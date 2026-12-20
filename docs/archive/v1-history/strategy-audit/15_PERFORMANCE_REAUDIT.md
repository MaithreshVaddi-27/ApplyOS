# 15 — Performance Re-Audit (2026-12-11)

> Reproducible micro-benchmarks on the reference machine (Apple M2, 8 GiB,
> macOS; medians of 3 runs, this date) compared against the recorded
> Phase-10 baseline (`04_PERFORMANCE_OPTIMIZATION.md`, measured
> 2026-11-26). Cross-date comparisons carry load/machine-state noise —
> treat deltas as directional, absolute budgets as the contract.

## Measured offline commands (2026-12-11)

| Command | Now (median) | Phase-10 baseline | Budget | Verdict |
|---|---:|---:|---:|---|
| Rust binary `doctor` (empty home) | 124 ms | n/a (binary path new since) | — | Fast; toolchain probing dominates |
| Rust binary `contract` | 6 ms | — | — | Trivial |
| Rust binary `rank` (empty store) | 7 ms | — | — | Trivial |
| TS `doctor` (bun, repo cwd) | 185 ms | ~1.0–1.2 s | 3 s | Well under budget (baseline was a colder/different load; direction only) |
| TS `contract` | 25 ms | ~50 ms | — | Same class, faster |
| TS `snapshot` | 25 ms | ~50 ms | — | Same class, faster |
| TS `patterns` | 25 ms | new (Phase 1.4) | — | Trivial |
| Python `spec_parity.py` | 38 ms | — | — | Trivial |
| Python `lint_skills.py` | 53 ms | — | — | Trivial |
| Python `security_guards.py` | 337 ms | slowest guard | — | Acceptable for CI/local gate |
| Eval suites (`cli.ts eval`) | breaches `[]` (exit 0) | 55/57 ms class above 500 ms budget suites | 500 ms | Within recorded class (full eval wall-clock not isolated this round) |

Memory (macOS `time -l`, max RSS): Rust `doctor` ≈ **18 MB**; TS
`contract` via Bun ≈ **39 MB**. Release binary 9.3 MB on disk
(~4.0 MB tar.gz measured locally). No command approaches the 8 GiB
envelope; the heaviest resident processes in normal use remain the
agent runtime + browser, both outside ApplyOS.

## Network-path bounds (failure behaviour, re-verified this audit)

| Path | Per-attempt | Total bound | Concurrency |
|---|---:|---:|---|
| TS engine fetch (`core/fetch.ts`) | 20 s | total deadline (retry only if it fits) | 7 fixed pools, distinct hosts, 300 ms pacing |
| TS SDK providers (`provider/fetch.ts`) | 20 s | optional `deadlineMs`; WWR fan-out passes 60 s | caller-bounded |
| Portal CLIs (13) | 15–20 s (`AbortSignal.timeout` own-helper ×7, SDK ×6) | ≤2 attempts on SDK path (≈41 s worst/board) | spec `/scrape` runs CLIs in parallel — 13 transient Bun processes is the known 8 GiB pressure point (§04), unchanged |
| Rust providers | 15 s client timeout | 3 attempts, backoff 250 ms→2 s | `Semaphore(8)` over JoinSet |
| Rust liveness | 10 s | single GET, 8 KiB snippet cap | sequential in rank loop |
| LaTeX compile (TS + Rust) | 60 s/pass | 2 passes max | sequential |
| MCP stdio | n/a (local) | rank clamped limit ≤100 | single-threaded request loop |

Worst-case scrape wall-clock is board-bound by design (a hung board costs
its bound, then becomes a note — per-source isolation), never unbounded:
the §04-era "standalone CLIs have no total deadline" is now recorded
accurately as "per-attempt bounded everywhere; total deadline on the
engine fetch, SDK fetch, and the WWR fan-out; single-board CLI search
worst ≈41 s".

## Regression evidence (test-suite scale)

| Suite | 2026-12-10 audit baseline | 2026-12-11 (this audit) |
|---|---:|---:|
| Python unittest | 679 pass / 1 skip | **691 pass / 1 skip** (56 files) |
| TS engine bun test | 887 pass | **887 pass** (72 files, 15.1 s wall) |
| Portal CLIs | 525 tests (13 suites) | green via `check_contribution` (565 at Phase-0 recount) |
| Rust cargo test | 35 pass | **45 pass**, clippy `-D warnings` clean |
| `check_contribution.py` | 12/12 (omitted portal+Rust) | **40/40** incl. portal typecheck/test + Rust |

Suite growth is test count, not runtime risk: TS suite wall-clock
15.1 s locally is dominated by subprocess-spawning CLI tests.

## Failure-recovery timings (bounds, not hopes)

- Hung LaTeX engine: killed at 60 s/pass both engines (Rust hung-child
  test; TS `spawnSync` timeout) — a stuck compile cannot hold a run.
- Dead board during scrape: bounded by per-attempt × attempts above,
  then isolated as a note; run continues.
- Corrupt DB/state: loud exit ≤1 s (measured probes, §14 §7) — fail-fast
  rather than degraded loops.
- Batch apply: per-item isolation, sequential (politeness), partial
  success exits 0 with failures as rows; all-fail exits 1.

## Unresolved / watch items

1. TS `doctor` remains the slowest offline command (toolchain probing);
   185 ms is comfortable, but the 3 s budget leaves little room if
   probing grows — keep it measured in CI only if it regresses.
2. `/scrape` spec-path parallelism (13 Bun CLIs) is the one unbounded-by-design
   fan-out; bounded in practice by per-CLI deadlines above.
3. No coverage/perf tooling in CI (advisory-only stance, F-3.4) — perf
   regressions are caught by budgets-as-tests (eval) and suite wall-clock,
   not by continuous profiling.
4. Cross-date baseline deltas (doctor 1.0 s → 185 ms) are **not** claimed
   as optimizations; same-machine A/B was not possible retroactively.

## Reproduction

```bash
# medians of 3, empty-home binary (no repo/Bun/Python needed at runtime)
time applyos-rs doctor --project --format json
/usr/bin/time -l applyos-rs doctor --project --format json   # RSS
bun run applyos/apps/cli/src/cli.ts contract --format json
python3 tools/spec_parity.py && python3 tools/security_guards.py && python3 tools/lint_skills.py
bash scripts/hybrid-smoke.sh   # isolated-cwd binary smoke, PATH stripped
```
