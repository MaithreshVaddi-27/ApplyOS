# Phase B — Release Readiness

## Completion gate check

| Criterion | Evidence |
|---|---|
| Create a verified candidate profile without an agent | PTY wizard E2E + flags path, both schema-validated pre-write (`05_…` #1–#3) |
| Execute the existing job-search pipeline standalone | `init` import → `rank` → `apply` offline E2E, 9/9 (`05_…`) |
| Understand eligibility & ranking evidence | Rank/apply JSON: gate FAILs quoted, `not evaluated` rows explicit (`04_…`) |
| Grounded pack or Markdown fallback | Pack always written pre-compile; compile note surfaced, exit 0 path unit-verified |
| No agent required | Zero LLM/network in wizard+rank paths; judgment optional+labelled |

## Gates

- Python 691 OK · TS 894 + typecheck 9/9 · Rust 51 + clippy clean (cli/core/docgen) ·
  portals 12/13 at default timeout (1 network flake, documented) · parity/guards/links OK.
- Eval baselines unchanged (no scoring changes) — CI eval gate unaffected.
- **Not done (needs maintainer/CI):** commit, 3-OS CI run, Windows PTY pass,
  binary smoke on a TeX-free machine, tagged release. No commits made in this phase.

## Recommended next steps (in order)

1. Maintainer review of wizard prompts (wording/defaults) with 2–3 non-developer testers;
   fix wording only from observed failures.
2. Windows terminal smoke of `setup` wizard on a real Windows machine.
3. Rank-time fetch-verify for top-N (the remaining P0 roadmap item) reusing corpus cases
   on both engines.
4. Port-or-retire inventory for TS-only surfaces (OQ1) before announcing the TS freeze.
