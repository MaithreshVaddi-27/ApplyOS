# Phase A — Evaluation Corpus Expansion & Provenance

> Discipline preserved from the original corpus: **labels by rubric, never by running the
> code under test.** `RUBRIC.md` Phase A extension was written before the new items were run.

## What was added (`applyos/evals/corpus/`)

| Suite | Before | After | New coverage |
|---|---|---|---|
| gates | 12 | 33 | Student frame (grad 2027, Hyderabad, stipend floor ₹15,000): below/at/above/unstated stipend, "3 p.m." non-stipend. Batch: inclusive range, exclusive-other, incidental years. Negations: no-bond, citizenship-not-required, German-a-plus. Variants: citizens-only, security clearance, Hindi-fluent, Bangalore alias, null location (fail-closed), empty-description abstention. Misleading CTC (headline vs fixed), rupee CTC. Seniority + degree want-rejects (ADR-0012 measured false-accepts). |
| dedupe | 8 | 12 | http/https scheme variant, utm+fragment combined, different `?jobId=` (distinct), repost-new-ID (distinct; repost detection documented gap). |
| ranking | 6 | 9 | Fresher-Hyderabad, student-stipend-text, fresher-Bengaluru-react items (stability suite unchanged in method). |
| documents | 3 | 5 | Ungrounded fresher internship metric; claim-absent + gap-not-preserved + budget-miss manifest. |
| Shared fixture | 6 key cases | 7 | `tests/fixtures/parity/dedupe_cases.json`: scheme-stripped expected keys + `scheme-variant-same-key` case (pins both engines). |

Provenance: all items synthetic/redacted (`redacted.example`), `labelMethod: rule`,
`labelledBy: maintainer`, `captured: 2026-12-11`, rationale per item. No real posting text,
no fabricated ground truth — labels follow the extended rubric text in
`applyos/evals/corpus/RUBRIC.md` (Phase A extension section: abstention, negation,
incidental years, fail-closed location, fixed-component CTC, repost-distinct).

## Formatting note

`gates.json`/`ranking.json` re-emitted in the corpus's original compact style to keep the
diff reviewable; `dedupe.json`/`documents.json` normalised to 2-space JSON (semantic
content of pre-existing items unchanged — verified by identical pre-fix metrics on the
original 12/8/3/6 subsets via the first expanded run's per-item probe).

## Corpus hash

`e7382f1dbfb2bf33` → `2b406166fa6fb75c` (manifest + 4 suite files, LF-normalised).
Baseline regenerated with `bun run apps/cli/src/cli.ts eval --update-baseline`;
`measured: 2026-12-11` now stamped by the tool itself.
