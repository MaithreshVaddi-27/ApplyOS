# Phase D — Regression Results & Known Issues

## Gate verdict: **PASS** (next phase awaits approval)

## Regression (post-change)

| Suite | Result |
|---|---|
| Rust workspace | **57 pass / 0 fail** (53 Phase C + 3 parser + 1 cli) |
| Clippy cli/core/docgen | clean |
| Python | 691 OK (1 skipped) |
| Parity / security / links guards | OK |
| TS | untouched src (Phase C targeted 232 pass stands; no TS changes in D) |

## E2E (7/7 + grounded-claim spot check)

Synthetic PDF import field-exact, skills P/R 1.0, placeholder rejected, missing
pdftotext actionable, pack grounded (`ungrounded=[]`), ATS email present.
See `00_…`/`01_…` for numbers.

## Changed files

`crates/cli/src/wizard.rs` (parser + 3 tests), `crates/cli/src/main.rs`
(`--from-resume` wiring, required-field guard, ATS email arg, manifest patch),
`crates/core/src/scoring.rs` + `lib.rs` (lexicon made pub for reuse),
`crates/docgen/src/lib.rs` (ATS email check). Docs `docs/phase-d/`.
No commits.

## Known issues / risks

1. **Single-fixture accuracy**: P/R 1.0 is one synthetic resume + unit texts.
   Real-world layout variance (multi-column, tables, scans/images) will lower
   recall — by design it degrades to "not extracted", never to fabrication.
   Scanned-image PDFs yield no text → extraction error path (pdftotext exits ok
   with empty text → name/email missing error). OCR is out of scope.
2. **Skill lexicon false positives**: standalone prose "go"/"spring"/"react"
   (verb/noun collisions) can import as skills — mitigated only by the printed
   review report. Same presence rule the ranker uses; documented.
3. **Phone shapes**: non-Indian numbers and landlines with STD codes may be
   missed or misread; first-match wins with a multiple-found note.
4. **Name heuristics** can pick a location/objective line on unusual layouts;
   placeholder/template guard covers the shipped stock example.
5. **Manifest grounding ≠ entailment** (pre-existing boundary, unchanged).

## Deviations
None. No new commands (one additive flag), no portals, no schema change, cover opt-in preserved.
