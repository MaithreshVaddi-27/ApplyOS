# Phase B — Accuracy & Performance

> All numbers measured this session (M2/8GB dev machine, debug binary E2E).
> Eval-suite accuracy is unchanged from Phase A by design — Phase B added **no**
> scoring/gate changes; it added wizard validation + compile-fallback surfacing.

## Accuracy

| Signal | Result |
|---|---|
| TS eval (Phase A baselines, re-run) | gates FRR 0 / FAR 0.231 (ADR-0012 seniority+degree, by design) / flagPrec 1.0; dedupe recall 1.0; ranking perfect — **identical to Phase A post-fix** (no scoring code touched) |
| Wizard validation (new) | Unit: invalid email/stage/grad-year(1800, "abc")/CTC 0/phone 12/name blank each rejected naming the field. Flags path: `--name ""` now rejected pre-write (E2E), previously wrote an unloadable profile |
| Wizard completion (test-measured only) | Scripted PTY run: 17/17 answers accepted first-try, review confirmed, profile saved. Unit loop: complete + cancel-at-review paths pass. **No field telemetry exists** (local-first/no-telemetry) — real-world completion/failure rates are unmeasured by design and must come from tester reports, not analytics |
| E2E eligibility | Seeded Bengaluru Python posting PASS (score 35, deterministic dims; other dims `not evaluated`); citizenship posting FAIL eligibility, apply vetoed with quoted reason, no pack |
| Judgment abstention | No-judgment rank JSON: experience/behavioral/career rows carry `not evaluated: no quoted evidence from the posting` — abstention explicit, score never inflated |

## Latency (wall-clock, this machine)

| Operation | Measured |
|---|---|
| `rank --format json` (2 seeded postings, from disk DB) | ~0.01s |
| `apply` pasted JD (pack, no compile) | within E2E run; sub-second |
| `apply --compile` (real lualatex, 2 passes) | ~3.6s — LaTeX-bound, unchanged |
| Eval suite (Phase A) | ~0.02–0.14s |
| Wizard (PTY scripted) | human-paced; zero network, zero LLM |

p50/p95 across stages are **not claimed**: n=2 postings in E2E. Stage costs are
dominated by board network (scrape/liveness/fetch) and LaTeX; the wizard and rank
paths add no measurable work. Re-measure p50/p95 with a realistic posting volume
before publishing any latency budget.

## Cost & resources

- Network: wizard 0 requests; rank 0 without `--liveness`; apply fetched-description
  path only with `--fetch`. LLM cost ₹0 (no built-in LLM, per decision #7).
- Memory/CPU: Rust binary only; no Bun/Python resident process in the guided path.
  TS/Python remain contributor/test requirements, not user requirements.
- Regression suites runtime: TS 17.3s, Python 11.0s, Rust workspace <1s incremental,
  portals ~10s (one network-shaped test; see `05_…`).
