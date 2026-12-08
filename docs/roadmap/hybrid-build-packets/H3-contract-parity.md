# Packet H3 — contract parity unit (filled from H3-UNIT-TEMPLATE)

**Wave:** H3 · **Prerequisite:** H3 gate parity done. **Status: DONE 2026-12-08.**

```
Unit (TS path):            applyos/packages/core/src/contract.ts (contractDocument)
Rust home:                 applyos-rs/crates/cli/src/main.rs (contract_json, EMBEDDED_CONTRACT)
End-state:                 replace-in-binary (TS copy stays canonical until programme cutover)
Existing TS tests:         applyos/packages/core/tests/framework.test.ts
Known risks (analyze):     drift between the TS document and the embedded snapshot
Example inputs added:      framework/contract.json (generated snapshot, parity-guarded both sides)
```

## What was done

- The Rust `contract` command previously emitted only `trackerColumns` /
  `trackerStatuses`. It now embeds `framework/contract.json` — the full TS
  `contractDocument()` (shapes, seen-store schema pointer, tracker, candidate
  stages, scoring source) — plus `runtime: "rust"` and the historical
  top-level tracker aliases for back-compat.
- `framework/contract.json` is generated, not hand-written:
  `bun -e 'import {contractDocument} from "./applyos/packages/core/src/contract.ts"; console.log(JSON.stringify(contractDocument(), null, 2))' > framework/contract.json`
- Drift is guarded both ways: `framework.test.ts` asserts
  `contractDocument()` deep-equals the snapshot; the Rust CLI test asserts the
  embedded document carries the shapes/stages.

## Cleanup (same session, ignored artifacts only)

- Removed `applyos-rs/target/` (~1.0 GB), `__pycache__/` dirs, `.DS_Store`
  files, and the empty untracked `documents/` dir. All were already
  `.gitignore`d; `applyos/node_modules/` was kept (tests need it offline).
  Tracked audit/status docs under `docs/audit/` / `docs/status/` were left
  untouched pending an explicit archive-vs-delete decision.

## Verify evidence (2026-12-08)

- `bun test applyos/packages/core/tests/framework.test.ts` — 24 pass (incl. snapshot).
- Cargo workspace + clippy: see commit `feat(hybrid): H3 contract parity …`.
- Isolated-cwd debug binary `contract --format json` exits 0 and prints
  `shapes.providerResult.fields[3]` (`location … Never ""`) plus aliases.

## Stop condition

Done for this unit. Next H3 unit requires a fresh packet + approval (template:
`./H3-UNIT-TEMPLATE.md`). Suggested next units in analyze order:
`docgen/src/profile.ts` validation parity, `matching/src/score.ts` explanation
parity (known design divergence — Rust scores standalone without agent judgment).
