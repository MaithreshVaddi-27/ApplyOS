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
pub use scoring::{evaluate_posting, Band, Candidate, EvaluationResult, GateResult, GateVerdict, ScoringModel};
pub use security::{detect_board_host, validate_public_url, BoardKind, DetectedBoard};
pub use store::{ApplyosStore, StoredPosting, TrackerEntry};
