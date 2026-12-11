# ADR-0013 Evaluation — Seniority/Degree as Score Evidence

ADR: `docs/architecture/adr/0013-seniority-degree-evidence.md` (status: proposed).
**`framework/scoring.json` was not modified.** No engine code was changed for
this evaluation; the proposal was simulated arithmetically on top of real
scorer output (canonical TS `scorePosting`, `@applyos/matching`; Rust mirrors
it under parity fixtures).

## 1. Rubric (fixed before measuring)

Fresher frame = 0–2 years. Proposal under test: for student/fresher frames,
if a description sentence states a **required** floor ≥ 3 years
(requirement words *required/minimum/at least/mandatory/must* in the same
sentence; excludes negations, `preferred`, ranges with floor ≤ 2, and
incidental mentions — *combined*, founding/team history, *years ago*),
discount experience raw by the existing single ×0.25 factor (never
compounded with the senior-title discount; expected maximum delta
fresher −7.5 pts, student −5.6 pts when the dimension is scored at all).

## 2. Rubric-first cases — current vs proposed (measured)

| Case | Rubric expectation | Current (fresher unless noted) | Proposed | Extractor |
|---|---|---|---|---|
| A1 floor 5+, no skill in title | discount | 35 Weak, exp **not evaluated** (raw 0) | 35 (Δ0) | discount |
| A2 floor 5+, skill in title | discount | 45 Moderate, exp raw .5 | 38 Weak (Δ−7) | discount |
| A3 "50+ years combined" team copy | none | 45 | 45 | none ✓ |
| A4 "No 5+ years requirement" | none | 45 | 45 | none ✓ |
| A5 "5+ years preferred…" | none | 45 | 45 | none ✓ |
| A6 range "2–5 years required" | none (floor 2) | 45 | 45 | none ✓ |
| A7 "At least 3 years required" | discount | 45 | 38 (Δ−7) | discount |
| A8 senior title + floor | none extra (no compounding) | 38 (title ×0.25 today) | 38 | floor seen, already discounted |
| A9 "B.Tech graduates only" | none (no degree field) | 28 Poor, gates pass | 28 | n/a |
| A10 "B.Tech or equivalent" | none | 28 Poor | 28 | n/a |
| A11 student, floor 4+ | discount | 38 Weak (w .15) | 32 (Δ−6) | discount |
| A12 experienced frame, floor 5+ | none | 43 | 43 | n/a ✓ |
| A13 "Founded 2019… 7 years" | none | 45 | 45 | none ✓ |
| A14 "4+ years (mandatory)" | none→discount | 45 | 38 (Δ−7) | discount |

Committed corpus spot-checks (fresher frame, `keep=false` want-rejects):
g-002 (Principal, 8+ yrs) 35→35 — floor missed (no requirement word in its
sentence) **and** exp unevaluated; g-032 (Staff, 6+) 35→35 — floor detected
but exp unevaluated; g-033 (B.Tech only) 18→18. Keep-true controls unchanged.

## 3. Findings

- **Gate false-accepts/rejects: unchanged by construction.** The proposal is
  score-only; gates stay citizenship/clearance-only (ADR-0012). Corpus gates
  FRR remains 0; FAR remains > 0 for g-002/g-032/g-033 — measured, documented,
  by-design (eval suite asserts `falseAcceptRate > 0`).
- **Ranking impact on the committed ranking corpus: zero.** P@3 1.000→1.000,
  P@5 0.800→0.800, recall identical, zero score changes across 18 items.
  Relevant items carry no floors; senior items are already title-discounted
  or experience-unevaluated.
- **Effect exists only where experience is scored** (a candidate skill token
  in the title). A1/g-002/g-032 show the common fresher posting shape
  ("Backend Engineer", skills in body) gets Δ0 — the proposal cannot demote
  the typical seniority false-accept. It helps only A2/A7/A11/A14 shapes.
- **Explainability requirement (blocking for implementation):** today the
  experience evidence quote is the title. A floor discount must quote the
  floor sentence; subtler: applying it where exp is *not evaluated* must not
  flip the dimension to "scored" with raw 0 (that would erase the honest
  incomplete-score note). Simulate-then-implement rule: discount only an
  already-scored dimension, evidence = floor sentence (title kept in note).
- **Extractor brittleness (residual risk):** sentence-local requirement-word
  proximity (g-002 miss), cross-sentence negation ("Experience: 5+ years.
  Freshers may also apply." → false discount), bullet text without periods.
  Cost of a false discount is bounded (−7 pts, never a veto, user-visible).
- **Degree:** profile wizard *does* collect `education[].degree`
  (verified in walkthrough, `03_…`), but the scorer's `Candidate` ignores it
  and `scoring.json` has no degree semantics. A9/A10 land Poor Fit
  incidentally (unevaluated behavioral/career), not because degree is
  evaluated. Any degree handling needs a schema+scoring decision (ADR-0013 §2).

## 4. Recommendation

**IMPLEMENT proposal (1) after V1; REJECT/DEFER degree handling for V1.**
Not a V1 blocker: ship current semantics with the false-accept class
documented. Before coding (1): add the 14 cases above (or equivalent) to
`applyos/evals/corpus/` in **both** engines with a shared parity fixture,
implement in TS canonical + Rust mirror with floor-sentence evidence quoting
and the no-compounding/no-status-flip rules above, and re-run gates+ranking
baselines. Do not touch `scoring.json` weights/gates for this. Degree:
revisit only with an explicit profile-schema decision.

## Addendum — implemented

Proposal (1) landed in both engines (TS canonical `requiredYearsFloor` in
`score.ts`; Rust mirror in `scoring.rs`), single ×0.25 (no compounding),
floor sentence as evidence quote when it is the discount source, dimension
stays "not evaluated" when no skill is in the title. Rubric cases A1–A14
from §2 are now parity fixtures (`adr13 *` in
`tests/fixtures/parity/score_cases.json`, expected scores recorded from TS:
38/35/45/45/38/32/28 for the seven added cases) plus direct extractor unit
tests in both engines. All pre-existing parity cases unchanged. Degree
(item 2) remains deferred. ADR-0013 status updated to implemented.
