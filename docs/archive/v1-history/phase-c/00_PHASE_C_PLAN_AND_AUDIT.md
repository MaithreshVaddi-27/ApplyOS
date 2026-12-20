# Phase C — Plan & Audit (Discovery & Verification)

## Locked constraints applied
Decisions #1–#16 (`docs/product-discovery/10_DECISION_LOG.md`); Phase A/B reports.
Rust-first (TS frozen reference), no new commands (one additive `rank --verify`
flag), no scoring/schema changes, SSRF/robots policy unchanged.

## Audit findings (pre-change)

| Path | Finding |
|---|---|
| `rank` | Liveness sequential per row (latency = Σ probes); output carried no verification labelling — stored-snippet rows with `not evaluated` text gates were indistinguishable from live-checked rows |
| `--liveness` | Classifier parity TS↔Rust claimed but only per-engine unit cases; no shared fixture |
| `--fetch` (`apply`/`detail`) | Full-text fetch existed but never before ranking; fine print (batch/bond/CTC) absent from stored snippets passed gates |
| Freshness | `stale_gate` advisory existed (gaps text) but no structured freshness label in output |
| Concurrency/caching | No concurrency in rank liveness; robots policy already per-origin with SSRF redirect guard (reused as-is) |
| Parity | TS rank gates run on empty description (search pass) vs Rust on stored description — documented surface difference, left intact |

## Plan executed
C1 shared liveness fixture (both engines) → C2 `verification` block → C3 `--verify N`
top-N fetch-verify + concurrent liveness → C4 measured benchmark + regression + docs.
Gate: reproducible verification behaviour, accurate labels, regression safety, measured latency.
