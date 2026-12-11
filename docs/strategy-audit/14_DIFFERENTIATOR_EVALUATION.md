# 14 — Differentiator Evaluation (2026-12-11)

> Method: for each candidate area, the user problem is taken from code/docs
> evidence in this repo (not competitor marketing), the competitor gap from
> §02 (fetched 2026-12-10), and a feature is built only if it is already an
> approved priority (§12 F-items / Q-decisions) with a smallest-complete
> implementation reusing existing modules. "Defer" below is a decision with a
> reason, not an omission.

## Summary of verdicts

| # | Area | Verdict | Slice |
|---|---|---|---|
| 1 | Candidate intelligence & evidence-backed profiles | Defer (spec-owned) | Existing `/setup`, `/expand`, `/upskill` specs; no engine gap demonstrated |
| 2 | Explainable matching & calibrated ranking | Ship the measurable part | ADR-0012 + patterns-by-fit-band (Phase 1); corpus growth blocked on labelling (D-A13) |
| 3 | Adaptive discovery & market intelligence | Ship reliability + distribution | F-3.4 parser closure (3 boards, 1 bug fixed) + F-2.1/F-2.2 binary releases & CI smoke |
| 4 | Application orchestration with human approval | Already safe by construction | Engine packs are stdout-only; answer pack (Phase 1.1) is the approval surface |
| 5 | Resume/document versioning & provenance | Ship provenance hash | `contentSha256` in every manifest (this round); diff-workbench rejected as checklist-chasing |
| 6 | Interview preparation & outcome intelligence | Defer (spec exists) | `/interview` spec + Rust prep exist; outcome intelligence shipped Phase 1.4 |
| 7 | Workflow observability & analytics | Ship via existing surfaces | `snapshot`, `patterns`, `questions`, eval runner; no dashboard without usage evidence (F-3.5) |
| — | Cover letters (Q-C approved) | Ship, default-off | Engine `--cover` from traced bullets + governed 1-page template on both TeX legs |

## 1. Candidate intelligence and evidence-backed profiles

- **User problem:** a profile built once goes stale; gaps (skills the market
  asks for that the profile lacks) are invisible until `/upskill` is run by
  hand. Evidence (this repo): `keywordGaps` already computes covered/missing
  per posting; `/expand` and `/upskill` specs consume ranked pools.
- **Competitor gap:** career-ops archetypes and OfferOS résumé rules infer
  fit from the CV alone; neither maintains a gap ledger. ApplyOS's
  ClaimTrace/manifest already is the evidence ledger — the advantage exists.
- **Design/deferral:** no new engine surface. The gap ledger is surfaced at
  pack time (`gaps[]` in every pack/manifest) and patterns-by-fit-band
  (Phase 1.4) shows which fit bands actually advance. Building an adaptive
  profile rewriter would cross the "never fabricate" line that defines the
  product (§11 principle 1) — rejected.
- **Security:** profile files are personal state; all processing stays local,
  gitignored (CI-guarded). Success criterion: gaps visible in 100% of packs
  (asserted by pack tests), zero invented claims (manifest `ungrounded`
  empty gates delivery).

## 2. Explainable job matching and calibrated ranking

- **User problem:** scores users cannot audit get ignored or mis-trusted;
  uncalibrated bands waste applications. Evidence: pre-ADR-0012 the engines
  renormalized scores differently per carrier (fixed Phase 0).
- **Competitor gap:** career-ops weight-provenance labels are model-judged
  (an "estimate" can reach mid-band by assertion); OfferOS fit is a badge.
  ApplyOS publishes arithmetic and pins it across Markdown/Python/TS/Rust.
- **Shipped:** ADR-0012 semantics; `patterns` byFitBand now measures whether
  70+ actually advances more than 40–69 in the user's own tracker — the only
  honest calibration available locally. **Blocked remainder:** eval corpus
  growth (gates n≥60, documents n≥20) needs maintainer labelling (D-A13);
  generating labels from the code under test would corrupt the baseline.
- **Security:** judgments are versioned files, validated loudly; no model
  output enters arithmetic unquoted. Success: cross-carrier agreement 100%
  on shared cases (`spec_parity` 0 diffs); gate false-reject 0.0000 held.

## 3. Adaptive job discovery and market intelligence

- **User problem (evidence):** three shipped boards (Ashby, Eightfold,
  Salesforce) had **no parser tests at all** — a shape change would silently
  return zero rows, indistinguishable from "no jobs". Seeded-company breadth
  is 7 vs career-ops' 180+, but untested breadth is worse than none.
- **Competitor gap:** career-ops wins on sheer module count; OfferOS wins on
  form-platform adapters (rejected: browser surface, §11 non-goals).
- **Shipped (F-3.4):** hand-authored fixtures + contract suites for all
  three parsers (48 tests). The suite immediately caught a real defect —
  Salesforce `detail` never threw `not-found` for unknown refs (any id
  fabricated a row); fixed in `salesforce.ts` (404 ⇒ `not-found`,
  429/5xx ⇒ retryable `http`).
- **Shipped (F-2.1/F-2.2):** `.github/workflows/release.yml` (tag-gated,
  3-OS builds, per-asset SHA-256 + verified combined `SHA256SUMS`, uploads
  via `gh` only — zero new third-party actions) and a `binary-smoke` CI job
  running `scripts/hybrid-smoke.sh` (empty-dir, Bun/Python off PATH).
  Local proof: smoke PASS; packaging round-trip `shasum -c` OK.
- **Security:** release workflow is the only one with `contents: write`,
  scoped to its file; tag-gated by a maintainer act; actions remain
  SHA-pinned checkout only. Regression-guarded by
  `tests/test_release_workflow.py`.
- **Deferred:** seeded-company breadth (F-3.2) stays contribution-driven via
  `/add-portal` (contract-tested boards only); Windows smoke twin needs a
  PowerShell port of `hybrid-smoke.sh` (no pwsh on the dev machine to verify
  against — documented follow-up, not guessed).

## 4. Reliable application orchestration with human approval

- **User problem:** automation that submits the wrong thing, or drafts
  answers nobody verified. Evidence: engine apply is stdout-only (packs),
  spec `/apply` is drafter→reviewer with a mandatory verification checklist.
- **Competitor gap:** OfferOS fills real forms (never submits, but the fill
  is the risk); career-ops fills then stops. ApplyOS answer pack (Phase 1.1)
  is the same trust point — verbatim-quote verification + pre-model refusals
  — with no browser, no key storage, nothing to submit *to*.
- **Verdict:** no new orchestration. Success criterion already measured:
  fabricated-quote fixture rejection 100%, zero submit/send call sites
  (grep-verified, §13).

## 5. Resume/document versioning and provenance

- **User problem (evidence):** two packs for the same company/role are
  indistinguishable after the fact — the manifest records claims but not
  *which rendering* they came from; archive write-once ("copied, never
  moved") means a re-draft silently supersedes without a fingerprint.
- **Competitor gap:** OfferOS has a versions/diffs workbench (its web UI's
  strength). Copying a diff UI is checklist-chasing; the underlying need —
  "is this the same document I reviewed?" — is a hash.
- **Shipped:** `contentSha256` (SHA-256 of the exact pack markdown) in every
  `DocumentManifest`, additive (verified `tools/verify_pdf.py --manifest`
  ignores unknown fields); cover manifests hash the letter, so resume vs
  cover provenance never collide. Tests: stable for identical markdown,
  changes on any byte change, distinct resume/cover hashes.
- **Security:** hash only, no content leaves the machine. Success: every
  delivered manifest carries a verifiable fingerprint; tamper-evident
  without a server.

## 6. Interview preparation and application outcome intelligence

- **User problem:** prep from memory contradicts the submitted CV.
- **Existing:** `/interview` spec builds prep from the archive only;
  Rust `build_interview_prep`/`upskill` exist. TS engine has no `interview`
  command — a parity gap, but the spec path is the primary workflow and no
  failure evidence demanded an engine port this round.
- **Shipped outcome intelligence (Phase 1.4):** per-gate/portal advance
  rates with n + small-n caveats. **Deferred:** engine `interview` parity
  (Phase 3 candidate if usage shows spec-path friction).

## 7. Workflow observability and actionable analytics

- **Existing surfaces:** `applyos snapshot` (stable JSON of tracker state),
  `patterns`, `questions`, eval runner with committed baseline, doctor.
- **Competitor gap:** career-ops' Go TUI (10 tabs) and OfferOS's web
  dashboard are real, but §12 F-3.5 already decided: dashboard parity only
  on usage evidence. HTML report is self-contained/offline by design.
- **Verdict:** no new UI. If analytics are wanted, they ride the existing
  JSON surfaces (`snapshot`/`patterns --format json`) — composable by any
  consumer without ApplyOS owning a port.

## Cover letters (approved Q-C, shipped default-off)

- **User problem:** experienced/global-remote applications often expect one;
  Indian mass-recruiter applications are harmed by plausible-but-empty ones
  (the original removal reason, `9eefe04`). Both benchmarks ship them.
- **Shipped:** engine `--cover` (letter quotes traced bullets verbatim,
  fails closed when no bullet traces, cover manifest with 1-page budget +
  own hash) + governed template `templates/cv-stock/cover_example.tex`
  compiled on **both** CI LaTeX legs (exact 1 page asserted on the template
  repo) + `/apply` spec gate (off for student/fresher & India-mass unless
  asked; tracker `cover_letter_file` reused only when produced).
- **Tests:** default-off asserted in docgen + apply suites; template
  compiles to exactly 1 page locally (lualatex + `verify_pdf.py --pages 1`);
  CI wiring count-guarded in `tests/test_release_workflow.py`.
- **Residual risk:** bookworm-leg (TeX Live 2022) compile is CI-only until
  the weekly/dispatch run — the template uses only `article`+`geometry`+
  `hyperref` basics to minimise that risk, but it is unverified here.

## Risks / open items carried forward

1. Release workflow has never executed (no tag pushed — by design; publishing
   is the maintainer's act). YAML validated locally; first tag is the test.
2. ~~Windows binary-smoke twin outstanding~~ — `scripts/hybrid-smoke.ps1`
   written 2026-12-11 and passing on the `windows-latest` CI leg
   (run on `93a9a44` after the `--offline` fix); the release workflow's own
   first execution is still pending the first tag.
3. Eval-corpus growth (D-A13) still needs maintainer labelling labour.
4. D-A12 refusal list still awaits explicit maintainer confirmation
   (§13 risks). D-A4 (Rust robots) is closed — gate implemented 2026-12-11.
