# Phase B — Known Issues

1. **Rank-time fetch-verification is partial.** Rank gates run on stored
   (scrape-time) descriptions; `--liveness` checks status only, full-text
   re-verification happens in `apply --fetch`. Top-N fetch-verify in rank
   remains future P0 work (roadmap), not silently implied.
2. **Location is single-string in profiles.** Wizard collects one preferred
   location; multi-location candidates use `rank --locations` overrides.
   Changing the profile schema was out of scope (parity surface).
3. **No PDF resume import in the wizard.** `--from-profile` imports JSON only;
   resume-PDF ingestion remains the agent `/setup` spec path. Wizard docs say so.
4. **Wizard completion/failure rates unmeasured.** Local-first/no-telemetry means
   no field data; rates in `04_…` are test-script results only. Needs human tester
   reports before any UX claim.
5. **Editing = re-run.** Review offers save/cancel only; per-field edit loops were
   deliberately skipped (re-running `setup` with flags/wizard overwrites atomically).
   No partial-write risk: cancel/EOF writes nothing.
6. **Compile-failure note unverifiable end-to-end on a TeX-equipped machine**
   (detector finds known TeX paths regardless of PATH). Unit-verified; CI machines
   without TeX exercise the Ok(None) branch naturally.
7. **Pre-existing, untouched:** repo-wide `cargo fmt` drift (331 hunks);
   linkedin-search test network-latency timeout at default 5s; salary path
   `PARTIAL`; seniority/degree false-accepts by ADR-0012 design (Phase A).
8. **Windows terminal behaviour** of the line-based wizard is untested locally
   (dev machine is macOS); std-only IO + 3-OS CI binary smoke cover build/startup,
   but a real Windows PTY run is still owed before claiming Windows-first-class UX.
