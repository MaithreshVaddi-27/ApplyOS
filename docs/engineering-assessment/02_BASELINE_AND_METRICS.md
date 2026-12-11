# Phase A — Baseline & Post-Change Metrics

> Machine: maintainer MacBook Air M2/8GB (dev constraint). All eval runs offline,
> deterministic module, injected clock 2026-11-26. Numbers are measured this session.

## Baseline reproduction (pre-change, committed corpus/baseline)

`bun run apps/cli/src/cli.ts eval` reproduced `baselines/current.json` exactly:
gates FRR 0 / FAR 0.20 / flagPrec 1.0 (12) · dedupe P/R 1.0 (8) ·
documents claimInPdf 0.80, ungrounded 0.333, gapPres 0.667, budget 0.667, ats 1.0 (3) ·
ranking all-perfect (6).

## Iteration 1 — expanded corpus, unfixed code (hypothesis test)

| Suite | Metric | Pre-fix (expanded) | Reading |
|---|---|---|---|
| gates (33) | falseRejectRate | **0.05** (1/20) | g-022 "Citizenship is not required" FAILed eligibility |
| gates | falseAcceptRate | **0.308** (4/13) | g-002 seniority (design), g-023 citizens-only (bug), g-032 seniority (design), g-033 degree (gap) |
| gates | flagPrecision | **0.80** | g-020 no-bond FLAG (undeserved), g-014 batch FLAG (undeserved) |
| gates | missed flags | g-030 compensation | Headline CTC passed; fixed component 3 LPA ignored |
| dedupe (12) | recall | **0.833** (5/6) | d-009 http/https scheme variant missed |
| documents (5) | — | 0.714 / 0.40 / 0.60 / 0.60 / 0.80 | New defective manifests measure manifest quality, not a regression |
| ranking (9) | — | perfect | Stability holds with India-fresher items |

## Iteration 2 — after demonstrated-bug fixes (F1–F6, see `03_…`)

| Suite | Metric | Post-fix | Δ vs iteration 1 |
|---|---|---|---|
| gates | falseRejectRate | **0** | −0.05 (negation guard) |
| gates | falseAcceptRate | **0.231** (3/13) | Remaining: g-002/g-032 seniority + g-033 degree — ADR-0012 by-design, documented not hidden |
| gates | flagPrecision | **1.0** | Bond-negation + batch-range fixes |
| dedupe | precision/recall/falseMerge | **1.0 / 1.0 / 0** | Scheme-strip fix |
| documents | unchanged | 0.714 / 0.40 / 0.60 / 0.60 / 0.80 | By design (corpus manifests) |
| ranking | unchanged | perfect | — |

No metric was improved by damaging another: FRR→0 without FAR/flagPrec cost;
dedupe recall→1.0 with precision/falseMerge unchanged at 1.0/0.

## Latency (eval command, wall time)

Pre-change first run ≈0.14s; post-change warm runs ≈0.02s (`/usr/bin/time -p`, 3 runs) —
startup-dominated; corpus nearly tripled with no measurable cost. `doctor`/`contract`/
`snapshot` untouched (Phase-10 budgets stand: 3000/500/500ms). No new network calls:
verification fixes are pure text functions; dedupe normalisation is string-only.

## Resources

No new dependencies. Test-time memory unmeasured beyond suite runtimes (TS full suite
16.7s, Rust workspace incremental, Python 10.2s) — all comfortable on 8GB.
