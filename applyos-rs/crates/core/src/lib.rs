//! ApplyOS Core: cross-platform paths, existing-LaTeX detection, SQLite + FTS5 persistence,
//! and spec-parity scoring over `framework/scoring.json`.

pub mod platform;
pub mod scoring;
pub mod security;
pub mod store;

pub use platform::{
    adapt_latex_source, detect_latex_engines, resolve_paths, resolve_runtime_targets, InstallScope,
    LatexDiscovery, LatexDistribution, LatexEngineInfo, LatexEngineKind, ResolvedPaths,
    RuntimeTarget, SupportedRuntime,
};
pub use scoring::{
    batch_gate, bond_gate, collapse_plan, collapse_req_spread, compensation_gate,
    compute_dedupe_key, contains_word_ascii, eligibility_for_candidate, eligibility_gate,
    evaluate_posting, evaluate_posting_with_options, explain_dimensions, explained_score,
    language_gate, location_gate, normalize_url, notice_gate, stale_gate, stipend_gate,
    timezone_gate, Band, Candidate, CollapsePlanEntry, CollapseRow, DimensionInput,
    EvaluationResult, ExplainedDimension, GateResult, GateVerdict, ScoringModel,
};
pub use security::{detect_board_host, validate_public_url, BoardKind, DetectedBoard};
pub use store::{
    atomic_write, fts_sanitize_query, normalize_tracker_status, sanitize_csv_cell,
    split_csv_records, ApplyosStore, StoredPosting, TrackerEntry,
};
