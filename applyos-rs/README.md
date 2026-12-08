# ApplyOS Rust Workspace (`applyos-rs`)

Native cross-platform Rust implementation alongside `applyos/`, designed for maximum product quality and extensibility:

- Single static native binary (`~8.7 MB`, `<5 ms` startup, zero JS/Python runtime prerequisite)
- Embedded **SQLite + FTS5** store (`applyos-core`) with automatic migration from `workspace/seen_jobs.json`, CSV import, and formula-safe 14-column CSV export (`tracker export`)
- Native async **16/16 ATS/board providers** (`--boards all`) + live posting `detail` hydration (`apply --fetch` / `detail <url>`) + external `--format json` portal CLI plugin bridge
- `upskill` missing-skill demand analytics ranked against `profile.json`
- Existing-LaTeX auto-detection (`lualatex`, `xelatex`, `pdflatex` across MacTeX, TeX Live, TinyTeX, MiKTeX) with `pdflatex` adaptation, `moderncv` / standalone `article` templates, and `pdftotext` ATS check (`applyos-docgen`)
- Split-pane **interactive keyboard TUI** powered by `ratatui` with live `/` FTS5 search and `f` status filters (`applyos-tui`)
- Full `--global` & `--project` CLI + AI-runtime skill/agent installer (`applyos-cli`)

## Crates

| Crate | Responsibility |
|---|---|
| `crates/core` | Cross-platform paths, AI runtime targets, SQLite + FTS5 storage + safe CSV export, `framework/scoring.json` evaluator, existing-LaTeX discovery & safe compilation |
| `crates/providers` | 16 native ATS/board fetchers (`ats`, `boards`, `enterprise`), `fetch_posting_detail`, official domain validator (SSRF/lookalike guard), and external `--format json` plugin runner |
| `crates/docgen` | Profile schema, claim traceability, LaTeX escaping, `moderncv` / `article` / custom template renderer, `pdftotext` ATS verification |
| `crates/tui` | Interactive `ratatui` pipeline + shortlist UI |
| `crates/cli` | `clap` binary (`applyos-rs` / `applyos`) preserving `applyos <cmd> --format json` |

## Building & Installing

```bash
cd applyos-rs
cargo test --workspace
cargo build --release -p applyos-cli
cargo install --locked --path crates/cli
```
