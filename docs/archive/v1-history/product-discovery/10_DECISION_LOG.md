# 10 — Decision Log (Product Discovery Interview, 2026-12-11)

> Confirmed decisions — do not re-ask. "Recommended" = the option marked recommended in the
> interview batch; deviations are the user's explicit picks over the recommendation.

| # | Question | Decision | Note |
|---|---|---|---|
| 1 | Primary user | India tech fresher/student | All stage weights/gates stay; experienced/global = supported, not headline |
| 2 | Market | India-first, global later | Global remote rows remain; no new global investment v1 |
| 3 | Core job | Eligibility-verified matching | Discovery/documents support it; post-apply is P1 |
| 4 | Automation | Human submits; agent drafts only | No autofill/submit/email in v1 |
| 5 | UX surface | Anyone: developers **and** non-developers/common users | Resolved via #9 guided CLI; dashboard is P2-on-evidence |
| 6 | Engine | Rust core, freeze TS | Ends triple maintenance; TS = reference fixtures |
| 7 | AI provider | No built-in LLM; agent supplies judgment | Deterministic engines; judgment labelled when absent |
| 8 | Beneficiary | All graduates/public; maintainer also uses it | Distribution quality matters; still free OSS (#12) |
| 9 | Non-dev path | Guided CLI, judgment optional-but-labelled | The bend that reconciles #5+#7 |
| 10 | Verification depth | Fetch page + deterministic checks (top-N) | Zero-token by design; LLM never verifies eligibility |
| 11 | V1 scope | Wedge-first (recommended), freeze rest | Interview/upskill/syncs maintained, no new features |
| 12 | Money | Free OSS, no paid tier | Sponsors/donations only; revisit on paying-demand evidence |
| 13 | Success metric | Accuracy metrics first | Eval corpus + liveness/gate accuracy gate releases; outcomes lagging |
| 14 | Platform | **All platforms equal (deviation)** | Via single Rust binary + existing 3-OS CI; no per-platform features. Cost accepted: Windows QA parity maintained in CI, not assumed |
| 15 | Tracking | **Invest in outcome intelligence (deviation)** | Sequenced P1 after P0 verification; existing surfaces only (#16) |
| 16 | Complexity | Freeze surface, deepen wedge | No new commands/portals in v1 |

## Tensions acknowledged (not hidden)

- #14 vs solo/8GB: equality achieved by binary+CI, not by testing every feature everywhere.
- #15 vs #16/#11: outcome intelligence invests *within* tracker/report/questions surfaces;
  any new surface reopens this log.
- #5 vs #7: non-devs get guided deterministic ranking; full judgment ranking needs an agent.
  Marketing copy must say so plainly.
