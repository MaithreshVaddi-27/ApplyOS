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
    #[serde(rename = "Strong Fit")]
    StrongFit,
    #[serde(rename = "Good Fit")]
    GoodFit,
    #[serde(rename = "Moderate Fit")]
    ModerateFit,
    #[serde(rename = "Weak Fit")]
    WeakFit,
    #[serde(rename = "Poor Fit")]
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

/// Test fixtures only — production entry points load via
/// `load_from_cwd`/`from_file` (ADR-0011 H1-02). Never substitute these
/// hand-mirrored values for missing framework input at runtime.
/// Deliberately NOT `Default` (ADR-0012): the compiler should make the
/// silent-substitution path impossible outside tests.
impl ScoringModel {
    pub fn test_fixtures() -> Self {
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

    /// Canonical scoring tables embedded at compile time (ADR-0011 H1-02), so
    /// the standalone binary carries its own copy of `framework/scoring.json`.
    pub fn embedded_json() -> &'static str {
        include_str!("../../../../framework/scoring.json")
    }

    pub fn from_embedded() -> Result<Self> {
        Ok(serde_json::from_str(Self::embedded_json())?)
    }

    /// Load scoring tables preferring an on-disk checkout (cwd, then parent,
    /// so repo workspaces always win), falling back to the embedded copy.
    /// Errors only when the embedded copy itself is unreadable — production
    /// callers must not substitute `ScoringModel::test_fixtures()` for this.
    pub fn load_from_cwd(cwd: &Path) -> Result<Self> {
        for p in [
            cwd.join("framework").join("scoring.json"),
            cwd.join("..").join("framework").join("scoring.json"),
        ] {
            if let Ok(m) = Self::from_file(&p) {
                return Ok(m);
            }
        }
        Self::from_embedded().map_err(|e| {
            anyhow::anyhow!(
                "framework/scoring.json not found under {} and the embedded copy is unreadable: {e}",
                cwd.display()
            )
        })
    }

    pub fn band_for(&self, rounded_score: f64) -> Band {
        let mut sorted = self.bands.clone();
        sorted.sort_by(|a, b| b.min.partial_cmp(&a.min).unwrap_or(std::cmp::Ordering::Equal));
        for b in sorted {
            if rounded_score >= b.min {
                return match b.name.as_str() {
                    "Strong Fit" => Band::StrongFit,
                    "Good Fit" => Band::GoodFit,
                    "Moderate Fit" => Band::ModerateFit,
                    "Weak Fit" => Band::WeakFit,
                    _ => Band::PoorFit,
                };
            }
        }
        Band::PoorFit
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
    /// Candidate working languages (lowercase, e.g. `["english", "german"]`).
    /// Empty defaults to English-only parity with `framework/scoring.json` v1.0.0.
    pub working_languages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationResult {
    pub score: f64,
    pub verdict: Band,
    pub pass: bool,
    pub gates: Vec<GateResult>,
    pub strengths: Vec<String>,
    pub gaps: Vec<String>,
    /// H3 explain-parity: dimension rows mirroring TS `explainDimensions`.
    /// Behavioural/career are `not evaluated` unless a judgment input was supplied.
    pub explanation: Vec<ExplainedDimension>,
    /// Rubric version when a judgment input contributed (ADR-0012).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judgment_version: Option<String>,
    /// Non-dimension observations (e.g. liveness could-not-tell, Phase 1.3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// Phase C: how this evaluation was verified (liveness observation,
    /// evidence source, freshness). Absent on pre-Phase-C constructions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verification: Option<VerificationInfo>,
}

/// Phase C verification labels. `verified` is true only when the posting was
/// observed live this run (`liveness == "open"`) **and** the gates actually
/// ran on non-empty text. Stored-snippet-only or not-checked rows are never
/// presented as verified.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VerificationInfo {
    pub liveness: String,
    pub evidence_source: String,
    pub freshness: String,
    pub verified: bool,
}

pub fn verification_info(
    liveness: Option<&str>,
    evidence_source: &str,
    description: &str,
    posted_date: Option<&str>,
    max_age_days: i64,
) -> VerificationInfo {
    let sg = stale_gate(posted_date, max_age_days, chrono::Local::now().date_naive());
    let freshness = match sg.verdict {
        GateVerdict::PASS => "fresh",
        GateVerdict::FLAG if sg.note.contains("unknown") => "unknown",
        _ => "stale",
    };
    let has_text = !description.trim().is_empty();
    VerificationInfo {
        verified: liveness == Some("open") && has_text && evidence_source != "none",
        liveness: liveness.unwrap_or("not-checked").into(),
        evidence_source: evidence_source.into(),
        freshness: freshness.into(),
    }
}

/// One judged dimension (TS `JudgmentInput` mirror, ADR-0012).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JudgmentDimension {
    pub score: f64,
    pub reason: String,
}

/// Versioned agent judgment: behavioural/career scores with quoted reasons.
/// The core combines it; it never re-derives judgment.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JudgmentInput {
    pub version: String,
    pub dimensions: std::collections::HashMap<String, JudgmentDimension>,
}

impl JudgmentInput {
    /// Validate an untrusted JSON judgment file. Fails loudly on malformed
    /// input — a typo'd dimension must never silently lose its quote.
    pub fn parse(raw: &serde_json::Value) -> Result<Self, String> {
        let obj = raw.as_object().ok_or("judgment: expected a JSON object {version, dimensions}")?;
        let version = obj.get("version").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty())
            .ok_or("judgment: version must be a non-empty string")?.to_string();
        let dims = obj.get("dimensions").and_then(|v| v.as_object())
            .ok_or("judgment: dimensions must be an object")?;
        let mut dimensions = std::collections::HashMap::new();
        for (name, value) in dims {
            if name != "behavioral" && name != "career" {
                return Err(format!("judgment: unknown dimension {name:?} (only behavioral, career)"));
            }
            let d = value.as_object().ok_or_else(|| format!("judgment: dimensions.{name} must be {{score, reason}}"))?;
            let score = d.get("score").and_then(|v| v.as_f64())
                .filter(|s| s.is_finite() && (0.0..=1.0).contains(s))
                .ok_or_else(|| format!("judgment: dimensions.{name}.score must be a number 0..1"))?;
            let reason = d.get("reason").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty())
                .ok_or_else(|| format!("judgment: dimensions.{name}.reason must be a non-empty quoted reason"))?
                .to_string();
            dimensions.insert(name.clone(), JudgmentDimension { score, reason });
        }
        if dimensions.is_empty() {
            return Err("judgment: dimensions must supply behavioral and/or career".into());
        }
        Ok(Self { version, dimensions })
    }
}

/// Parse a batch judgment file `{version, byUrl:{"<url>":{behavioral, career}}}`.
pub fn parse_judgment_by_url(raw: &serde_json::Value) -> Result<std::collections::HashMap<String, JudgmentInput>, String> {
    let obj = raw.as_object().ok_or("judgment: expected {version, byUrl}")?;
    let version = obj.get("version").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty())
        .ok_or("judgment: version must be a non-empty string")?;
    let by_url = obj.get("byUrl").and_then(|v| v.as_object())
        .ok_or("judgment: byUrl must be an object keyed by posting URL")?;
    let mut out = std::collections::HashMap::new();
    for (url, dims) in by_url {
        let wrapped = serde_json::json!({ "version": version, "dimensions": dims });
        out.insert(url.clone(), JudgmentInput::parse(&wrapped)?);
    }
    Ok(out)
}

/// One scored dimension's derivation (TS `ExplainedDimension`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExplainedDimension {
    pub name: String,
    /// Phase E: "deterministic" | "judgment" | "none".
    pub source: String,
    pub weight: f64,
    #[serde(rename = "canonicalWeight")]
    pub canonical_weight: f64,
    pub raw: f64,
    pub contribution: f64,
    pub evidence: String,
    pub status: String,
}

/// TS `DimensionInput`.
#[derive(Debug, Clone)]
pub struct DimensionInput {
    pub name: String,
    pub canonical_weight: f64,
    pub raw: f64,
    pub evidence: String,
    /// Phase E: empty means "deterministic" (TS default); judgment dims pass "judgment".
    pub source: String,
}

/// TS `notEvaluated`: a dimension the core did not evaluate. Canonical weight retained (ADR-0012).
pub fn not_evaluated_dimension(name: &str, canonical_weight: f64) -> ExplainedDimension {
    ExplainedDimension {
        name: name.to_string(),
        source: "none".to_string(),
        weight: canonical_weight,
        canonical_weight,
        raw: 0.0,
        contribution: 0.0,
        evidence: "not evaluated: no quoted evidence from the posting".to_string(),
        status: "not evaluated".to_string(),
    }
}

/// TS `explainDimensions` (ADR-0012): canonical weights always; no
/// renormalization. Unevaluated dimensions keep weight, contribute 0.
pub fn explain_dimensions(inputs: &[DimensionInput]) -> Vec<ExplainedDimension> {
    inputs
        .iter()
        .map(|d| {
            if d.evidence.trim().is_empty() {
                return not_evaluated_dimension(&d.name, d.canonical_weight);
            }
            ExplainedDimension {
                name: d.name.clone(),
                source: if d.source.is_empty() { "deterministic".to_string() } else { d.source.clone() },
                weight: d.canonical_weight,
                canonical_weight: d.canonical_weight,
                raw: d.raw,
                contribution: d.canonical_weight * d.raw,
                evidence: d.evidence.clone(),
                status: "scored".to_string(),
            }
        })
        .collect()
}

/// TS `explainedScore`: Σ contribution × 100, rounded the same way.
pub fn explained_score(dimensions: &[ExplainedDimension]) -> f64 {
    (100.0 * dimensions.iter().map(|d| d.contribution).sum::<f64>()).round()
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

/// Extract a UTF-8 char-safe snippet from `haystack` around the first match of `needle_lower`.
fn safe_snippet_around(haystack: &str, needle_lower: &str, max_chars: usize) -> Option<String> {
    let lower = haystack.to_lowercase();
    let pos_lower = lower.find(needle_lower)?;
    let prefix_chars = lower[..pos_lower].chars().count();
    let byte_start = haystack
        .char_indices()
        .nth(prefix_chars)
        .map(|(idx, _)| idx)
        .unwrap_or(0);
    let snippet: String = haystack[byte_start..]
        .chars()
        .take(max_chars)
        .map(|c| if c == '\r' || c == '\n' { ' ' } else { c })
        .collect();
    Some(snippet.trim().to_string())
}

pub fn contains_word_ascii(haystack_lower: &str, word_lower: &str) -> bool {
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
        let step = haystack_lower[abs..]
            .chars()
            .next()
            .map_or(1, char::len_utf8);
        start = abs + step;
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
    let loc_city = loc.split(',').next().unwrap_or("").trim();
    for cand_loc in &candidate.locations {
        let norm_cand = normalize_location(cand_loc);
        let cand_city = norm_cand.split(',').next().unwrap_or("").trim();
        let cand_country = norm_cand
            .split(',')
            .nth(1)
            .map(str::trim)
            .unwrap_or("");
        if loc.contains(&norm_cand)
            || (!cand_city.is_empty() && loc.contains(cand_city))
            || (!loc_city.is_empty() && norm_cand.contains(loc_city))
            || (loc.contains("remote") && !cand_country.is_empty() && loc.contains(cand_country))
        {
            return pass("location");
        }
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

/// Candidate-aware language gate (scoring v2 foundation, backwards-compatible with v1.0.0).
/// When `candidate.working_languages` is empty, behaves identically to `language_gate`.
/// When populated, passes a non-English requirement if the candidate lists that language.
pub fn language_gate_for_candidate(description: &str, candidate: &Candidate) -> GateResult {
    if description.trim().is_empty() {
        return not_evaluated("language");
    }
    if candidate.working_languages.is_empty() {
        return language_gate(description);
    }
    let lower = description.to_lowercase();
    let known: Vec<String> = candidate
        .working_languages
        .iter()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    for lang in NON_ENGLISH_LANGS {
        for pat in [
            format!("fluent in {lang}"),
            format!("fluent {lang}"),
            format!("{lang} required"),
            format!("{lang} must"),
            format!("{lang} essential"),
        ] {
            if contains_word_ascii(&lower, &pat) {
                if known.iter().any(|k| k == lang) {
                    return GateResult {
                        gate: "language".into(),
                        verdict: GateVerdict::PASS,
                        note: format!("required language \"{lang}\" matches candidate working languages"),
                    };
                }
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
    // Phase A mirrors of the TS fixes (eval g-022/g-023): negated requirements
    // ("no citizenship required") must not fail; "citizens may apply" /
    // "citizens only" phrasing must. (TS regex negation inside the match has
    // no substring equivalent here; the before-window guard covers the
    // substring-visible negation forms.)
    let lower = description.to_lowercase();
    let negated_before = |pos: usize| -> bool {
        let from = pos.saturating_sub(25);
        let before = &lower[from..pos];
        before
            .split(|c: char| !c.is_alphabetic())
            .any(|w| matches!(w, "no" | "not" | "never" | "without"))
    };
    for pat in [
        "citizenship required",
        "citizenship mandatory",
        "must be a citizen",
        "citizens may apply",
        "citizens only",
        "citizen only",
        "permanent residency required",
        "permanent resident of",
        "pr required",
        "security clearance required",
        "security clearance mandatory",
        "requires security clearance",
    ] {
        if lower.find(pat).is_some_and(negated_before) {
            continue;
        }
        if let Some(snippet) = safe_snippet_around(description, pat, 60) {
            return GateResult {
                gate: "eligibility".into(),
                verdict: GateVerdict::FAIL,
                note: format!("eligibility requirement: \"{}\"", snippet),
            };
        }
    }
    pass("eligibility")
}

/// Citizenship/clearance eligibility only (ADR-0012). Seniority/experience
/// floors are experience-dimension evidence, never an eligibility veto —
/// the spec's eligibility gate is citizenship/residency/clearance. Kept as a
/// named entry point for callers that pass a candidate; semantics = TS gate.
pub fn eligibility_for_candidate(description: &str, _candidate: &Candidate) -> GateResult {
    eligibility_gate(description)
}

/// Word tokens (byte ranges) of `lower`, for proximity-based gate checks.
fn word_token_ranges(lower: &str) -> Vec<(usize, usize, &str)> {
    let mut tokens = Vec::new();
    let mut start: Option<usize> = None;
    for (idx, ch) in lower.char_indices() {
        if ch.is_alphanumeric() {
            if start.is_none() {
                start = Some(idx);
            }
        } else if let Some(s) = start.take() {
            tokens.push((s, idx, &lower[s..idx]));
        }
    }
    if let Some(s) = start {
        tokens.push((s, lower.len(), &lower[s..]));
    }
    tokens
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
    // Mirror TS batchGate intent: a year counts as a batch year only when a
    // batch term sits within 30 chars of it in the same clause. A year merely
    // sharing a long sentence with a batch word ("founded in 2019 ... hiring
    // 2025 batch") must not be read as a batch restriction.
    let lower = description.to_lowercase();
    let tokens = word_token_ranges(&lower);
    let single_terms = [
        "batch", "graduat", "graduating", "graduates", "graduation", "graduator", "graduators",
        "passout", "cohort", "fresher",
    ];
    let pair_terms: [(&str, &str); 3] = [("pass", "out"), ("passing", "out"), ("class", "of")];
    let mut term_ranges: Vec<(usize, usize)> = Vec::new();
    for (i, &(s, e, tok)) in tokens.iter().enumerate() {
        if single_terms.contains(&tok) {
            term_ranges.push((s, e));
        }
        for &(a, b) in &pair_terms {
            if tok == a {
                if let Some(&(s2, _, tok2)) = tokens.get(i + 1) {
                    let between = &lower[e..s2];
                    if tok2 == b && !between.is_empty() && between.chars().all(|c| c.is_whitespace()) {
                        term_ranges.push((s, tokens[i + 1].1));
                    }
                }
            }
        }
    }
    let near = |a_start: usize, a_end: usize, b_start: usize, b_end: usize| -> bool {
        let (lo_end, hi_start) = if a_end <= b_start {
            (a_end, b_start)
        } else if b_end <= a_start {
            (b_end, a_start)
        } else {
            return false;
        };
        let between = &lower[lo_end..hi_start];
        between.chars().count() <= 30
            && !between
                .chars()
                .any(|c| matches!(c, '.' | ';' | '!' | '?' | '|' | '\n'))
    };
    let sentence_exclusive = |at: usize| -> bool {
        let start = lower[..at.min(lower.len())]
            .rfind(['.', ';', '!', '?'])
            .map(|i| i + 1)
            .unwrap_or(0);
        let end = lower[at.min(lower.len())..]
            .find(['.', ';', '!', '?', '\n'])
            .map(|i| at + i + 1)
            .unwrap_or(lower.len());
        let segment = &lower[start..end];
        word_token_ranges(segment)
            .iter()
            .any(|&(_, _, t)| matches!(t, "only" | "exclusively" | "exclusive" | "restricted"))
    };
    let mut found_years: Vec<u32> = Vec::new();
    let mut exclusive = false;
    for &(ys, ye, ytok) in &tokens {
        if ytok.len() != 4 || !ytok.starts_with("20") || !ytok.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        if !term_ranges.iter().any(|&(ts, te)| near(ys, ye, ts, te)) {
            continue;
        }
        let Ok(year) = ytok.parse::<u32>() else { continue };
        if !found_years.contains(&year) {
            found_years.push(year);
        }
        exclusive |= sentence_exclusive(ys);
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

/// Extract numeric monetary amount tied to `unit_markers` without confusing headcounts or work-hours.
/// Split text into sentences on `;`, `!`, `?`, `\n`, or `.` when NOT between two ASCII digits
/// so decimal compensation values like `3.5 LPA` or `$1.2M` are never split across sentences.
fn split_sentences_preserving_decimals(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut start = 0usize;
    for (i, &b) in bytes.iter().enumerate() {
        let is_sep = matches!(b, b';' | b'!' | b'?' | b'\n')
            || (b == b'.'
                && !(i > 0
                    && i + 1 < bytes.len()
                    && bytes[i - 1].is_ascii_digit()
                    && bytes[i + 1].is_ascii_digit()));
        if is_sep {
            out.push(&text[start..i]);
            start = i + 1;
        }
    }
    if start <= text.len() {
        out.push(&text[start..]);
    }
    out
}

fn parse_first_amount_near(text_lower: &str, unit_markers: &[&str]) -> Option<f64> {
    let time_words = ["hour", "hours", "hr", "hrs", "day", "days", "week", "weeks", "intern", "interns", "people", "month", "months"];
    for sentence in split_sentences_preserving_decimals(text_lower) {
        let mut best_pos: Option<usize> = None;
        for marker in unit_markers {
            if let Some(p) = sentence.find(marker) {
                best_pos = Some(best_pos.map_or(p, |b| b.min(p)));
            }
        }
        let Some(marker_pos) = best_pos else {
            continue;
        };

        // Scan whitespace-or-slash separated tokens, tracking byte distance to marker & currency prefix.
        let mut candidates: Vec<(usize, f64, bool)> = Vec::new();
        for tok in sentence.split(|c: char| c.is_whitespace() || c == '/') {
            let tok_trim = tok.trim_matches(|c: char| matches!(c, '(' | ')' | ':' | ',' | '-'));
            if tok_trim.is_empty() {
                continue;
            }
            let ptr = tok_trim.as_ptr() as usize;
            let base = sentence.as_ptr() as usize;
            let offset = ptr.saturating_sub(base);
            let after_tok = sentence.get(offset + tok_trim.len()..).unwrap_or("").trim_start();
            let first_after = after_tok.split_whitespace().next().unwrap_or("").trim_matches(|c: char| !c.is_ascii_alphanumeric());
            if time_words.contains(&first_after) && !tok_trim.contains('₹') && !tok_trim.starts_with("rs") && !tok_trim.starts_with("inr") {
                continue;
            }

            let has_cur = tok_trim.contains(['₹', '$', '€', '£'])
                || tok_trim.starts_with("rs")
                || tok_trim.starts_with("inr")
                || tok_trim.starts_with("usd")
                || tok_trim.starts_with("eur")
                || tok_trim.starts_with("gbp")
                || offset.checked_sub(4).and_then(|s| sentence.get(s..offset)).is_some_and(|prev| {
                    prev.contains(['₹', '$', '€', '£'])
                        || prev.contains("rs")
                        || prev.contains("inr")
                        || prev.contains("usd")
                        || prev.contains("eur")
                        || prev.contains("gbp")
                });

            let mut norm = tok_trim
                .trim_start_matches(['₹', '$', '€', '£'])
                .trim_start_matches("rs.")
                .trim_start_matches("rs")
                .trim_start_matches("inr")
                .trim_start_matches("usd")
                .trim_start_matches("eur")
                .trim_start_matches("gbp")
                .replace(',', "");
            let mut mult = 1.0_f64;
            if let Some(stripped) = norm.strip_suffix("lpa") {
                norm = stripped.to_string();
            } else if let Some(stripped) = norm.strip_suffix('k') {
                norm = stripped.to_string();
                mult = 1_000.0;
            }
            if let Ok(val) = norm.parse::<f64>() {
                let scaled = val * mult;
                if scaled.is_finite() && scaled > 0.0 {
                    let dist = offset.abs_diff(marker_pos);
                    if dist <= 32 {
                        candidates.push((dist, scaled, has_cur));
                    }
                }
            }
        }
        // Prefer currency-marked amounts closest to the unit marker cleanly.
        candidates.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
        if let Some((_, amount, _)) = candidates.first() {
            return Some(*amount);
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
    // Phase A mirror (eval g-030): a named fixed component governs over the
    // headline total ("12 LPA (3 LPA fixed, rest variable)").
    if let Some(fixed_lpa) =
        parse_first_amount_near(&lower, &["lpa fixed", "lakh fixed", "lakhs fixed", "lpa base", "lakh base"])
    {
        if fixed_lpa < floor {
            return GateResult {
                gate: "compensation".into(),
                verdict: GateVerdict::FLAG,
                note: format!("fixed CTC ~{fixed_lpa:.1} LPA < floor {floor} LPA (advertised in posting)"),
            };
        }
        return pass("compensation");
    }
    if let Some(lpa) = parse_first_amount_near(&lower, &["lpa", "lakh", "lakhs"]) {
        if lpa < floor {
            return GateResult {
                gate: "compensation".into(),
                verdict: GateVerdict::FLAG,
                note: format!("CTC ~{lpa:.1} LPA < floor {floor} LPA (advertised in posting)"),
            };
        }
        return pass("compensation");
    }
    if let Some(ann) = parse_first_amount_near(
        &lower,
        &["per annum", "per year", "annually", "/yr", "/year", "salary", "compensation"],
    ) {
        // A lakh-scale floor (< 500) means the annual figure is rupees unless a
        // foreign-currency symbol says otherwise; requiring an explicit ₹/INR
        // marker missed bare Indian-format amounts ("8,00,000 per annum").
        let has_foreign = lower.contains(['$', '€', '£']);
        let normalized = if floor < 500.0 && !has_foreign { ann / 100_000.0 } else { ann };
        if normalized < floor {
            return GateResult {
                gate: "compensation".into(),
                verdict: GateVerdict::FLAG,
                note: format!("compensation ~{normalized:.0} < floor {floor:.0} (advertised in posting)"),
            };
        }
        return pass("compensation");
    }
    GateResult { gate: "compensation".into(), verdict: GateVerdict::FLAG, note: "no compensation stated (not advertised)".into() }
}

pub fn bond_gate(description: &str) -> GateResult {
    if description.trim().is_empty() {
        return not_evaluated("bond");
    }
    // Phase A mirror (eval g-020): "no service bond" / "zero service bond" is not a bond.
    let lower_bond = description.to_lowercase();
    for term in ["service agreement", "service bond", "training bond", "bond of"] {
        if let Some(pos) = lower_bond.find(term) {
            let mut from = pos.saturating_sub(25);
            while from > 0 && !lower_bond.is_char_boundary(from) {
                from -= 1;
            }
            let before = &lower_bond[from..pos];
            if before
                .split(|c: char| !c.is_alphabetic())
                .any(|w| matches!(w, "no" | "not" | "without" | "never" | "zero" | "none" | "free"))
            {
                continue;
            }
        }
        if let Some(snippet) = safe_snippet_around(description, term, 80) {
            let quoted = snippet.replace('|', "\\|");
            return GateResult { gate: "bond".into(), verdict: GateVerdict::FLAG, note: format!("bond terms: \"{quoted}\"") };
        }
    }
    pass("bond")
}

pub fn notice_gate(description: &str, candidate: &Candidate) -> GateResult {
    if candidate.stage != "experienced" {
        return pass("notice-period");
    }
    let Some(cand_days) = candidate.notice_period_days else {
        return pass("notice-period");
    };
    if description.trim().is_empty() {
        return not_evaluated("notice-period");
    }
    let lower = description.to_lowercase();
    for sentence in lower.split(['.', ';', '\n']) {
        if !sentence.contains("notice period") {
            continue;
        }
        let tokens: Vec<&str> = sentence.split_whitespace().collect();
        for w in tokens.windows(2) {
            if let Ok(n) = w[0].parse::<u32>() {
                let mult: u32 = if w[1].starts_with("month") { 30 } else if w[1].starts_with("week") { 7 } else if w[1].starts_with("day") { 1 } else { 0 };
                if mult > 0 && n.saturating_mul(mult) > cand_days {
                    return GateResult {
                        gate: "notice-period".into(),
                        verdict: GateVerdict::FLAG,
                        note: format!("notice period \"{} {}\" exceeds {cand_days}d", w[0], w[1]),
                    };
                }
            }
        }
    }
    pass("notice-period")
}

pub fn timezone_gate(description: &str, candidate: &Candidate) -> GateResult {
    if candidate.stage != "remote-global" {
        return pass("timezone-overlap");
    }
    if description.trim().is_empty() {
        return not_evaluated("timezone-overlap");
    }
    let lower = description.to_lowercase();
    for sentence in lower.split(['.', ';', '\n']) {
        if !(sentence.contains("timezone") || sentence.contains("time zone") || sentence.contains("overlap") || sentence.contains("ist shift")) {
            continue;
        }
        if sentence.contains("async") || sentence.contains("flexible hours") || sentence.contains("no overlap required") {
            return pass("timezone-overlap");
        }
        if let Some(tz) = &candidate.timezone {
            if sentence.contains(&tz.to_lowercase()) {
                return pass("timezone-overlap");
            }
        }
        return GateResult {
            gate: "timezone-overlap".into(),
            verdict: GateVerdict::FLAG,
            note: format!("timezone requirement: \"{}\"", sentence.trim()),
        };
    }
    pass("timezone-overlap")
}

/// Tracking parameters dropped by `normalizeUrl` in
/// `applyos/packages/core/src/dedupe.ts`. All other parameters are kept so
/// distinct postings stay distinct.
const TRACKING_PARAMS: [&str; 7] = [
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
    "ref",
    "source",
];

/// Drop a leading `http://`/`https://` so scheme variants share one key.
fn strip_scheme(s: &str) -> String {
    for p in ["https://", "http://"] {
        if let Some(rest) = s.strip_prefix(p) {
            return rest.to_string();
        }
    }
    s.to_string()
}

/// Mirror of `normalizeUrl` in `@applyos/core/dedupe`: trim, drop the fragment
/// and tracking parameters (keep the rest, case preserved), strip one trailing
/// `/`. Unparseable input falls back to lowercase with the fragment cut.
pub fn normalize_url(url: &str) -> String {
    let u = url.trim();
    if u.is_empty() {
        return String::new();
    }
    match url::Url::parse(u) {
        Ok(mut parsed) => {
            parsed.set_fragment(None);
            let kept: Vec<(String, String)> = parsed
                .query_pairs()
                .filter(|(k, _)| !TRACKING_PARAMS.contains(&k.as_ref()))
                .map(|(k, v)| (k.into_owned(), v.into_owned()))
                .collect();
            parsed.query_pairs_mut().clear();
            // `clear()` leaves a trailing `?` in the serialization; reset the
            // query so an all-tracking-params URL serializes clean.
            parsed.set_query(None);
            for (k, v) in &kept {
                parsed.query_pairs_mut().append_pair(k, v);
            }
            let s = parsed.to_string();
            let s = s.strip_suffix('/').map(|x| x.to_string()).unwrap_or(s);
            // Phase A mirror (eval d-009): scheme is not identity.
            strip_scheme(&s)
        }
        Err(_) => {
            let lower = u.to_lowercase();
            let cut = lower.split('#').next().unwrap_or(&lower);
            strip_scheme(cut.strip_suffix('/').unwrap_or(cut))
        }
    }
}

/// Canonical URL deduplication key mirroring `@applyos/core/dedupe`.
pub fn compute_dedupe_key(company: &str, title: &str, location: Option<&str>, url: &str) -> String {
    let normalized = normalize_url(url);
    if !normalized.is_empty() {
        return normalized;
    }
    let field = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    format!(
        "{}|{}|{}",
        field(company),
        field(title),
        field(location.unwrap_or(""))
    )
}

/// Row shape `collapse_req_spread` needs — mirrors the TS `JobPosting` fields
/// the algorithm reads (company, title, location, url).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollapseRow {
    pub company: String,
    pub title: String,
    pub location: Option<String>,
    pub url: String,
}

fn is_date_only(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 8 || !b.iter().all(|c| c.is_ascii_digit()) {
        return false;
    }
    if &s[0..2] != "19" && &s[0..2] != "20" {
        return false;
    }
    let month: u32 = s[2..4].parse().unwrap_or(0);
    let day: u32 = s[4..6].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

fn contains_date_like(seg: &str) -> bool {
    let b = seg.as_bytes();
    b.windows(10).any(|w| {
        w[4] == b'-'
            && w[7] == b'-'
            && w.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    })
}

fn req_id_in_segment(segment: &str) -> Option<String> {
    let seg = segment.to_lowercase();
    if seg.is_empty() || contains_date_like(&seg) || is_date_only(&seg) {
        return None;
    }
    let groups_ok = {
        let parts: Vec<&str> = seg.split('-').collect();
        parts.len() >= 2
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_hexdigit()))
    };
    if groups_ok && seg.replace('-', "").len() >= 8 && seg.chars().any(|c| c.is_ascii_digit()) {
        return Some(seg);
    }
    for token in seg.split(['-', '.']) {
        if token.len() >= 8
            && token.chars().all(|c| c.is_ascii_hexdigit())
            && token.chars().any(|c| c.is_ascii_digit())
            && !is_date_only(token)
        {
            return Some(token.to_string());
        }
        let mut run = String::new();
        for ch in token.chars().chain(std::iter::once(' ')) {
            if ch.is_ascii_digit() {
                run.push(ch);
            } else {
                if run.len() >= 8 && !is_date_only(&run) {
                    return Some(run);
                }
                run.clear();
            }
        }
    }
    None
}

fn req_id_of(url: &str) -> Option<String> {
    let path = match url::Url::parse(url.trim()) {
        Ok(u) => u.path().to_string(),
        Err(_) => url.split(['?', '#']).next().unwrap_or("").to_string(),
    };
    path.split('/').find_map(req_id_in_segment)
}

fn collapse_group_key(r: &CollapseRow) -> String {
    let id = req_id_of(&r.url).unwrap_or_else(|| normalize_url(&r.url));
    let key_part = if !id.is_empty() { id } else { r.title.to_lowercase() };
    format!("{}|{}", r.company.to_lowercase(), key_part)
}

fn collapse_group_location(list: &[CollapseRow]) -> Option<String> {
    let mut cities: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for r in list {
        let city = r.location.as_deref().unwrap_or("").trim();
        if city.is_empty() {
            continue;
        }
        let key = city.to_lowercase();
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        cities.push(city.to_string());
    }
    if cities.len() > 1 {
        Some(format!(
            "{} (+{} cities: {})",
            cities[0],
            cities.len() - 1,
            cities[1..].join(", ")
        ))
    } else if let Some(c) = cities.into_iter().next() {
        Some(c)
    } else {
        list[0].location.clone()
    }
}

/// Group row indices by requisition key, preserving first-seen order.
fn collapse_groups(rows: &[CollapseRow]) -> Vec<Vec<usize>> {
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for (idx, r) in rows.iter().enumerate() {
        let req = collapse_group_key(r);
        match groups.iter_mut().find(|(k, _)| *k == req) {
            Some((_, list)) => list.push(idx),
            None => groups.push((req, vec![idx])),
        }
    }
    groups.into_iter().map(|(_, list)| list).collect()
}

/// Collapse same-requisition rows posted across cities into one row with a
/// spread note. Mirror of `collapseReqSpread` in `@applyos/core/dedupe`
/// (H3 dedupe unit, ADR-0011): group key is company + requisition id (whole
/// hex/digit token in a URL segment), else the normalized URL, else the
/// lowercased title. Returns (rows, collapsed_count) preserving first-seen order.
pub fn collapse_req_spread(rows: Vec<CollapseRow>) -> (Vec<CollapseRow>, usize) {
    let groups = collapse_groups(&rows);
    let mut out: Vec<CollapseRow> = Vec::new();
    let mut collapsed = 0usize;
    for list in groups {
        if list.len() == 1 {
            out.push(rows[list[0]].clone());
            continue;
        }
        let members: Vec<CollapseRow> = list.iter().map(|&i| rows[i].clone()).collect();
        let mut first = members[0].clone();
        first.location = collapse_group_location(&members);
        collapsed += members.len() - 1;
        out.push(first);
    }
    (out, collapsed)
}

/// One kept row from a collapse group: index into the caller's slice, the
/// location it should carry (spread note applied), and how many duplicate
/// rows it absorbed. Lets callers collapse richer row types (e.g.
/// `ProviderRow`) by index without losing fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollapsePlanEntry {
    pub keep: usize,
    pub location: Option<String>,
    pub collapsed: usize,
}

pub fn collapse_plan(rows: &[CollapseRow]) -> Vec<CollapsePlanEntry> {
    collapse_groups(rows)
        .into_iter()
        .map(|list| {
            // TS leaves singleton rows untouched, whitespace included.
            let location = if list.len() == 1 {
                rows[list[0]].location.clone()
            } else {
                let members: Vec<CollapseRow> =
                    list.iter().map(|&i| rows[i].clone()).collect();
                collapse_group_location(&members)
            };
            CollapsePlanEntry {
                keep: list[0],
                location,
                collapsed: list.len() - 1,
            }
        })
        .collect()
}

/// Skill lexicon for presence-based extraction (Phase D: resume import reuses
/// the same word-boundary presence rule the ranker uses for JD skills).
pub const TECH_SKILL_LEXICON: &[(&str, &str)] = &[
    ("rust", "Rust"),
    ("python", "Python"),
    ("golang", "Go"),
    ("go", "Go"),
    ("java", "Java"),
    ("kotlin", "Kotlin"),
    ("typescript", "TypeScript"),
    ("javascript", "JavaScript"),
    ("c++", "C++"),
    ("c#", "C#"),
    ("sql", "SQL"),
    ("postgresql", "PostgreSQL"),
    ("postgres", "PostgreSQL"),
    ("mysql", "MySQL"),
    ("sqlite", "SQLite"),
    ("redis", "Redis"),
    ("mongodb", "MongoDB"),
    ("kafka", "Kafka"),
    ("rabbitmq", "RabbitMQ"),
    ("docker", "Docker"),
    ("kubernetes", "Kubernetes"),
    ("k8s", "Kubernetes"),
    ("terraform", "Terraform"),
    ("aws", "AWS"),
    ("gcp", "GCP"),
    ("azure", "Azure"),
    ("linux", "Linux"),
    ("git", "Git"),
    ("react", "React"),
    ("next.js", "Next.js"),
    ("node.js", "Node.js"),
    ("nodejs", "Node.js"),
    ("django", "Django"),
    ("fastapi", "FastAPI"),
    ("spring", "Spring"),
    ("graphql", "GraphQL"),
    ("grpc", "gRPC"),
    ("ci/cd", "CI/CD"),
    ("prometheus", "Prometheus"),
    ("grafana", "Grafana"),
    ("pytorch", "PyTorch"),
    ("tensorflow", "TensorFlow"),
    ("spark", "Apache Spark"),
    ("airflow", "Airflow"),
];

fn normalize_skill_key(raw: &str) -> String {
    match raw.trim().to_lowercase().as_str() {
        "golang" | "go" => "go".into(),
        "postgres" | "postgresql" => "postgresql".into(),
        "k8s" | "kubernetes" => "kubernetes".into(),
        "node" | "nodejs" | "node.js" => "node.js".into(),
        "next" | "nextjs" | "next.js" => "next.js".into(),
        "ts" | "typescript" => "typescript".into(),
        "js" | "javascript" => "javascript".into(),
        "py" | "python" => "python".into(),
        other => other.into(),
    }
}

/// TS `words()` + `titleMatch` (score.ts): title words longer than 2 chars,
/// skill hits via word set OR substring, capped at 1 over min(skills, 3).
/// ADR-0013 mirror of TS `requiredYearsFloor`: the sentence (original
/// casing) stating a REQUIRED floor of 3+ years, or None. Negations, soft
/// preferences, low range floors, and incidental mentions never count.
fn required_years_floor(description: &str) -> Option<String> {
    let mut best: Option<(u32, String)> = None;
    for raw in description.split(['.', '!', '?', '\n']) {
        let sentence = raw.trim();
        if sentence.is_empty() {
            continue;
        }
        let s = sentence.to_lowercase();
        let Some(floor) = years_floor_in(&s) else { continue };
        let has_req = ["required", "requires", "requirement", "minimum", "mandatory", "must"]
            .iter()
            .any(|w| contains_word_ascii(&s, w))
            || s.contains("at least");
        if !has_req || contains_word_ascii(&s, "preferred") {
            continue;
        }
        if negated_require(&s) {
            continue;
        }
        if ["combined", "founded", "years ago", "team has", "across the team"].iter().any(|w| s.contains(w)) {
            continue;
        }
        let fresher_welcome = (contains_word_ascii(&s, "fresher") || contains_word_ascii(&s, "freshers"))
            && (contains_word_ascii(&s, "welcome") || contains_word_ascii(&s, "encouraged"));
        let strong = ["minimum", "mandatory"].iter().any(|w| contains_word_ascii(&s, w)) || s.contains("at least");
        if fresher_welcome && !strong {
            continue;
        }
        if best.as_ref().is_none_or(|(b, _)| floor > *b) {
            best = Some((floor, sentence.to_string()));
        }
    }
    best.filter(|(f, _)| *f >= 3).map(|(_, sen)| sen)
}

fn negated_require(s: &str) -> bool {
    let Some(idx) = s.find("require") else { return false };
    s[..idx]
        .split(|c: char| !c.is_ascii_alphabetic())
        .any(|t| matches!(t, "no" | "not" | "never"))
}

/// First years-floor in a lowercased sentence: `5+ years`, `5 years or more`,
/// `2-5 years` (floor = low end). Regex-free mirror of the TS patterns.
fn years_floor_in(s: &str) -> Option<u32> {
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i + 4 <= chars.len() {
        if chars[i..i + 4] != ['y', 'e', 'a', 'r'] {
            i += 1;
            continue;
        }
        // Walk back over spaces, an optional '+', or an "or more" suffix.
        let mut end = i;
        while end > 0 && chars[end - 1] == ' ' {
            end -= 1;
        }
        let mut head: String = chars[..end].iter().collect();
        let head_trimmed = head.trim_end().to_string();
        head = if let Some(stripped) = head_trimmed.strip_suffix("or more") {
            stripped.trim_end().to_string()
        } else {
            head_trimmed
        };
        let hc: Vec<char> = head.chars().collect();
        let mut k = hc.len();
        while k > 0 && (hc[k - 1] == ' ' || hc[k - 1] == '+') {
            k -= 1;
        }
        let hi_end = k;
        while k > 0 && hc[k - 1].is_ascii_digit() {
            k -= 1;
        }
        if k == hi_end {
            i += 4;
            continue;
        }
        let hi: u32 = hc[k..hi_end].iter().collect::<String>().parse().ok()?;
        // Range low end: `<lo> - <hi> years`.
        let mut m = k;
        while m > 0 && hc[m - 1] == ' ' {
            m -= 1;
        }
        if m > 0 && hc[m - 1] == '-' {
            m -= 1;
            while m > 0 && hc[m - 1] == ' ' {
                m -= 1;
            }
            let lo_end = m;
            while m > 0 && hc[m - 1].is_ascii_digit() {
                m -= 1;
            }
            if m < lo_end {
                if let Ok(lo) = hc[m..lo_end].iter().collect::<String>().parse::<u32>() {
                    return Some(lo);
                }
            }
        }
        return Some(hi);
    }
    None
}

fn title_match(title: &str, skills: &[String]) -> f64 {
    if skills.is_empty() {
        return 0.5;
    }
    let title_lower = title.to_lowercase();
    let word_set: std::collections::HashSet<String> = title_lower
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '+' | '#' | '.' | ' ') {
                c
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .filter(|w| w.chars().count() > 2)
        .map(str::to_string)
        .collect();
    let hits = skills
        .iter()
        .filter(|s| {
            let l = s.to_lowercase();
            word_set.contains(&l) || contains_word_ascii(&title_lower, &l)
        })
        .count();
    (hits as f64 / (skills.len().min(3) as f64)).min(1.0)
}

/// TS `quoteSkill`: the posting's own spelling of `skill`, char-safe.
fn quote_skill_lower(text: &str, lower: &str, skill: &str) -> String {
    let needle = skill.to_lowercase();
    let Some(pos) = lower.find(&needle) else {
        return String::new();
    };
    let prefix_chars = lower[..pos].chars().count();
    let byte_start = text
        .char_indices()
        .nth(prefix_chars)
        .map(|(idx, _)| idx)
        .unwrap_or(0);
    text[byte_start..]
        .chars()
        .take(skill.chars().count())
        .collect()
}

/// Evaluate all 9 gates (+ optional `stale_gate`) and stage-weighted score over a posting & candidate.
pub fn evaluate_posting(
    title: &str,
    description: &str,
    location: Option<&str>,
    candidate: &Candidate,
    model: &ScoringModel,
) -> EvaluationResult {
    evaluate_posting_with_options(title, description, location, None, None, candidate, model)
}

/// Evaluate with an explicit versioned judgment input (ADR-0012). Behavioural/
/// career dimensions are scored only from `judgment`; without it they stay
/// `not evaluated` at canonical weight (contribution 0, flagged in gaps).
#[allow(clippy::too_many_arguments)]
pub fn evaluate_posting_with_judgment(
    title: &str,
    description: &str,
    location: Option<&str>,
    posted_date: Option<&str>,
    max_age_days: Option<i64>,
    candidate: &Candidate,
    model: &ScoringModel,
    judgment: Option<&JudgmentInput>,
) -> EvaluationResult {
    evaluate_inner(title, description, location, posted_date, max_age_days, candidate, model, judgment)
}

/// Extended posting evaluation accepting optional `posted_date` and `max_age_days` staleness window.
pub fn evaluate_posting_with_options(
    title: &str,
    description: &str,
    location: Option<&str>,
    posted_date: Option<&str>,
    max_age_days: Option<i64>,
    candidate: &Candidate,
    model: &ScoringModel,
) -> EvaluationResult {
    evaluate_inner(title, description, location, posted_date, max_age_days, candidate, model, None)
}

#[allow(clippy::too_many_arguments)]
fn evaluate_inner(
    title: &str,
    description: &str,
    location: Option<&str>,
    posted_date: Option<&str>,
    max_age_days: Option<i64>,
    candidate: &Candidate,
    model: &ScoringModel,
    judgment: Option<&JudgmentInput>,
) -> EvaluationResult {
    let gates = vec![
        eligibility_for_candidate(description, candidate),
        location_gate(location, candidate),
        language_gate_for_candidate(description, candidate),
        batch_gate(description, candidate),
        stipend_gate(description, candidate),
        compensation_gate(description, candidate),
        bond_gate(description),
        notice_gate(description, candidate),
        timezone_gate(description, candidate),
    ];
    // ADR-0012: `stale` is a standalone advisory (stale_gate), never a member
    // of the nine gates — mirroring TS runGates. Callers that want the flag
    // call stale_gate() themselves; freshness text surfaces via gaps below.
    let _ = (posted_date, max_age_days);
    let pass = gates.iter().all(|g| g.verdict != GateVerdict::FAIL);

    let text = format!("{title} {description}").to_lowercase();
    let cand_keys: std::collections::HashSet<String> =
        candidate.skills.iter().map(|s| normalize_skill_key(s)).collect();

    // Build JD-requested skill list from both candidate's declared skills mentioned in the JD
    // and canonical tech lexicon entries present on word boundaries, avoiding penalizing broad profiles.
    let mut jd_skills: Vec<(String, String)> = Vec::new();
    let mut seen_keys = std::collections::HashSet::new();
    for cand_skill in &candidate.skills {
        let lower_skill = cand_skill.trim().to_lowercase();
        let key = normalize_skill_key(cand_skill);
        if !lower_skill.is_empty() && contains_word_ascii(&text, &lower_skill) && seen_keys.insert(key.clone()) {
            jd_skills.push((key, cand_skill.clone()));
        }
    }
    for &(token, display) in TECH_SKILL_LEXICON {
        if contains_word_ascii(&text, token) {
            let key = normalize_skill_key(token);
            if seen_keys.insert(key.clone()) {
                jd_skills.push((key, display.to_string()));
            }
        }
    }

    let mut hits = Vec::new();
    let mut gaps = Vec::new();
    for (key, display) in &jd_skills {
        if cand_keys.contains(key) {
            hits.push(display.clone());
        } else {
            gaps.push(display.clone());
        }
    }

    // H3 score-parity (2026-12-08): TS scorePosting is canonical (ADR-0011).
    // Technical = candidate skills present in the posting text using
    // word-boundary matching (preventing "rust" matching "trust" or "go"
    // matching "good") over the CANDIDATE count; experience = titleMatch.
    let cand_hit_skills: Vec<&String> = candidate
        .skills
        .iter()
        .filter(|s| {
            let l = s.trim().to_lowercase();
            !l.is_empty() && contains_word_ascii(&text, &l)
        })
        .collect();
    let tech_raw = if candidate.skills.is_empty() {
        0.0
    } else {
        cand_hit_skills.len() as f64 / candidate.skills.len() as f64
    };
    // Phase E mirror of TS: senior-level title discounts (never vetoes) the
    // experience raw score for student/fresher frames (eval r-011).
    // ADR-0013 mirror: a description-level required-years floor discounts the
    // same dimension once (x0.25 total, never compounded); TS canonical in
    // applyos/packages/matching/src/score.ts `requiredYearsFloor`.
    let frame_discountable = candidate.stage == "student" || candidate.stage == "fresher";
    let title_lower = title.to_lowercase();
    let senior_title = frame_discountable
        && ["senior", "principal", "staff", "lead", "manager", "architect", "director", "sr"]
            .iter()
            .any(|w| contains_word_ascii(&title_lower, w));
    let floor_sentence = if frame_discountable && !senior_title {
        required_years_floor(description)
    } else {
        None
    };
    let mut notes = Vec::new();
    if senior_title {
        notes.push(format!(
            "seniority mismatch for {} frame (title \"{title}\"); experience dimension discounted x0.25",
            candidate.stage
        ));
    } else if let Some(ref fs) = floor_sentence {
        notes.push(format!(
            "years-floor mismatch for {} frame (\"{fs}\"); experience dimension discounted x0.25",
            candidate.stage
        ));
    }
    let exp_raw = {
        let raw = title_match(title, &candidate.skills);
        if senior_title || floor_sentence.is_some() {
            raw * 0.25
        } else {
            raw
        }
    };

    // TS weightsFor fallback chain: stage -> experienced -> remote-global -> {}.
    let weights = model
        .stage_weights
        .get(&candidate.stage)
        .or_else(|| model.stage_weights.get("experienced"))
        .or_else(|| model.stage_weights.get("remote-global"))
        .cloned()
        .unwrap_or(StageWeights { technical: 0.0, experience: 0.0, behavioral: 0.0, career: 0.0 });

    // TS quoteSkill: the posting's own spelling of the first hit skill.
    let technical_evidence = cand_hit_skills
        .first()
        .map(|s| {
            let in_title = quote_skill_lower(title, &title_lower, s);
            if !in_title.is_empty() {
                in_title
            } else {
                let desc_lower = description.to_lowercase();
                quote_skill_lower(description, &desc_lower, s)
            }
        })
        .unwrap_or_default();
    let experience_evidence = if candidate
        .skills
        .iter()
        .any(|s| contains_word_ascii(&title_lower, &s.to_lowercase()))
    {
        floor_sentence.clone().unwrap_or_else(|| title.to_string())
    } else {
        String::new()
    };
    let explanation = explain_dimensions(&[
        DimensionInput { name: "technical".into(), canonical_weight: weights.technical, raw: tech_raw, evidence: technical_evidence, source: "deterministic".into() },
        DimensionInput { name: "experience".into(), canonical_weight: weights.experience, raw: exp_raw, evidence: experience_evidence, source: "deterministic".into() },
        DimensionInput { name: "behavioral".into(), canonical_weight: weights.behavioral, raw: judgment_dim(judgment, "behavioral").0, evidence: judgment_dim(judgment, "behavioral").1, source: "judgment".into() },
        DimensionInput { name: "career".into(), canonical_weight: weights.career, raw: judgment_dim(judgment, "career").0, evidence: judgment_dim(judgment, "career").1, source: "judgment".into() },
    ]);
    let unevaluated: Vec<&str> = explanation.iter().filter(|d| d.status != "scored").map(|d| d.name.as_str()).collect();
    if !unevaluated.is_empty() {
        gaps.push(format!("incomplete score: {} not evaluated (no judgment input or no quoted evidence); canonical weights applied, missing dimensions contribute 0", unevaluated.join(", ")));
    }
    if let (Some(pd), Some(ma)) = (posted_date, max_age_days) {
        let today = chrono::Local::now().date_naive();
        let sg = stale_gate(Some(pd), ma, today);
        if sg.verdict == GateVerdict::FLAG {
            gaps.push(sg.note);
        }
    }
    let score = explained_score(&explanation);
    let judgment_version = judgment.map(|j| j.version.clone());

    EvaluationResult {
        score,
        verdict: model.band_for(score),
        pass,
        gates,
        strengths: hits,
        gaps,
        explanation,
        judgment_version,
        notes,
        verification: None,
    }
}

/// (raw, evidence) for a judged dimension; (0, "") when absent. Mirrors TS
/// scorePosting: non-finite scores clamp to 0, out-of-range clamp to 0..1.
fn judgment_dim(judgment: Option<&JudgmentInput>, name: &str) -> (f64, String) {
    let Some(j) = judgment else { return (0.0, String::new()) };
    let Some(d) = j.dimensions.get(name) else { return (0.0, String::new()) };
    if d.reason.trim().is_empty() { return (0.0, String::new()); }
    let raw = if d.score.is_finite() { d.score.clamp(0.0, 1.0) } else { 0.0 };
    (raw, d.reason.clone())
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
        let model = ScoringModel::test_fixtures();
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
    fn relevance_metrics_match_ts_over_shared_corpus() {
        // Phase E: same ranking corpus + relevance labels as the TS eval
        // runner (applyos/evals/corpus/ranking.json). Deterministic scores
        // (no judgment) must reproduce the TS precision/recall@k exactly —
        // score-order parity across engines, not just per-case scores.
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../applyos/evals/corpus/ranking.json");
        let raw = std::fs::read_to_string(&path).expect("ranking corpus readable");
        let items: serde_json::Value = serde_json::from_str(&raw).expect("corpus parses");
        let model = ScoringModel::from_embedded().expect("embedded scoring loads");
        let mut scored: Vec<(f64, bool)> = Vec::new();
        for item in items.as_array().expect("items array") {
            let c = &item["candidate"];
            let cand = Candidate {
                stage: c["stage"].as_str().unwrap_or("experienced").to_string(),
                skills: c["skills"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default(),
                locations: c["locations"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default(),
                grad_year: c.get("gradYear").and_then(|v| v.as_u64()).map(|v| v as u32),
                stipend_floor: c.get("stipendFloor").and_then(|v| v.as_f64()),
                ctc_floor: c.get("ctcFloor").and_then(|v| v.as_f64()),
                ..Default::default()
            };
            let g = &item["gated"];
            let eval = evaluate_posting_with_judgment(
                g["posting"]["title"].as_str().unwrap_or(""),
                g["description"].as_str().unwrap_or(""),
                g["posting"]["location"].as_str(),
                g["posting"]["postedDate"].as_str(),
                Some(30),
                &cand,
                &model,
                None,
            );
            scored.push((eval.score, item["labels"]["relevant"].as_bool().unwrap_or(false)));
        }
        let total_relevant = scored.iter().filter(|(_, r)| *r).count() as f64;
        let mut order: Vec<usize> = (0..scored.len()).collect();
        order.sort_by(|&a, &b| scored[b].0.partial_cmp(&scored[a].0).unwrap_or(std::cmp::Ordering::Equal));
        let at_k = |k: usize| {
            let hits = order.iter().take(k).filter(|&&i| scored[i].1).count() as f64;
            (hits / k.min(scored.len()) as f64, hits / total_relevant)
        };
        let (p3, r3) = at_k(3);
        let (p5, r5) = at_k(5);
        assert!((p3 - 1.0).abs() < 1e-9, "P@3={p3}");
        assert!((r3 - 3.0 / 11.0).abs() < 1e-9, "R@3={r3}");
        assert!((p5 - 0.8).abs() < 1e-9, "P@5={p5}");
        assert!((r5 - 4.0 / 11.0).abs() < 1e-9, "R@5={r5}");
    }

    #[test]
    fn verification_labels_never_overclaim() {
        // Stored snippet alone is never "verified".
        let v = verification_info(None, "stored", "Python role", Some("2026-12-01"), 30);
        assert!(!v.verified && v.liveness == "not-checked" && v.freshness == "fresh");
        // Live-open + fetched text verifies.
        let v = verification_info(Some("open"), "fetched", "Python role", Some("2026-12-01"), 30);
        assert!(v.verified);
        // Live-open but no text gated: still not verified.
        let v = verification_info(Some("open"), "none", "", Some("2026-12-01"), 30);
        assert!(!v.verified);
        // Could-not-tell never verifies; stale/unknown freshness labelled.
        let v = verification_info(Some("could-not-tell"), "stored", "Python role", Some("2020-01-01"), 30);
        assert!(!v.verified && v.freshness == "stale");
        let v = verification_info(None, "stored", "Python role", None, 30);
        assert_eq!(v.freshness, "unknown");
    }

    #[test]
    fn phase_a_negation_and_variant_gates_match_ts() {
        // eval g-022/g-023: negated citizenship passes; citizens-only phrasing fails.
        assert_eq!(eligibility_gate("No citizenship required.").verdict, GateVerdict::PASS);
        assert_eq!(eligibility_gate("Only Indian citizens may apply.").verdict, GateVerdict::FAIL);
        assert_eq!(eligibility_gate("Indian citizens only.").verdict, GateVerdict::FAIL);
        // eval g-020: explicit no-bond statement is not a bond.
        assert_eq!(bond_gate("No service bond is required for this position.").verdict, GateVerdict::PASS);
        assert_eq!(bond_gate("A training bond of 18 months applies.").verdict, GateVerdict::FLAG);
        // eval g-030: named fixed component governs over the headline total.
        let cand = Candidate { stage: "fresher".into(), ctc_floor: Some(12.0), ..Default::default() };
        assert_eq!(
            compensation_gate("CTC up to 12 LPA (3 LPA fixed, rest variable).", &cand).verdict,
            GateVerdict::FLAG
        );
        // eval g-014 (already correct via alphanumeric tokenisation): inclusive range passes.
        let fresher = Candidate { stage: "fresher".into(), grad_year: Some(2026), ..Default::default() };
        assert_eq!(batch_gate("2025/2026 batch graduates welcome.", &fresher).verdict, GateVerdict::PASS);
        // eval d-009: scheme is not identity.
        assert_eq!(
            normalize_url("http://boards.example/jobs/kk11111"),
            normalize_url("https://boards.example/jobs/kk11111")
        );
    }

    #[test]
    fn language_gate_vetoes_non_english_fluency_without_false_positive() {
        assert_eq!(language_gate("Fluent in Hindi required for field visits").verdict, GateVerdict::FAIL);
        assert_eq!(language_gate("Strong English communication skills").verdict, GateVerdict::PASS);
        // Scoring v2 foundation: candidate-aware language gate (empty = v1 English-only parity).
        let default_cand = Candidate::default();
        assert_eq!(
            language_gate_for_candidate("Fluent in German required", &default_cand).verdict,
            GateVerdict::FAIL
        );
        let de_cand = Candidate {
            working_languages: vec!["English".into(), "German".into()],
            ..Default::default()
        };
        assert_eq!(
            language_gate_for_candidate("Fluent in German required", &de_cand).verdict,
            GateVerdict::PASS
        );
        let fr_cand = Candidate {
            working_languages: vec!["english".into(), "french".into()],
            ..Default::default()
        };
        assert_eq!(
            language_gate_for_candidate("Fluent in German required", &fr_cand).verdict,
            GateVerdict::FAIL
        );
    }

    #[test]
    fn contains_word_ascii_prevents_substring_traps_and_utf8_panics() {
        assert!(contains_word_ascii("seeking a rust engineer", "rust"));
        assert!(!contains_word_ascii("zero trust engineer", "rust"));
        assert!(!contains_word_ascii("software defined networking", "defi"));
        // Multi-byte needle / haystack must advance by full UTF-8 char length, never panic.
        assert!(!contains_word_ascii("cafés and résumés", "café"));
        assert!(contains_word_ascii("work at café studio", "café"));
    }

    #[test]
    fn manual_e2e_regressions_decimal_lpa_zero_bond_remote_country_and_seniority_note() {
        let model = ScoringModel::from_embedded().unwrap();
        let cand = Candidate {
            stage: "fresher".into(),
            skills: vec!["Python".into(), "SQL".into()],
            locations: vec!["Bengaluru, India".into()],
            ctc_floor: Some(10.0),
            ..Default::default()
        };
        // Decimal CTC `3.5 LPA` must parse as 3.5 (never 5.0).
        let comp = compensation_gate("Hiring freshers. CTC: 3.5 LPA.", &cand);
        assert_eq!(comp.verdict, GateVerdict::FLAG);
        assert!(comp.note.contains("3.5 LPA"), "got: {}", comp.note);
        // Negated `Zero service bond` must PASS.
        assert_eq!(bond_gate("Competitive pay. Zero service bond. Immediate joining.").verdict, GateVerdict::PASS);
        // `Remote (India)` matches candidate in `Bengaluru, India`.
        assert_eq!(location_gate(Some("Remote (India)"), &cand).verdict, GateVerdict::PASS);
        assert_eq!(location_gate(Some("Berlin, Germany (Onsite)"), &cand).verdict, GateVerdict::FAIL);
        // Seniority mismatch emits explicit advisory note.
        let senior = evaluate_posting("Senior Principal Architect", "Python role.", Some("Bengaluru"), &cand, &model);
        assert!(senior.notes.iter().any(|n| n.contains("seniority mismatch")), "notes: {:?}", senior.notes);
    }

    #[test]
    fn utf8_and_money_parser_edge_cases_match_audit_rules() {
        // Multi-byte chars (₹, —, İ) must never panic when slicing eligibility or bond snippets.
        let tricky = "İstanbul role — ₹25,000 stipend. Service bond of 2 years with ₹50,000 indemnity. Must be a citizen of Utopia.";
        assert_eq!(eligibility_gate(tricky).verdict, GateVerdict::FAIL);
        assert_eq!(bond_gate(tricky).verdict, GateVerdict::FLAG);

        // Headcount & hours never spoof stipends; ₹25k/month parses as 25000.
        let student = Candidate { stage: "student".into(), stipend_floor: Some(20_000.0), ..Default::default() };
        assert_eq!(stipend_gate("Hiring 3 interns, monthly stipend ₹25k/month", &student).verdict, GateVerdict::PASS);
        assert_eq!(stipend_gate("40 hours per month part-time schedule", &student).verdict, GateVerdict::FLAG);

        // Global location city matching ("Bengaluru, India" <-> "Bengaluru") & multi-currency checks.
        let global_cand = Candidate {
            stage: "experienced".into(),
            skills: vec!["Rust".into()],
            locations: vec!["San Francisco, US".into(), "London, UK".into()],
            ctc_floor: Some(120_000.0),
            ..Default::default()
        };
        assert_eq!(location_gate(Some("San Francisco"), &global_cand).verdict, GateVerdict::PASS);
        assert_eq!(location_gate(Some("London"), &global_cand).verdict, GateVerdict::PASS);
        assert_eq!(compensation_gate("Compensation: $95k/yr base", &global_cand).verdict, GateVerdict::FLAG);
        assert_eq!(compensation_gate("Compensation: $140,000 per year", &global_cand).verdict, GateVerdict::PASS);

        // Band aligns with rounded score cleanly.
        let model = ScoringModel::test_fixtures();
        assert_eq!(model.band_for(60.0), Band::GoodFit);

        // Broad candidate profiles are scored against JD-requested skills, not penalized for extra skills.
        let broad = Candidate {
            stage: "fresher".into(),
            skills: vec![
                "Go", "Python", "Rust", "SQL", "PostgreSQL", "Redis", "Docker", "Kubernetes", "AWS", "Linux", "Git", "Kafka",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            locations: vec!["Bengaluru".into()],
            ..Default::default()
        };
        let eval_jd = evaluate_posting(
            "Backend Software Engineer",
            "Looking for strong Go, PostgreSQL, and Redis fundamentals for backend APIs.",
            Some("Bengaluru, India"),
            &broad,
            &model,
        );
        // Word-boundary skill matching (fixing substring over-match): Go,
        // PostgreSQL, and Redis match 3/12 ("sql" does NOT match inside
        // "PostgreSQL"); experience+judgment contribute 0 => 0.25 * 0.35 * 100 = 8.75 -> 9.
        assert_eq!(eval_jd.score, 9.0, "expected word-boundary score 9, got {}", eval_jd.score);
        assert_eq!(eval_jd.verdict, Band::PoorFit);
        assert!(eval_jd.gaps.iter().all(|g| g.contains("incomplete score")), "gaps: {:?}", eval_jd.gaps);

        // ADR-0012: seniority is NOT an eligibility veto (spec eligibility =
        // citizenship/clearance only); stale is a standalone advisory, never
        // one of the nine gates.
        let senior_jd = evaluate_posting_with_options(
            "Senior Platform Engineer",
            "Minimum 5+ years of experience with Go and Kubernetes required.",
            Some("Bengaluru"),
            Some("2025-01-01"),
            Some(30),
            &broad,
            &model,
        );
        assert!(senior_jd.pass, "experience floor must not veto via eligibility");
        assert_eq!(senior_jd.gates.iter().find(|g| g.gate == "eligibility").unwrap().verdict, GateVerdict::PASS);
        assert!(senior_jd.gates.iter().find(|g| g.gate == "stale").is_none(), "stale must not be a gate");
        assert_eq!(senior_jd.gates.len(), 9);
        // ADR-0013: required-years floor extraction mirrors TS requiredYearsFloor.
        assert!(required_years_floor("Minimum 5+ years of experience required.").is_some());
        assert!(required_years_floor("At least 3 years of experience required.").is_some());
        assert!(required_years_floor("Candidates with 5 years or more of experience required.").is_some());
        assert!(required_years_floor("Our team brings 50+ years of combined experience.").is_none());
        assert!(required_years_floor("No 5+ years requirement here.").is_none());
        assert!(required_years_floor("5+ years preferred, but freshers welcome.").is_none());
        assert!(required_years_floor("2-5 years of experience required.").is_none());
        assert!(required_years_floor("Founded in 2019, over 7 years we grew.").is_none());
        let today = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        assert_eq!(stale_gate(Some("2025-01-01"), 30, today).verdict, GateVerdict::FLAG);
    }

    #[test]
    fn explain_dimensions_match_shared_fixture() {
        // Hybrid packet H3-explain-parity: tests/fixtures/parity/explain_cases.json,
        // also asserted by applyos/packages/matching/tests/parity_explain.test.ts.
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let fixture_path = manifest_dir
            .join("..").join("..").join("..")
            .join("tests").join("fixtures").join("parity").join("explain_cases.json");
        let raw = std::fs::read_to_string(&fixture_path).expect("explain_cases.json must exist");
        let fixture: serde_json::Value = serde_json::from_str(&raw).expect("fixture is valid JSON");
        for case in fixture["cases"].as_array().expect("cases array") {
            let inputs: Vec<DimensionInput> = case["inputs"].as_array().expect("inputs").iter().map(|d| DimensionInput {
                name: d["name"].as_str().unwrap().to_string(),
                canonical_weight: d["canonicalWeight"].as_f64().unwrap(),
                raw: d["raw"].as_f64().unwrap(),
                evidence: d["evidence"].as_str().unwrap().to_string(),
                source: d.get("source").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            }).collect();
            let dims = explain_dimensions(&inputs);
            assert_eq!(explained_score(&dims), case["expected_score"].as_f64().unwrap(), "case {}", case["name"]);
            for (dim, exp) in dims.iter().zip(case["expected"].as_array().unwrap()) {
                assert_eq!(dim.name, exp["name"].as_str().unwrap());
                assert_eq!(dim.status, exp["status"].as_str().unwrap(), "{} {}", case["name"], dim.name);
                assert!((dim.weight - exp["weight"].as_f64().unwrap()).abs() < 1e-9, "{} weight", dim.name);
                assert!((dim.contribution - exp["contribution"].as_f64().unwrap()).abs() < 1e-9, "{} contribution", dim.name);
                if let Some(src) = exp.get("source").and_then(|v| v.as_str()) {
                    assert_eq!(dim.source, src, "{} {} source", case["name"], dim.name);
                }
            }
        }
    }

    #[test]
    fn evaluation_explanation_marks_judgment_dimensions_not_evaluated() {
        let model = ScoringModel::test_fixtures();
        let cand = Candidate {
            stage: "fresher".into(),
            skills: vec!["Python".into()],
            locations: vec!["Bengaluru".into()],
            ..Default::default()
        };
        let r = evaluate_posting("Python Engineer", "We need Python.", Some("Bengaluru"), &cand, &model);
        assert_eq!(r.explanation.len(), 4);
        for name in ["behavioral", "career"] {
            let d = r.explanation.iter().find(|d| d.name == name).unwrap();
            assert_eq!(d.status, "not evaluated", "{name}");
            // Canonical weight retained, contribution 0 (ADR-0012).
            assert_eq!(d.weight, d.canonical_weight, "{name}");
            assert_eq!(d.contribution, 0.0, "{name}");
        }
        assert!(r.gaps.iter().any(|g| g.contains("incomplete score")), "gaps: {:?}", r.gaps);
        assert!(r.judgment_version.is_none());
    }

    #[test]
    fn judgment_input_completes_dimensions_and_validates() {
        let model = ScoringModel::test_fixtures();
        let cand = Candidate {
            stage: "fresher".into(),
            skills: vec!["Python".into()],
            locations: vec!["Bengaluru".into()],
            ..Default::default()
        };
        let judgment = JudgmentInput::parse(&serde_json::json!({
            "version": "rubric-2",
            "dimensions": {
                "behavioral": {"score": 0.9, "reason": "small team role"},
                "career": {"score": 0.8, "reason": "backend trajectory"}
            }
        })).expect("valid judgment");
        let r = evaluate_posting_with_judgment("Python Engineer", "We need Python.", Some("Bengaluru"), None, None, &cand, &model, Some(&judgment));
        assert_eq!(r.judgment_version.as_deref(), Some("rubric-2"));
        assert!(r.explanation.iter().all(|d| d.status == "scored"));
        // Validation fails loudly (typo'd dimension, out-of-range score).
        assert!(JudgmentInput::parse(&serde_json::json!({"version":"r","dimensions":{"behavorial":{"score":0.5,"reason":"x"}}})).is_err());
        assert!(JudgmentInput::parse(&serde_json::json!({"version":"r","dimensions":{"career":{"score":2,"reason":"x"}}})).is_err());
        assert!(parse_judgment_by_url(&serde_json::json!({"version":"r","byUrl":[]})).is_err());
    }
}
