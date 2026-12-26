# ADR-0016: Rust becomes the canonical engine, unit-by-unit (Option B)

**Date**: 2026-12-26
**Status**: accepted
**Deciders**: Maintainer (approved Option B, 2026-12-26)

## Context

Measured 2026-12-26 ([RUST-TS-PYTHON-DECISION.md](../../redesign/RUST-TS-PYTHON-DECISION.md)):
Rust release binary 6.1 MB, `doctor` ~0.11 s, only MCP/TUI implementation;
TS engine 17,419 SRC LOC with 663 tests and 0 external runtime deps;
mirror pairs ≈5,939 Rust LOC ↔ ≈3,590 TS LOC for one semantics. Every
scoring/gate change pays a 2× tax (implement twice + shared fixtures +
text-based `spec_parity` invariants broke on the 2026-12 scoring patch).
H3 packets already proved 6 units (dedupe, gates, contract, profile,
explain, score) byte-parity Rust↔TS on 2026-12-08. Rust test mass is thin
(82 `#[test]` vs TS 663), which gates the pace per unit.

## Decision

Rust becomes the canonical engine **one unit at a time** under the H3
packet template: record TS behaviour as shared fixtures → implement/diff in
Rust → cargo suite green on 3 OS + `spec_parity` OK → delete the TS unit in
its own commit. TS portal-search skill CLIs and Python `verify_pdf`/CI
guards are explicitly out of scope and stay. `framework/scoring.json`
remains the single weights source. ADR-0011's "TS canonical until parity"
half is superseded per unit as packets pass; its front-door half stands.

## Alternatives Considered

### Alternative A: Retain hybrid permanently
- **Pros**: zero migration; TS test mass retained.
- **Cons**: permanent 2× change tax; brittle substring invariants.
- **Why not**: cost is paid on every future scoring/gate change; H3 already de-risked convergence unit-by-unit.

### Alternative C: Reduce Rust, consolidate into TS/Python
- **Pros**: one engine language; TS has 0 external runtime deps and 663 tests.
- **Cons**: deletes the only MCP server, TUI, and 6.1 MB standalone binary; Bun runtime is 83 MB; reimplementation risk with no measured benefit.
- **Why not**: distribution/startup regression for no measured gain (TS CLI help 0.023 s warm vs Rust `doctor` 0.11 s is not the bottleneck — install footprint is).

## Consequences

### Positive
- One engine semantics to keep green; change tax drops 2×→1× per migrated unit.
- Rollback per unit: TS unit deleted last, in a separate commit, restorable from history.

### Negative
- During convergence both implementations still exist; TS test corpus must be triaged into shared fixtures as units migrate (one-time cost, bounded per packet).
- Contributors to engine units need Rust; portal skills remain TS for contributors.

### Risks
- Thin Rust tests (82) — gate requires fixture suites cargo-green before any deletion.
- Monoliths (`main.rs`, `scoring.rs`) slow safe edits — split opportunistically in touched hunks only.
- A unit whose fixture suite cannot reach parity stops the programme at that unit (TS stays canonical there) rather than forcing the port.
