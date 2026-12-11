# Labelling rubric — committed before any label was assigned

This rubric was written on 2026-11-26, before the corpus items below were labelled. It is the rule
source for every `labelMethod: "rule"` label in the corpus. A `manual` or `candidate` label may
disagree with it; that disagreement is recorded in `rationale`, never smoothed away.

## Candidate frame (the reference profile for these labels)

- Stage: `fresher` (graduated 2026; 0–2 years' experience).
- Targets: backend/software roles in India or remote; skills Python, SQL, React.
- Deal-breakers: requires 5+ years, requires citizenship/residency the candidate does not hold,
  requires an on-site location outside the accepted set, or requires a working language other than
  English (the framework is English-only).
- Accepts: a stale posting **with a flag** (it is still visible to the human); a bond or low CTC
  **with a flag** (information, not a veto).

## Labels

| Label | Rule |
|---|---|
| `keep` | A role the candidate would want to see: within skill reach, no hard deal-breaker. |
| `keep_with_flag` | Worth seeing, but one informational condition applies (stale, bond, low CTC, notice period, timezone). The flag must name that condition. |
| `reject` | Hard deal-breaker: seniority far beyond the candidate, a citizenship/residency requirement, or an unaccepted location. |

A label is **never** derived by running gates over the item. The gates are what the evaluation
measures; using them to label would make the score trivially perfect and prove nothing. Labels come
from this rubric applied to the redacted text by a maintainer with the frame above.

## Dedupe pairs

- `duplicate` — the same requisition: tracking parameters, trailing slash or fragment differ; or the
  posting is a multi-city spread of one requisition ID at one company.
- `distinct` — different requisitions: a shared numeric ID at **different companies**, different
  IDs at the same company, a date-shaped path segment that looks ID-like but is not, or a
  hex-looking **word inside a slug** (`facade-engineering`, `facade-experience`) that shares a run
  of letters with a sibling posting but is not a requisition ID.

## Documents

- A claim is `grounded` if its `source` names a profile section that actually contains the fact.
- `ungrounded` in a delivered manifest must be empty.
- A page budget is `compliant` when actual pages equal required pages.

## Ranking

- Two runs of the same deterministic scorer over the same postings and profile must produce the same
  score (σ = 0) and the same order (Spearman ρ = 1). A perturbation of the **order of input rows**
  must not change either — that is the stability property under test.

## Phase A extension (2026-12-11) — Indian fresher/student frames

Written before the Phase A items below were run. Labels still come from this rubric applied to the
redacted text, never from gate output. New candidate frames, recorded per item in `candidate`:

- Student frame: `stage: student`, `gradYear: 2027`, `locations: [Hyderabad]`, `stipendFloor: 15000`.
- Fresher frame unchanged unless the item says otherwise.

### Hard gates vs. relevance (labels)

- `reject` remains "would not want to see". Two reject classes are labelled separately in
  `rationale` because the gate model treats them differently **by design** (ADR-0012):
  seniority/experience floors and degree restrictions have no gate; they are score-dimension
  evidence. A gate PASS on those items is a *measured* false accept of the want-to-see label,
  recorded as such — it is not smoothed into `keep`.
- Explicit negation is not a requirement: "No service bond", "Citizenship is not required",
  "German is a plus" label `keep` with no flag. A flag/veto raised on negated text is a defect.
- Citizenship/restriction wording variants ("Only Indian citizens may apply", "security
  clearance required") label `reject`: the rubric reads meaning, not one phrasing.
- A posting whose source states **no location** labels `reject`: unstated location fails closed
  rather than guessing a city the candidate may not accept. (Recorded default; revisit if
  portal location-null rates prove high.)
- An empty description labels `keep` with no flags: text gates abstain ("not evaluated") when
  there is no text to read; abstention is not a pass claim and must not raise flags.
- Years without a batch word nearby ("founded in 2019", "rewritten in 2020") are incidental
  prose, not batch restrictions: `keep`.
- Stipend: below the student floor labels `reject` (FAIL gate); unstated stipend labels
  `keep_with_flag: stipend`. A time expression ("interviews at 3 p.m.") is not a stipend.
- CTC: the **fixed** component governs the label. "12 LPA (3 LPA fixed, rest variable)" with a
  12 LPA floor labels `keep_with_flag: compensation`. Rupee-denominated CTC ("₹8,00,000 per
  annum") is compared after conversion to lakhs.

### Phase E extension (2026-12-11) — relevance labels for ranking quality

Written before the Phase E items were run. `labels.relevant` (ranking suite):
`true` iff **all** hold for the item's candidate frame — (a) level appropriate
(fresher/student roles: entry/junior/graduate/intern titles and no seniority
floor far beyond the frame), (b) a majority of the candidate's listed skills are
named in title+description, (c) location in the accepted set (or remote accepted).
Seniority/degree want-rejects from the gates rubric remain `relevant: false` here
even though gates pass them by ADR-0012 design — this suite measures *ranking*
quality (score ordering), the gates suite measures *veto* behaviour. Precision@k /
recall@k are computed on the deterministic score (no judgment input): ranking
quality must be measurable without an agent.

### Dedupe additions

- Scheme-only difference (`http` vs `https`, same host/path): `duplicate`.
- Tracking parameters **and** fragment together: `duplicate`.
- A different `?jobId=` value is a different requisition: `distinct`, even at one company.
- Same company/title/location reposted under a new ID weeks later: `distinct` for dedupe
  (repost detection is a separate, not-yet-built concern — recorded, not merged).
