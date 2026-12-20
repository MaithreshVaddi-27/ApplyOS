//! Deterministic claim-provenance auditor for story banks, CV notes, and interview prep.
//!
//! Ensures quantified claims never silently enter generated CVs or cover letters
//! without tracing to a primary user-authored source (`cv.md` / `profile.json`) or an
//! explicit user confirmation marker.
//!
//! Adapted in concept from career-ops `story-provenance-check.mjs` (MIT).

use serde::{Deserialize, Serialize};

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

fn classify_marker(marker: Option<&str>) -> ProvenanceStatus {
    let Some(m) = marker else {
        return ProvenanceStatus::DerivedUnverified;
    };
    let lower = m.to_lowercase();
    if lower.contains("user-cannot-confirm") {
        ProvenanceStatus::UserCannotConfirm
    } else if lower.contains("derived-unverified") {
        ProvenanceStatus::DerivedUnverified
    } else if lower.starts_with("source:") || lower.contains("source: cv") {
        ProvenanceStatus::SourceBacked
    } else if lower.starts_with("user-stated") {
        ProvenanceStatus::UserStated
    } else {
        ProvenanceStatus::DerivedUnverified
    }
}

/// Detect conservative quantified claims (e.g. `40%`, `3x`, `$1.2M`, `10,000+`, `15 LPA`, `200ms`).
pub fn extract_quantified_claims(text: &str) -> Vec<String> {
    let mut claims = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_lowercase();
        if lower.starts_with("**provenance:**") || lower.starts_with("provenance:") {
            continue;
        }
        for raw_tok in trimmed.split_whitespace() {
            let tok = raw_tok.trim_matches(|c: char| {
                matches!(c, ',' | '.' | ';' | ':' | '(' | ')' | '[' | ']' | '"' | '\'')
            });
            if tok.is_empty() {
                continue;
            }
            let has_digit = tok.chars().any(|c| c.is_ascii_digit());
            if !has_digit {
                continue;
            }
            let looks_metric = tok.ends_with('%')
                || tok.ends_with('+')
                || tok.starts_with('$')
                || tok.starts_with('₹')
                || tok.starts_with('€')
                || tok.starts_with('£')
                || (tok.len() >= 2
                    && (tok.ends_with('x') || tok.ends_with('X'))
                    && tok[..tok.len() - 1].chars().all(|c| c.is_ascii_digit() || c == '.'))
                || (tok.len() >= 3
                    && (tok.ends_with("ms") || tok.ends_with("kb") || tok.ends_with("mb") || tok.ends_with("gb"))
                    && tok[..tok.len() - 2].chars().all(|c| c.is_ascii_digit() || c == '.'))
                || tok.contains(',');
            if looks_metric && !claims.contains(&tok.to_string()) {
                claims.push(tok.to_string());
            }
        }
    }
    claims
}

/// Audit a markdown story bank or prep note file for claim provenance.
pub fn audit_provenance_markdown(markdown: &str) -> ProvenanceReport {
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
        let status = classify_marker(marker.as_deref());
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
}
