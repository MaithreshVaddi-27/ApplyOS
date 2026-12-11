# 16 — Release Readiness (2026-12-11)

> **Verdict: NOT READY for a tagged production release.** The implementation
> is locally verified, but production readiness requires evidence this
> environment cannot produce: a committed tree, green remote CI on that
> commit (including both LaTeX legs and the new binary-smoke job), and at
> least one executed run of the release workflow. Nothing below is claimed
> without its evidence command.

## Readiness checklist

| Gate | Evidence | State |
|---|---|---|
| Full local suites green | Python 691✓ (1 skip), TS 884✓ + 9/9 typecheck, portals green, Rust 39✓ + clippy, `check_contribution` 40/40, eval breaches `[]` | ✅ (this machine, uncommitted tree) |
| Isolated binary smoke | `scripts/hybrid-smoke.sh` → SMOKE PASS (empty dir, Bun/Python off PATH) | ✅ local; ⛔ not yet in remote CI |
| Release workflow exists & is guarded | `.github/workflows/release.yml` (tag-gated, 3 OS, SHA256SUMS, gh-only uploads); YAML parses; `tests/test_release_workflow.py` green | ✅ written; ⛔ never executed (no tag pushed — deliberate) |
| Packaging round-trip | Local tar.gz + `shasum -c` OK (macOS arm64); Windows packaging path untested (no pwsh here) | ⚠️ partial |
| CI on the exact release commit | — | ⛔ **Blocker**: tree uncommitted; remote CI (16 jobs incl. `binary-smoke`, both LaTeX legs, `spec-conformance`) has not run on Phase 0/1/differentiator/audit changes |
| LaTeX legs (exact pages) | Local: resume 1p ✓, cover 1p ✓ (lualatex + `verify_pdf.py`); CV 2p asserted in CI only | ⚠️ bookworm leg (TeX Live 2022) unverified until weekly/dispatch CI |
| Security re-audit | `14_SECURITY_REAUDIT.md`: 2 fixes landed (+tests), 5 residual risks documented (Rust robots warn-only, Rust tracker sole-copy, TS SSRF residual, integrity-gate Rust parity, lenient LaTeX fallback) | ✅ audited; ⚠️ residuals accepted-or-fixed decision needed |
| Performance budgets | `15_PERFORMANCE_REAUDIT.md`: all offline commands ≪ budgets; bounds verified | ✅ local |
| Maintainer decisions pending | D-A12 refusal list (applied at default), D-A4 Rust robots, D-A1 release shape is what the workflow implements (binary-first per Q-A interpretation — **correction invited**, §09) | ⛔ confirm before tagging |
| Windows smoke | PowerShell twin of `hybrid-smoke.sh` does not exist; Windows CI covers cargo test/clippy only | ⛔ known gap |

## Required steps before tagging `v*` (in order)

1. **Review + commit by packet** (Phase 0 semantics → SSRF/timeout →
   liveness → answer pack → memory/patterns → differentiators →
   re-audit fixes). One concern per commit; keep `Co-authored-by`/mention
   norms (CONTRIBUTING).
2. **Push and watch remote CI** — all jobs green on that commit,
   specifically: `binary-smoke` (new), `latex-smoke` + weekly
   `latex-smoke-bookworm` (cover template first bookworm compile),
   `spec-conformance`, `security-guards`, `eval`.
3. **Confirm the remaining defaults** that shape the release (D-A12 confirmed
   2026-12-11; D-A4 robots gate now implemented): D-A4 robots posture for the Rust binary being shipped, and the
   Q-A binary-first interpretation. Amend workflow/spec in the same
   commit if any answer differs.
4. **Dry-run the release path** if possible (dispatch from a throwaway
   `v0.0.0-rc` tag on a fork or accept first real tag as the test — the
   workflow is idempotent-create + `--clobber` uploads, so a failed first
   run can be re-dispatched).
5. **Tag, verify assets**: download each artefact + `SHA256SUMS` from the
   draft/published release, `sha256sum -c`, run the binary smoke from the
   downloaded artefact on a clean directory (all 3 OSes; the PowerShell
   smoke twin runs on the CI `windows-latest` leg).
6. **CHANGELOG entry** generated from the packet commits; update
   `IMPLEMENTATION_STATUS.md` counts from the tagged commit's CI run, not
   local numbers.

## What "production ready" would additionally require (not claimed)

- A second operator reproducing first-run (clone → doctor-green) from
  docs alone (F-2.2 acceptance) — only the smoke script has proven the
  binary half so far.
- Eval corpus growth to gates n≥60 / documents n≥20 (D-A13) before any
  tolerance/calibration claims.
- Branch protection / required checks on the remote (repo settings,
  Q12 — outside in-repo guards' reach, §09 blocker 2).

## Addendum 2026-12-11 (leftover round)

Windows PowerShell smoke twin written and wired into both CI and release
windows legs, then **executed green** on `windows-latest` in remote CI
(run on `93a9a44`, after the `--offline` cargo fix); Bun pin aligned to the
verified 1.4.5; Dependabot added. Verdict unchanged: still NOT READY —
the missing evidence is remote (committed tree → CI → executed release),
not local. The committed tree is now on `main`; the first executed release
tag remains the open gate.

## Addendum 2026-12-11 (release executed)

`v0.1.0` was tagged (moved once to the workflow-fix commit `3939028` after
the first execution exposed a PowerShell `$env:` bug in the Windows upload
step) and the release workflow completed successfully
(run 48733410790): Linux/macOS/Windows assets plus per-asset `.sha256` and
combined `SHA256SUMS` published; checksums independently re-verified after
download (`sha256sum -c`: all OK; the Windows sidecar's CRLF endings were
rewritten to LF in the published asset and in the workflow). The
evidence-transfer gate — committed tree → remote CI green → executed
release — is closed for the release machinery. "Production ready" still
requires the second-operator reproduction and eval-corpus growth above;
neither is claimed.

## Bottom line

Implementation quality is release-candidate grade **locally**: every
suite green, adversarial probes pass or have landed fixes with regression
tests, performance is comfortably within budgets, and the distribution
machinery exists and is guarded. The remaining distance is entirely
evidence-transfer: commit → remote CI → one executed release. Until
those three artefacts exist, describing this tree as production-ready
would be assertion without evidence — which this project's own doctrine
(§11 principle 9) forbids.
