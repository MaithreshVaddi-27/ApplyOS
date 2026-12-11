// Guided setup wizard (Phase B, decision #9): a beginner-friendly prompt loop
// on the existing `setup` command. No new commands, no schema change — it
// writes the same schemaVersion-1 `profile.json` the flags path writes.
// Deterministic: no LLM, no network. Eligibility-relevant fields (graduation
// year, stipend/CTC floors, notice period) are asked only because the
// matching gates use them, and each prompt says so.
use anyhow::{bail, Result};
use applyos_docgen::{CandidateProfile, EducationEntry, ExperienceEntry, ProfileBullet};
use std::io::{BufRead, Write};

pub const STAGES: [&str; 4] = ["student", "fresher", "experienced", "remote-global"];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RawExperience {
    pub role: String,
    pub company: String,
    pub period: String,
    pub bullet: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WizardAnswers {
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub location: Option<String>,
    pub stage: String,
    pub grad_year: Option<String>,
    pub degree: Option<String>,
    pub school: Option<String>,
    pub skills: String,
    pub summary: Option<String>,
    pub stipend_floor: Option<String>,
    pub ctc_floor: Option<String>,
    pub notice_period_days: Option<String>,
    pub experience: Vec<RawExperience>,
}

fn opt(s: &Option<String>) -> Option<String> {
    s.as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
}

fn parse_u32_range(raw: &str, label: &str, lo: u32, hi: u32) -> std::result::Result<u32, String> {
    match raw.trim().parse::<u32>() {
        Ok(v) if (lo..=hi).contains(&v) => Ok(v),
        _ => Err(format!(
            "{label} must be a whole number between {lo} and {hi} (got {raw:?})"
        )),
    }
}

fn parse_positive_f64(raw: &str, label: &str) -> std::result::Result<f64, String> {
    match raw.trim().parse::<f64>() {
        Ok(v) if v.is_finite() && v > 0.0 => Ok(v),
        _ => Err(format!(
            "{label} must be a number greater than 0 (got {raw:?})"
        )),
    }
}

/// Build + validate a profile from raw wizard answers. Errors name the field
/// so the caller can fix exactly one thing. Nothing is fabricated: blank
/// optional answers stay absent, never defaulted to invented values.
pub fn build_profile(a: &WizardAnswers) -> std::result::Result<CandidateProfile, String> {
    let name = a.name.trim().to_string();
    if name.is_empty() {
        return Err("name must not be empty".into());
    }
    let email = a.email.trim().to_string();
    match email.split_once('@') {
        Some((local, domain))
            if !local.is_empty() && !domain.is_empty() && !email.contains(' ') => {}
        _ => {
            return Err(format!(
                "email looks incomplete — enter an address like name@example.com (got {email:?})"
            ))
        }
    }
    if let Some(phone) = opt(&a.phone) {
        let digits = phone.chars().filter(char::is_ascii_digit).count();
        if digits < 7 {
            return Err(format!(
                "phone needs at least 7 digits (got {phone:?}); leave blank to skip"
            ));
        }
    }
    let stage = a.stage.trim().to_lowercase();
    if !STAGES.contains(&stage.as_str()) {
        return Err(format!(
            "stage must be one of {} (got {:?})",
            STAGES.join("|"),
            a.stage
        ));
    }
    let grad_year = match opt(&a.grad_year) {
        Some(raw) => Some(parse_u32_range(&raw, "graduation year", 1950, 2100)?),
        None => None,
    };
    let stipend_floor = match opt(&a.stipend_floor) {
        Some(raw) => Some(parse_positive_f64(&raw, "stipend floor")?),
        None => None,
    };
    let ctc_floor = match opt(&a.ctc_floor) {
        Some(raw) => Some(parse_positive_f64(&raw, "CTC floor")?),
        None => None,
    };
    let notice_period_days = match opt(&a.notice_period_days) {
        Some(raw) => Some(parse_u32_range(&raw, "notice period in days", 0, 3650)?),
        None => None,
    };

    let mut skills: Vec<String> = Vec::new();
    for part in a.skills.split(',') {
        let s = part.trim();
        if !s.is_empty() && !skills.iter().any(|k| k.eq_ignore_ascii_case(s)) {
            skills.push(s.to_string());
        }
    }

    let education = match opt(&a.degree) {
        Some(degree) => vec![EducationEntry {
            degree,
            school: opt(&a.school).unwrap_or_default(),
            year: grad_year.map(|y| y.to_string()),
        }],
        None => Vec::new(),
    };

    let experience = a
        .experience
        .iter()
        .filter(|e| !e.role.trim().is_empty())
        .map(|e| ExperienceEntry {
            role: e.role.trim().to_string(),
            company: e.company.trim().to_string(),
            period: e.period.trim().to_string(),
            bullets: opt(&e.bullet)
                .map(|text| ProfileBullet {
                    text,
                    source: Some("profile.json#experience".into()),
                })
                .into_iter()
                .collect(),
        })
        .collect();

    Ok(CandidateProfile {
        schema_version: Some(1),
        name,
        email,
        phone: opt(&a.phone),
        location: opt(&a.location),
        summary: opt(&a.summary),
        stage: Some(stage),
        grad_year,
        graduation_year: grad_year,
        stipend_floor,
        ctc_floor,
        notice_period_days,
        skills,
        experience,
        education,
        ..Default::default()
    })
}

fn ask<R: BufRead, W: Write>(input: &mut R, output: &mut W, prompt: &str) -> Result<String> {
    write!(output, "{prompt}")?;
    output.flush()?;
    let mut line = String::new();
    let n = input.read_line(&mut line)?;
    if n == 0 {
        bail!("setup cancelled: end of input");
    }
    Ok(line.trim().to_string())
}

fn ask_required<R: BufRead, W: Write>(
    input: &mut R,
    output: &mut W,
    prompt: &str,
    label: &str,
) -> Result<String> {
    for _ in 0..3 {
        let v = ask(input, output, prompt)?;
        if !v.is_empty() {
            return Ok(v);
        }
        writeln!(output, "{label} must not be empty — please try again.")?;
    }
    bail!("setup cancelled: {label} is required");
}

fn ask_stage<R: BufRead, W: Write>(input: &mut R, output: &mut W) -> Result<String> {
    for _ in 0..3 {
        let v = ask(
            input,
            output,
            "Your stage — student / fresher / experienced / remote-global [fresher]: ",
        )?;
        if v.is_empty() {
            return Ok("fresher".into());
        }
        if STAGES.contains(&v.to_lowercase().as_str()) {
            return Ok(v.to_lowercase());
        }
        writeln!(
            output,
            "Please answer student, fresher, experienced, or remote-global."
        )?;
    }
    bail!("setup cancelled: stage is required");
}

fn ask_optional_number<R: BufRead, W: Write>(
    input: &mut R,
    output: &mut W,
    prompt: &str,
    check: &dyn Fn(&str) -> std::result::Result<(), String>,
) -> Result<Option<String>> {
    for _ in 0..3 {
        let v = ask(input, output, prompt)?;
        if v.is_empty() {
            return Ok(None);
        }
        match check(&v) {
            Ok(()) => return Ok(Some(v)),
            Err(e) => writeln!(output, "{e} — please try again (or press Enter to skip).")?,
        }
    }
    Ok(None)
}

pub fn summarize(p: &CandidateProfile) -> String {
    let mut lines = vec![format!("Name: {}", p.name), format!("Email: {}", p.email)];
    if let Some(v) = &p.phone {
        lines.push(format!("Phone: {v}"));
    }
    if let Some(v) = &p.location {
        lines.push(format!("Location: {v}"));
    }
    lines.push(format!(
        "Stage: {}",
        p.stage.as_deref().unwrap_or("fresher")
    ));
    if let Some(y) = p.grad_year {
        lines.push(format!("Graduation year: {y}"));
    }
    for e in &p.education {
        lines.push(format!("Education: {} — {}", e.degree, e.school));
    }
    if !p.skills.is_empty() {
        lines.push(format!("Skills: {}", p.skills.join(", ")));
    }
    lines.push(format!("Experience entries: {}", p.experience.len()));
    if let Some(v) = p.stipend_floor {
        lines.push(format!("Stipend floor: {v}/month"));
    }
    if let Some(v) = p.ctc_floor {
        lines.push(format!("CTC floor: {v} LPA"));
    }
    if let Some(v) = p.notice_period_days {
        lines.push(format!("Notice period: {v} days"));
    }
    lines.join("\n")
}

/// Interactive loop. Returns the validated profile; Err("setup cancelled…")
/// when the user declines at review or input ends — nothing is written then.
pub fn run_wizard<R: BufRead, W: Write>(input: &mut R, output: &mut W) -> Result<CandidateProfile> {
    writeln!(output, "ApplyOS guided setup — your answers are saved only in profile.json on this machine.\nFields marked optional can be left blank.\n")?;
    let name = ask_required(input, output, "Your full name: ", "name")?;
    let email = loop {
        let v = ask(input, output, "Email address (used on your resume): ")?;
        if v.split_once('@')
            .is_some_and(|(l, d)| !l.is_empty() && !d.is_empty())
        {
            break v;
        }
        writeln!(
            output,
            "That email looks incomplete — enter an address like name@example.com."
        )?;
    };
    let phone = ask(input, output, "Phone (optional, blank to skip): ")?;
    let phone = (!phone.is_empty()).then_some(phone);
    let loc = ask(
        input,
        output,
        "Preferred work location, e.g. Bengaluru / Hyderabad / Remote (optional, blank to skip): ",
    )?;
    let location = (!loc.is_empty()).then_some(loc);
    let stage = ask_stage(input, output)?;
    let grad_year = if stage == "student" || stage == "fresher" {
        ask_optional_number(
            input,
            output,
            "Graduation year (helps match batch-restricted roles; blank to skip): ",
            &|v| {
                parse_u32_range(v, "graduation year", 1950, 2100)?;
                Ok(())
            },
        )?
    } else {
        None
    };
    let degree_raw = ask(
        input,
        output,
        "Degree, e.g. B.Tech CSE (optional, blank to skip): ",
    )?;
    let (degree, school) = if degree_raw.is_empty() {
        (None, None)
    } else {
        (
            Some(degree_raw),
            Some(ask(input, output, "College / university: ")?),
        )
    };
    let skills = ask(
        input,
        output,
        "Skills, comma-separated, e.g. Python, SQL, React (blank if none yet): ",
    )?;
    let (stipend_floor, ctc_floor, notice_period_days) = match stage.as_str() {
        "student" => (
            ask_optional_number(
                input,
                output,
                "Minimum monthly stipend in ₹ (optional; internships below this are flagged): ",
                &|v| {
                    parse_positive_f64(v, "stipend floor")?;
                    Ok(())
                },
            )?,
            None,
            None,
        ),
        "fresher" => (
            None,
            ask_optional_number(
                input,
                output,
                "Minimum CTC in LPA (optional; roles below this are flagged): ",
                &|v| {
                    parse_positive_f64(v, "CTC floor")?;
                    Ok(())
                },
            )?,
            None,
        ),
        "experienced" => (
            None,
            None,
            ask_optional_number(
                input,
                output,
                "Notice period you must serve, in days (optional): ",
                &|v| {
                    parse_u32_range(v, "notice period in days", 0, 3650)?;
                    Ok(())
                },
            )?,
        ),
        _ => (None, None, None),
    };
    let summary_raw = ask(
        input,
        output,
        "One-line summary for your resume (optional, blank to skip): ",
    )?;
    let summary = (!summary_raw.is_empty()).then_some(summary_raw);
    writeln!(
        output,
        "Projects / internships / experience (press Enter on the role to stop):"
    )?;
    let mut experience: Vec<RawExperience> = Vec::new();
    for _ in 0..5 {
        let role = ask(input, output, "  Role or project name: ")?;
        if role.is_empty() {
            break;
        }
        let company = ask(input, output, "  Organisation (may be blank): ")?;
        let period = ask(
            input,
            output,
            "  Period, e.g. Jun 2025 - Aug 2025 (may be blank): ",
        )?;
        let bullet = ask(
            input,
            output,
            "  One achievement/responsibility in your own words (optional): ",
        )?;
        experience.push(RawExperience {
            role,
            company,
            period,
            bullet: (!bullet.is_empty()).then_some(bullet),
        });
    }
    let answers = WizardAnswers {
        name,
        email,
        phone,
        location,
        stage,
        grad_year,
        degree,
        school,
        skills,
        summary,
        stipend_floor,
        ctc_floor,
        notice_period_days,
        experience,
    };
    let profile = build_profile(&answers).map_err(|e| anyhow::anyhow!("{e}"))?;
    loop {
        writeln!(output, "\nReview your profile:\n{}\n", summarize(&profile))?;
        let v = ask(input, output, "Save this profile? [y/n] (Enter = yes): ")?;
        match v.to_lowercase().as_str() {
            "" | "y" | "yes" => return Ok(profile),
            "n" | "no" => bail!("setup cancelled: profile not saved"),
            _ => writeln!(output, "Please answer y or n.")?,
        }
    }
}

/// Conservative resume-text extraction result (Phase D). Only
/// high-confidence fields are returned; everything else is reported as not
/// extracted — structured experience/education/location are never guessed
/// from layout text.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParsedResume {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub grad_year: Option<u32>,
    pub skills: Vec<String>,
    /// Human-readable import report lines (extracted evidence + not-extracted).
    pub report: Vec<String>,
}

fn snippet(line: &str) -> String {
    let t = line.trim();
    if t.chars().count() > 80 {
        format!("{}…", t.chars().take(80).collect::<String>())
    } else {
        t.to_string()
    }
}

fn is_header_word(word_lower: &str) -> bool {
    matches!(
        word_lower,
        "resume"
            | "curriculum"
            | "vitae"
            | "cv"
            | "skills"
            | "education"
            | "experience"
            | "projects"
            | "internships"
            | "contact"
            | "portfolio"
            | "summary"
            | "objective"
            | "profile"
            | "references"
    )
}

pub fn parse_resume_text(text: &str) -> ParsedResume {
    let mut out = ParsedResume::default();
    let lines: Vec<&str> = text.lines().collect();

    // --- email: first plausible token; bracketed template placeholders skipped.
    let mut emails: Vec<String> = Vec::new();
    for tok in text.split(|c: char| c.is_whitespace()) {
        let t = tok.trim_matches(|c| matches!(c, '<' | '>' | '(' | ')' | ',' | ';' | '"' | '\''));
        if t.starts_with('[') || !t.contains('@') {
            continue;
        }
        let bad = t.to_lowercase();
        let local = bad.split('@').next().unwrap_or("");
        if local.contains("your")
            || local == "email"
            || bad.contains("yourdomain")
            || bad.contains("placeholder")
        {
            continue;
        }
        if let Some((local, domain)) = t.split_once('@') {
            if !local.is_empty() && domain.contains('.') && !domain.ends_with('.') {
                let e = t.to_string();
                if !emails.iter().any(|x| x.eq_ignore_ascii_case(&e)) {
                    emails.push(e);
                }
            }
        }
    }
    out.email = emails.first().cloned();
    if let Some(e) = &out.email {
        out.report.push(format!("email: {e}"));
    }
    if emails.len() > 1 {
        out.report.push(format!(
            "note: {} email addresses found ({}); using the first — review profile.json",
            emails.len(),
            emails.join(", ")
        ));
    }

    // --- phone: Indian mobile shapes only (10 digits, or 91/0 prefixed).
    let mut phones: Vec<String> = Vec::new();
    for line in &lines {
        let mut run = String::new();
        let flush = |run: &mut String, phones: &mut Vec<String>| {
            let raw = run.trim().to_string();
            run.clear();
            if raw.len() < 10 {
                return;
            }
            let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
            let valid = match digits.len() {
                10 => matches!(digits.as_bytes()[0], b'6'..=b'9'),
                11 => digits.starts_with('0') && matches!(digits.as_bytes()[1], b'6'..=b'9'),
                12 => digits.starts_with("91") && matches!(digits.as_bytes()[2], b'6'..=b'9'),
                _ => false,
            };
            if valid && !phones.iter().any(|p| p == &raw) {
                phones.push(raw);
            }
        };
        for ch in line.chars() {
            if ch.is_ascii_digit() || matches!(ch, '+' | '-' | '(' | ')' | ' ') {
                run.push(ch);
            } else {
                flush(&mut run, &mut phones);
            }
        }
        flush(&mut run, &mut phones);
    }
    out.phone = phones.first().cloned();
    if let Some(p) = &out.phone {
        out.report.push(format!("phone: {p}"));
    }
    if phones.len() > 1 {
        out.report.push(format!(
            "note: {} phone-like numbers found; using the first — review profile.json",
            phones.len()
        ));
    }

    // --- name: first plausible line in the first 8 non-empty lines.
    let mut checked = 0;
    for line in &lines {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        checked += 1;
        if checked > 8 {
            break;
        }
        if t.contains('@') || t.contains('[') || t.contains('•') || t.contains('|') {
            continue;
        }
        let words: Vec<&str> = t.split_whitespace().collect();
        if words.is_empty() || words.len() > 5 {
            continue;
        }
        if words
            .iter()
            .any(|w| is_header_word(w.to_lowercase().trim_matches(|c| !char::is_alphabetic(c))))
        {
            continue;
        }
        let alpha = t.chars().filter(|c| c.is_alphabetic()).count();
        let digit = t.chars().filter(|c| c.is_ascii_digit()).count();
        if alpha >= 3 && digit == 0 {
            out.name = Some(t.to_string());
            break;
        }
    }
    if let Some(n) = &out.name {
        out.report.push(format!("name: {n}"));
    }

    // --- graduation year: keyword-bearing lines only.
    const GRAD_WORDS: &[&str] = &[
        "graduat",
        "batch",
        "pass out",
        "passing out",
        "class of",
        "cohort",
        "fresher",
    ];
    const DEGREE_WORDS: &[&str] = &[
        "b.tech", "b.e.", "m.tech", "b.sc", "m.sc", "bca", "mca", "bachelor", "master",
    ];
    let mut candidates: Vec<(u32, String)> = Vec::new();
    for line in &lines {
        let low = line.to_lowercase();
        let has_grad = GRAD_WORDS.iter().any(|w| low.contains(w));
        let has_degree = DEGREE_WORDS.iter().any(|w| low.contains(w));
        if !has_grad && !has_degree {
            continue;
        }
        let mut years: Vec<u32> = Vec::new();
        let mut cur = String::new();
        for ch in low.chars().chain(std::iter::once(' ')) {
            if ch.is_ascii_digit() {
                cur.push(ch);
            } else {
                if cur.len() == 4 {
                    if let Ok(y) = cur.parse::<u32>() {
                        if (1950..=2100).contains(&y) && !years.contains(&y) {
                            years.push(y);
                        }
                    }
                }
                cur.clear();
            }
        }
        if years.len() == 1 {
            candidates.push((years[0], line.trim().to_string()));
        } else if years.len() == 2 && has_degree {
            let (a, b) = (years[0], years[1]);
            if b > a && b - a <= 6 && (low.contains('-') || low.contains('/')) {
                candidates.push((b, line.trim().to_string()));
            }
        }
    }
    let mut distinct: Vec<u32> = Vec::new();
    for (y, _) in &candidates {
        if !distinct.contains(y) {
            distinct.push(*y);
        }
    }
    if distinct.len() == 1 {
        out.grad_year = Some(distinct[0]);
        let evidence = candidates
            .iter()
            .find(|(y, _)| *y == distinct[0])
            .map(|(_, l)| l.clone())
            .unwrap_or_default();
        out.report.push(format!(
            "graduation year: {} (from: {})",
            distinct[0],
            snippet(&evidence)
        ));
    } else if distinct.len() > 1 {
        out.report.push(format!(
            "note: multiple graduation years mentioned ({}); none imported — set --grad-year",
            distinct
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    // --- skills: lexicon presence (word-boundary), same rule as ranker JD skills.
    let lower = text.to_lowercase();
    for &(token, display) in applyos_core::TECH_SKILL_LEXICON {
        let present = if token.chars().any(|c| !c.is_alphanumeric()) {
            lower.contains(token)
        } else {
            applyos_core::contains_word_ascii(&lower, token)
        };
        if present && !out.skills.iter().any(|s| s == display) {
            out.skills.push(display.to_string());
        }
    }
    if !out.skills.is_empty() {
        out.report.push(format!(
            "skills found in resume text (review before use): {}",
            out.skills.join(", ")
        ));
    }

    out.report.push("not extracted (add via guided setup or flags): education details, experience/projects, location, stage".into());
    out
}

/// Local text extraction via Poppler `pdftotext` (already used for ATS
/// verification). The file never leaves this machine.
pub fn extract_pdf_text(path: &std::path::Path) -> Result<String> {
    let out = std::process::Command::new("pdftotext")
        .arg("-layout")
        .arg(path)
        .arg("-")
        .output()
        .map_err(|_| anyhow::anyhow!("pdftotext not found — install Poppler (macOS: brew install poppler) or import a profile.json with --from-profile"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let first = err.lines().next().unwrap_or("pdftotext failed").trim();
        bail!("could not extract text from {}: {}", path.display(), first);
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn base() -> WizardAnswers {
        WizardAnswers {
            name: "Asha Rao".into(),
            email: "asha@example.com".into(),
            stage: "fresher".into(),
            grad_year: Some("2026".into()),
            skills: "Python, python , SQL".into(),
            ..Default::default()
        }
    }

    #[test]
    fn builds_valid_profile_and_dedupes_skills() {
        let p = build_profile(&base()).expect("valid");
        assert_eq!(p.skills, vec!["Python".to_string(), "SQL".to_string()]);
        assert_eq!(p.grad_year, Some(2026));
        assert_eq!(p.graduation_year, Some(2026));
        assert_eq!(p.stage.as_deref(), Some("fresher"));
    }

    #[test]
    fn field_errors_name_the_field() {
        let mut a = base();
        a.email = "not-an-email".into();
        assert!(build_profile(&a).unwrap_err().contains("email"));
        let mut a = base();
        a.stage = "newbie".into();
        assert!(build_profile(&a).unwrap_err().contains("stage"));
        let mut a = base();
        a.grad_year = Some("1800".into());
        assert!(build_profile(&a).unwrap_err().contains("graduation year"));
        let mut a = base();
        a.grad_year = Some("abc".into());
        assert!(build_profile(&a).unwrap_err().contains("graduation year"));
        let mut a = base();
        a.ctc_floor = Some("0".into());
        assert!(build_profile(&a).unwrap_err().contains("CTC floor"));
        let mut a = base();
        a.phone = Some("12".into());
        assert!(build_profile(&a).unwrap_err().contains("phone"));
        let mut a = base();
        a.name = "  ".into();
        assert!(build_profile(&a).unwrap_err().contains("name"));
    }

    #[test]
    fn blank_optionals_stay_absent_never_fabricated() {
        let p = build_profile(&base()).expect("valid");
        assert!(
            p.phone.is_none()
                && p.location.is_none()
                && p.ctc_floor.is_none()
                && p.education.is_empty()
        );
    }

    #[test]
    fn education_and_experience_entries_carry() {
        let mut a = base();
        a.degree = Some("B.Tech CSE".into());
        a.school = Some("Example Institute".into());
        a.experience = vec![RawExperience {
            role: "Python Intern".into(),
            company: "ExampleCo".into(),
            period: "Jun 2025 - Aug 2025".into(),
            bullet: Some("Built a report tool".into()),
        }];
        let p = build_profile(&a).expect("valid");
        assert_eq!(p.education[0].degree, "B.Tech CSE");
        assert_eq!(p.education[0].year.as_deref(), Some("2026"));
        assert_eq!(
            p.experience[0].bullets[0].source.as_deref(),
            Some("profile.json#experience")
        );
    }

    #[test]
    fn wizard_end_to_end_and_cancel() {
        let script = "Asha Rao\nasha@example.com\n\nBengaluru\nfresher\n2026\nB.Tech CSE\nExample Institute\nPython, SQL\n12\n\n\n\n";
        let mut input = Cursor::new(script.as_bytes());
        let mut out: Vec<u8> = Vec::new();
        let p = run_wizard(&mut input, &mut out).expect("wizard completes");
        assert_eq!(p.name, "Asha Rao");
        assert_eq!(p.ctc_floor, Some(12.0));
        assert_eq!(p.location.as_deref(), Some("Bengaluru"));

        let script_no = "Asha Rao\nasha@example.com\n\n\nfresher\n2026\n\n\nPython\n\n\n\nn\n";
        let mut input = Cursor::new(script_no.as_bytes());
        let mut out: Vec<u8> = Vec::new();
        let e = run_wizard(&mut input, &mut out).unwrap_err().to_string();
        assert!(e.contains("cancelled"), "got: {e}");
    }

    const FRESHER_RESUME: &str = "Asha Rao\nBengaluru, India\nasha.rao@example.com | +91 98765 43210\n\nSummary\nBackend engineer skilled in Python, SQL and React. Going to market with Docker and Kubernetes.\n\nEducation\nB.Tech Computer Science, Example Institute, 2022-2026\n\nExperience\nPython Intern at ExampleCo (Jun 2025 - Aug 2025)\n";

    #[test]
    fn resume_parse_extracts_only_high_confidence_fields() {
        let p = parse_resume_text(FRESHER_RESUME);
        assert_eq!(p.name.as_deref(), Some("Asha Rao"));
        assert_eq!(p.email.as_deref(), Some("asha.rao@example.com"));
        assert_eq!(p.phone.as_deref(), Some("+91 98765 43210"));
        assert_eq!(p.grad_year, Some(2026)); // range end on a degree line
        for s in ["Python", "SQL", "React", "Docker", "Kubernetes"] {
            assert!(
                p.skills.iter().any(|x| x == s),
                "missing skill {s} in {:?}",
                p.skills
            );
        }
        // "Going" must not yield a Go skill claim.
        assert!(
            !p.skills.iter().any(|x| x == "Go"),
            "false Go from 'Going': {:?}",
            p.skills
        );
        assert!(p.report.iter().any(|r| r.contains("not extracted")));
    }

    #[test]
    fn resume_parse_rejects_template_placeholders() {
        let tpl = "[First] [Last]\n[City, State]\nMOBILE-ALT +91 XXXXX XXXXX • Envelope [your.email@example.com]\n\nSkills\nLanguages: [Language 1]\n";
        let p = parse_resume_text(tpl);
        assert_eq!(p.name, None);
        assert_eq!(p.email, None);
        assert_eq!(p.phone, None);
    }

    #[test]
    fn resume_parse_variant_layouts_degrade_honestly() {
        // Contact-first layout: name shares its line with email/phone (the
        // header line is skipped for name), skills as a comma list.
        let contact_first = "Asha Rao | asha.rao@example.com | +91 98765 43210\n\nEducation\nB.Tech CSE, Example Institute, Class of 2027\n\nSkills: Python, SQL, React, C++\n";
        let p = parse_resume_text(contact_first);
        assert_eq!(p.email.as_deref(), Some("asha.rao@example.com"));
        assert_eq!(p.phone.as_deref(), Some("+91 98765 43210"));
        assert_eq!(p.grad_year, Some(2027)); // "Class of 2027" grad-bearing line
        for s in ["Python", "SQL", "React"] {
            assert!(p.skills.iter().any(|x| x == s), "missing {s} in {:?}", p.skills);
        }
        assert!(p.report.iter().any(|r| r.contains("not extracted")));

        // Header-heavy layout: CV banner and blank lines before the name,
        // parenthesised email, skills described in prose.
        let header_heavy = "\n\nCURRICULUM VITAE\n\nRavi Kumar\n(ravi.kumar@example.in)\nSkills: backend development with Python and PostgreSQL; some Docker.\nGraduation: B.E. 2026 batch\n";
        let p = parse_resume_text(header_heavy);
        assert_eq!(p.name.as_deref(), Some("Ravi Kumar"));
        assert_eq!(p.email.as_deref(), Some("ravi.kumar@example.in"));
        assert_eq!(p.grad_year, Some(2026));
        assert!(p.skills.iter().any(|x| x == "Python"), "{:?}", p.skills);
        assert!(p.skills.iter().any(|x| x == "Docker"), "{:?}", p.skills);
    }

    #[test]
    fn resume_grad_year_ambiguous_and_incidental_years() {
        let amb = "Priya Nair\npriya@example.com\nGraduated 2024\nClass of 2026\n";
        assert_eq!(parse_resume_text(amb).grad_year, None);
        let inc = "Priya Nair\npriya@example.com\nFounded in 2019, rewritten in 2020. Python engineer since.\n";
        assert_eq!(parse_resume_text(inc).grad_year, None);
        let one = "Priya Nair\npriya@example.com\n2026 batch, B.Tech CSE\n";
        assert_eq!(parse_resume_text(one).grad_year, Some(2026));
    }
}
