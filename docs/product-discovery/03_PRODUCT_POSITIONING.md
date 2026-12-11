# 03 — Product Positioning

## Recommended positioning (from interview decisions, `10_DECISION_LOG.md`)

> **ApplyOS is the eligibility-verified job-search pipeline for Indian tech freshers and
> students: it discovers roles, proves you're actually eligible from the live posting,
> explains the fit with quoted evidence, and produces a grounded, ATS-verified application
> pack — local-first, free, human-submits, usable standalone or through any coding agent.**

This narrows the README's current "local-first job search automation" (true but generic)
to the differentiator competitors demonstrably don't own: deterministic eligibility
verification against the live posting + India stage gates + verified documents.

## Evaluation of candidate identities (scored against decided constraints)

| Identity | Pain | Differentiation | Feasibility (8GB solo) | Verdict |
|---|---|---|---|---|
| Eligibility-verified matching | High (problem #1) | High — gates exist, verification missing everywhere | High — fetch+rules, no LLM | **P0 core** |
| Opportunity intelligence (discovery) | Med | Low — career-ops 55+ providers | Med | Supporting, not headline |
| Candidate/career intelligence | Med | Med | Med | P2 (upskill frozen) |
| Resume/application intelligence | High | Med — LaTeX manifest is real | Done mostly | Pillar, not positioning |
| Application automation (autofill) | High | Med — OfferOS ahead | Low (browser surface) | Reject v1 (decided: drafts only) |
| Interview prep intelligence | Med | Low | Done, freeze | Maintain |
| Agent career OS (everything) | Diluted | Low | Low | **Reject as positioning** — it's the sprawl that caused triple-engine cost |
| Outcome intelligence | Med-High | Med — OfferOS first | Med (data exists: tracker/patterns/questions) | P1, sequenced after P0 |

## Core pillars

1. **Verified profile** — guided setup wizard (non-dev) + agent `/setup`; markdown stays source of truth, JSON twin derived.
2. **Trustworthy discovery** — existing portal set frozen; dedupe; freshness.
3. **Eligibility verification** — fetch live posting for top-N, deterministic gate re-check, liveness open/closed/could-not-tell surfaced in shortlist.
4. **Explainable ranking** — canonical 9 gates + 4 dimensions; judgment dimensions labelled when unevaluated, never silently zero-inflated in UI copy.
5. **Grounded documents** — claim-traced pack, manifest vs PDF text layer; Markdown/HTML fallback pack for non-LaTeX users.
6. **Outcome learning** (P1) — tracker + patterns + question-memory → "what's stuck and why", within existing surfaces.

## Non-goals (explicit)

Hosted service/accounts/telemetry; auto-submit or email sending; browser autofill in v1;
multi-language documents; global-everything parity with career-ops; new commands/portals
during v1 (freeze-surface decision).
