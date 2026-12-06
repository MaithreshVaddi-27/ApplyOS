# ApplyOS Native Rust Architecture (`applyos-rs`)

This document outlines the native Rust workspace located in [applyos-rs](../../applyos-rs/Cargo.toml) on branch `rust-app`, built alongside the TypeScript/Bun engine in [applyos](../../applyos/package.json).

## Workspace Layout

| Crate | Purpose | Replaces / Mirrors |
|---|---|---|
| [applyos-core](../../applyos-rs/crates/core/Cargo.toml) | OS paths (`--global` / `--project`), AI runtime targets, SQLite + FTS5 database (`postings`, `tracker`, CSV formula-safe export), `framework/scoring.json` 9-gate parity evaluator, existing-LaTeX auto-detection (`lualatex`, `xelatex`, `pdflatex`), SSRF/lookalike URL guard | `@applyos/core`, `@applyos/matching` |
| [applyos-providers](../../applyos-rs/crates/providers/Cargo.toml) | Async ATS/board implementations covering all 16 `registry.yaml` providers, `fetch_posting_detail` live hydration, and external `--format json` bridge invoking `.agents/skills/*-search/` plugins | `@applyos/provider`, `@applyos/company-scraper`, `@applyos/portals` |
| [applyos-docgen](../../applyos-rs/crates/docgen/Cargo.toml) | Profile model, strict LaTeX escaping, `moderncv` + standalone `article` generation, custom `--template` substitution, `--no-shell-escape` compilation + `pdftotext` ATS check | `@applyos/docgen` |
| [applyos-tui](../../applyos-rs/crates/tui/Cargo.toml) | Read-only interactive keyboard UI (`ratatui`) with `/` live FTS5 search, `f` status filter, and headless `TestBackend` support | `applyos/apps/tui` |
| [applyos-cli](../../applyos-rs/crates/cli/Cargo.toml) | `clap` binary (`applyos-rs` / `applyos` symlink) preserving `applyos <command> --format json`, batch `--batch`, `--fetch`, `detail`, `upskill`, `tracker import/export`, and bundled skill/agent installer | `applyos/apps/cli` |

## Migration Progress

1. **Co-existence & Cross-OS CI (complete):** `applyos-rs/` runs alongside `applyos/` and is verified on Linux, macOS, and Windows in CI (`rust-checks`), Bun tests/typecheck, and Python CI + `unittest`.
2. **Phase 1 — Core, SQLite + FTS5 & Interactive TUI (complete):** `applyos-core::ApplyosStore` provides WAL-mode SQLite + FTS5 with CSV/JSON import, 9-gate scoring over `framework/scoring.json`, existing-LaTeX detection/fallback, and `ratatui` TUI.
3. **Phase 2 — 16/16 Native Provider Parity (complete):** All 16 `applyos/packages/provider/registry.yaml` providers (`remoteok`, `remotive`, `freehire`, `unstop`, `weworkremotely`, `arbeitnow`, `greenhouse`, `lever`, `smartrecruiters`, `workday`, `amazon`, `ashby`, `salesforce`, `eightfold`, `darwinbox`, `keka`) implemented natively with fixture parity tests and concurrent `--boards all` fan-in.
4. **Phase 3 — Detail Hydration, Skill-Gap Analytics & Safe CSV Export (complete):** Added live ATS `detail` fetching (`applyos-rs detail <url>` + `apply --fetch` + SQLite cache fallback), `upskill` missing-skill demand ranking across archived postings, direct SQLite `list_postings`, and `tracker export` with RFC-4180 + formula-injection neutralization (`sanitize_csv_cell`).
5. **Phase 4 — Bootstrap & Global `applyos` Entrypoint Cutover (complete):** Integrated Rust verification/install into [bootstrap.sh](../../scripts/bootstrap.sh) and [bootstrap.ps1](../../scripts/bootstrap.ps1) and exposed both `applyos-rs` and `applyos` on `$PATH` (`~/.local/bin/`).
