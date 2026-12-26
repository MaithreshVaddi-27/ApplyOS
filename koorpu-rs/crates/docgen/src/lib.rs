//! Grounded profile loader, trace/gap extractor, LaTeX CV builder, and existing-TeX compiler.

use anyhow::Result;
use koorpu_core::{adapt_latex_source, detect_latex_engines, scan_posting_integrity, IntegrityFinding, LatexEngineKind};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Per-pass LaTeX timeout, mirroring the TS engine's 60 s spawnSync default
/// (audit 0.4). Without it a hung engine blocked `applyos-rs apply` forever.
pub const LATEX_PASS_TIMEOUT: Duration = Duration::from_secs(60);

/// Run a command to completion (capturing stdout) with a hard timeout.
/// Returns Ok(Some(stdout)) on exit, Ok(None) on timeout (child killed and
/// reaped), Err only when spawning/reading itself fails. Stdout is drained
/// by wait_with_output after exit; to avoid pipe-fill deadlock on chatty
/// children, callers redirect large output to a file instead (see compile).
pub(crate) fn run_with_timeout(cmd: &mut Command, timeout: Duration) -> std::io::Result<Option<(bool, Vec<u8>)>> {
    let mut child = cmd.spawn()?;
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait()? {
            Some(_) => {
                let out = child.wait_with_output()?;
                return Ok(Some((out.status.success(), out.stdout)));
            }
            None => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Ok(None);
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProfileBullet {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExperienceEntry {
    pub role: String,
    pub company: String,
    pub period: String,
    #[serde(default)]
    pub bullets: Vec<ProfileBullet>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EducationEntry {
    pub degree: String,
    pub school: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CandidateProfile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<u32>,
    pub name: String,
    pub email: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grad_year: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graduation_year: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stipend_floor: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ctc_floor: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice_period_days: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default, alias = "workingLanguages", skip_serializing_if = "Vec::is_empty")]
    pub working_languages: Vec<String>,
    #[serde(default)]
    pub experience: Vec<ExperienceEntry>,
    #[serde(default)]
    pub education: Vec<EducationEntry>,
}

/// TS `String(value)` spellings for the schemaVersion/stage error messages.
fn js_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::Null => "null".into(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => s.clone(),
        _ => "[object Object]".into(),
    }
}

/// Mirror of TS `validateProfile` (docgen/src/profile.ts): shape-only checks
/// with field-named `profile invalid: …` errors, in the same order.
pub fn validate_profile_value(value: &serde_json::Value) -> Result<Vec<String>> {
    let invalid = |msg: String| anyhow::anyhow!("profile invalid: {msg}");
    let Some(obj) = value.as_object() else {
        return Err(invalid("must be an object".into()));
    };
    // Lenient read: JSON null counts as absent for optional fields (older
    // Rust writers emitted nulls); writes omit them (skip_serializing_if).
    if let Some(v) = obj.get("schemaVersion").filter(|v| !v.is_null()) {
        let ok = v.as_u64() == Some(1) && v.is_number();
        if !ok {
            return Err(invalid(format!("schemaVersion {} is unsupported (want 1)", js_string(v))));
        }
    }
    for key in ["name", "email"] {
        let ok = obj.get(key).and_then(|v| v.as_str()).is_some_and(|s| !s.trim().is_empty());
        if !ok {
            return Err(invalid(format!("{key} must be a non-empty string")));
        }
    }
    for key in ["phone", "location", "summary", "documentType"] {
        if let Some(v) = obj.get(key).filter(|v| !v.is_null()) {
            if !v.is_string() {
                return Err(invalid(format!("{key} must be a string")));
            }
        }
    }
    if let Some(v) = obj.get("stage").filter(|v| !v.is_null()) {
        let stage = js_string(v);
        if !["student", "fresher", "experienced", "remote-global"].contains(&stage.as_str()) {
            return Err(invalid(format!(
                "stage must be one of student|fresher|experienced|remote-global (got {stage})"
            )));
        }
    }
    for key in ["graduationYear", "gradYear", "stipendFloor", "ctcFloor"] {
        if let Some(v) = obj.get(key).filter(|v| !v.is_null()) {
            if !v.is_number() {
                return Err(invalid(format!("{key} must be a number")));
            }
        }
    }
    let Some(skills) = obj.get("skills").and_then(|v| v.as_array()) else {
        return Err(invalid("skills must be an array of strings".into()));
    };
    for (i, s) in skills.iter().enumerate() {
        if !s.is_string() {
            return Err(invalid(format!("skills[{i}] must be a string")));
        }
    }
    let Some(experience) = obj.get("experience").and_then(|v| v.as_array()) else {
        return Err(invalid("experience must be an array".into()));
    };
    let mut warnings = Vec::new();
    for (i, raw) in experience.iter().enumerate() {
        let Some(entry) = raw.as_object() else {
            return Err(invalid(format!("experience[{i}] must be an object")));
        };
        for key in ["role", "company", "period"] {
            if !entry.get(key).is_some_and(|v| v.is_string()) {
                return Err(invalid(format!("experience[{i}].{key} must be a string")));
            }
        }
        let Some(bullets) = entry.get("bullets").and_then(|v| v.as_array()) else {
            return Err(invalid(format!("experience[{i}].bullets must be an array")));
        };
        for (j, b) in bullets.iter().enumerate() {
            let Some(bullet) = b.as_object() else {
                return Err(invalid(format!("experience[{i}].bullets[{j}] must be an object")));
            };
            if !bullet.get("text").is_some_and(|v| v.is_string()) {
                return Err(invalid(format!("experience[{i}].bullets[{j}].text must be a string")));
            }
            if let Some(src) = bullet.get("source").filter(|v| !v.is_null()) {
                if !src.is_string() {
                    return Err(invalid(format!("experience[{i}].bullets[{j}].source must be a string")));
                }
            }
            let has_source = bullet.get("source").and_then(|v| v.as_str()).is_some_and(|s| !s.is_empty());
            if !has_source {
                warnings.push(format!("experience[{i}].bullets[{j}] has no source (grounding gap)"));
            }
        }
    }
    let Some(education) = obj.get("education").and_then(|v| v.as_array()) else {
        return Err(invalid("education must be an array".into()));
    };
    for (i, raw) in education.iter().enumerate() {
        let Some(entry) = raw.as_object() else {
            return Err(invalid(format!("education[{i}] must be an object")));
        };
        for key in ["degree", "school"] {
            if !entry.get(key).is_some_and(|v| v.is_string()) {
                return Err(invalid(format!("education[{i}].{key} must be a string")));
            }
        }
        if let Some(y) = entry.get("year").filter(|v| !v.is_null()) {
            if !y.is_string() {
                return Err(invalid(format!("education[{i}].year must be a string")));
            }
        }
    }
    if let Some(links) = obj.get("links").filter(|v| !v.is_null()) {
        let Some(links) = links.as_array() else {
            return Err(invalid("links must be an array of strings".into()));
        };
        for (i, l) in links.iter().enumerate() {
            if !l.is_string() {
                return Err(invalid(format!("links[{i}] must be a string")));
            }
        }
    }
    if let Some(salary) = obj.get("salary").filter(|v| !v.is_null()) {
        let Some(salary) = salary.as_object() else {
            return Err(invalid("salary must be an object".into()));
        };
        for key in ["stipendFloor", "ctcFloor"] {
            if let Some(v) = salary.get(key).filter(|v| !v.is_null()) {
                if !v.is_number() {
                    return Err(invalid(format!("salary.{key} must be a number")));
                }
            }
        }
    }
    if let Some(source) = obj.get("source").filter(|v| !v.is_null()) {
        let Some(source) = source.as_object() else {
            return Err(invalid("source must be an object".into()));
        };
        let profile = source.get("profile").and_then(|v| v.as_str());
        if profile.is_none_or(|s| s.trim().is_empty()) {
            return Err(invalid("source.profile must name the markdown profile it was derived from".into()));
        }
        if let Some(g) = source.get("generated").filter(|v| !v.is_null()) {
            if !g.is_string() {
                return Err(invalid("source.generated must be a string".into()));
            }
        }
        let profile_path = profile.expect("checked non-empty above");
        if !Path::new(profile_path).exists() {
            return Err(invalid(format!("source.profile \"{profile_path}\" does not exist")));
        }
    }
    Ok(warnings)
}

impl CandidateProfile {
    pub fn from_file(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)?;
        let value: serde_json::Value = serde_json::from_str(&raw)
            .map_err(|_| anyhow::anyhow!("profile invalid: {} is not valid JSON", path.display()))?;
        let warnings = validate_profile_value(&value)?;
        for w in &warnings {
            eprintln!("warning: profile: {w}");
        }
        let p: Self = serde_json::from_value(value)
            .map_err(|e| anyhow::anyhow!("profile invalid: {e}"))?;
        Ok(p)
    }
}

const SHORT_TECH_KEYWORDS: &[&str] = &["go", "sql", "aws", "gcp", "c++", "c#", "k8s", "git", "ts", "js", "py"];

/// Keyword coverage vs honest missing keywords (preserves short tech terms like `go`/`sql`/`aws`).
pub fn keyword_gaps(title: &str, description: &str, skills: &[String]) -> (Vec<String>, Vec<String>) {
    let noise: HashSet<&str> = [
        "with", "will", "from", "have", "this", "that", "team", "work", "role", "your", "their",
        "join", "help", "strong", "more", "than", "also", "such", "about", "into", "software",
        "engineer", "engineering", "developer", "backend", "frontend", "fullstack", "systems",
        "build", "building", "experience", "years", "year", "looking", "using", "design",
        "services", "requirements", "required", "preferred", "responsibilities", "solutions",
        "ability", "skills", "skill", "including", "across", "must", "within", "platform",
        "product", "company", "fast", "high", "scale", "scalable", "good", "great", "plus",
        "bonus", "knowledge", "understanding", "fundamentals", "apis", "api", "batch", "only",
        "graduates", "fresher", "intern", "internship", "remote", "hybrid", "india", "global",
        // Compensation/legal boilerplate is never a skill gap (manual-probe repro).
        "salary", "compensation", "stipend", "bond", "monthly", "month", "months",
        "apply", "applies", "indemnity", "notice", "period",
    ]
    .into_iter()
    .collect();

    let mut freq: BTreeMap<String, usize> = BTreeMap::new();
    let add_words = |txt: &str, weight: usize, map: &mut BTreeMap<String, usize>| {
        for raw_tok in txt
            .to_lowercase()
            .split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '+' | '#' | '.'))
        {
            let tok = raw_tok.trim_matches('.');
            let is_numeric_only = !tok.is_empty() && tok.bytes().all(|b| b.is_ascii_digit());
            if !is_numeric_only
                && (tok.len() > 3 || SHORT_TECH_KEYWORDS.contains(&tok))
                && !noise.contains(tok)
            {
                *map.entry(tok.to_string()).or_insert(0) += weight;
            }
        }
    };
    add_words(title, 2, &mut freq);
    add_words(description, 1, &mut freq);

    let mut ranked: Vec<(String, usize)> = freq.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let prof_lower: Vec<String> = skills.iter().map(|s| s.to_lowercase()).collect();
    let mut covered = Vec::new();
    let mut missing = Vec::new();
    for (kw, _) in ranked.into_iter().take(12) {
        if prof_lower.iter().any(|s| s.contains(&kw) || kw.contains(s.as_str())) {
            covered.push(kw);
        } else if missing.len() < 5 {
            missing.push(kw);
        }
    }
    (covered, missing)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClaimTrace {
    pub claim: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationPack {
    pub resume_markdown: String,
    pub pitch: String,
    pub follow_up: String,
    pub traces: Vec<ClaimTrace>,
    pub gaps: Vec<String>,
    pub tex: String,
    pub template_kind: String,
    /// Posting-integrity findings (re-audit gate, TS mirror). Empty ⇒ omitted.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub integrity_findings: Vec<IntegrityFinding>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AtsCheckResult {
    pub checked: bool,
    pub ok: bool,
    pub extracted_chars: usize,
    pub reason: String,
}

/// Rank existing profile bullets strictly by posting keyword matches; preserve trace sources.
pub fn select_grounded_traces(profile: &CandidateProfile, keywords: &[String], take: usize) -> Vec<ClaimTrace> {
    let mut all: Vec<(usize, ClaimTrace)> = profile
        .experience
        .iter()
        .enumerate()
        .flat_map(|(i, e)| {
            e.bullets.iter().enumerate().map(move |(j, b)| {
                let lower = b.text.to_lowercase();
                let hits = keywords.iter().filter(|k| lower.contains(&k.to_lowercase())).count();
                let source = b
                    .source
                    .clone()
                    .unwrap_or_else(|| format!("experience[{i}].bullets[{j}]"));
                (hits, ClaimTrace { claim: b.text.clone(), source })
            })
        })
        .collect();
    all.sort_by_key(|a| std::cmp::Reverse(a.0));
    all.into_iter().take(take).map(|(_, t)| t).collect()
}

/// Rank existing profile bullets strictly by posting keyword matches; never invents bullets.
pub fn select_grounded_bullets(profile: &CandidateProfile, keywords: &[String], take: usize) -> Vec<String> {
    select_grounded_traces(profile, keywords, take)
        .into_iter()
        .map(|t| t.claim)
        .collect()
}

/// Escape user/posting text cleanly so special chars (`# $ % & _ { } ~ ^ \`) never break LaTeX.
pub fn escape_latex(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\textbackslash{}"),
            '#' | '$' | '%' | '&' | '_' | '{' | '}' => {
                out.push('\\');
                out.push(ch);
            }
            '~' => out.push_str("\\textasciitilde{}"),
            '^' => out.push_str("\\textasciicircum{}"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn split_name(full_name: &str) -> (&str, &str) {
    let trimmed = full_name.trim();
    match trimmed.rsplit_once(char::is_whitespace) {
        Some((first, last)) if !first.is_empty() && !last.is_empty() => (first.trim(), last.trim()),
        _ => (trimmed, ""),
    }
}

pub fn render_moderncv(profile: &CandidateProfile, bullets: &[String]) -> String {
    let (first, last) = split_name(&profile.name);
    let last_safe = if last.is_empty() { first } else { last };
    let loc_line = profile
        .location
        .as_deref()
        .filter(|l| !l.trim().is_empty())
        .map(|l| format!("\\address{{{}}}{{}}{{}}\n", escape_latex(l)))
        .unwrap_or_default();
    let phone_line = profile
        .phone
        .as_deref()
        .filter(|p| !p.trim().is_empty())
        .map(|p| format!("\\phone[mobile]{{{}}}\n", escape_latex(p)))
        .unwrap_or_default();
    let summary_sec = profile
        .summary
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| format!("\\section{{Profile Summary}}\n{}\n\n", escape_latex(s)))
        .unwrap_or_default();
    let skills = profile.skills.iter().map(|s| escape_latex(s)).collect::<Vec<_>>().join(", ");
    let bullet_items = if bullets.is_empty() {
        "  \\item No matching experience bullets provided in profile.".to_string()
    } else {
        bullets.iter().map(|b| format!("  \\item {}", escape_latex(b))).collect::<Vec<_>>().join("\n")
    };

    let edu_sec = if profile.education.is_empty() {
        String::new()
    } else {
        let items: String = profile
            .education
            .iter()
            .map(|e| {
                format!(
                    "\\cventry{{{}}}{{{}}}{{{}}}{{}}{{}}{{}}\n",
                    escape_latex(e.year.as_deref().unwrap_or("")),
                    escape_latex(&e.degree),
                    escape_latex(&e.school)
                )
            })
            .collect();
        format!("\\section{{Education}}\n{items}\n")
    };
    let exp_sec = if profile.experience.is_empty() {
        String::new()
    } else {
        let entries: String = profile
            .experience
            .iter()
            .map(|ex| {
                let role_bullets: String = ex
                    .bullets
                    .iter()
                    .take(4)
                    .map(|b| format!("\\item {}", escape_latex(&b.text)))
                    .collect::<Vec<_>>()
                    .join("\n");
                let body = if role_bullets.is_empty() {
                    String::new()
                } else {
                    format!("\\begin{{itemize}}\n{role_bullets}\n\\end{{itemize}}")
                };
                format!(
                    "\\cventry{{{}}}{{{}}}{{{}}}{{}}{{}}{{{body}}}\n",
                    escape_latex(&ex.period),
                    escape_latex(&ex.role),
                    escape_latex(&ex.company)
                )
            })
            .collect();
        format!("\\section{{Experience}}\n{entries}\n")
    };

    // Avoid duplicating experience bullets into "Relevant Highlights" when structured Experience exists.
    let highlights_sec = if profile.experience.is_empty() {
        format!(
            "\\section{{Relevant Highlights}}\n\\begin{{itemize}}\n{bullet_items}\n\\end{{itemize}}\n\n"
        )
    } else {
        String::new()
    };

    format!(
        "\\documentclass[11pt,a4paper,sans]{{moderncv}}\n\
\\moderncvstyle{{banking}}\n\
\\moderncvcolor{{blue}}\n\
\\usepackage[utf8]{{inputenc}}\n\
\\usepackage[scale=0.80]{{geometry}}\n\
\\nopagenumbers{{}}\n\
\\AtBeginDocument{{\\renewcommand*{{\\labelitemi}}{{\\textbullet}}\\renewcommand*{{\\mobilephonesymbol}}{{Tel:~}}\\renewcommand*{{\\emailsymbol}}{{Email:~}}\\renewcommand*{{\\addresssymbol}}{{}}}}\n\
\\name{{{}}}{{{}}}\n\
{loc_line}{phone_line}\\email{{{}}}\n\n\
\\begin{{document}}\n\
\\makecvtitle\n\n\
{summary_sec}{exp_sec}\\section{{Core Skills}}\n\
{skills}\n\n\
{highlights_sec}{edu_sec}\\end{{document}}\n",
        escape_latex(first),
        escape_latex(last_safe),
        escape_latex(&profile.email),
    )
}

pub fn render_custom_template(
    template: &str,
    profile: &CandidateProfile,
    company: &str,
    title: &str,
    bullets: &[String],
) -> String {
    let (first, last) = split_name(&profile.name);
    let skills = profile.skills.iter().map(|s| escape_latex(s)).collect::<Vec<_>>().join(", ");
    let bullet_items = bullets.iter().map(|b| format!("\\item {}", escape_latex(b))).collect::<Vec<_>>().join("\n");
    template
        .replace("{{NAME}}", &escape_latex(&profile.name))
        .replace("{{FIRST_NAME}}", &escape_latex(first))
        .replace("{{LAST_NAME}}", &escape_latex(last))
        .replace("{{EMAIL}}", &escape_latex(&profile.email))
        .replace("{{PHONE}}", &escape_latex(profile.phone.as_deref().unwrap_or("")))
        .replace("{{LOCATION}}", &escape_latex(profile.location.as_deref().unwrap_or("")))
        .replace("{{TARGET_COMPANY}}", &escape_latex(company))
        .replace("{{TARGET_ROLE}}", &escape_latex(title))
        .replace("{{SUMMARY}}", &escape_latex(profile.summary.as_deref().unwrap_or("")))
        .replace("{{SKILLS}}", &skills)
        .replace("{{BULLETS}}", &bullet_items)
}

pub fn build_application_pack(
    profile: &CandidateProfile,
    company: &str,
    title: &str,
    description: &str,
    custom_template: Option<&str>,
    use_moderncv: bool,
) -> ApplicationPack {
    let (covered, gaps) = keyword_gaps(title, description, &profile.skills);
    let traces = select_grounded_traces(profile, &covered, 6);
    let bullets: Vec<String> = traces.iter().map(|t| t.claim.clone()).collect();

    let (tex, template_kind) = if let Some(tpl) = custom_template {
        (render_custom_template(tpl, profile, company, title, &bullets), "custom".to_string())
    } else if use_moderncv {
        (render_moderncv(profile, &bullets), "moderncv".to_string())
    } else {
        (render_standalone_cv(profile, &bullets), "standalone".to_string())
    };

    let summary_md = profile
        .summary
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| format!("\n## Summary\n{}\n", s.trim()))
        .unwrap_or_default();
    let exp_or_highlights_md = if !profile.experience.is_empty() {
        let entries: Vec<String> = profile
            .experience
            .iter()
            .map(|ex| {
                let items: Vec<String> = ex.bullets.iter().take(4).map(|b| format!("- {}", b.text)).collect();
                format!("### {} — {} ({})\n{}", ex.role, ex.company, ex.period, items.join("\n"))
            })
            .collect();
        format!("## Experience\n{}\n", entries.join("\n\n"))
    } else {
        let md_bullets = bullets.iter().map(|b| format!("- {b}")).collect::<Vec<_>>().join("\n");
        format!(
            "## Relevant Highlights\n{}\n",
            if md_bullets.is_empty() { "- (No matching bullets in profile)" } else { &md_bullets }
        )
    };
    let edu_md = if profile.education.is_empty() {
        String::new()
    } else {
        let lines: Vec<String> = profile
            .education
            .iter()
            .map(|e| format!("- {} — {} ({})", e.degree, e.school, e.year.as_deref().unwrap_or("")))
            .collect();
        format!("\n## Education\n{}\n", lines.join("\n"))
    };
    let resume_markdown = format!(
        "# {}\n{}{}\n\n## Core Skills\n{}\n\n{}{edu_md}",
        profile.name,
        profile.email,
        summary_md,
        profile.skills.join(", "),
        exp_or_highlights_md,
    );
    let pitch = format!(
        "Applying for {title} at {company}. Core alignment: {}.",
        if covered.is_empty() { "profile foundation".into() } else { covered.join(", ") }
    )
    .chars()
    .take(600)
    .collect();
    let follow_up = format!("Following up on my application for {title} at {company}. Happy to share additional project details.");

    ApplicationPack {
        resume_markdown,
        pitch,
        follow_up,
        traces,
        gaps,
        tex,
        template_kind,
        integrity_findings: scan_posting_integrity(description),
    }
}

/// Build the TS-shaped DocumentManifest (manual-test parity fix 2026-12-11):
/// the manifest FILE now matches `tools/verify_pdf.py --manifest` expectations
/// (claims cross-checked against the PDF text layer, page budget, ATS facts,
/// contentSha256 provenance) instead of reusing the apply-result summary.
pub fn build_document_manifest(
    pack: &ApplicationPack,
    posting_url: &str,
    title: &str,
    company: &str,
    profile_label: &str,
) -> serde_json::Value {
    use sha2::{Digest, Sha256};
    let claims: Vec<serde_json::Value> = pack
        .traces
        .iter()
        .map(|t| {
            let grounded = !t.source.trim().is_empty();
            let mut claim = serde_json::json!({ "text": t.claim, "grounded": grounded });
            if grounded {
                claim["source"] = serde_json::Value::String(t.source.clone());
            }
            claim
        })
        .collect();
    let ungrounded: Vec<&str> = pack
        .traces
        .iter()
        .filter(|t| t.source.trim().is_empty())
        .map(|t| t.claim.as_str())
        .collect();
    let mut hasher = Sha256::new();
    hasher.update(pack.resume_markdown.as_bytes());
    serde_json::json!({
        "documentVersion": 1,
        "documentType": "resume",
        "posting": { "url": posting_url, "title": title, "company": company },
        "profile": profile_label,
        "claims": claims,
        "ungrounded": ungrounded,
        "gaps": pack.gaps,
        "pageBudget": { "document": "resume", "pages": 1, "required": 1 },
        "ats": {
            "extractable": !pack.resume_markdown.trim().is_empty(),
            "chars": pack.resume_markdown.encode_utf16().count(),
        },
        "contentSha256": format!("{:x}", hasher.finalize()),
    })
}

/// Extract text layer via `pdftotext` when installed to confirm ATS readability.
/// Phase D: the candidate email must also survive as literal text — a PDF
/// whose contact line garbles/mangles it must not pass on name+length alone.
pub fn verify_pdf_ats(pdf_path: &Path, expected_name: &str, expected_email: &str) -> AtsCheckResult {
    let Ok(out) = Command::new("pdftotext").arg(pdf_path).arg("-").output() else {
        return AtsCheckResult { checked: false, ok: false, extracted_chars: 0, reason: "pdftotext not found".into() };
    };
    if !out.status.success() {
        return AtsCheckResult { checked: true, ok: false, extracted_chars: 0, reason: "pdftotext exited non-zero".into() };
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let trimmed = text.trim();
    let lower = trimmed.to_lowercase();
    let has_name = expected_name.trim().is_empty() || lower.contains(&expected_name.trim().to_lowercase());
    let has_email = expected_email.trim().is_empty() || lower.contains(&expected_email.trim().to_lowercase());
    let ok = trimmed.len() >= 40 && has_name && has_email;
    AtsCheckResult {
        checked: true,
        ok,
        extracted_chars: trimmed.len(),
        reason: if ok {
            "extractable ATS text layer verified (name + email present)".into()
        } else {
            "extracted PDF text too short or missing candidate name/email".into()
        },
    }
}

pub fn render_standalone_cv(profile: &CandidateProfile, bullets: &[String]) -> String {
    let contact = std::iter::once(escape_latex(&profile.email))
        .chain(profile.phone.as_deref().map(escape_latex))
        .chain(profile.location.as_deref().map(escape_latex))
        .collect::<Vec<_>>()
        .join(" \\quad|\\quad ");

    let skills = profile.skills.iter().map(|s| escape_latex(s)).collect::<Vec<_>>().join(", ");
    let bullet_items = if bullets.is_empty() {
        "  \\item No matching experience bullets provided in profile.".to_string()
    } else {
        bullets
            .iter()
            .map(|b| format!("  \\item {}", escape_latex(b)))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let summary_sec = profile
        .summary
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| format!("\\section*{{Profile Summary}}\n{}\n\n", escape_latex(s)))
        .unwrap_or_default();
    let edu_sec = if profile.education.is_empty() {
        String::new()
    } else {
        let items = profile
            .education
            .iter()
            .map(|e| {
                format!(
                    "  \\item \\textbf{{{}}} — {} ({})",
                    escape_latex(&e.degree),
                    escape_latex(&e.school),
                    escape_latex(e.year.as_deref().unwrap_or(""))
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        format!("\\section*{{Education}}\n\\begin{{itemize}}\n{items}\n\\end{{itemize}}\n\n")
    };

    format!(
        "\\documentclass[11pt,a4paper]{{article}}\n\
\\usepackage[T1]{{fontenc}}\n\
\\usepackage[utf8]{{inputenc}}\n\
\\usepackage[margin=0.7in]{{geometry}}\n\
\\pagestyle{{empty}}\n\
\\begin{{document}}\n\
{{\\LARGE \\textbf{{{}}}}}\\\\[2pt]\n\
{contact}\n\n\
{summary_sec}\\section*{{Core Skills}}\n\
{skills}\n\n\
\\section*{{Relevant Highlights}}\n\
\\begin{{itemize}}\n\
{bullet_items}\n\
\\end{{itemize}}\n\n\
{edu_sec}\\end{{document}}\n",
        escape_latex(&profile.name)
    )
}

/// Compile a `.tex` file with `-no-shell-escape`, per-PID isolated writable cache dirs,
/// and up to 2 passes if TeX requests a cross-reference rerun.
pub fn compile_with_existing_latex(
    tex_path: &Path,
    out_dir: &Path,
    preferred: Option<LatexEngineKind>,
) -> Result<Option<(LatexEngineKind, PathBuf)>> {
    let discovery = detect_latex_engines(preferred);
    if discovery.available.is_empty() {
        return Ok(None);
    }
    std::fs::create_dir_all(out_dir)?;
    let pid = std::process::id();
    let texmf = std::env::temp_dir().join(format!("applyos-rs-texmf-{pid}"));
    let _ = std::fs::create_dir_all(texmf.join("var"));
    let _ = std::fs::create_dir_all(texmf.join("cache"));

    let raw_tex = std::fs::read_to_string(tex_path)?;
    let stem = tex_path.file_stem().and_then(|s| s.to_str()).unwrap_or("cv");
    let pdf_path = out_dir.join(format!("{stem}.pdf"));

    for eng in discovery.available {
        let (adapted_tex, adapted) = adapt_latex_source(&raw_tex, eng.kind);
        let adapted_name = format!(".adapted-{stem}-{pid}.tex");
        let build_tex = if adapted {
            let p = out_dir.join(&adapted_name);
            std::fs::write(&p, adapted_tex)?;
            p
        } else {
            tex_path.to_path_buf()
        };
        let build_stem = build_tex.file_stem().and_then(|s| s.to_str()).unwrap_or(stem);

        let mut succeeded = false;
        for pass in 0..2 {
            // stdout goes to a file: polling try_wait must never deadlock on a
            // full pipe, and the log stays available for the rerun check.
            let log_path = out_dir.join(format!(".applyos-latex-{pid}-{pass}.log"));
            let log_file = match std::fs::File::create(&log_path) {
                Ok(f) => f,
                Err(_) => break,
            };
            let mut cmd = Command::new(&eng.command);
            cmd.env("TEXMFVAR", texmf.join("var"))
                .env("TEXMFCACHE", texmf.join("cache"))
                .args([
                    "-interaction=nonstopmode",
                    "-halt-on-error",
                    "-no-shell-escape",
                    &format!("-output-directory={}", out_dir.display()),
                ])
                .arg(&build_tex)
                .stdout(Stdio::from(log_file))
                .stderr(Stdio::null());
            match run_with_timeout(&mut cmd, LATEX_PASS_TIMEOUT) {
                Ok(Some((exit_ok, stdout))) => {
                    if !exit_ok {
                        let _ = std::fs::remove_file(&log_path);
                        succeeded = false;
                        break;
                    }
                    let mut txt = String::from_utf8_lossy(&stdout).to_string();
                    if txt.is_empty() {
                        if let Ok(mut f) = std::fs::File::open(&log_path) {
                            let _ = f.read_to_string(&mut txt);
                        }
                    }
                    let _ = std::fs::remove_file(&log_path);
                    succeeded = true;
                    if pass == 0 && (txt.contains("Rerun to get") || txt.contains("Rerun LaTeX")) {
                        continue;
                    }
                    break;
                }
                Ok(None) => {
                    // Timeout: kill already happened in run_with_timeout.
                    let _ = std::fs::remove_file(&log_path);
                    succeeded = false;
                    break;
                }
                Err(_) => {
                    let _ = std::fs::remove_file(&log_path);
                    succeeded = false;
                    break;
                }
            }
        }

        let built_pdf = out_dir.join(format!("{build_stem}.pdf"));
        if succeeded && built_pdf.exists() {
            if built_pdf != pdf_path {
                let _ = std::fs::rename(&built_pdf, &pdf_path);
            }
            for ext in ["aux", "log", "out"] {
                let _ = std::fs::remove_file(out_dir.join(format!("{stem}.{ext}")));
                let _ = std::fs::remove_file(out_dir.join(format!("{build_stem}.{ext}")));
            }
            let _ = std::fs::remove_file(out_dir.join(&adapted_name));
            return Ok(Some((eng.kind, pdf_path)));
        }
        let _ = std::fs::remove_file(out_dir.join(&adapted_name));
    }
    Ok(None)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterviewPrep {
    pub company: String,
    pub role: String,
    pub aligned_keywords: Vec<String>,
    pub gaps: Vec<String>,
    pub star_stories: Vec<ClaimTrace>,
    pub technical_prompts: Vec<String>,
    pub gap_mitigations: Vec<String>,
    pub markdown: String,
}

/// Build an offline, grounded STAR + technical interview preparation guide from profile + posting text.
pub fn build_interview_prep(
    profile: &CandidateProfile,
    company: &str,
    role: &str,
    description: &str,
) -> InterviewPrep {
    let (covered, gaps) = keyword_gaps(role, description, &profile.skills);
    let star_stories = select_grounded_traces(profile, &covered, 5);
    let technical_prompts: Vec<String> = covered
        .iter()
        .take(5)
        .map(|kw| format!("Walk through a production decision or bottleneck you solved using {kw}."))
        .collect();
    let gap_mitigations: Vec<String> = gaps
        .iter()
        .map(|g| format!("'{g}' is not listed in your profile; prepare how adjacent fundamentals transfer without claiming direct experience."))
        .collect();

    let stories_md = if star_stories.is_empty() {
        "- Add experience bullets in profile.json to generate grounded STAR stories.".into()
    } else {
        star_stories
            .iter()
            .map(|s| format!("- {} (`{}`)", s.claim, s.source))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let tech_md = if technical_prompts.is_empty() {
        "- Explain your flagship architecture end-to-end (requirements, trade-offs, verification).".into()
    } else {
        technical_prompts.iter().map(|q| format!("- {q}")).collect::<Vec<_>>().join("\n")
    };
    let gap_md = if gap_mitigations.is_empty() {
        "- None detected against extracted posting terms.".into()
    } else {
        gap_mitigations.iter().map(|g| format!("- {g}")).collect::<Vec<_>>().join("\n")
    };
    let markdown = format!(
        "# Interview Prep: {role} @ {company}\n\n\
         **Candidate:** {}\n\n\
         ## Grounded STAR Proof Points\n{stories_md}\n\n\
         ## Technical Deep-Dive Prompts\n{tech_md}\n\n\
         ## Honest Gap Preparation\n{gap_md}\n",
        profile.name
    );

    InterviewPrep {
        company: company.to_string(),
        role: role.to_string(),
        aligned_keywords: covered,
        gaps,
        star_stories,
        technical_prompts,
        gap_mitigations,
        markdown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn run_with_timeout_kills_hung_children() {
        let started = Instant::now();
        let mut sleep_cmd = Command::new("sleep");
        let out = run_with_timeout(sleep_cmd.arg("10"), Duration::from_millis(200))
            .expect("spawn sleep");
        assert!(out.is_none(), "hung child must time out, got {out:?}");
        assert!(started.elapsed() < Duration::from_secs(5), "timeout took {:?}", started.elapsed());
        let mut cmd = Command::new("true");
        let ok = run_with_timeout(&mut cmd, Duration::from_secs(5)).expect("spawn true");
        assert_eq!(ok, Some((true, Vec::new())));
    }

    #[test]
    fn document_manifest_matches_ts_shape_with_provenance_hash() {
        use sha2::{Digest, Sha256};
        let pack = ApplicationPack {
            resume_markdown: "# Priya Nair\n".into(),
            pitch: String::new(),
            follow_up: String::new(),
            traces: vec![
                ClaimTrace { claim: "Built ETL".into(), source: "experience[0]".into() },
                ClaimTrace { claim: "Unsourced claim".into(), source: String::new() },
            ],
            gaps: vec!["kubernetes".into()],
            tex: String::new(),
            template_kind: "standalone".into(),
            integrity_findings: Vec::new(),
        };
        let m = build_document_manifest(&pack, "https://x/1", "Backend Intern", "Finlytics", "profile.json");
        assert_eq!(m["documentType"], "resume");
        assert_eq!(m["pageBudget"], serde_json::json!({"document": "resume", "pages": 1, "required": 1}));
        assert_eq!(m["claims"][0]["grounded"], true);
        assert_eq!(m["claims"][1]["grounded"], false);
        assert_eq!(m["ungrounded"], serde_json::json!(["Unsourced claim"]));
        let mut h = Sha256::new();
        h.update(pack.resume_markdown.as_bytes());
        assert_eq!(m["contentSha256"], format!("{:x}", h.finalize()));
    }

    #[test]
    fn escapes_latex_and_keeps_missing_keywords_honestly_as_gaps() {
        assert_eq!(escape_latex("40% & $5k_saved"), "40\\% \\& \\$5k\\_saved");
        let prof = CandidateProfile {
            name: "Asha Rao".into(),
            email: "asha@example.com".into(),
            skills: vec!["Python".into(), "SQL".into()],
            experience: vec![ExperienceEntry {
                role: "Intern".into(),
                company: "Acme".into(),
                period: "2025".into(),
                bullets: vec![ProfileBullet { text: "Built Python ETL cutting latency by 40%".into(), source: Some("exp[0]".into()) }],
            }],
            ..Default::default()
        };
        let (covered, missing) = keyword_gaps("Rust Python Engineer", "Need Python and Kubernetes experience", &prof.skills);
        assert!(covered.contains(&"python".to_string()));
        assert!(missing.iter().any(|m| m == "kubernetes" || m == "rust"));
        let (_, comp_missing) = keyword_gaps("Intern", "Monthly stipend. Service bond of 2 years applies with indemnity.", &prof.skills);
        for w in ["salary", "stipend", "bond", "monthly", "applies", "indemnity"] {
            assert!(!comp_missing.iter().any(|m| m == w), "boilerplate {w} reported as gap");
        }
        let selected = select_grounded_bullets(&prof, &["python".into()], 3);
        let tex = render_standalone_cv(&prof, &selected);
        assert!(tex.contains("40\\%"));
        assert!(!tex.contains("kubernetes"));

        let pack = build_application_pack(&prof, "Acme", "Rust Python Engineer", "Need Python and Kubernetes 2026 backend systems", None, true);
        assert_eq!(pack.template_kind, "moderncv");
        assert!(pack.tex.contains("\\documentclass[11pt,a4paper,sans]{moderncv}"));
        assert!(!pack.tex.contains("\\section{Relevant Highlights}"), "must not duplicate experience bullets");
        assert!(pack.resume_markdown.contains("## Experience"));
        assert!(!pack.gaps.iter().any(|g| g == "2026" || g == "backend" || g == "systems"));
        assert_eq!(pack.traces[0].source, "exp[0]");

        let prep = build_interview_prep(&prof, "Acme", "Rust Python Engineer", "Need Python and Kubernetes");
        assert!(prep.aligned_keywords.contains(&"python".to_string()));
        assert_eq!(prep.star_stories[0].source, "exp[0]");
        assert!(prep.markdown.contains("Honest Gap Preparation"));
    }
}
