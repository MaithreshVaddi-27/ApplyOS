# Packet H3 — profile validation parity unit (filled from H3-UNIT-TEMPLATE)

**Wave:** H3 · **Prerequisite:** H3 contract parity done. **Status: DONE 2026-12-08.**

```
Unit (TS path):            applyos/packages/docgen/src/profile.ts (validateProfile/loadProfileFile)
Rust home:                 applyos-rs/crates/docgen/src/lib.rs (validate_profile_value, from_file)
End-state:                 replace-in-binary (TS copy stays canonical until programme cutover)
Existing TS tests:         applyos/packages/docgen/tests/profile.test.ts
Known risks (analyze):     strictness drift (missing skills/experience/education arrays now rejected like TS)
Example inputs added:      tests/fixtures/parity/profile_cases.json (14 cases, same file asserted in TS + Rust)
```

## What was done

- Rust `CandidateProfile::from_file` previously checked only name/email combined.
  It now validates the parsed JSON with `validate_profile_value`, mirroring TS
  `validateProfile` check-for-check and in the same order: schemaVersion == 1,
  non-empty name/email, optional string fields, stage enum, numeric floors,
  skills/experience/education array shapes, bullet grounding warnings,
  links/salary/source objects. Errors are field-named
  (`profile invalid: stage must be one of …`) and malformed JSON reports
  `profile invalid: <path> is not valid JSON`, like TS.
- Bullets without a `source` warn to stderr (`grounding gap`) but still load,
  matching TS warnings semantics.
- Shared cases in `tests/fixtures/parity/profile_cases.json` are asserted by
  TS (`parity_profile.test.ts`) and Rust (`parity_profile.rs`). No TS production
  code changed.

## Practical re-check (diagnose skill, mapped to this repo)

- Tool health: `scripts/hybrid-smoke.sh` PASS; all 19 CLI commands + tracker
  subcommands answer `--help`; tracker set/list/export/import round-trip,
  search, upskill, interview, latex-detect, `ui --snapshot`, and MCP
  `initialize` probed OK in an isolated dir.
- Safety/reliability: `tools/lint_skills.py` and `tools/security_guards.py` OK.
  Main finding was the profile-validation gap above (fixed here); scout probe
  initially used stale release binary — debug binary shows invalid stage now
  exits 1 with a field-named error.
- Spec/context: full contract document now available from the Rust binary
  (previous packet); old `docs/audit/` + `docs/status/` files remain pending
  an explicit archive-vs-delete decision.

## Verify evidence (2026-12-08)

- `bun test applyos/packages/docgen/tests/` — pass (incl. 14 parity cases).
- `cargo test --workspace` — 32 pass (incl. `profile_cases_match_ts`); clippy clean.
- CLI probe: `setup --from-profile` with `stage: " senior "` exits 1
  (`profile invalid: stage must be one of …`); unsourced bullet exits 0 with
  a grounding-gap warning on stderr.

## Follow-up (same day)

- `load_profile_or_default` now fails loudly for an explicitly named missing
  profile (`profile not found: …`, like TS) instead of silently defaulting;
  `rank`/`upskill` propagate validation errors instead of swallowing them.
- Round-trip bug found by the extended smoke: Rust `setup` serialized absent
  optionals as JSON `null`, which validation rejects. Writes now omit nulls
  (`skip_serializing_if`), reads treat null as absent for optional fields.
- `scripts/hybrid-smoke.sh` extended with tracker round-trip, contract-shape,
  and invalid-profile steps (SMOKE PASS).

## Stop condition

Done for this unit. Next H3 unit requires a fresh packet + approval (template:
`./H3-UNIT-TEMPLATE.md`). Suggested next units in analyze order:
`matching/src/score.ts` explanation parity (known design divergence — Rust
scores standalone without agent judgment), then landing `rust-app` → `main`
via PR so 3-OS CI runs.
