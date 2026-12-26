//! ApplyOS Core: cross-platform paths, existing-LaTeX detection, SQLite + FTS5 persistence,
//! and spec-parity scoring over `framework/scoring.json`.

pub mod analytics;
pub mod deadlines;
pub mod eligibility;
pub mod integrity;
pub mod liveness;
pub mod pii;
pub mod platform;
pub mod provenance;
pub mod scoring;
pub mod security;
pub mod store;

pub use analytics::{compute_funnel_summary, FunnelSummary};
pub use deadlines::{filter_closing_soon, render_ics_event, CalendarEvent, DeadlineItem};
pub use eligibility::{build_eligibility_records, sha256_hex, EligibilityRecord, EvidenceStatus};
pub use pii::{restore_pii, scrub_pii, PiiMap, ScrubResult};
pub use provenance::{
    audit_provenance_markdown, audit_provenance_markdown_with_base, extract_quantified_claims,
    ProvenanceEntry, ProvenanceReport, ProvenanceStatus,
};

pub use platform::{
    adapt_latex_source, detect_latex_engines, resolve_paths, resolve_runtime_targets, InstallScope,
    LatexDiscovery, LatexDistribution, LatexEngineInfo, LatexEngineKind, ResolvedPaths,
    RuntimeTarget, SupportedRuntime,
};
pub use scoring::{
    batch_gate, bond_gate, collapse_plan, collapse_req_spread, compensation_gate,
    compute_dedupe_key, contains_word_ascii, eligibility_for_candidate, eligibility_gate,
    evaluate_posting, evaluate_posting_with_judgment, evaluate_posting_with_options,
    explain_dimensions, explained_score, language_gate, language_gate_for_candidate, location_gate, normalize_url,
    notice_gate, parse_judgment_by_url, stale_gate, stipend_gate, timezone_gate, Band,
    TECH_SKILL_LEXICON,
    verification_info, Candidate, CollapsePlanEntry, CollapseRow, DimensionInput, EvaluationResult,
    ExplainedDimension, GateResult, GateVerdict, JudgmentDimension, JudgmentInput,
    ScoringModel, VerificationInfo,
};
pub use integrity::{scan_posting_integrity, IntegrityFinding};
pub use liveness::{classify_liveness, LivenessResult, LivenessStatus};
pub use security::{any_disallowed_ip, detect_board_host, validate_public_url, BoardKind, DetectedBoard};
pub use store::{
    atomic_write, fts_sanitize_query, normalize_tracker_status, sanitize_csv_cell,
    split_csv_records, ApplyosStore, DeadlineRow, StoredPosting, TrackerEntry, TRACKER_COLUMNS,
};
