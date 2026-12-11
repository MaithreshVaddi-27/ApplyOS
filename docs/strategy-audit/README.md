# Strategy Audit Pack (2026-12-10/11)

This folder is the dated evidence pack behind the approved target
architecture ([`11_TARGET_ARCHITECTURE.md`](11_TARGET_ARCHITECTURE.md),
[`12_PRODUCT_SPECIFICATION.md`](12_PRODUCT_SPECIFICATION.md), ADR-0012) and
the Phase 0/1, differentiator, security, and leftover work that followed.
It is a **record**, not a live backlog: numeric baselines in the earlier
files are superseded by [`17_FINAL_PRODUCT_AUDIT.md`](17_FINAL_PRODUCT_AUDIT.md)
and the addenda of 2026-12-11 in `09`, `14_SECURITY_REAUDIT.md`, `16`, and
`17`. The live status ledgers are
[`../IMPLEMENTATION_STATUS.md`](../IMPLEMENTATION_STATUS.md),
[`../FEATURE_MATRIX.md`](../FEATURE_MATRIX.md), and
[`../OPEN_QUESTIONS.md`](../OPEN_QUESTIONS.md).

## Reading order

| # | Document | What it is | Status |
|---|---|---|---|
| 00 | [Executive summary](00_EXECUTIVE_SUMMARY.md) | One-page verdict and findings F1–F9 | Snapshot (2026-12-10 baselines) |
| 01 | [Architecture audit](01_ARCHITECTURE_AUDIT.md) | Layer-by-layer findings A1–A7 | Snapshot |
| 02 | [Competitive analysis](02_COMPETITIVE_ANALYSIS.md) | ApplyOS vs career-ops / ai-job-search / OfferOS | Snapshot; see `FEATURE_MATRIX.md` for the current matrix |
| 03 | [Security & privacy audit](03_SECURITY_PRIVACY_AUDIT.md) | Threat model and S1–S3 classes | Snapshot |
| 04 | [Performance optimization](04_PERFORMANCE_OPTIMIZATION.md) | P1–P5 optimization candidates | Snapshot; several items landed in Phase 0/1 |
| 05 | [Product roadmap](05_PRODUCT_ROADMAP.md) | Phase 0–3 roadmap | Superseded in part by §11/§12 approvals |
| 06 | [Technical debt](06_TECHNICAL_DEBT.md) | Debt register D1–D8 | Snapshot |
| 07 | [Implementation plan](07_IMPLEMENTATION_PLAN.md) | Packet order and gates | Executed for Phase 0/1 |
| 08 | [Resource inventory](08_RESOURCE_INVENTORY.md) | Skills/agents/tools actually available | Snapshot (counts superseded) |
| 09 | [Status & decisions](09_STATUS_AND_DECISIONS.md) | Decision log and blockers | Maintained (addendum 2026-12-11) |
| 10 | [Open questions](10_OPEN_QUESTIONS.md) | Q-A…Q-L maintainer questions | D-A12 confirmation still open |
| 11 | [Target architecture](11_TARGET_ARCHITECTURE.md) | Approved target (D-A1…D-A13) | Approved 2026-12-10 |
| 12 | [Product specification](12_PRODUCT_SPECIFICATION.md) | Approved product spec | Approved 2026-12-10 |
| 13 | [Implementation log](13_IMPLEMENTATION_LOG.md) | Phase 0/1 evidence and test counts | Maintained record |
| 14a | [Differentiator evaluation](14_DIFFERENTIATOR_EVALUATION.md) | Ashby/Eightfold/Salesforce closure, release workflow, cover mode | Implemented 2026-12-11 |
| 14b | [Security re-audit](14_SECURITY_REAUDIT.md) | Adversarial probes S1–S7 and fixes | S4/S6/integrity resolved 2026-12-11 |
| 15 | [Performance re-audit](15_PERFORMANCE_REAUDIT.md) | Re-measured budgets | Snapshot (2026-12-11 measurements) |
| 16 | [Release readiness](16_RELEASE_READINESS.md) | NOT READY verdict and pre-tag checklist | Maintained (addendum 2026-12-11) |
| 17 | [Final product audit](17_FINAL_PRODUCT_AUDIT.md) | End-to-end verdict and milestones | Maintained (addendum 2026-12-11) |

## What remains open (as of 2026-12-11)

1. **First release tag** — `.github/workflows/release.yml` is wired but
   unexecuted; remote CI on `main` is green, including all three
   `binary-smoke` legs, and the bookworm TeX leg completed successfully
   via `workflow_dispatch` (run 48728559232 on `107097d`).
2. **D-A12 refusal-list confirmation** — applied at its §11 default,
   awaiting explicit maintainer confirmation.
3. **Eval corpus growth (D-A13)** — needs maintainer labelling; deliberately
   not automatable.
4. **Bookworm TeX leg cadence** — verified by dispatch on 2026-12-11; on
   pushes it remains schedule/dispatch-only by design (skipped, not failed).

Everything else in this pack is either implemented with regression tests
(see `13_IMPLEMENTATION_LOG.md`) or closed by the 2026-12-11 addenda.
