# Phase A — Regression Results, Unresolved Issues & Next Recommendations

## Regression results (all run this session, post-change)

| Suite | Command | Result |
|---|---|---|
| Python | `python3 -m unittest discover -s tests -t .` | **691 OK (1 skipped)** — 1 failure along the way (fixture count pin) fixed by updating the pin to 7 |
| Guards | `security_guards.py`, `spec_parity.py`, `lint_skills.py`, `check_links.py` | OK (parity 0 known differences) |
| TypeScript | `cd applyos && bun test` | **894 pass / 0 fail** (72 files; +1 shared parity case vs 893 pre-fix run) |
| Typecheck | `bun run --filter '*' typecheck` | 9/9 exit 0 |
| Rust | `cargo test --offline --locked --workspace` | **46 pass / 0 fail** (incl. new `phase_a_negation_and_variant_gates_match_ts`) |
| Portal CLIs | `bun test` in each `.agents/skills/*-search/cli` | **13/13 suites pass** |
| Evals | `bun run apps/cli/src/cli.ts eval` | exit 0 vs regenerated baseline (hash `2b406166fa6fb75c`) |

Unavailable suites: none in scope. Live-portal tests remain gated (`APPLYOS_LIVE_TESTS`);
no network calls were made by the eval loop.

## Changed files

Code: `packages/matching/src/gates.ts`, `packages/core/src/dedupe.ts`,
`applyos-rs/crates/core/src/scoring.rs`, `evals/runners/gates.ts`, `evals/runner.ts`.
Tests/fixtures: `matching.test.ts` (+4 Phase A tests), `evals.test.ts`, Rust scoring test,
`tests/fixtures/parity/dedupe_cases.json`, `tests/test_parity_fixtures.py` (count 6→7).
Corpus: `RUBRIC.md`, `MANIFEST.json`, `gates/dedupe/ranking/documents.json`, baseline regen.
No scoring weights, schemas, specs, portals, commands, or dependencies changed. No commits made.

## Unresolved issues / risks

1. **Seniority & degree false-accepts (3/13 rejects)** — by-design ADR-0012 behaviour now
   measured honestly. If product wants vetoes, that's an ADR decision + scoring.json gate
   change, not a Phase A bugfix. Score-dimension handling still ranks these low.
2. **Strategy divergence TS↔Rust** — regex vs substring/token gates can drift on new
   phrasings even with shared fixtures. Mitigation going forward: every corpus addition
   runs both engines (eval = TS; Rust parity fixtures pin the shared cases). A Rust eval
   runner remains open (OQ1).
3. **Null-location fail-closed** may over-reject real postings from location-less sources;
   revisit with portal null-rate data before Phase B verification claims.
4. **Repost detection** — d-012 documents the gap (distinct by design today).
5. **TS-only surfaces** (answer-pack, eval runners, parts of docgen/latex) still need the
   port-or-retire inventory before the TS freeze bites (OQ1, Phase A inventory §0).

## Next recommendations (Phase B entry, in order)

1. Port-or-retire inventory per TS-only surface; freeze announcement update.
2. Rust: surface liveness/verify in rank output using the now-pinned gate semantics;
   reuse corpus cases as Rust fixtures.
3. Guided wizard (Rust) writing the existing profile schema — Phase A gate semantics are
   the contract it must not fork.
4. Measure judgment-parse failures from real agent use before any prompt optimization.
5. Revisit null-location default + repost detection with live portal data, not assumptions.
