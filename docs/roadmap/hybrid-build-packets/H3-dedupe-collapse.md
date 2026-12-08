# Packet H3 — dedupe collapse unit (filled from H3-UNIT-TEMPLATE)

**Wave:** H3 · **Prerequisite:** H2-01 done. **Status: DONE 2026-12-08.**

```
Unit (TS path):            applyos/packages/core/src/dedupe.ts (collapseReqSpread + reqIdOf)
Rust home:                 applyos-rs/crates/core/src/scoring.rs (collapse_req_spread, collapse_plan, CollapseRow)
End-state:                 replace-in-binary (TS copy stays canonical until programme cutover)
Existing TS tests:         applyos/packages/core/tests/dedupe.test.ts
Known risks (analyze):     regex-syntax (id-token/date patterns), string-offsets (URL segments)
Example inputs added:      H1-01 collapse_cases (date segments, hex-slug words, hyphenated ids, blank locations)
```

## What was done

- Ported `collapseReqSpread` + `reqIdOf`/`req_id_in_segment` to Rust without a regex
  dependency (manual ASCII token/date checks mirroring the TS patterns), preserving
  first-seen group order and the blank/case-variant city rules.
- Behaviour recorded in H1-01 (`tests/fixtures/parity/dedupe_cases.json`); Rust parity
  test `collapse_cases_match_ts` now asserts the same cases as TS. No production TS
  code changed; no known-diffs needed.
- Production wiring (2026-12-08 follow-up): the Rust CLI `scrape` command now applies
  `collapse_plan` by index before storing rows, preserving richer `ProviderRow`
  fields while applying the TS spread-note location. `collapse_plan` matches
  `collapse_req_spread` on every fixture case and leaves singleton rows untouched.

## Verify evidence (2026-12-08)

- `cargo test -p applyos-core --test parity_fixtures` — 7 pass (incl. collapse and
  collapse-plan equivalence).
- Full workspace + clippy: see commit `feat(hybrid): H3 dedupe collapse …` and the
  production-wiring follow-up commit.

## Stop condition

Done for this unit. Next H3 unit requires a fresh packet + approval (template:
`./H3-UNIT-TEMPLATE.md`). Suggested next units in analyze order: `core/src/contract.ts`,
`docgen/src/profile.ts`, `matching/src/score.ts` validation against existing Rust scoring.
