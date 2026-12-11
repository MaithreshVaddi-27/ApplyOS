# Phase F — Regression Results & Known Issues

## Gate verdict: **PASS** (next phase awaits approval)

## Regression (post-change)

| Suite | Result |
|---|---|
| Rust workspace | **59 pass / 0 fail** (57 Phase E + 2 outcome-insight tests) |
| Clippy (cli/core/docgen) | clean (dead `render_html_report` wrapper removed) |
| TS `bun test` | **899 pass / 0 fail** (73 files) |
| TS typecheck | 9/9 exit 0 |
| Python | 691 OK (1 skipped) |
| spec_parity / security_guards / check_links | OK (0 known differences) |

## Changed files

`crates/cli/src/skills.rs` (insights + report sections + 2 tests),
`crates/cli/src/main.rs` (report salary arg, doctor `salaryData`),
`crates/core/src/scoring.rs` + `packages/matching/src/gates.ts` (salary labels),
`packages/matching/tests/matching.test.ts` (note expectation). Docs `docs/phase-f/`.
No commits (Phase A–E were committed separately at user request; Phase F changes
are uncommitted pending direction).

## Known issues / limits (documented, not hidden)

1. **Portal = URL host.** Tracker rows carry no portal field; host derivation
   (`www.` stripped) groups `naukri.com` correctly but cannot distinguish two
   boards sharing a host or short-link redirects. Counts are honest about the
   join used; a real portal column would be a schema change (out of scope).
2. **Salary-data check is cwd-relative.** `doctor`/`report` look for
   `salary_data.json` in the working directory (repo-root convention, same as
   `tools/salary_lookup.py`). Running from elsewhere reports absent even if a
   file exists at the repo root — presence is a hint, never a ranking input.
3. **Conversion is descriptive, not causal.** No significance testing, no
   “portal X causes interviews” language; small-n caveat ships with every rate.
4. **Stale follow-ups use tracker `date` only** (no per-status timestamps exist),
   so a recently-updated-but-old-applied row still flags. Mirrors `/outcome`’s
   7-day default over the same fields.
5. **TS `patterns` command unchanged** — funnel semantics were mirrored into
   Rust, not unified. Gate-outcome joins (`byGate`) remain TS-only.

## Deviations
None: no new commands, no schema/weights changes, salary estimates stay
unintegrated, no outcome inference beyond counting existing fields.
