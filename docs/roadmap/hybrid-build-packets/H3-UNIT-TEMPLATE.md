# Packet H3-UNIT — TEMPLATE (copy to H3-<unit>.md, fill the blanks, then execute)

**Wave:** H3 · **Prerequisite:** H2-01 done. **One unit per session. Stop after this unit.**

## Fill before starting (no code yet)

```
Unit (TS path):            applyos/packages/<...>/<unit>.ts
Rust home:                 applyos-rs/crates/<crate>/src/<file>.rs   (existing hand-written port?)
End-state:                 replace-in-binary   (TS copy stays until programme cutover, ADR-0011)
Existing TS tests:         <path>  (count: n)
Known risks (analyze):     <regex-syntax / string-offsets / ... from `rust-anything analyze applyos --json`>
Example inputs I will add: <real strings the patterns see — dates, ₹ amounts, URLs, unicode>
```

## Read first (max 3)

1. The TS unit itself.
2. Its TS test file.
3. The current Rust counterpart (if any) — treat it as untrusted until diff proves it.

## Touch only

- The Rust file(s) named above.
- New fixtures under `tests/fixtures/parity/` named after the unit.
- `known-diffs.jsonl` **only** for intended differences approved in your report — never to turn a red diff green silently.

## Do not touch

TS/Python production code (the original is the oracle), `framework/scoring.json`, CLI flags/surface.

## Steps (rust-anything loop)

1. `rust-anything analyze applyos --json` — confirm this unit's risks/readiness; paste the unit entry in your report.
2. Record behaviour: `rust-anything record <crate> --from-tests -- bun test <ts-test-path>` where the tooling supports it; otherwise hand-add the test vectors + your example inputs as parity fixtures (H1-01 format). A port keeps behaviour, bugs included.
3. Port/fix Rust to match the recording. No `unsafe` without a `// SAFETY:` comment. Return `Err("Type: message")` where TS throws.
4. Prove it, in this order, stopping at the first failure:
   `cargo build` → `rust-anything diff <crate>` (must be N/N) → `cargo test --workspace` (incl. parity fixtures) → clippy clean.
5. Shadow check: run the same fixture inputs through TS (`bun test` / CLI) and Rust; outputs must match byte-for-byte on the fields the contract names. Paste both outputs (or diff) in the report.
6. Do NOT enable/cut over anything. TS remains the shipped path.

## Verify (run all, paste output)

```sh
cargo test --manifest-path applyos-rs/Cargo.toml --workspace
python3 -m unittest discover -s tests -t .        # repo-wide regression check
bun test --timeout 30000 --cwd applyos            # adapt to repo's working invocation; paste exact command used
```

## Done when

- [ ] `diff` is N/N with zero unexplained mismatches; every mismatch is either fixed or listed in `known-diffs.jsonl` with a reason for human approval.
- [ ] Verify commands exit 0 (or the failure is reported as BLOCKED with output).
- [ ] Report (template in `./README.md`) includes bench/manual timing only if measured — never invented numbers.
- [ ] **Stop. Wait for approval before the next unit.**
