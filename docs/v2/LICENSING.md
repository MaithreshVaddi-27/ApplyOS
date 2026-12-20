# ApplyOS v2 — Licensing & Attribution Report

- **Project License:** MIT License (`LICENSE`, `Copyright (c) 2026 ApplyOS contributors`).
- **Workspace crates:** All crates under `applyos-rs/` declare `license.workspace = true` (`MIT`).
- **Preserved upstream notices in `NOTICE`:**
  1. `MadsLorentzen/ai-job-search` (MIT) — original application pipeline, LaTeX templates, verification loops.
  2. `mikkelkrogsholm/skills` — job-search CLI skills lineage.
  3. `career-ops-hq/career-ops` (MIT, `Copyright (c) 2026 Santiago Fernández de Valderrama`) — v2 conceptual adaptations: posting-guard heuristics, claim provenance markers, reversible PII scrubbing, RFC-5545 calendar export, and trait-based AI provider abstractions with budget controls.
- **No incompatible copyleft dependencies** were introduced in v2; `applyos-ai` reuses only existing workspace crates (`anyhow`, `reqwest`, `serde`, `serde_json`, `tokio`).
