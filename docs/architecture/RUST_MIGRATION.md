# ApplyOS Native Rust Architecture (`applyos-rs`)

This document outlines the native Rust workspace located in [applyos-rs](../../applyos-rs/Cargo.toml) on branch `rust-app`, built alongside the verified TypeScript/Bun engine in [applyos](../../applyos/package.json).

## Workspace Layout

| Crate | Purpose | Replaces / Mirrors |
|---|---|---|
| `crates/core` | OS paths (`--global` / `--project`), AI runtime targets, SQLite + FTS5 database, `framework/scoring.json` parity evaluator, existing-LaTeX auto-detection (`lualatex`, `xelatex`, `pdflatex`), SSRF/lookalike URL guard | `@applyos/core`, `@applyos/matching` |
| `crates/providers` | Async ATS/board provider trait + external `--format json` bridge invoking `.agents/skills/*-search/` plugins | `@applyos/provider`, `@applyos/company-scraper`, `@applyos/portals` |
| `crates/docgen` | Profile model, strict LaTeX escaping, standalone `article` / `moderncv` generation, safe `--no-shell-escape` compilation | `@applyos/docgen` |
| `crates/tui` | Read-only interactive keyboard UI powered by `ratatui` | `applyos/apps/tui` |
| `crates/cli` | `clap` binary (`applyos-rs`) preserving the `applyos <command> --format json` invocation contract | `applyos/apps/cli` |

## Migration Strategy Without Breaking Production Parity

1. **Co-existence phase (current):** `applyos-rs/` sits cleanly alongside `applyos/` so all existing Bun tests, TypeScript checks, Python tests, and CI parity guards (`tools/spec_parity.py`, `tools/check_specs.py`, `tools/security_guards.py`) remain completely intact.
2. **Phase 1 (Storage + Interactive TUI):** `applyos-core::ApplyosStore` introduces WAL-mode SQLite + FTS5 (`postings_fts`, `tracker`) with lossless ingestion of `seen_jobs.json` and `job_search_tracker.csv`.
3. **Phase 2 (Native ATS Parity & Binary Cutover):** Port the 16 ATS/board providers into `crates/providers` while retaining external `--format json` plugin execution for user-added `/add-portal` scrapers, then replace `applyos` entrypoint with the compiled Rust release binary.
