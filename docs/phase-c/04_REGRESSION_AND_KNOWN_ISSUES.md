# Phase C — Regression Results & Known Issues

## Gate verdict: **PASS** (evidence below; next phase awaits approval)

## Implemented changes

- `verification` block on rank/apply evaluations (core `VerificationInfo` +
  `verification_info`, additive serde field; TS shapes untouched).
- `rank --verify N`: top-N fetch-verify with re-evaluation, bounded concurrency;
  concurrent indexed `--liveness`.
- Shared liveness parity fixture (21 cases) run in both engines.
- Apply evidence tracking (provided/stored/fetched) feeding the same labels.

## Regression (post-change, this session)

| Suite | Result |
|---|---|
| Rust workspace | **53 pass / 0 fail** (51 Phase B + fixture + verification tests) |
| Rust clippy (cli/core) | clean |
| TS core+evals targeted | 232 pass / 0 fail (incl. new liveness-parity fixture test) |
| Python | 691 OK (1 skipped) |
| Guards: parity / security / links | OK |

Full TS/portal suites unchanged since Phase B (no TS src or portal edits);
Phase B numbers stand (TS 894, portals 12/13 + documented linkedin flake).

## Unresolved / risks

1. **No cross-run verification cache** — re-running rank re-probes/re-fetches.
   Persisting verified_at/liveness in the store is a schema decision for later.
2. **DNS-name SSRF gap (pre-existing):** `validate_public_url` checks host strings,
   not resolved IPs — `127.0.0.1.nip.io` passes. Redirect targets get the same
   string check. A resolve-and-pin check is the correct fix; flagged for Phase G
   security audit, not silently patched here (behaviour change).
3. **Fetched-vs-stored length heuristic:** shorter fetched text keeps stored evidence
   (note recorded). A fetched *correction* shorter than a bloated snippet would be missed.
4. **Verify selection bias:** only top-N passing rows are fetched; a snippet-falsely-FAILed
   row already excluded by stored gates never gets its fetched second chance in rank
   (apply --fetch remains the path). Documented; revisiting needs ranking-order design.
5. Benchmark hostnames/timings are local-only; public-board + Windows/CI timings owed.

## Deviations from scope
None. No new commands (one additive flag), no portals, no scoring/schema/TS-src changes.
