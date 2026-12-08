# Packet H3 — explain parity (`matching/src/explain.ts`)

**Wave:** H3 · **Prerequisite:** H3 profile parity (done). **Status: DONE 2026-12-08.**

## Unit card

```
Unit (TS path):            applyos/packages/matching/src/explain.ts
Rust home:                 applyos-rs/crates/core/src/scoring.rs (new: explain_dimensions)
End-state:                 replace-in-binary (TS copy stays until programme cutover, ADR-0011)
Existing TS tests:         applyos/packages/matching/tests/explain.test.ts (3)
Known risks:               float weight renormalisation; zero-weight scored edge
Example inputs added:      all-scored, unevaluated-removal, all-unevaluated, zero-weight-scored
```

## What changed

- Rust port of `explainDimensions` / `notEvaluated` / `explainedScore` with TS-identical
  field names (`canonicalWeight`, statuses `scored` / `not evaluated`).
- `EvaluationResult` gains an additive `explanation` field built from the two
  deterministic dimensions; behavioral/career are `not evaluated` (Rust has no
  judgment input — same shape as TS `scorePosting` called without judgment).
- Shared cases in `tests/fixtures/parity/explain_cases.json` asserted by TS
  (`parity_explain.test.ts`, expected values generated from the TS oracle) and
  Rust (`explain_dimensions_match_shared_fixture`). No TS production code changed.

## Behaviour differences found (known, recorded not hidden)

- Rust `score` still includes the experience dimension even without quoted title
  evidence; TS (and the new Rust explanation) renormalises it out. Explanation rows
  can therefore sum to something other than `score` when the title echoes no
  candidate skill. Full score-math parity (incl. Rust's JD-skill technical
  denominator vs TS candidate-skill denominator) remains the deferred design
  decision — see Stop condition.
- Technical evidence quotes the first hit skill, falling back to the first
  JD-present skill so the technical dimension stays in the renormalisation
  exactly when `score` includes it.

## Housekeeping in the same change

- `docs/audit/` + `docs/status/` archived to `docs/archive/{audit,status}/`
  (reversible; history preserved). All inbound links updated; `check_links` OK.
- Packet index status note updated: PR #1 merged to `main` (`329d9fb`).

## Verify evidence (2026-12-08)

- `bun test` (applyos/) — 774 pass (incl. 4 explain parity cases); matching typecheck clean.
- `cargo test --workspace` — all suites pass (incl. 2 new explain tests); clippy clean.
- `python3 -m unittest discover -s tests -t .` — OK; `check_links`/`lint_skills`/`security_guards` OK.
- `scripts/hybrid-smoke.sh` — SMOKE PASS (explanation field rides along in apply JSON).

## Stop condition

Done for this unit. Next H3 unit needs a fresh packet + approval. Suggested next:
full score-math parity decision (TS candidate-denominator vs Rust JD-denominator +
experience gating), or the Windows `scripts/hybrid-smoke.ps1` twin.
