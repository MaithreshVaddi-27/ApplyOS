# ADR-0013: Seniority/degree floors are score evidence, not eligibility vetoes

**Date**: 2026-12-11
**Status**: accepted and implemented 2026-12-11 (V1 validation follow-up):
item (1) description-level floor discount landed in both engines with the
rubric-first parity cases in `tests/fixtures/parity/score_cases.json`
(`adr13 *` cases) and unit tests (`adr13-floor.test.ts`, Rust
`required_years_floor` asserts). Item (2) degree remains deferred — no
degree field in the scorer `Candidate`, no `scoring.json` change.
**Deciders**: Maintainer

## Context

Phase A eval measurement (docs/engineering-assessment/03) showed the remaining
gate false-accepts are seniority (g-002 "5+ years", g-032) and degree
(g-033 "B.Tech required") postings passing eligibility for a fresher frame —
by ADR-0012 design: seniority/experience floors are experience-dimension
evidence, never a veto, so the spec model is not silently forked in code.

Phase E (docs/phase-e/00) then measured ranking quality directly. Findings:

- Title-level seniority ("Senior Python Engineer") was fixed *inside* existing
  semantics: experience raw ×0.25 for student/fresher frames when the title
  carries a seniority word (spec §2 defines the dimension as level/function
  alignment). Deterministic P@3 0.667 → 1.000, both engines.
- Description-level floors ("5+ years of required experience", r-015) still
  score on skill presence alone (35, tied with relevant items).
- Degree has no representation: `Candidate` carries no degree field, and
  `framework/scoring.json` gate semantics are frozen — a degree veto would
  need both a profile-schema addition and a scoring change.

## Decision under consideration

Keep seniority/degree out of the eligibility gates (ADR-0012), and address
them only as score evidence:

1. **Description-level seniority** — extend the experience proxy beyond title
   words (e.g. extract "N+ years" floors from the description and discount
   raw experience for student/fresher frames; never a FAIL). Requires care:
   "5+ years" inside negations/benefit copy ("team has 50+ years combined")
   must not discount — needs rubric-first eval cases before code.
2. **Degree** — only if a degree field is ever added to the profile schema
   (separate schema decision; wizard/`validate_profile_value` impact), treat
   degree mismatch as experience-dimension evidence. Until then, degree
   postings remain a documented false-accept class in the gates suite.

## Consequences

- Gates stay citizenship/clearance-only (ADR-0012 invariant intact).
- Ranking recall@k remains tie-limited at the top until (1) lands; measured,
  not hidden (Phase E known issue 1).
- No code change in this ADR; (1) is the recommended next increment, gated on
  new rubric-first eval items (negated/incidental "years" mentions) in both
  engines with a shared parity fixture.

## Alternatives rejected

- **Seniority/degree vetoes in gates**: contradicts ADR-0012's spec-wins
  decision; would fork `scoring.json` semantics without spec evidence.
- **LLM judgment for level fit**: violates the deterministic-core decision
  (decision #7); judgment dimensions already exist and are labelled.
