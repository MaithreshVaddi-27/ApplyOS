# Branch Verification — 2026-12-08 (re-check of P0–P3)

**HEAD verified:** `rust-app@2abe9ee` (working tree clean before and after; no branch, dependency, or config changes made).
**Method:** ancestry counts, per-branch tree inspection, local test runs on `rust-app`, a detached temp worktree of `origin/main`, GitHub Actions run history via `gh`, and live competitor repo metadata. The earlier P0–P4 audits in this directory were written against `standalone@add2c23` (2026-10-13); several of their findings were against code that `origin/main` has since changed, so each claim below was re-checked rather than carried forward.

## 1. Branch reality (the part that surprises everyone)

All refs are ancestors of the next — there is **no divergence to merge**:

| Ref | Tip | Date | Relationship |
|---|---|---|---|
| `main` (local) | `119163e` | 2026-10-06 | Ancestor of `origin/main`; 151 commits behind it, 0 ahead. Stale checkout only. |
| `origin/standalone` | `5190d53` | 2026-10-07 | Ancestor of `origin/main` (+139) and of `rust-app`. Nothing unique. |
| `origin/main` | `02666de` | 2026-12-03 | Ancestor of `rust-app` (+12). Default branch. |
| `origin/rust-app` (= local `rust-app`) | `2abe9ee` | 2026-12-07 | `origin/main` + 12 commits. 123 files, +15,606/−182 vs `main`. |

`add2c23` (the P0 baseline commit) is an ancestor of `origin/main`, not a branch tip anywhere. The `feat/applyos-standalone-skills` branch named in `UPGRADE_DEGRADATION_LOG.md` UDL-101/105 no longer exists as a ref; its work landed on `rust-app` via `eddb635`.

## 2. What each branch actually contains

| | `origin/standalone` | `origin/main` | `origin/rust-app` |
|---|---|---|---|
| Files | 352 | 666 | 754 |
| Markdown workflow specs (`.claude/`) | yes | yes | yes |
| TS engine `applyos/` | no | yes — complete (phases 1–12) | yes, plus lifecycle additions |
| Portal/search CLIs `.agents/skills/*-search` | 12 | 13 (adds `arbeitnow`) | 13 |
| Providers in registry | — | 14 | 16 (adds `darwinbox`, `keka`) |
| Rust workspace `applyos-rs/` | no | no | yes — 5 crates, 23 files, 7,313 LOC |
| TS lifecycle cmds (`init`, `latex`, `skills`) | no | no | yes (`eddb635`) |
| Read-only subagents (`posting-fetcher/scorer`, `cv-reviewer`) | no | no | yes |
| Audit docs (`docs/audit/`) | no | no | yes (P0–P4, this file) |
| CI jobs | 9 | 14 | 14 + `rust-checks` |

`rust-app` minus `main` is additive: audits, 3 read-only agent specs, `echo-traps`/`posting-guard`/`latex-toolchain` skills, 2 connectors, TS platform/lifecycle code, bootstrap changes, and the Rust workspace. It removes nothing.

## 3. Verification evidence (run 2026-12-08, this machine)

| Check | `origin/main@02666de` | `rust-app@2abe9ee` |
|---|---|---|
| Python suite | 671 tests OK (1 skip) — temp worktree | 673 tests OK (1 skip) |
| `lint_skills.py` / `security_guards.py` / `check_links.py` | OK (35 skills) | OK (51 skills) |
| TS engine `bun test` | CI: green except 1 eval-baseline hash test (see §4) | 707 pass / 0 fail, 58 files |
| Portal CLIs `bun test` (13) | CI: all green | All pass except 1 flaky `linkedin-search` failure on first run (86 pass/1 fail/9.9s), not reproduced on re-run; 21 live tests skip-gated |
| Rust `cargo test --workspace` | n/a | 23 tests, all pass |
| Rust `cargo clippy --workspace --all-targets` | n/a | clean (no warnings) |
| Rust release binary | n/a | 9.2 MB, `doctor` ≈0.20–0.27 s |
| TS `doctor` startup | — | ≈0.20–0.32 s (no measurable Rust startup advantage) |
| LaTeX smoke | CI green | `lualatex` present locally (TeX Live 2026) |

Local `origin/main` engine test in the temp worktree (491 pass/39 fail) used a symlinked `node_modules` from the `rust-app` checkout and is **not** evidence about `main`; the CI result in §4 is.

## 4. CI reality (GitHub, via `gh run list/view`)

- Push trigger is `branches: [main]` only. **`rust-app` has never run GitHub CI** — its `rust-checks` job is inert until a PR targets `main` or it lands on `main`.
- `origin/main` CI (run `47824283575`, 2026-12-07) is **red on one job**: `ApplyOS engine checks` fails on ubuntu/windows (macos cancelled) due to a single test — `the committed baseline matches a fresh run with no breaches` (eval baseline hash `e7382f1dbfb2bf33` mismatch). Every other job, including all 13 portal CLI checks, Python on 3 OSes, LaTeX smoke, spec conformance, security guards, and placeholder integrity, is green. `rust-app` already changes `applyos/evals/baselines/current.json` + `runner.ts`, consistent with fixing exactly this — but unproven in CI.

## 5. Competitor freshness (live `gh repo view`, 2026-12-08)

Prior analysis dated 2026-12-06 remains materially valid; only traction moved:

| Repo | Stars (12-06 → now) | Forks | Last push | License |
|---|---|---|---|---|
| `career-ops-hq/career-ops` | 86,660 → 87,270 | 15,934 | 2026-12-08 | MIT (employers data CC BY 4.0) |
| `ai-job-search-dev/ai-job-search` | 74,702 → 75,012 | 23,817 | 2026-12-07 | MIT |

## 6. Practical verdict: which branch is best for what

- **Daily job-search use right now → `rust-app` checkout, via the spec workflows + TS engine.** It is a strict superset of `main`, its local suites are green here, and it carries the lifecycle/platform fixes. Use it locally; do not treat the Rust binary as the product surface yet (23 tests, no CI).
- **Contribution / PR target → `main`.** It is the default branch, the only one CI runs on, and placeholder-integrity only guards it. Any Rust/platform work must land here through a PR so `rust-checks` actually executes.
- **Standalone-binary experiment (no Bun/Python on user machine) → `rust-app`'s `applyos-rs`.** The real Rust ROI is distribution: one 9.2 MB binary vs a Bun compile (~55–95 MB claimed in `PLATFORM_DECISIONS.md` ADR-006) and zero runtime installs. It is **not** speed: measured `doctor` startup is a wash vs TS, and the workload is network-bound. Risk: scoring/providers now exist in three implementations (Python specs, TS, Rust) — drift control (`framework/scoring.json` parity tests) is the gating concern, and Rust has fixture-level parity tests only.
- **`origin/standalone` → archive/delete.** Pure ancestor; zero unique commits. Keeping it only invites basing work on a 352-file, pre-engine tree.
- **Local `main@119163e` → fast-forward to `origin/main`, then stop using it as a work branch.** It is 151 commits stale and confuses every audit (it caused the original P0 divergence confusion).

## 7. Open decisions before P5 (recommendations in final report)

1. Land `rust-app` → `main` via PR (or merge) so CI, incl. `rust-checks` and the eval-baseline fix, actually runs — recommended **yes**, after one local full-suite pass.
2. Rust's role: distribution binary only (keep TS engine canonical), vs full migration — recommended **distribution only** until parity harness (same fixtures through TS + Rust + Python) is green in CI.
3. Delete `origin/standalone` and fast-forward local `main` — recommended **yes** (needs explicit approval; branch ops are out of bounds until then).
