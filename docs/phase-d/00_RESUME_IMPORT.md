# Phase D — Resume Import (feasibility, privacy, accuracy)

## Feasibility verdict

Local `pdftotext` (Poppler) extraction is feasible and consistent with existing
code (ATS verification already shells out to the same binary). No new dependency,
no network: the PDF is read on-machine only and never copied/uploaded.

## What `setup --from-resume <pdf>` does (`crates/cli/src/wizard.rs`)

Conservative parser — precision first, missing beats wrong:

| Field | Rule | Evidence standard |
|---|---|---|
| email | First plausible token (bracketed/placeholder-like rejected); multiples reported, first used | Token shape |
| phone | Indian mobile shapes only (10-digit 6–9 start, or 91/0-prefixed) | Digit-shape validation |
| name | First plausible line in first 8 lines (no digits/brackets/separators/header words) | Line heuristics |
| graduation year | Keyword-bearing lines only; single year, or degree-line range end (span ≤6); multiple distinct years → ambiguous, none imported | Line evidence quoted in report |
| skills | Core tech lexicon word-boundary presence (same rule as ranker JD skills); printed for review | Token presence in text |
| education / experience / location / stage | **Not extracted** — printed as such; add via wizard/flags | — |

Flags still override/fill any field; result passes the same schema validation
before write. Missing name/email after import+flags ⇒ actionable error, nothing
written. Missing pdftotext ⇒ error naming Poppler install and the JSON alternative.

## Privacy

Extraction is local; output is the existing local `profile.json`. The import
report prints only field values + one evidence line for grad year — not the
resume body. No telemetry exists anywhere in the pipeline.

## Measured accuracy (synthetic ground truth, 2026-12-11)

Hand-built PDF (Asha Rao fixture) imported end-to-end:

- name/email/phone/gradYear: **exact match (4/4)**
- skills: precision **1.0**, recall **1.0** vs the 5 ground-truth skills
  (Python, SQL, React, Docker, Kubernetes); "Going" correctly yields no Go claim
- experience/education: correctly **empty** (not extracted, by design)
- Stock template PDF (`resume_example.pdf`): correctly **rejected** (no profile written)
- Parser unit tests additionally pin: ambiguous grad years, incidental founding
  years ignored, placeholder rejection.

Limits: single synthetic fixture + unit texts. Layout-heavy/multi-column resumes
pdftotext reshuffles may degrade name/grad-year detection (fails to None, never
to a guess). Skills recall is lexicon-bounded by design.
