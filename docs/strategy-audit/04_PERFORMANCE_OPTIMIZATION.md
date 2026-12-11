# 04 — Performance & M2 / 8 GiB Optimisation

> **Machine (Verified):** Apple M2, 8 GiB unified memory, macOS 27.2.1.
> Rust 1.100.1, Bun 1.4.5, Python 3.12.16, TeX Live 2026 present.
> **Method:** code-derived analysis + existing measured budgets
> (`docs/engineering/performance.md` §6, Q8). **No new benchmarks were
> run** except the test suites in §00 — timings below marked UNKNOWN are honestly unknown.

## Where time and memory actually go

| Cost centre | Evidence | M2/8 GiB impact |
|---|---|---|
| **LLM/agent tokens (dominant)** | Specs ≈4.6k lines/run; `/rank` fetches full posting text per ~5 jobs/agent (14-day cache mitigates); `/apply` sends posting+drafts to reviewer | Not RAM — wallet/time. No token budget exists anywhere (Verified gap) |
| **LaTeX compile** | TS `platform.ts:compileLatex` `spawnSync` 60 s/pass, ≤2 passes × every detected engine on failure (worst ~6 min blocking); Rust `docgen` same loop with **`Command::output()` and no timeout** | Heaviest local job; first-run LuaTeX font-cache build spikes RAM/disk. Sequential = RAM-safe |
| **Scraping wall-clock** | Standalone CLIs: LinkedIn 6 retries, Internshala 5, others 4×15 s + backoff, **no total deadline** (~2 min/page worst). Engine paths bounded: core TS total-deadline + Retry-After cap; SDK 2×20 s (+60 s only WWR fan-out); Rust 3×15 s, 250 ms→2 s | A hung portal stalls `/scrape` for minutes. P-M12 (WWR fan-out) fixed Phase 11 in SDK; standalone CLIs still unbounded |
| **Concurrency** | TS `scrape.ts` `Promise.all` over 7 pools (distinct hosts); company boards sequential + 300 ms pacing; Rust `Semaphore(8)`; `/scrape` spec runs 13 Bun CLIs in parallel | Sane. 13 transient Bun processes + IDE/browser on 8 GiB is the pressure point — not the engine |
| **SQLite FTS5 (Rust)** | `store.rs`: WAL, `busy_timeout=5000`, trigger-maintained FTS5, single-txn batch upserts, sanitised MATCH | Fine at personal scale (10²–10⁴ postings). No vacuum/optimise seen — negligible until then |
| **Build artifacts** | `applyos-rs/target/` **1.4 GB** (Verified `du`); `applyos/node_modules` 38 MB | Disk, not RAM. `cargo clean` discipline matters on a small SSD; target is gitignored |
| **Measured offline budgets** (Phase 10, 2026-11-26) | eval 55/57 ms (budget 500 ms), contract 50 ms, snapshot ~50 ms, doctor ~1.0–1.2 s (budget 3 s) on reference machine | Comfortably fast; doctor is I/O-bound (toolchain probing) |

## Findings

| ID | Finding | Severity | Effort | Priority | Confidence |
|---|---|---|---|---|---|
| P1 | Rust LaTeX compile has **no timeout** (`Command::output()` in `crates/docgen`) vs TS 60 s/pass. A hung engine blocks `applyos-rs apply` indefinitely on an 8 GiB machine also running an IDE. | Medium | S | **P0** (correctness-adjacent) | High (code-read) |
| P2 | Standalone portal CLIs lack total deadlines (retries × 15 s worst-case minutes/page). Engine fixed this (P-M12); CLIs not yet. | Medium | M | P1 | High |
| P3 | **No token/cost budget** for agent workflows. `/rank` + `/apply` reviewer loops are the spend; career-ops publishes a zero-token scan + budget tiers (`RUNNING_ON_A_BUDGET.md`, free-tier guides); ApplyOS has count caps (~20/scrape) but no per-run token accounting. | Medium (cost) | M | P1 | High |
| P4 | Doctor/TS startup probes toolchain serially (~1 s measured). Fine; do not optimise prematurely. | Low | — | P3 | High |
| P5 | Bun pin drift (installed 1.4.5 vs pinned 1.4.3) causes WARN noise; CI pins via `.bun-version`. Align local pin or relax doctor to advisory. | Low | S | P2 | High |
| P6 | `seen_jobs.json` append-only growth: `compact` (dry-run default, Q9) + `candidates` projection mitigate tokens; raw-file reads in any spec would scale with history (Hypothesis H-A2). | Low | S | P2 | Medium |
| P7 | No memory ceiling defined for parallel `/scrape` (13 Bun CLIs). On 8 GiB with browser+IDE resident, marginal. Mitigation exists in prose (sequential company boards); portal fan-out is spec-driven, unmeasured. | Low | S | P2 | Medium |

## Optimisation recommendations (M2/8 GiB-specific, no rewrites)

1. **P0 — Timeout the Rust LaTeX spawn** to match TS (60 s/pass, kill process group,
   surface engine output). One file (`crates/docgen/src/lib.rs`), parity test.
2. **P1 — Total-deadline wrapper for standalone CLIs**, reusing the SDK `providerFetch`
   deadline pattern already proven on WWR. Bound: ~45 s/page worst-case. Keep per-board
   retry counts (they encode real board behaviour, Q5).
3. **P1 — Token budget line in `/rank` and `/apply` specs**: max postings/agent-batch
   already ~5; add a run-level cap + report actuals in the shortlist header. Zero-token
   pre-filter already exists in gates — lean on it (score deterministically first,
   spend model judgement only on survivors — the engine already does two-stage matching).
4. **P2 — Local-LLM tier as documented option, not code**: career-ops' Ollama/OpenAI-compat
   standalone evaluators prove demand. On M2/8 GiB, a small quantized model (≤4 GB weights)
   can do gate pre-screening; **do not** bundle models or add a server. Document the
   command shape (`applyos-rs` already accepts external `--format json` plugins) — Q-G.
5. **P2 — `cargo` hygiene**: `CARGO_TARGET_DIR` on external volume or periodic
   `cargo clean` if SSD is tight; release binary (9.3 MB) is the artefact to keep.
   Rust is the *lightest* runtime path (single binary, no Bun/Python resident) —
   on 8 GiB, prefer `applyos-rs` for routine scrape/rank, reserve Bun/TS for parity work.
6. **P3 — Doctor parallelism** only if doctor exceeds ~2 s on a clean machine. It doesn't.

## What NOT to optimise

- Network politeness pacing (300 ms, sequential company boards) — deliberate (§03).
- Parsing/dedupe CPU — pure in-memory over hundreds of rows (performance.md §3).
- Adding a daemon/cache server — violates local-first simplicity; FTS5+files suffice.

## Benchmark honesty box

Offline command medians (eval/contract/snapshot/doctor) are measured (Phase 10).
Scrape/rank/apply wall-clock and peak RSS on M2/8 GiB are **UNKNOWN** — any future
claim needs a `hyperfine`-style run recorded with machine + dataset size, per
`docs/engineering/performance.md` §6 discipline. This audit ran none.
