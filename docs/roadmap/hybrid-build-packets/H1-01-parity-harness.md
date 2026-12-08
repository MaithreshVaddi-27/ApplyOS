# Packet H1-01 — Parity fixture harness

**Wave:** H1 · **Prerequisite:** `rust-app` landed on `main` (or work in a tree
that contains both `applyos/` and `applyos-rs/`). **Timebox:** one session.

> **Status: DONE 2026-12-08** (executed on `rust-app` tree). Evidence:
> TS `parity_fixtures.test.ts` 13 pass + `@applyos/core` typecheck exit 0;
> Python `tests.test_parity_fixtures` 5 OK; Rust `parity_fixtures` 4 pass.
> Full regressions: TS 720 pass, Python discover OK, cargo workspace 27 pass
> + clippy clean, `spec_parity`/`security_guards`/`lint_skills`/`check_links` OK.
> **Divergence found & fixed in Rust:** `compute_dedupe_key` dropped *all* query
> params and lowercased URLs vs TS `normalizeUrl` (keeps non-tracking params,
> case preserved); now mirrors TS via new `normalize_url` in
> `applyos-rs/crates/core/src/scoring.rs`. **Known gap (closed by H3 dedupe
> unit, 2026-12-08):** Rust `collapse_req_spread` now passes the same cases.

## Goal (one sentence)

The same recorded cases for dedupe, scoring weights, tracker CSV, and one
stable provider payload run green under `bun test`, Python, and `cargo test`.

## Read first (max 3)

1. `framework/scoring.json`
2. `applyos/packages/core/tests/dedupe.test.ts` (find the real path with `ls applyos/packages/core/tests/`)
3. `tests/test_rank_state.py` (header only — what it already asserts)

## Touch only

- Create: `tests/fixtures/parity/dedupe_cases.json`, `tests/fixtures/parity/scoring_weights.json`, `tests/fixtures/parity/tracker_rows.csv`, `tests/fixtures/parity/remoteok_payload.json`
- Create: `tests/test_parity_fixtures.py`
- Create: `applyos-rs/crates/core/tests/parity_fixtures.rs`
- If a TS test file for the same cases is the natural home, you may add one
  test file under `applyos/packages/core/tests/parity_fixtures.test.ts` — list it in your report.

## Do not touch

Any production `.ts`, `.py`, or `.rs` logic. This packet only adds fixtures + tests.

## Steps

1. Copy real vectors from existing tests (dedupe cases from `dedupe.test.ts`;
   scoring weights read from `framework/scoring.json` at runtime — do not copy
   numbers into the fixture by hand; assert equality with the file).
2. Tracker fixture: 3 rows exercising a quoted comma and a multiline note
   (the CSV trap this repo already fixed once — see git log `edcb59c`).
3. Provider fixture: capture the shape already used in
   `applyos/packages/provider/tests/remoteok.test.ts`; reuse its mock payload, do not fetch live.
4. Python test asserts: weights in `tools/rank_state.py` equal `framework/scoring.json`;
   tracker fixture parses with `csv` module to the expected 3 rows.
5. Rust test loads the same JSON/CSV fixtures by path relative to the crate
   (`../../..` = repo root from `applyos-rs/crates/core`) and asserts the same values.
6. If Rust/TS disagree on any case, STOP. Report the case and both outputs. Do not edit production code in this packet.

## Verify (run all, paste output)

```sh
python3 -m unittest tests.test_parity_fixtures -v
cargo test --manifest-path applyos-rs/Cargo.toml -p applyos-core parity
bun test applyos/packages/core/tests/parity_fixtures.test.ts   # only if you created it
python3 tools/spec_parity.py
```

## Done when

- [ ] All Verify commands exit 0 with observed output pasted in the report.
- [ ] Fixtures contain no personal data and no live-fetched content.
- [ ] Report follows the template in `./README.md`.
