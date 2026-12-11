# Phase D — Grounded Packs, ATS Validation, Fallback

## Changes

1. **ATS check now requires the email literal** in the PDF text layer
   (`verify_pdf_ats(pdf, name, email)`): previously name+length only, so a
   garbled contact line passed. Reason strings name the missing piece.
2. **Manifest ATS facts describe the real PDF** when compiled: `ats.extractable/
   chars` patched from the actual pdftotext check instead of Markdown length.
3. **Markdown fallback unchanged and re-verified**: pack files are written before
   compile; compile failure/no-engine carries `compileNote` (Phase B) with the
   Markdown pack as deliverable. Cover mode untouched (opt-in, spec layer).

## Validation evidence (E2E, imported profile → apply → compile)

- Manifest `ungrounded == []`; with a wizard-completed sourced bullet, claims =
  `[{text: "Built a Python report tool", source: "profile.json#experience", grounded: true}]`.
- ATS: `extractable=true, chars=192`, candidate email present in extracted PDF text.
- Imported-only profile (no experience bullets): claims empty, highlights note
  "(No matching bullets in profile)" — honest thin pack, nothing invented.
  Completing experience via wizard/flags is the documented next step.

## Known limits

- Claim grounding is source-presence (`source` non-empty), not semantic entailment
  of bullet text vs source section (pre-existing; TS manifest has the same boundary).
- ATS check remains literal-presence (name+email+length), not full ATS simulation —
  no keyword-stuffing claims are made; gaps stay visible in pack `gaps`.
- PDF import does not populate experience (see `00_…`) — pack richness depends on
  the user completing the profile; the import report says so at import time.
