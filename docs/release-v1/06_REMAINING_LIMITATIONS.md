# Remaining Limitations (accepted for V1, with owners/next steps)

Severity = impact on a V1 (clone-the-repo + tagged binaries) user. None of
these block the tag under the conditions in `00_…` §3; all are tracked here
so they are not rediscovered as surprises.

| # | Limitation | Severity | Evidence | Next step |
|---|---|---|---|---|
| L1 | TS portal CLIs fetched with Bun `redirect:"follow"`, no DNS gate/IP pinning (fixed first-party origins; needs portal-side open redirect to exploit) | Medium | `01_…` §4.1 | **RESOLVED** — `gatedFetch` manual per-hop validation in cli-shared + provider + core; fetch() still cannot pin DNS (string stage only) |
| L2 | No human-participant validation; usability evidence is an agent walkthrough | Medium | `03_…` | Moderated fresher/student pass post-tag; probe list §4 there |
| L3 | Windows interactive wizard PTY never machine-verified (CI has no PTY harness); logic is unit-tested, flag setup works | Low | `04_…` §3 | **RESOLVED (machine-verified)** — dispatch-only ConPTY workflow passed (run `48763181431`): all 13 prompts over a live Windows console, exit 0, profile asserted. Human spot-check still welcome but no longer the only evidence |
| L4 | Trailing-dot fix + tests not yet pushed/CI-verified at audit end | **Gate** | `01_…` §3, `05_…` | Push → CI green → tag that commit |
| L5 | ADR-0013: seniority/degree remain documented false-accepts at gate level (by ADR-0012 design); score-evidence fix evaluated, not implemented | Low (by design) | `02_…` | **RESOLVED (item 1)** — floor discount implemented both engines + parity cases; degree deferred by design |
| L6 | https→http downgrade redirects permitted (re-gated per hop) | Low | `01_…` §4.2 | **RESOLVED** — blocked in Rust + all TS copies |
| L7 | Robots policy checked for original origin only, not redirect targets | Low | `01_…` §4.3 | **RESOLVED** — per-hop re-check in Rust gated_send for provider fetches |
| L8 | `build_http_client`/`build_liveness_client` keep string-only redirect policy (dead transport today; footgun) | Low | `01_…` §4.4 | **RESOLVED** — `Policy::none()` |
| L9 | True flipping-resolver rebinding not attack-tested (needs resolver control); resistance by construction + pinning proof | Low | `01_…` §1 | **SIMULATED** — flipping-answer seam test proves connect uses gated answer; live custom-DNS harness still needs root |
| L10 | `salary_data.json` path PARTIAL (flag-only honesty; estimates unintegrated) — carried from Phase H | Low | `docs/phase-h/00_…` | **VERIFIED BY DESIGN** — example file validates (`--validate` OK), tool works, non-integration is the documented honesty design; fresh-checkout absence is the shipped WARN state |
| L11 | Resume-import accuracy measured on synthetic fixture + unit texts; real layouts degrade to "not extracted", never fabrication | Low | Phase H | **IMPROVED** — variant-layout tests added (contact-first, header-heavy); real-world layouts still degrade honestly by design |
| L12 | Rank table output jargon (`pass=true verified=false`); best judgment-free fresher match reads "Weak Fit" without caveat in table form | Low | `03_…` §4 | **RESOLVED** — plainwords (`eligible/ineligible`, `checked online/not checked online`) + incomplete-score note in table output |
| L13 | Versions still `0.1.0`; CHANGELOG `[1.0.0]` section unwritten | **Gate (process)** | `04_…` §5, `05_…` | Maintainer checklist steps |

## Explicitly not limitations (verified clean)

- No secrets in tracked tree; security-guards + placeholder-integrity CI green.
- No telemetry in the Rust engine (grep clean); wizard writes local files only.
- No fabricated claims found in SECURITY.md (no SSRF overclaim); README's
  template/CI claims spot-checked accurate after the one-line PTY fix.
- `scoring.json` untouched; ADR-0012 gate semantics intact (FRR 0).
