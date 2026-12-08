# ADR-0011: Hybrid front door — Rust distribution shell, TS/Python canonical core

**Date**: 2026-12-08
**Status**: accepted
**Deciders**: Maintainer (approved 2026-12-08)

## Context

ApplyOS has a canonical TS/Bun engine (`applyos/`, 707 tests) plus stdlib Python tools, and a hand-written Rust workspace (`applyos-rs/`, 7,313 LOC, 23 tests) that duplicates scoring, providers, and docgen. Measured 2026-12-08: a Bun-compiled binary is 84 MB and fails standalone (framework files are not embedded); the Rust binary is 9.2 MB and runs from an isolated directory, but silently falls back to a default scoring model when `framework/scoring.json` is missing, where TS fails loudly. Full evidence: [HYBRID_UPDATE_PROPOSAL_2026-12-08.md](../HYBRID_UPDATE_PROPOSAL_2026-12-08.md).

## Decision

Rust is the **distribution front door** (single binary, SQLite/FTS5 store, TUI, MCP stdio, init/doctor/update) and earns each additional unit only through a recorded parity gate against TS behaviour. TS/Python stays canonical until a unit passes its gate and the programme-level cutover criteria in the proposal §5 are met. Canonical state remains the human-readable files; SQLite is a derived index.

## Alternatives Considered

### Alternative 1: Full Rust migration now
- **Pros**: one language eventually; small binaries everywhere.
- **Cons**: ports 707-test surface with a 23-test Rust suite; provider iteration slows; three implementations during transition anyway.
- **Why not**: no measured speed need (scraping is network-bound; `doctor` startup is a wash vs TS). Revisit only after H1–H3 gates pass.

### Alternative 2: TS-only, discard Rust
- **Pros**: one implementation; simplest maintenance.
- **Cons**: Bun-compiled binary is 84 MB and currently not standalone; throws away a working 9.2 MB binary and SQLite store.
- **Why not**: distribution is a real user-facing gap vs competitors' one-command installers.

### Alternative 3: Rust via napi bindings inside TS
- **Pros**: TS keeps orchestration; Rust accelerates hot units.
- **Cons**: `.node` artifacts complicate Bun compile and cross-platform packaging; does not solve standalone distribution.
- **Why not**: front-door shape solves distribution directly; bindings remain available per-unit if profiling ever shows a hot spot (rust-anything `profile` first).

## Consequences

### Positive
- Standalone install becomes achievable without forking the canonical core.
- Every Rust unit that ships carries recorded TS-behaviour proof (`diff` N/N, `gate` pass).
- Rollback always exists: TS/Python remains shipped and tested until programme cutover.

### Negative
- Until H4 contraction, scoring/provider parsers exist in up to three implementations; drift is controlled only by the H1 parity harness.
- Contributors must learn which side of the front door a change belongs on (packets state this per task).

### Risks
- Silent-fallback drift (the `ScoringModel::default()` case) — closed by packet H1-02 making missing embedded assets fail loudly.
- Rust CI has never run on GitHub (push trigger is `main`-only) — closed by landing on `main` via PR before H2 claims Verified status.
