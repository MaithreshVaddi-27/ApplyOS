# Phase A — TypeScript Surface Inventory & Freeze Boundaries

> Inspected 2026-12-11. Decisions: `docs/product-discovery/10_DECISION_LOG.md`
> (#6 Rust core/freeze TS, #11 wedge-first, #16 freeze surface).
> "Freeze" = no new features; bug fixes allowed **only** with a demonstrated failing
> case + Rust mirror + parity fixture. "Reference" = keep runnable as fixtures/tests.

## Package inventory (`applyos/`)

| Package | Src files | Lines | Test files | Rust counterpart | Freeze class |
|---|---|---|---|---|---|
| `packages/core` | 23 | 3,730 | 19 | `core` crate (store/scoring/liveness/integrity/security/platform) | FREEZE |
| `packages/provider` | 23 | 5,403 | 19 | `providers` crate (boards/ats/enterprise) | FREEZE |
| `packages/matching` | 5 | 626 | 5 | `core/scoring.rs` gates+score+dedupe | FREEZE (canonical semantics; changes need mirror) |
| `packages/docgen` | 5 | 622 | 5 | `docgen` crate (partial: profile/pack; answer-pack TS-only — grep found no Rust answer-pack) | FREEZE; answer-pack port-or-retire TBD (OQ1) |
| `packages/portals` | 6 | 568 | 4 | via provider SDK surfaces | FREEZE |
| `packages/company-scraper` | 12 | 882 | 3 | `providers` ATS/enterprise | FREEZE |
| `apps/cli` | 12 | 2,923 | 15 | `cli` crate (main/mcp/skills) | FREEZE (latex.ts/doctor/init have Rust analogues; verify per-command at port time) |
| `apps/tui` | 2 | 419 | 1 | `tui` crate | FREEZE (read-only snapshot consumer) |
| `evals` | 6 | 320 | 1 | none (runners TS-only; corpus JSON is the shared asset) | REFERENCE — keep runnable; corpushash/baseline discipline applies |

Workspace deps: zero external runtime deps (workspace-only + bun types) — verified in
`package.json` files; no new dependencies added in Phase A.

## Frozen interfaces (must not change silently)

- `framework/scoring.json` — weights/bands/gates (parity-gated across spec/Python/TS/Rust). **Untouched in Phase A.**
- Portal contract: `search|detail`, `--format json|table|plain`, `{meta,results}`, stderr JSON errors.
- CLI `--format json` envelopes + `applyos contract` shapes; MCP tool names (doctor/rank/detail/tracker_list/upskill/interview_prep).
- Seen-store schema (`framework/seen_store.schema.json`), tracker CSV writer, profile schema v1.
- Eval baseline discipline: corpus hash + tolerance compare in CI (`evals/runner.ts`).

## Rust boundaries (surviving core)

`crates/core` (scoring 1,525 lines incl. gates/dedupe/liveness-token logic, store, integrity,
security, platform), `crates/providers` (2,220 lines), `crates/docgen` (1,017), `crates/cli`
(1,965 incl. MCP), `crates/tui` (437). 46 tests (43 pre-existing + 1 Phase A + parity fixtures).
Known strategy divergence: TS gates use regex; Rust uses substring/token proximity. Parity
fixtures pin *cases*, not strategies — every new phrasing class must be checked on both sides
(Phase A found exactly this split on batch ranges: Rust tokenisation was already correct,
TS regex consumption was not).

## Undocumented behaviour found

1. Eval gates runner smeared every false-accept across 4 hard gates (fixed, C5).
2. `eval --update-baseline` dropped the baseline `measured` field (fixed: `updateBaseline` now stamps it).
3. `apps/cli/src/snapshot.ts` is a 2-line re-export of core's builder (documented in-file; not a stub).
4. `Candidate` has no degree/experience fields — seniority/degree are score-dimension matters
   by ADR-0012, yet the old rubric's `reject` label conflated them with gate vetoes (rubric extended, C1).

## Baseline plan (executed)

Reproduce committed baseline before changes → rubric-first corpus expansion → per-item probe
→ fix only demonstrated bugs (TS+mirror) → regen baseline → full regression (Python/TS/Rust/portals).
Results: `02_BASELINE_AND_METRICS.md`, `04_REGRESSION_AND_RISKS.md`.
