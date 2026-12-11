# Phase G — Regression Results & Known Issues

## Gate verdict: **PASS with documented residuals** (next phase awaits approval)

## Regression (post-change)

| Suite | Result |
|---|---|
| Rust workspace | **62 pass / 0 fail** at audit close (59 Phase F + SSRF-gate test + resolved-IP test + redirect-decision test; clippy gate is workspace --all-targets -D warnings) |
| Clippy (cli/core/docgen/providers) | clean |
| TS `bun test` | **899 pass / 0 fail** (untouched) |
| TS typecheck | 9/9 exit 0 |
| Python | 691 OK (1 skipped) |
| spec_parity / security_guards / check_links | OK |

## Changed files

`crates/core/src/security.rs` (`any_disallowed_ip` + test),
`crates/core/src/lib.rs` (re-export), `crates/providers/src/lib.rs`
(`dns_gate`, two call sites, test), `crates/providers/src/robots.rs`
(poison recovery). Docs `docs/phase-g/`. Uncommitted.

## Known issues / residuals

1. **Redirect-hop SSRF + rebinding TOCTOU: CLOSED post-audit** — manual
   per-hop gated+pinned redirect following (see `00_…` update). Live-redirect
   integration test still owed (needs a public test origin; decision logic is
   unit-pinned).
2. **Windows TTY**: narrowed by CI evidence — `rust-checks` runs the full
   workspace test suite on `windows-latest`, and `binary-smoke` exercises the
   non-TTY `setup` path on Windows. Interactive PTY prompting itself cannot
   run under CI (no PTY harness); wizard prompt logic is covered cross-platform
   by stdin-cursor unit tests.
3. **Public-board timings not measured** — deliberately not fabricated;
   offline + local-server numbers are the reproducible evidence.
4. DNS gate adds a resolver round-trip per fetch to a new host (cached
   thereafter by the OS resolver); on flaky DNS this fails closed, which may
   surface as board errors where previously the connect itself would fail —
   same user-visible outcome class, clearer reason.

## Deviations
None: no weakening of existing checks (gate is additive), no new commands,
no schema changes. Phase C bench methodology intentionally obsoleted by the fix.
