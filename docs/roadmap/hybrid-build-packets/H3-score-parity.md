# Packet H3 — score parity (`matching/src/score.ts` math in Rust)

**Wave:** H3 · **Prerequisite:** H3 explain parity (done). **Status: DONE 2026-12-08.**

## Unit card

```
Unit (TS path):            applyos/packages/matching/src/score.ts (scorePosting, no-judgment path)
Rust home:                 applyos-rs/crates/core/src/scoring.rs (evaluate_posting_with_options)
End-state:                 replace-in-binary (TS copy stays until programme cutover, ADR-0011)
Existing TS tests:         applyos/packages/matching/tests/matching.test.ts
Known risks:               substring vs word-boundary skill matching; unicode slicing in evidence quotes
Example inputs added:      manual-probe cases p1-p4 + broad-profile substring case
```

## Decision

TS is canonical (ADR-0011). Rust score math now mirrors TS `scorePosting`
exactly on the no-judgment path:

- Technical: candidate skills present in posting text (TS substring
  semantics, over-match included — e.g. `sql` inside `PostgreSQL` counts)
  over the **candidate** skill count. Evidence quotes the posting's own
  spelling of the first hit (`quote_skill`, char-safe).
- Experience: ported `titleMatch` (word-set hits OR substring, capped by
  `min(skills, 3)`); evidence is the title only when a skill echoes in it.
- Weights fallback mirrors TS `weightsFor`: stage → experienced →
  remote-global → zeros. The hardcoded fallback weights are gone.
- `score` is derived from the explanation (`explained_score`), so score
  and explanation can never diverge. Behavioral/career remain
  `not evaluated` (Rust takes no judgment input — same as TS without one).

Removed: JD-skill denominator, stage-keyword experience heuristic
(0.8/0.25/0.85…), and the 0.5 no-evidence technical fallback that scored
empty-evidence postings at 61.

## Behaviour differences found (recorded)

- Manual probes before this packet: Rust vs TS scores were p1 61/33,
  p2 93/67, p3 33→93/33, p4 61/0. After: 33/67/33/0 — identical, and
  explained sums equal scores in all four (verified by hand via the CLI).
- `strengths`/`gaps` lists still use the Rust JD-lexicon derivation
  (richer than TS's dimension-evidence strings) — display surface only,
  does not feed the score. Recorded divergence, revisit if consumers need
  byte-parity there.
- TS `words()`/`includes` operate on JS UTF-16 strings; Rust ports use
  char indices. Exotic unicode case-folding (e.g. İ) can still differ in
  evidence quoting only, never in score bands for tested cases.

## Verify evidence (2026-12-08)

- Shared cases `tests/fixtures/parity/score_cases.json` asserted by TS
  (`parity_score.test.ts`, scores recorded from the TS oracle) and Rust
  (`score_cases_match_ts` in parity_fixtures.rs) — 5/5 both sides.
- `cargo test --workspace` — 35 pass; clippy clean. One existing Rust test
  updated: broad-profile expectation 85→33 (TS-parity value).
- `bun test applyos/packages/matching/tests/` — 72 pass; typecheck clean.
- `scripts/hybrid-smoke.sh` — SMOKE PASS.
- Manual CLI probe (fresh temp dir): p1–p4 Rust scores 33/67/33/0 match TS
  oracle exactly; explanation sums equal scores.

## Stop condition

Done for this unit. Next candidates: Windows `hybrid-smoke.ps1` twin, or
judgment-input plumbing if Rust ever needs behavioral/career dimensions
from an agent (design decision, not scheduled).
