# 11 — Open Questions

> Blocking = v1 plan cannot finalize that piece without it. Non-blocking = proceed with stated default.

| # | Question | Blocks | Default until answered |
|---|---|---|---|
| OQ1 | TS-only surface inventory: which docgen/eval/applications features have no Rust equivalent, port or retire each? | Phase A freeze | Freeze features; port only what P0 touches, per-surface checklist |
| OQ2 | Salary data: will a starter `salary_data.json` (sourced, dated) ship, or does CTC gate stay flag-only with honest copy? | P1 | Flag-only honesty; no gate claim without data |
| OQ3 | Liveness reliability per portal (Naukri/LinkedIn blocking?) under fetch-verify | P0 claim wording | Measure in eval/live probes; could-not-tell is a first-class outcome |
| OQ4 | Guided wizard: terminal prompts only, or also HTML report-driven setup? | P0 UX | Terminal wizard in Rust binary (no server) |
| OQ5 | Fallback pack format priority: Markdown vs HTML vs both? | P0 | Markdown first (verifier exists for text layer); HTML if trivial share |
| OQ6 | Outcome intelligence: which 2–3 metrics exactly (stuck reasons? per-portal yield? never-answered ranking?) | P1 | Tracker funnel + existing `patterns`/questions outputs, surfaced better — no new metrics invented without fixture data |
| OQ7 | Cover mode exposure in guided flow: opt-in prompt or post-rank suggestion? | P1 | Opt-in only; manifest-verified; never default |
| OQ8 | Commercial competitor facts (pricing/features/complaints) — verify before any positioning claim | External copy | No claims until sourced (search was unavailable this session) |
| OQ9 | External-user evidence: how many non-dev testers try guided mode, where do they drop? | Phase D | Recruit small tester set at Phase B gate; instrument locally only (no telemetry) |
| OQ10 | Branch protection / required checks on GitHub (repo Q12, still open) | Release trust | Existing CI matrix; settings change is maintainer action outside repo |

## Resolved by interview (not open)
Primary user, market wedge, core job, automation boundary, UX bend, engine survivor,
LLM model, beneficiary, verification depth, v1 scope, monetization, success metric,
platform stance, tracking investment, complexity ceiling — see `10_DECISION_LOG.md`.
