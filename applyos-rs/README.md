# ApplyOS Rust Workspace (`applyos-rs`)

Native cross-platform Rust implementation alongside `applyos/`, designed for maximum product quality and extensibility:

- Single static native binary (`~8-12 MB`, `<5 ms` startup, zero JS/Python runtime prerequisite)
- Embedded **SQLite + FTS5** store (`applyos-core`) with automatic migration from `workspace/seen_jobs.json` and `workspace/job_search_tracker.csv`
- Native async **16+ ATS/board providers** + external `--format json` portal CLI plugin bridge (`.agents/skills/*-search/`) (`applyos-providers`)
- Existing-LaTeX auto-detection (`lualatex`, `xelatex`, `pdflatex` across MacTeX, TeX Live, TinyTeX, MiKTeX) with `pdflatex` adaptation and `.tex`/Markdown fallback (`applyos-docgen`)
- Split-pane **interactive keyboard TUI** powered by `ratatui` (`applyos-tui`)
- Full global (`--global`) & per-project (`--project`) CLI + AI-runtime skill/agent installer (`applyos-cli`)

## Crates

| Crate | Responsibility |
|---|---|
| `crates/core` | Cross-platform paths, AI runtime targets, SQLite + FTS5 storage, `framework/scoring.json` evaluator, existing-LaTeX engine discovery & safe compilation |
| `crates/providers` | `Provider` trait, ATS/board models, official domain validator (SSRF/lookalike guard), and external `--format json` plugin runner |
| `crates/docgen` | Profile schema, claim traceability, LaTeX escaping, `moderncv` / standalone `article` template renderer |
| `crates/tui` | Interactive `ratatui` pipeline + shortlist UI |
| `crates/cli` | `clap` binary (`applyos`) preserving the canonical `applyos <cmd> --format json` contract |

## Building & Testing (once Rust toolchain is installed)

```bash
cd applyos-rs
cargo test --workspace
cargo build --release -p applyos-cli
```
