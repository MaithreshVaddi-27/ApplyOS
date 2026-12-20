# 17 — Final Product Audit (2026-12-11, independent)

> Scope: ApplyOS as an open-source product — functionality, onboarding,
> docs, portability, runtimes, install, config, tests, release process —
> verified by execution where feasible, against the three benchmarks
> re-fetched today. Companion evidence: §13 (implementation log), §14
> (differentiator evaluation), `14_SECURITY_REAUDIT.md`,
> `15_PERFORMANCE_REAUDIT.md`, `16_RELEASE_READINESS.md`,
> `docs/FEATURE_MATRIX.md` (created by this audit).

## 1. Verified capabilities (executed, not inferred)

| Capability | Evidence executed today |
|---|---|
| Isolated binary onboarding | `scripts/hybrid-smoke.sh` → **SMOKE PASS**: empty dir, Bun/Python off PATH, `init→doctor→setup→apply --batch→rank→tracker→contract→invalid-profile→report` |
| Live discovery | RemoteOK CLI live search (`--query python`) → exit 0, contract envelope `{meta{count,page,total}, results[]}`, 14 real rows |
| Spec/TS engine offline | `contract/snapshot/patterns/questions` in clean tmp cwd: empty-state honest zeros; full suites green (below) |
| Scoring parity | `spec_parity.py` OK — spec = `framework/scoring.json` = TS = Rust semantics (ADR-0012), 0 known differences |
| Document pipeline | All 3 stock templates compile fresh: CV **2 pp**, resume **1 p**, cover **1 p**; `verify_pdf.py` passes; tampered manifest rejected (exit 1) |
| Answer pack | Fabricated quote rejected + dropped; 8 refusal categories verified pre-model (Phase 1 tests) |
| Liveness | Classifier corpus TS+Rust mirror; closed gated pre-scoring, could-not-tell preserved |
| Integrity gate | Crafted posting (HTML comment + zero-width + instruction lines) flagged on all channels; clean posting carries no findings |
| MCP server | stdio probe: parse errors handled, invalid judgment rejected loudly, server survives; 6 read-only tools |
| Corrupt-state behaviour | Garbage SQLite → exit 1 loud; malformed `seen_jobs.json` → loud named failure |
| Runtime adapters | `.claude/.opencode/.factory/.codex` trees + 12 `source-command-*` wrappers present; mirror/adapter tests green |
| Distribution machinery | Release workflow YAML-valid, packaging+checksum round-trip OK locally, smoke-tag sequence scripted (never executed — §16) |

## 2. Competitive comparison (benchmarks re-fetched 2026-12-11)

Full matrix: `docs/FEATURE_MATRIX.md`. Delta since §02 (2026-12-10):
career-ops 87.8k→**87.9k★** (16.0k forks, 5,492 commits) and has since
shipped/documented a `calibrate` mode, Playwright autofill, pattern
analysis, and backup-strategy docs; ai-job-search **75.4k★** unchanged
(23.9k forks) and now ships a deterministic `posting_guard.py` integrity
gate (convergent with ApplyOS's 2026-12-11 fix) plus `verify_layout.py`;
OfferOS **46★** unchanged (275 commits, still pre-alpha; its README now
states the evidence model as its headline).

Honest positioning, by dimension:

- **ApplyOS demonstrably leads:** cross-carrier score parity (one
  arithmetic, four implementations, CI-pinned — none of the benchmarks
  publishes equivalent verification); India×stage gates (batch/stipend/
  CTC/bond/notice — absent from all three public descriptions);
  CI-mechanical privacy (guards fail PRs; competitors state policies);
  deterministic multi-runtime thin-pointer enforcement (tested, not prose).
- **ApplyOS demonstrably trails:** distribution (no executed release,
  source-build only vs career-ops `npx init` and ai-job-search weekly
  tagged releases); seeded-company breadth (7 vs 180+); dashboard depth
  (HTML report + basic TUIs vs Go TUI/web UI); form filling (none vs
  OfferOS/career-ops); community/proof (no funnel story, no users yet —
  the benchmarks' authors publish theirs).
- **Converged:** integrity gate (all three now have one), cover letters
  (all three now ship one — ApplyOS latest, default-off), liveness
  tri-state, answer-gap counting, pattern analysis.

**Unsupported claims found and corrected by this audit:** README's
"14 workflows" (12 commands), "seniority scoring" (removed Phase 0),
`check_contribution` "verifies evaluation suites" (separate CI job),
"no package installer" (release workflow now exists), RELEASING.md
"no binary artifact" step, plus missing `questions/patterns/--cover/
--liveness` surface listings. All fixed in README/RELEASING/SETUP/
CHANGELOG alongside the new `docs/FEATURE_MATRIX.md` and SETUP backup
guidance. Any remaining doc claim not executed today is listed as such
in §6 rather than silently trusted.

## 3. Test and benchmark evidence (2026-12-11, this machine)

| Suite | Result |
|---|---|
| Python unittest | 691 pass, 1 skipped (56 files) |
| TS engine (bun test) | 887 pass, 0 fail (72 files, 15.1 s) |
| TS typecheck | 9/9 packages exit 0 |
| Portal CLIs (13) | typecheck+test green via `check_contribution` (565 tests at last recount) |
| Rust cargo test + clippy `-D warnings` | 45 pass, clean |
| `check_contribution.py` | 40/40 (Python + guards + TS + portals + Rust + example) |
| Evals (`applyos eval`) | breaches `[]` (corpus: 29 items — gates/documents still small, D-A13) |
| Offline perf (medians) | Rust doctor 124 ms, contract 6 ms; TS doctor 185 ms, contract/snapshot/patterns ~25 ms; RSS: Rust ≈18 MB, TS-via-Bun ≈39 MB; binary 9.3 MB |

Baseline comparison vs 2026-12-10 audit (Python 679→691, TS 779→884,
Rust 35→39) shows growth from added coverage (parity, liveness, answer
pack, memory, patterns, provider closure, integrity, gitignore), not
regression. Absolute Phase-10 budgets still met (§15).

## 4. Security and privacy status (summary of `14_SECURITY_REAUDIT.md`)

Two real issues found and fixed with regression tests (missing integrity
gate; gitignore leaks for Phase-1 state). No secrets tracked, no servers,
no stored keys, narrow permission allowlists, SSRF validation on Rust
fetches, host allowlists on portal detail fetches, tamper-evident
document manifests. Residual risks remain documented and unhidden:
Rust robots warn-only (D-A4), Rust tracker sole-copy in SQLite (export
habit now documented in SETUP), TS slug-path residual (low), integrity
gate TS-only parity, lenient LaTeX fallback semantics. Prompt injection
remains an inherent class for agent-read postings — mitigated
mechanically at the engine boundary, not eliminated.

## 5. Performance and resource profile (summary of §15)

Comfortable on the 8 GiB reference machine: offline commands in
milliseconds, binary-only path needs no Bun/Python resident, every
network path timeout-bounded, concurrency capped (Rust semaphore 8).
The `/scrape` spec path (13 parallel Bun CLIs) remains the one
pressure point by design. No measured regressions vs baseline.

## 6. Remaining limitations (verified, not hypothetical)

1. **Unreleased.** No tag, no executed release workflow, no remote-CI run
   on this tree. First-run experience for a stranger is clone + source
   build (Rust + Bun + Python + TeX Live) — the heaviest onboarding of
   the four products.
2. **Eval corpus is tiny** (29 items; documents n=3). Calibration claims
   beyond "parity holds on shared cases" are not yet supported.
3. **Seeded breadth is 7 companies** / 16 boards vs career-ops' 180+;
   quality-over-quantity is defensible only while parsers stay tested
   (F-3.4 closed the known gap; board drift remains manual).
4. **Rust path lags TS** on robots gating and integrity scanning;
   standalone-binary users get warn-only protections.
5. **Windows** lacks the smoke twin; release packaging for Windows is
   written but unexecuted.
6. **Bun version pin drift** observed live (doctor WARN: 1.4.5 vs pinned
   1.4.5) — first-run friction the doctor correctly surfaces.
7. **Single-maintainer bus factor** and four-carrier parity cost
   (spec/Python/TS/Rust) are structural maintenance risks no test removes.
8. Docs beyond the corrected set (blueprint, older architecture notes)
   contain acknowledged-stale snapshots; `current-state.md` carries a
   superseded banner, others rely on IMPLEMENTATION_STATUS as truth.

## 7. Release blockers (from §16, restated)

Commit by packet → remote CI green incl. both LaTeX legs + new
`binary-smoke` → D-A12 confirmed 2026-12-11, D-A4/Q-A defaults stand → first tag →
verify assets (`SHA256SUMS` + clean-dir smoke from the downloaded
artefact on each OS). Until then: **not production-ready**, and no
superiority claim to any benchmark is supported.

## 8. Recommended next milestones (ordered, measurable)

1. **Ship the first binary release** (blockers above) with the
   `hybrid-smoke` transcript + checksums published as evidence.
   Success: clean-machine `init→apply--batch→rank→tracker` green on
   macOS-arm64/Linux/Windows from downloaded artefacts, timed <5 min.
2. **Windows smoke twin** (`hybrid-smoke.ps1`) + CI leg. Success:
   windows-latest smoke job green.
3. **Rust parity completions:** robots gate (D-A4 implement) and
   integrity scan mirror. Success: parity tests analogous to liveness.
4. **Eval corpus growth** with maintainer labelling to gates n≥60 /
   documents n≥20 (D-A13), then revisit tolerance/calibration claims.
5. **Seeded breadth via `/add-portal` cadence** with a board-health
   check (offline fixture re-validation), not just scaffolding.
6. **Second-operator first-run rehearsal** from docs alone; fix every
   snag found. Success: <5 min to doctor-ready by a non-author.

## Addendum 2026-12-11 (leftover round executed)

Milestones 2–3 partially landed locally: Windows smoke twin written
(`scripts/hybrid-smoke.ps1`, wired into CI/release windows legs — first
CI run is its execution test); Rust robots gate + integrity mirror
shipped with parity pins; Slice seeded live-verified (8 companies);
Bun pin bumped to the verified 1.4.5; Dependabot added (actions + cargo).
Clean-room rehearsal in a fresh copy passed: offline cargo build (33 s),
`bun install --frozen-lockfile`, both doctors (toolchain ok; profile
fail expected on template), portal CLI install+test, hybrid smoke PASS.
Still blocked on the same gate as §16: commit → remote CI → first tag.

## Final verdict

ApplyOS is a **real, functioning, unusually verifiable product** whose
strongest claims (one scoring arithmetic across four carriers, India×
stage intelligence, mechanical privacy, evidence-checked documents and
answers) are backed by executed tests any reader can re-run today. It is
**not** superior to career-ops, ai-job-search, or OfferOS overall: it
trails on distribution, breadth, dashboard depth, form-fill, and —
decisively — on being unreleased and unproven by outside users, while
those projects ship and accumulate exactly that evidence. The honest
claim is narrower and defensible: *for a candidate who values auditable
fit, local-first mechanics, and India/remote-global stage semantics
enough to build from source, ApplyOS offers guarantees the benchmarks
do not currently ship — and it currently asks more setup effort and
forgiveness for unreleased status than any of them.* Closing the
release-evidence gap (milestone 1) is worth more than any further
feature work.
