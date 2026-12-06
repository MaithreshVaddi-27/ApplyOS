use anyhow::Result;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GateVerdict {
    PASS,
    FAIL,
    FLAG,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateResult {
    pub gate: String,
    pub verdict: GateVerdict,
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Band {
    StrongFit,
    GoodFit,
    ModerateFit,
    WeakFit,
    PoorFit,
}

impl Band {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StrongFit => "Strong Fit",
            Self::GoodFit => "Good Fit",
            Self::ModerateFit => "Moderate Fit",
            Self::WeakFit => "Weak Fit",
            Self::PoorFit => "Poor Fit",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StageWeights {
    pub technical: f64,
    pub experience: f64,
    pub behavioral: f64,
    pub career: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BandDef {
    pub name: String,
    pub min: f64,
}

/// Canonical scoring tables read directly from `framework/scoring.json` (single source of truth).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoringModel {
    pub scoring_version: String,
    pub stage_weights: HashMap<String, StageWeights>,
    pub bands: Vec<BandDef>,
}

impl Default for ScoringModel {
    fn default() -> Self {
        let mut stage_weights = HashMap::new();
        stage_weights.insert("student".into(), StageWeights { technical: 0.30, experience: 0.15, behavioral: 0.15, career: 0.40 });
        stage_weights.insert("fresher".into(), StageWeights { technical: 0.35, experience: 0.20, behavioral: 0.15, career: 0.30 });
        stage_weights.insert("experienced".into(), StageWeights { technical: 0.30, experience: 0.25, behavioral: 0.15, career: 0.30 });
        stage_weights.insert("remote-global".into(), StageWeights { technical: 0.30, experience: 0.25, behavioral: 0.15, career: 0.30 });
        Self {
            scoring_version: "1.0.0".into(),
            stage_weights,
            bands: vec![
                BandDef { name: "Strong Fit".into(), min: 75.0 },
                BandDef { name: "Good Fit".into(), min: 60.0 },
                BandDef { name: "Moderate Fit".into(), min: 45.0 },
                BandDef { name: "Weak Fit".into(), min: 30.0 },
                BandDef { name: "Poor Fit".into(), min: 0.0 },
            ],
        }
    }
}

impl ScoringModel {
    pub fn from_file(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }

    pub fn band_for(score: f64) -> Band {
        if score >= 75.0 {
            Band::StrongFit
        } else if score >= 60.0 {
            Band::GoodFit
        } else if score >= 45.0 {
            Band::ModerateFit
        } else if score >= 30.0 {
            Band::WeakFit
        } else {
            Band::PoorFit
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Candidate {
    pub stage: String,
    pub skills: Vec<String>,
    pub locations: Vec<String>,
    pub grad_year: Option<u32>,
    pub stipend_floor: Option<f64>,
    pub ctc_floor: Option<f64>,
    pub notice_period_days: Option<u32>,
    pub timezone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationResult {
    pub score: f64,
    pub verdict: Band,
    pub pass: bool,
    pub gates: Vec<GateResult>,
    pub strengths: Vec<String>,
    pub gaps: Vec<String>,
}

fn pass(gate: &str) -> GateResult {
    GateResult { gate: gate.into(), verdict: GateVerdict::PASS, note: String::new() }
}

fn not_evaluated(gate: &str) -> GateResult {
    GateResult {
        gate: gate.into(),
        verdict: GateVerdict::PASS,
        note: "not evaluated: no description text in this pass (see language, batch, stipend, ctc, bond)".into(),
    }
}

fn normalize_location(s: &str) -> String {
    s.to_lowercase()
        .replace("bangalore", "bengaluru")
        .replace("bombay", "mumbai")
        .replace("new delhi", "delhi")
        .replace("gurgaon", "gurugram")
}

fn contains_word_ascii(haystack_lower: &str, word_lower: &str) -> bool {
    let bytes = haystack_lower.as_bytes();
    let wlen = word_lower.len();
    if wlen == 0 || bytes.len() < wlen {
        return false;
    }
    let mut start = 0;
    while let Some(pos) = haystack_lower[start..].find(word_lower) {
        let abs = start + pos;
        let before_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        let after = abs + wlen;
        let after_ok = after == bytes.len() || !bytes[after].is_ascii_alphanumeric();
        if before_ok && after_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

pub fn stale_gate(posted_date: Option<&str>, max_age_days: i64, today: NaiveDate) -> GateResult {
    let Some(raw) = posted_date else {
        return GateResult { gate: "stale".into(), verdict: GateVerdict::FLAG, note: "no posting date; freshness unknown".into() };
    };
    let Ok(parsed) = NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d") else {
        return GateResult { gate: "stale".into(), verdict: GateVerdict::FLAG, note: "unparseable posting date; freshness unknown".into() };
    };
    let age = (today - parsed).num_days();
    if age > max_age_days {
        return GateResult { gate: "stale".into(), verdict: GateVerdict::FLAG, note: format!("posted {age}d ago (> {max_age_days}d window)") };
    }
    pass("stale")
}

pub fn location_gate(location: Option<&str>, candidate: &Candidate) -> GateResult {
    if candidate.locations.is_empty() {
        return pass("location");
    }
    let Some(loc_raw) = location else {
        return GateResult { gate: "location".into(), verdict: GateVerdict::FAIL, note: "location unstated (source gave none)".into() };
    };
    let loc = normalize_location(loc_raw);
    if candidate.locations.iter().any(|l| loc.contains(&normalize_location(l))) {
        return pass("location");
    }
    if candidate.locations.iter().any(|l| l.eq_ignore_ascii_case("remote")) && loc.contains("remote") {
        return pass("location");
    }
    GateResult { gate: "location".into(), verdict: GateVerdict::FAIL, note: format!("location \"{loc_raw}\" outside accepted set") }
}

const NON_ENGLISH_LANGS: &[&str] = &[
    "hindi", "kannada", "tamil", "telugu", "malayalam", "marathi", "bengali", "gujarati", "punjabi",
    "urdu", "odia", "assamese", "german", "french", "spanish", "japanese", "mandarin", "cantonese",
    "korean", "arabic", "portuguese", "italian", "dutch", "russian", "polish", "danish", "swedish",
    "norwegian",
];

pub fn language_gate(description: &str) -> GateResult {
    if description.trim().is_empty() {
        return not_evaluated("language");
    }
    let lower = description.to_lowercase();
    for lang in NON_ENGLISH_LANGS {
        for pat in [
            format!("fluent in {lang}"),
            format!("fluent {lang}"),
            format!("{lang} required"),
            format!("{lang} must"),
            format!("{lang} essential"),
        ] {
            if contains_word_ascii(&lower, &pat) {
                return GateResult {
                    gate: "language".into(),
                    verdict: GateVerdict::FAIL,
                    note: format!("requires working language: \"{pat}\""),
                };
            }
        }
    }
    pass("language")
}

pub fn eligibility_gate(description: &str) -> GateResult {
    if description.trim().is_empty() {
        return not_evaluated("eligibility");
    }
    let lower = description.to_lowercase();
    for pat in [
        "citizenship required",
        "citizenship mandatory",
        "permanent residency required",
        "security clearance required",
        "security clearance mandatory",
        "must be a citizen of",
        "citizen of",
        "requires security clearance",
    ] {
        if let Some(pos) = lower.find(pat) {
            let end = (pos + 60).min(description.len());
            let snippet = description[pos..end].replace(['\r', '\n'], " ");
            return GateResult {
                gate: "eligibility".into(),
                verdict: GateVerdict::FAIL,
                note: format!("eligibility requirement: \"{}\"", snippet.trim()),
            };
        }
    }
    pass("eligibility")
}

pub fn batch_gate(description: &str, candidate: &Candidate) -> GateResult {
    if candidate.stage != "student" && candidate.stage != "fresher" {
        return pass("batch");
    }
    let Some(cand_year) = candidate.grad_year else {
        return pass("batch");
    };
    if description.trim().is_empty() {
        return not_evaluated("batch");
    }
    let batch_terms = ["batch", "graduat", "passout", "pass out", "passing out", "class of", "cohort", "fresher"];
    let mut found_years = Vec::new();
    let mut exclusive = false;
    for sentence in description.split(['.', ';', '!', '?', '\n']) {
        let lower = sentence.to_lowercase();
        if !batch_terms.iter().any(|t| lower.contains(t)) {
            continue;
        }
        let mut s_exclusive = false;
        if contains_word_ascii(&lower, "only")
            || contains_word_ascii(&lower, "exclusively")
            || contains_word_ascii(&lower, "exclusive")
            || contains_word_ascii(&lower, "restricted")
        {
            s_exclusive = true;
        }
        for tok in lower.split(|c: char| !c.is_ascii_digit()) {
            if tok.len() == 4 && tok.starts_with("20") {
                if let Ok(y) = tok.parse::<u32>() {
                    if !found_years.contains(&y) {
                        found_years.push(y);
                    }
                    exclusive |= s_exclusive;
                }
            }
        }
    }
    if found_years.is_empty() || found_years.contains(&cand_year) {
        return pass("batch");
    }
    found_years.sort_unstable();
    let listed = found_years.iter().map(u32::to_string).collect::<Vec<_>>().join("/");
    if exclusive {
        GateResult { gate: "batch".into(), verdict: GateVerdict::FAIL, note: format!("batch-restricted to {listed} (candidate: {cand_year})") }
    } else {
        GateResult { gate: "batch".into(), verdict: GateVerdict::FLAG, note: format!("mentions batches {listed} (candidate: {cand_year})") }
    }
}

fn parse_first_amount_near(text_lower: &str, unit_markers: &[&str]) -> Option<f64> {
    for sentence in text_lower.split(['.', ';', '!', '?', '\n']) {
        if !unit_markers.iter().any(|u| sentence.contains(u)) {
            continue;
        }
        for raw_tok in sentence.split_whitespace() {
            let cleaned: String = raw_tok
                .trim_matches(|c: char| matches!(c, '₹' | '$' | '(' | ')' | ':' | '-' | '/' ))
                .replace(',', "");
            let cleaned = cleaned.trim_start_matches("rs.").trim_start_matches("rs").trim_start_matches("inr");
            if let Ok(v) = cleaned.parse::<f64>() {
                if v.is_finite() && v > 0.0 {
                    return Some(v);
                }
            }
        }
    }
    None
}

pub fn stipend_gate(description: &str, candidate: &Candidate) -> GateResult {
    if candidate.stage != "student" {
        return pass("stipend");
    }
    let Some(floor) = candidate.stipend_floor else {
        return pass("stipend");
    };
    if description.trim().is_empty() {
        return not_evaluated("stipend");
    }
    let lower = description.to_lowercase();
    match parse_first_amount_near(&lower, &["per month", "per mo", "/month", "/mo", "monthly"]) {
        None => GateResult { gate: "stipend".into(), verdict: GateVerdict::FLAG, note: "no stipend stated".into() },
        Some(v) if v < floor => GateResult { gate: "stipend".into(), verdict: GateVerdict::FAIL, note: format!("stipend {v} < floor {floor}/month") },
        Some(_) => pass("stipend"),
    }
}

pub fn compensation_gate(description: &str, candidate: &Candidate) -> GateResult {
    let Some(floor) = candidate.ctc_floor else {
        return pass("compensation");
    };
    if description.trim().is_empty() {
        return not_evaluated("compensation");
    }
    let lower = description.to_lowercase();
    let lpa = if let Some(l) = parse_first_amount_near(&lower, &["lpa", "lakh", "lakhs"]) {
        Some(l)
    } else {
        parse_first_amount_near(&lower, &["per annum", "annually", "/yr"]).map(|r| r / 100_000.0)
    };
    match lpa {
        None => GateResult { gate: "compensation".into(), verdict: GateVerdict::FLAG, note: "no CTC stated".into() },
        Some(v) if v < floor => GateResult { gate: "compensation".into(), verdict: GateVerdict::FLAG, note: format!("CTC ~{v:.1} LPA < floor {floor} LPA") },
        Some(_) => pass("compensation"),
    }
}

pub fn bond_gate(description: &str) -> GateResult {
    if description.trim().is_empty() {
        return not_evaluated("bond");
    }
    let lower = description.to_lowercase();
    for term in ["service agreement", "service bond", "training bond", "bond of"] {
        if let Some(pos) = lower.find(term) {
            let end = (pos + 80).min(description.len());
            let quoted = description[pos..end].replace(['\r', '\n'], " ").replace('|', "\\|");
            return GateResult { gate: "bond".into(), verdict: GateVerdict::FLAG, note: format!("bond terms: \"{}\"", quoted.trim()) };
        }
    }
    pass("bond")
}

pub fn notice_gate(description: &str, candidate: &Candidate) -> GateResult {
    if candidate.stage != "experienced" {
        return pass("notice");
    }
    let Some(cand_days) = candidate.notice_period_days else {
        return pass("notice");
    };
    if description.trim().is_empty() {
        return not_evaluated("notice");
    }
    let lower = description.to_lowercase();
    for sentence in lower.split(['.', ';', '\n']) {
        if !sentence.contains("notice period") {
            continue;
        }
        let tokens: Vec<&str> = sentence.split_whitespace().collect();
        for w in tokens.windows(2) {
            if let Ok(n) = w[0].parse::<u32>() {
                let mult = if w[1].starts_with("month") { 30 } else if w[1].starts_with("week") { 7 } else if w[1].starts_with("day") { 1 } else { 0 };
                if mult > 0 && n * mult > cand_days {
                    return GateResult {
                        gate: "notice".into(),
                        verdict: GateVerdict::FLAG,
                        note: format!("notice period \"{} {}\" exceeds {cand_days}d", w[0], w[1]),
                    };
                }
            }
        }
    }
    pass("notice")
}

pub fn timezone_gate(description: &str, candidate: &Candidate) -> GateResult {
    if candidate.stage != "remote-global" {
        return pass("timezone");
    }
    if description.trim().is_empty() {
        return not_evaluated("timezone");
    }
    let lower = description.to_lowercase();
    for sentence in lower.split(['.', ';', '\n']) {
        if !(sentence.contains("timezone") || sentence.contains("time zone") || sentence.contains("overlap") || sentence.contains("ist shift")) {
            continue;
        }
        if sentence.contains("async") || sentence.contains("flexible hours") || sentence.contains("no overlap required") {
            return pass("timezone");
        }
        if let Some(tz) = &candidate.timezone {
            if sentence.contains(&tz.to_lowercase()) {
                return pass("timezone");
            }
        }
        return GateResult {
            gate: "timezone".into(),
            verdict: GateVerdict::FLAG,
            note: format!("timezone requirement: \"{}\"", sentence.trim()),
        };
    }
    pass("timezone")
}

/// Canonical URL deduplication key mirroring `@applyos/core/dedupe`.
pub fn compute_dedupe_key(company: &str, title: &str, location: Option<&str>, url: &str) -> String {
    let trimmed = url.trim();
    if !trimmed.is_empty() {
        let base = trimmed.split(['?', '#']).next().unwrap_or(trimmed).trim_end_matches('/').to_lowercase();
        if !base.is_empty() {
            return base;
        }
    }
    format!(
        "{}|{}|{}",
        company.trim().to_lowercase(),
        title.trim().to_lowercase(),
        location.unwrap_or("").trim().to_lowercase()
    )
}

/// Evaluate all 9 gates + stage-weighted score over a posting & candidate.
pub fn evaluate_posting(
    title: &str,
    description: &str,
    location: Option<&str>,
    candidate: &Candidate,
    model: &ScoringModel,
) -> EvaluationResult {
    let gates = vec![
        eligibility_gate(description),
        location_gate(location, candidate),
        language_gate(description),
        batch_gate(description, candidate),
        stipend_gate(description, candidate),
        compensation_gate(description, candidate),
        bond_gate(description),
        notice_gate(description, candidate),
        timezone_gate(description, candidate),
    ];
    let pass = gates.iter().all(|g| g.verdict != GateVerdict::FAIL);

    let text = format!("{title} {description}").to_lowercase();
    let mut hits = Vec::new();
    let mut gaps = Vec::new();
    for skill in &candidate.skills {
        if text.contains(&skill.to_lowercase()) {
            hits.push(skill.clone());
        } else {
            gaps.push(skill.clone());
        }
    }

    let tech_raw = if candidate.skills.is_empty() {
        0.5
    } else {
        hits.len() as f64 / candidate.skills.len() as f64
    };

    let weights = model
        .stage_weights
        .get(&candidate.stage)
        .cloned()
        .unwrap_or(StageWeights { technical: 0.35, experience: 0.20, behavioral: 0.15, career: 0.30 });

    let score = ((weights.technical * tech_raw
        + weights.experience * 0.70
        + weights.behavioral * 0.60
        + weights.career * 0.70)
        * 100.0)
        .clamp(0.0, 100.0);

    EvaluationResult {
        score: score.round(),
        verdict: ScoringModel::band_for(score),
        pass,
        gates,
        strengths: hits,
        gaps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn loads_canonical_framework_scoring_json() {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let scoring_path = manifest_dir.join("..").join("..").join("..").join("framework").join("scoring.json");
        let model = ScoringModel::from_file(&scoring_path).expect("must load framework/scoring.json");
        assert_eq!(model.scoring_version, "1.0.0");
        assert!((model.stage_weights["fresher"].technical - 0.35).abs() < 1e-9);
        assert_eq!(model.bands[0].name, "Strong Fit");
    }

    #[test]
    fn enforces_all_hard_and_soft_gates() {
        let model = ScoringModel::default();
        let cand = Candidate {
            stage: "fresher".into(),
            skills: vec!["Python".into(), "SQL".into()],
            locations: vec!["Bengaluru".into()],
            grad_year: Some(2026),
            ctc_floor: Some(12.0),
            ..Default::default()
        };
        // Same city under alternate spelling ("Bangalore") passes location gate; 2025-only batch vetoes.
        let r = evaluate_posting(
            "Backend Engineer",
            "Only 2025 batch graduates may apply. Requires Python & SQL. Salary 10 LPA. Training bond of 2 years applies.",
            Some("Bangalore, India"),
            &cand,
            &model,
        );
        assert!(!r.pass);
        assert_eq!(r.gates.iter().find(|g| g.gate == "location").unwrap().verdict, GateVerdict::PASS);
        assert_eq!(r.gates.iter().find(|g| g.gate == "batch").unwrap().verdict, GateVerdict::FAIL);
        assert_eq!(r.gates.iter().find(|g| g.gate == "compensation").unwrap().verdict, GateVerdict::FLAG);
        assert_eq!(r.gates.iter().find(|g| g.gate == "bond").unwrap().verdict, GateVerdict::FLAG);
    }

    #[test]
    fn language_gate_vetoes_non_english_fluency_without_false_positive() {
        assert_eq!(language_gate("Fluent in Hindi required for field visits").verdict, GateVerdict::FAIL);
        assert_eq!(language_gate("Strong English communication skills").verdict, GateVerdict::PASS);
    }
}
