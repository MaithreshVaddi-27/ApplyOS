# ApplyOS Native Rust Architecture (`applyos-rs`)

This document outlines the native Rust workspace located in [applyos-rs](../../applyos-rs/Cargo.toml) on branch `rust-app`, built alongside the TypeScript/Bun engine in [applyos](../../applyos/package.json).

## Workspace Layout

| Crate | Purpose | Replaces / Mirrors |
|---|---|---|
| [applyos-core](../../applyos-rs/crates/core/Cargo.toml) | OS paths (`--global` / `--project`), AI runtime targets, SQLite + FTS5 database, `framework/scoring.json` 9-gate parity evaluator, existing-LaTeX auto-detection (`lualatex`, `xelatex`, `pdflatex`), SSRF/lookalike URL guard | `@applyos/core`, `@applyos/matching` |
| [applyos-providers](../../applyos-rs/crates/providers/Cargo.toml) | Async ATS/board implementations covering all 16 `registry.yaml` providers + external `--format json` bridge invoking `.agents/skills/*-search/` plugins | `@applyos/provider`, `@applyos/company-scraper`, `@applyos/portals` |
| [applyos-docgen](../../applyos-rs/crates/docgen/Cargo.toml) | Profile model, strict LaTeX escaping, `moderncv` + standalone `article` generation, custom `--template` substitution, `--no-shell-escape` compilation + `pdftotext` ATS check | `@applyos/docgen` |
| [applyos-tui](../../applyos-rs/crates/tui/Cargo.toml) | Read-only interactive keyboard UI (`ratatui`) with `/` live FTS5 search, `f` status filter, and headless `TestBackend` support | `applyos/apps/tui` |
| [applyos-cli](../../applyos-rs/crates/cli/Cargo.toml) | `clap` binary (`applyos-rs`) preserving the `applyos <command> --format json` invocation contract, batch `--batch`, and bundled skill/agent installer | `applyos/apps/cli` |

## Migration Progress

1. **Co-existence & CI parity (complete):** `applyos-rs/` runs cleanly alongside `applyos/`, checked in CI across macOS/Linux/Windows alongside Bun, Python CI (`lint_skills`, `security_guards`, `check_framework_version`, `spec_parity`, `check_specs`, `check_links`), and Python `unittest`.
2. **Phase 1 — Core, SQLite + FTS5 & Interactive TUI (complete):** `applyos-core::ApplyosStore` provides WAL-mode SQLite + FTS5 (`postings_fts`, `tracker`) with CSV/JSON import, 9-gate scoring over `framework/scoring.json`, existing-LaTeX detection/fallback, and `ratatui` TUI (`/` search + `f` filter).
3. **Phase 2 — 16/16 Native Provider Parity & Binary Install (complete):** All 16 `applyos/packages/provider/registry.yaml` providers (`remoteok`, `remotive`, `freehire`, `unstop`, `weworkremotely`, `arbeitnow`, `greenhouse`, `lever`, `smartrecruiters`, `workday`, `amazon`, `ashby`, `salesforce`, `eightfold`, `darwinbox`, `keka`) are implemented natively with fixture parity tests, concurrent `--boards all` fan-in, external `--format json` portal plugin support, and `applyos-rs` release binary installation.
