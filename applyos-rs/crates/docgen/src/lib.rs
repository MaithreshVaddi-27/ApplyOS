//! Grounded profile loader, trace/gap extractor, LaTeX CV builder, and existing-TeX compiler.

use anyhow::{bail, Result};
use applyos_core::{adapt_latex_source, detect_latex_engines, LatexEngineKind};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProfileBullet {
    pub text: String,
    #[serde(default)]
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
    #[serde(default)]
    pub year: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CandidateProfile {
    #[serde(default)]
    pub schema_version: Option<u32>,
    pub name: String,
    pub email: String,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub stage: Option<String>,
    #[serde(default)]
    pub grad_year: Option<u32>,
    #[serde(default)]
    pub graduation_year: Option<u32>,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub experience: Vec<ExperienceEntry>,
    #[serde(default)]
    pub education: Vec<EducationEntry>,
}

impl CandidateProfile {
    pub fn from_file(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)?;
        let p: Self = serde_json::from_str(&raw)?;
        if p.name.trim().is_empty() || p.email.trim().is_empty() {
            bail!("profile invalid: name and email must be non-empty strings");
        }
        Ok(p)
    }
}

/// Keyword coverage vs honest missing keywords (never stuffed into resume bullets).
pub fn keyword_gaps(title: &str, description: &str, skills: &[String]) -> (Vec<String>, Vec<String>) {
    let noise: HashSet<&str> = [
        "with", "will", "from", "have", "this", "that", "team", "work", "role", "your", "their",
        "join", "help", "strong", "more", "than", "also", "such", "about", "into",
    ]
    .into_iter()
    .collect();

    let mut freq: BTreeMap<String, usize> = BTreeMap::new();
    let add_words = |txt: &str, weight: usize, map: &mut BTreeMap<String, usize>| {
        for tok in txt
            .to_lowercase()
            .split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '+' | '#' | '.'))
        {
            if tok.len() > 3 && !noise.contains(tok) {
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

/// Rank existing profile bullets strictly by posting keyword matches; never invents bullets.
pub fn select_grounded_bullets(profile: &CandidateProfile, keywords: &[String], take: usize) -> Vec<String> {
    let mut all: Vec<(usize, String)> = profile
        .experience
        .iter()
        .flat_map(|e| e.bullets.iter())
        .map(|b| {
            let lower = b.text.to_lowercase();
            let hits = keywords.iter().filter(|k| lower.contains(&k.to_lowercase())).count();
            (hits, b.text.clone())
        })
        .collect();
    all.sort_by_key(|a| std::cmp::Reverse(a.0));
    all.into_iter().take(take).map(|(_, text)| text).collect()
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

    format!(
        "\\documentclass[11pt,a4paper]{{article}}\n\
\\usepackage[T1]{{fontenc}}\n\
\\usepackage[utf8]{{inputenc}}\n\
\\usepackage[margin=0.7in]{{geometry}}\n\
\\pagestyle{{empty}}\n\
\\begin{{document}}\n\
{{\\LARGE \\textbf{{{}}}}}\\\\[2pt]\n\
{contact}\n\n\
\\section*{{Core Skills}}\n\
{skills}\n\n\
\\section*{{Relevant Highlights}}\n\
\\begin{{itemize}}\n\
{bullet_items}\n\
\\end{{itemize}}\n\
\\end{{document}}\n",
        escape_latex(&profile.name)
    )
}

/// Compile a `.tex` file with `-no-shell-escape` and isolated writable cache dirs across
/// whichever TeX engine is installed, returning `Ok(None)` cleanly if compilation isn't possible.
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
    let texmf = std::env::temp_dir().join("applyos-rs-texmf");
    let _ = std::fs::create_dir_all(texmf.join("var"));
    let _ = std::fs::create_dir_all(texmf.join("cache"));

    let raw_tex = std::fs::read_to_string(tex_path)?;
    let stem = tex_path.file_stem().and_then(|s| s.to_str()).unwrap_or("cv");
    let pdf_path = out_dir.join(format!("{stem}.pdf"));

    for eng in discovery.available {
        let (adapted_tex, adapted) = adapt_latex_source(&raw_tex, eng.kind);
        let build_tex = if adapted {
            let p = out_dir.join(format!(".adapted-{stem}.tex"));
            std::fs::write(&p, adapted_tex)?;
            p
        } else {
            tex_path.to_path_buf()
        };

        let status = Command::new(&eng.command)
            .env("TEXMFVAR", texmf.join("var"))
            .env("TEXMFCACHE", texmf.join("cache"))
            .args([
                "-interaction=nonstopmode",
                "-halt-on-error",
                "-no-shell-escape",
                &format!("-output-directory={}", out_dir.display()),
            ])
            .arg(&build_tex)
            .output();

        if let Ok(out) = status {
            if out.status.success() && pdf_path.exists() {
                return Ok(Some((eng.kind, pdf_path)));
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let selected = select_grounded_bullets(&prof, &["python".into()], 3);
        let tex = render_standalone_cv(&prof, &selected);
        assert!(tex.contains("40\\%"));
        assert!(!tex.contains("kubernetes"));
    }
}
