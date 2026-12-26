//! Evidence-backed eligibility verification records (`EligibilityRecord`).
//!
//! Turns regex/heuristic gate outcomes into auditable, timestamped records carrying:
//! - explicit 4-state evidence status (`verified` | `inferred` | `unknown` | `not_evaluated`)
//! - verbatim evidence quote (when available)
//! - canonical source URL and SHA-256 digest of the source text checked
//! - check timestamp (`checked_at`, RFC-3339)
//!
//! Honesty invariant: snippet-only evaluations are marked `inferred` (or `not_evaluated`),
//! **never** `verified`. `verified` requires an explicit official-source fetch flag.

use crate::scoring::{GateResult, GateVerdict};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceStatus {
    /// Confirmed directly against the official posting page fetched under robots/SSRF gates.
    Verified,
    /// Derived from cached posting text/snippet without a fresh official-page re-fetch.
    Inferred,
    /// Source text was present, but the requirement could not be determined reliably.
    Unknown,
    /// No input text or rule did not apply to the candidate's stage/market.
    NotEvaluated,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EligibilityRecord {
    pub posting_id: String,
    pub profile_version: String,
    pub field: String,
    pub status: EvidenceStatus,
    pub verdict: GateVerdict,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_quote: Option<String>,
    pub source_url: String,
    pub source_sha256: String,
    pub checked_at: String,
}

/// Lowercase hex SHA-256 digest of raw UTF-8 source text.
pub fn sha256_hex(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn classify_gate_status(gate: &GateResult, has_source_text: bool, verified_official_fetch: bool) -> EvidenceStatus {
    let note_lower = gate.note.to_lowercase();
    if note_lower.contains("not evaluated") || note_lower.contains("not applicable") || note_lower.contains("skipped") {
        return EvidenceStatus::NotEvaluated;
    }
    if !has_source_text {
        return EvidenceStatus::NotEvaluated;
    }
    if note_lower.contains("unknown") || note_lower.contains("could not") {
        return EvidenceStatus::Unknown;
    }
    if verified_official_fetch {
        EvidenceStatus::Verified
    } else {
        EvidenceStatus::Inferred
    }
}

/// Convert a posting's gate results into auditable `EligibilityRecord` entries.
pub fn build_eligibility_records(
    posting_id: &str,
    profile_version: &str,
    source_url: &str,
    source_text: &str,
    gates: &[GateResult],
    verified_official_fetch: bool,
    checked_at: &str,
) -> Vec<EligibilityRecord> {
    let has_source_text = !source_text.trim().is_empty();
    let digest = sha256_hex(source_text);

    gates
        .iter()
        .map(|g| {
            let status = classify_gate_status(g, has_source_text, verified_official_fetch);
            let evidence_quote = if g.note.trim().is_empty() {
                None
            } else {
                Some(g.note.clone())
            };
            EligibilityRecord {
                posting_id: posting_id.to_string(),
                profile_version: profile_version.to_string(),
                field: g.gate.clone(),
                status,
                verdict: g.verdict,
                evidence_quote,
                source_url: source_url.to_string(),
                source_sha256: digest.clone(),
                checked_at: checked_at.to_string(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_hex_matches_known_vector() {
        assert_eq!(
            sha256_hex("hello"),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn snippet_evaluations_are_inferred_never_verified() {
        let gates = vec![
            GateResult {
                gate: "language".into(),
                verdict: GateVerdict::FAIL,
                note: "requires working language: \"fluent in german\"".into(),
            },
            GateResult {
                gate: "stipend".into(),
                verdict: GateVerdict::PASS,
                note: "not evaluated: no description".into(),
            },
        ];
        let records = build_eligibility_records(
            "job-1",
            "1.0.0",
            "https://example.com/jobs/1",
            "Fluent in German required.",
            &gates,
            false,
            "2026-12-26T09:40:00Z",
        );
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].status, EvidenceStatus::Inferred);
        assert_eq!(records[0].verdict, GateVerdict::FAIL);
        assert_eq!(records[0].source_sha256.len(), 64);
        assert_eq!(records[1].status, EvidenceStatus::NotEvaluated);
    }

    #[test]
    fn official_fetch_promotes_evaluated_gates_to_verified() {
        let gates = vec![GateResult {
            gate: "eligibility".into(),
            verdict: GateVerdict::PASS,
            note: "no citizenship or clearance restriction found".into(),
        }];
        let records = build_eligibility_records(
            "job-2",
            "1.0.0",
            "https://careers.example.com/2",
            "Open to all qualified applicants.",
            &gates,
            true,
            "2026-12-26T09:40:00Z",
        );
        assert_eq!(records[0].status, EvidenceStatus::Verified);
        let json = serde_json::to_string(&records[0]).unwrap();
        assert!(json.contains("\"status\":\"verified\""));
        assert!(json.contains("\"source_sha256\""));
    }

    #[test]
    fn empty_source_text_yields_not_evaluated() {
        let gates = vec![GateResult {
            gate: "batch".into(),
            verdict: GateVerdict::PASS,
            note: "ok".into(),
        }];
        let records = build_eligibility_records(
            "job-3",
            "1.0.0",
            "https://example.com/3",
            "   ",
            &gates,
            true,
            "2026-12-26T09:40:00Z",
        );
        assert_eq!(records[0].status, EvidenceStatus::NotEvaluated);
    }
}
