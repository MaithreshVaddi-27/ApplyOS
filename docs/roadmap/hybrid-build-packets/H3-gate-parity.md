# Packet H3 — gate parity unit (filled from H3-UNIT-TEMPLATE)

**Wave:** H3 · **Prerequisite:** H3 dedupe collapse done. **Status: DONE 2026-12-08.**

```
Unit (TS path):            applyos/packages/matching/src/gates.ts (runGates gates)
Rust home:                 applyos-rs/crates/core/src/scoring.rs (individual *_gate fns)
End-state:                 replace-in-binary (TS copy stays canonical until programme cutover)
Existing TS tests:         applyos/packages/matching/tests/matching.test.ts
Known risks (analyze):     regex-syntax (batch proximity, money parsing), string-offsets (sentence windows)
Example inputs added:      tests/fixtures/parity/gate_cases.json (35 cases, same file asserted in TS + Rust)
```

## What was done

- Recorded 35 shared gate cases (location, language, eligibility, batch, stipend,
  compensation, bond, empty-text) in `tests/fixtures/parity/gate_cases.json`, asserted
  by `applyos/packages/matching/tests/parity_gates.test.ts` and Rust
  `gate_cases_match_ts`. Python has no gate implementation, so no Python leg.
- **Rust `batch_gate` fixed:** years now count only when a batch term sits within
  30 chars in the same clause (TS intent). Previously any year sharing a sentence
  with a batch word counted, which could false-FAIL on incidental years
  (e.g. "founded in 2019 … hiring 2025 batch" listed 2019).
- **Rust `compensation_gate` fixed:** bare rupee amounts (`8,00,000 per annum`)
  now scale to lakhs for lakh-scale floors. Previously an explicit ₹/INR marker
  was required, so such postings wrongly PASSed a 12 LPA floor.
- No production TS code changed.

## Known diffs (recorded, verdicts still match)

- Overlapping batch windows (`2024/2025 batch`): the TS regex consumes the second
  year inside the first match, so its note lists only 2024; Rust lists both.
  Fixture asserts verdict + generic note for that case.

## Verify evidence (2026-12-08)

- `bun test applyos/packages/matching/tests/` — 63 pass (incl. 35 parity cases).
- `cargo test --workspace` — 31 pass (incl. `gate_cases_match_ts`); clippy clean.
- `python3 -m unittest tests.test_parity_fixtures` — 5 pass; `check_links` OK.

## Stop condition

Done for this unit. Next H3 unit requires a fresh packet + approval (template:
`./H3-UNIT-TEMPLATE.md`). Suggested next units in analyze order: `core/src/contract.ts`,
`docgen/src/profile.ts`, `matching/src/score.ts` explanation/score parity.
