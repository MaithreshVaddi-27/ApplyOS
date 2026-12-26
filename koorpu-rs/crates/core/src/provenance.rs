//! Deterministic claim-provenance auditor for story banks, CV notes, and interview prep.
//!
//! Ensures quantified claims never silently enter generated CVs or cover letters
//! without tracing to a primary user-authored source (`cv.md` / `profile.json`) or an
//! explicit user confirmation marker.
//!
//! Adapted in concept from career-ops `story-provenance-check.mjs` (MIT).

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProvenanceStatus {
    /// Traces directly to a primary user-authored file (`source: cv.md`, etc.).
    SourceBacked,
    /// Explicitly confirmed by the user with a date (`user-stated YYYY-MM-DD`).
    UserStated,
    /// Contains quantified claim(s) with no verifying provenance marker.
    DerivedUnverified,
    /// Permanently marked unconfirmable by the user — narrative-only, never quantified.
    UserCannotConfirm,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceEntry {
    pub heading: String,
    pub status: ProvenanceStatus,
    pub marker: Option<String>,
    pub quantified_claims: Vec<String>,
    pub line_start: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceReport {
    pub total_entries: usize,
    pub source_backed: usize,
    pub user_stated: usize,
    pub derived_unverified: usize,
    pub user_cannot_confirm: usize,
    pub entries: Vec<ProvenanceEntry>,
}

fn extract_marker(section: &str) -> Option<String> {
    for line in section.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_lowercase();
        for prefix in ["**provenance:**", "provenance:"] {
            if lower.starts_with(prefix) {
                let value = trimmed[prefix.len()..].trim();
                if !value.is_empty() {
                    return Some(value.to_string());
                }
            }
        }
    }
    None
}

fn extract_source_path(marker: &str) -> Option<&str> {
    let trimmed = marker.trim();
    let lower = trimmed.to_lowercase();
    let idx = lower.find("source:")?;
    let rest = trimmed[idx + "source:".len()..].trim();
    let first = rest.split_whitespace().next()?;
    let cleaned = first.trim_matches(|c: char| matches!(c, '`' | '"' | '\'' | ',' | ';'));
    if cleaned.is_empty() || cleaned.starts_with("http://") || cleaned.starts_with("https://") {
        None
    } else {
        Some(cleaned)
    }
}

fn classify_marker(marker: Option<&str>, base_dir: Option<&Path>) -> ProvenanceStatus {
    let Some(m) = marker else {
        return ProvenanceStatus::DerivedUnverified;
    };
    let lower = m.to_lowercase();
    if lower.contains("user-cannot-confirm") {
        ProvenanceStatus::UserCannotConfirm
    } else if lower.contains("derived-unverified") {
        ProvenanceStatus::DerivedUnverified
    } else if lower.starts_with("source:") || lower.contains("source: cv") {
        if let (Some(base), Some(rel)) = (base_dir, extract_source_path(m)) {
            let candidate = Path::new(rel);
            let exists = if candidate.is_absolute() {
                candidate.is_file()
            } else {
                base.join(candidate).is_file()
            };
            if !exists {
                return ProvenanceStatus::DerivedUnverified;
            }
        }
        ProvenanceStatus::SourceBacked
    } else if lower.starts_with("user-stated") {
        ProvenanceStatus::UserStated
    } else {
        ProvenanceStatus::DerivedUnverified
    }
}

fn is_numeric_stem(s: &str) -> bool {
    !s.is_empty()
        && s.chars().any(|c| c.is_ascii_digit())
        && s.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',')
}

/// Detect conservative quantified claims (e.g. `40%`, `3x`, `$1.2M`, `50K`, `10,000+`, `15 LPA`, `200ms`, `5 years`, `100 users`).
pub fn extract_quantified_claims(text: &str) -> Vec<String> {
    let mut claims = Vec::new();
    let unit_words = [
        "lpa", "ctc", "users", "customers", "clients", "requests", "rps", "qps",
        "years", "year", "months", "month", "engineers", "people", "teams", "team",
        "services", "endpoints", "repos", "hrs", "hours", "days", "weeks",
    ];
    for line in text.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_lowercase();
        if lower.starts_with("**provenance:**") || lower.starts_with("provenance:") {
            continue;
        }
        let tokens: Vec<&str> = trimmed
            .split_whitespace()
            .map(|raw| {
                raw.trim_matches(|c: char| {
                    matches!(c, ',' | '.' | ';' | ':' | '(' | ')' | '[' | ']' | '"' | '\'')
                })
            })
            .filter(|t| !t.is_empty())
            .collect();
        for (idx, tok) in tokens.iter().enumerate() {
            let has_digit = tok.chars().any(|c| c.is_ascii_digit());
            if !has_digit {
                continue;
            }
            let tok_lower = tok.to_ascii_lowercase();
            let looks_metric = tok.ends_with('%')
                || tok.ends_with('+')
                || tok.starts_with('$')
                || tok.starts_with('₹')
                || tok.starts_with('€')
                || tok.starts_with('£')
                || (tok.len() >= 2
                    && matches!(tok_lower.as_bytes().last(), Some(b'x' | b'k' | b'm' | b'b'))
                    && is_numeric_stem(&tok[..tok.len() - 1]))
                || (tok.len() >= 3
                    && (tok_lower.ends_with("ms")
                        || tok_lower.ends_with("kb")
                        || tok_lower.ends_with("mb")
                        || tok_lower.ends_with("gb"))
                    && is_numeric_stem(&tok[..tok.len() - 2]))
                || (tok.contains(',') && is_numeric_stem(tok));
            if looks_metric && !claims.contains(&(*tok).to_string()) {
                claims.push((*tok).to_string());
                continue;
            }
            if is_numeric_stem(tok) {
                if let Some(next) = tokens.get(idx + 1) {
                    let next_lower = next.to_ascii_lowercase();
                    if unit_words.contains(&next_lower.as_str()) {
                        let phrase = format!("{tok} {next}");
                        if !claims.contains(&phrase) {
                            claims.push(phrase);
                        }
                    }
                }
            }
        }
    }
    claims
}

/// Audit a markdown story bank or prep note file for claim provenance.
pub fn audit_provenance_markdown(markdown: &str) -> ProvenanceReport {
    audit_provenance_markdown_with_base(markdown, None)
}

/// Audit markdown provenance and, when `base_dir` is provided, verify local `source: <path>`
/// references exist on disk (downgrading missing source files to `DerivedUnverified`).
pub fn audit_provenance_markdown_with_base(
    markdown: &str,
    base_dir: Option<&Path>,
) -> ProvenanceReport {
    let mut sections: Vec<(String, usize, String)> = Vec::new();
    let mut current_heading: Option<String> = None;
    let mut current_start = 1usize;
    let mut current_body = String::new();

    for (idx, line) in markdown.lines().enumerate() {
        let lineno = idx + 1;
        if line.starts_with("## ") || line.starts_with("### ") {
            if let Some(h) = current_heading.take() {
                sections.push((h, current_start, std::mem::take(&mut current_body)));
            }
            current_heading = Some(line.trim_start_matches('#').trim().to_string());
            current_start = lineno;
        } else if current_heading.is_some() {
            current_body.push_str(line);
            current_body.push('\n');
        }
    }
    if let Some(h) = current_heading {
        sections.push((h, current_start, current_body));
    } else if !markdown.trim().is_empty() {
        sections.push(("Document".to_string(), 1, markdown.to_string()));
    }

    let mut entries = Vec::new();
    let mut source_backed = 0usize;
    let mut user_stated = 0usize;
    let mut derived_unverified = 0usize;
    let mut user_cannot_confirm = 0usize;

    for (heading, line_start, body) in sections {
        let marker = extract_marker(&body);
        let status = classify_marker(marker.as_deref(), base_dir);
        let quantified_claims = extract_quantified_claims(&body);
        match status {
            ProvenanceStatus::SourceBacked => source_backed += 1,
            ProvenanceStatus::UserStated => user_stated += 1,
            ProvenanceStatus::DerivedUnverified => derived_unverified += 1,
            ProvenanceStatus::UserCannotConfirm => user_cannot_confirm += 1,
        }
        entries.push(ProvenanceEntry {
            heading,
            status,
            marker,
            quantified_claims,
            line_start,
        });
    }

    ProvenanceReport {
        total_entries: entries.len(),
        source_backed,
        user_stated,
        derived_unverified,
        user_cannot_confirm,
        entries,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_all_four_provenance_states() {
        let doc = r#"
## Latency win
**Provenance:** source: cv.md
Reduced API p99 latency by 40% (from 200ms to 120ms).

## Migration story
**Provenance:** user-stated 2026-12-01
Moved 10,000+ records with 2x faster indexing.

## Unmarked claim
Cut cloud spend by $5,000 per month.

## Unconfirmable story
**Provenance:** user-cannot-confirm
Saved team roughly 30% time during onboarding.
"#;
        let report = audit_provenance_markdown(doc);
        assert_eq!(report.total_entries, 4);
        assert_eq!(report.source_backed, 1);
        assert_eq!(report.user_stated, 1);
        assert_eq!(report.derived_unverified, 1);
        assert_eq!(report.user_cannot_confirm, 1);
        assert!(report.entries[0].quantified_claims.contains(&"40%".to_string()));
        assert!(report.entries[2].quantified_claims.contains(&"$5,000".to_string()));
        assert_eq!(report.entries[3].status, ProvenanceStatus::UserCannotConfirm);
    }

    #[test]
    fn empty_markdown_produces_empty_report() {
        let report = audit_provenance_markdown("");
        assert_eq!(report.total_entries, 0);
        assert!(report.entries.is_empty());
    }

    #[test]
    fn detects_lpa_k_m_units_and_missing_source_paths() {
        let claims = extract_quantified_claims(
            "Raised CTC to 18 LPA serving 50K users across 3 years and 1.2M requests.",
        );
        assert!(claims.contains(&"18 LPA".to_string()), "{claims:?}");
        assert!(claims.contains(&"50K".to_string()), "{claims:?}");
        assert!(claims.contains(&"3 years".to_string()), "{claims:?}");
        assert!(claims.contains(&"1.2M".to_string()), "{claims:?}");

        let dir = std::env::temp_dir().join(format!("applyos_prov_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("cv.md"), "real source").unwrap();
        let doc = "## Good\n**Provenance:** source: cv.md\nSaved 10 hours.\n## Bad\n**Provenance:** source: ghost.md\nSaved 20 hours.\n";
        let rep = audit_provenance_markdown_with_base(doc, Some(&dir));
        assert_eq!(rep.entries[0].status, ProvenanceStatus::SourceBacked);
        assert_eq!(rep.entries[1].status, ProvenanceStatus::DerivedUnverified);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
