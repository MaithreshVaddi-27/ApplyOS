# Phase C — Metrics & Latency

## Accuracy (unchanged by design — no scoring changes)

TS eval suites re-run green at Phase A baselines (gates FRR 0 / FAR 0.231 by-design /
flagPrec 1.0; dedupe recall 1.0). Phase C changes are labelling + fetch surfacing;
the batch-flip E2E (`02_…`) is the new behavioural evidence: unverified snippet
pass → verified FAIL with quoted reason.

## Latency & request counts (local delayed server, 300ms/response, M2 dev machine)

| Measurement | Result |
|---|---|
| Sequential baseline: 12 × 300ms probes (urllib, serial) | **3.71s** |
| `rank --liveness --verify 2` (12 rows, chunks of 4) | **1.29s wall, 16 requests** = 12 liveness GETs + 2 robots.txt (one per UA client) + 2 detail GETs |
| Plain offline `rank` (12 seeded rows, 20 runs, debug binary) | p50 **11.8ms**, p95 **13.8ms** |
| Eval suite (offline) | 0.02–0.14s (Phase A method) |

Concurrency claim is bounded and honest: wall time ≈ ceil(12/4)×0.3s + verify batch
≈ 0.9–1.3s observed, vs 3.71s serial — the gain is parallelism, not fewer requests
(request count identical by design; robots cached per origin per client).

## Method limits

- Local server via `127.0.0.1.nip.io` (public-DNS loopback name passing the SSRF
  *string* checks; literal loopback remains blocked — by design). Real-board latency
  will differ; CI/Linux + public-board timings remain owed (Phase G).
- Debug binary timings; release binary expected faster — not claimed.
- p95 from n=20 offline runs only; network p95 needs the Phase G benchmark harness.
