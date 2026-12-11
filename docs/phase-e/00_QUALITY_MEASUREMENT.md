# Phase E — Ranking & Evaluation Quality

## New measurement (deterministic, judgment-free)

Ranking suite extended from stability-only to relevance quality: 18 labelled items
(RUBRIC Phase E extension written before running; 11 relevant / 7 not) scored by the
deterministic core with **no judgment input**, in both engines.

| Metric | Before (measured) | After senior-title discount |
|---|---|---|
| precision@3 | 0.667 | **1.000** |
| recall@3 | 0.182 | **0.273** |
| precision@5 | 0.800 | 0.800 |
| recall@5 | 0.364 | 0.364 |
| abstentionRate | 1.000 | 1.000 (every item lacks behavioral/career without judgment — honest ceiling, not a defect) |
| Stability (spearman/topK/bandChurn/σ) | perfect | perfect (unchanged) |

Pre-fix defect pinpointed by the labels: `r-011` "Senior Python Engineer" (irrelevant
for a fresher) scored 45, rank #2. Post-fix: 38, rank #4. P@5 unchanged because the
discounted 38 ties with a relevant student item at the boundary — documented tie
clustering, not hidden.

## Seniority (ADR-0012 investigation)

- **Implemented (inside existing semantics):** title-level discount — student/fresher
  frames discount experience raw ×0.25 when the title carries a seniority word
  (senior/principal/staff/lead/manager/architect/director/sr). Spec §2 defines the
  experience dimension as level/function alignment, so this strengthens the existing
  proxy without adding a gate. Experienced stage unaffected (unit-pinned).
  TS + Rust mirrored; shared `score_cases.json` p5 pins the exact score (13).
- **Residual (measured, accepted):** description-level floors ("5+ years required",
  r-015) still score on skills alone (35, tied with relevant items). Fixing that needs
  candidate experience-years semantics — a dimension redesign, out of Phase E scope.
- **Degree:** no `Candidate.degree` exists; degree-restricted postings remain
  score-evidence gaps (gates-suite FAR contributor since Phase A). Adding a degree
  gate would fork `scoring.json` (frozen) — recorded trade-off, needs its own ADR.

## Explanations: verified / inferred / unevaluated

Every dimension row now carries `source`:
- `deterministic` — technical/experience from quoted posting text;
- `judgment` — behavioral/career supplied by an agent (never presented as deterministic);
- `none` — not evaluated (empty evidence overrides even judgment inputs).
Pinned by shared `explain_cases.json` case + unit tests in both engines.

## Cross-engine consistency

Rust relevance mirror test computes P@3/R@3/P@5/R@5 over the same corpus file and
asserts the TS values exactly — passing. Score/explain parity fixtures extended
(p5 senior case; judgment-source case); spec_parity still 0 differences.
