# 04 — Feature Prioritization

> P0 = essential foundation · P1 = core advantage · P2 = valuable expansion ·
> P3 = experimental · Reject = poor ROI / decided against.
> Scoring basis: user impact × differentiation × feasibility ÷ (effort × risk), solo/8GB constraint.

## P0 — v1 foundation (wedge must-haves)

| Feature | Why | Effort/risk |
|---|---|---|
| Guided setup wizard in Rust binary (non-dev path; questions → profile files) | Unlocks "any graduate" audience; today `/setup` needs an agent | M / med — reuse existing profile schema+validation |
| Fetch-page verification for top-N: liveness (open/closed/could-not-tell) + full-JD gate re-check | The headline claim; snippets truncate bond/batch/CTC fine print | M / med — `liveness` exists in TS/Rust; needs default-on flow + SSRF guards already present |
| Judgment-optional labelling end-to-end (CLI/TUI/report copy) | Non-dev ranking must not silently score behavioral/career as 0 | S / low — explanation already carries status |
| Markdown/HTML fallback apply pack (no LaTeX required) | Windows/non-dev users can't install TeX chain | M / med — docgen pack exists; render path needed |
| Rust consolidation (freeze TS features; parity fixtures become the contract) | Ends 3× maintenance; single binary = distribution | M / med — H1–H3 done; remaining TS-only surfaces inventoried in `09_…` |
| Eval expansion: India fresher gate/liveness cases + baselines | Accuracy-metrics-first success criterion (decided) | S–M / low |
| Windows-first-class install test (binary smoke already in CI ×3 OS) | Users are on Windows; dev machine is macOS | S / low |

## P1 — core competitive advantage (after P0 metrics move)

| Feature | Why |
|---|---|
| Outcome intelligence within existing surfaces: per-status funnel, stuck-reason patterns, never-answered questions surfaced in report/shortlist | Explicit user decision to invest; data already collected (tracker/`patterns`/`question_memory`). Sequenced after verification to respect freeze-surface. |
| Salary data path completed (`salary_data.json` starter + guidance) or CTC gate honestly downgraded to flag-always | Today `PARTIAL`; compensation gate without data is theatre |
| Cover-letter mode promoted from default-off to guided option in apply pack | Upstream + both competitors ship it; manifest/grounding machinery exists. Only with wizard exposure, not spec default |
| Repost/ghost heuristics beyond dedupe (same role reposted w/ new ID) | career-ops has it; fits verification pillar |

## P2 — valuable expansion

Interview-prep refresh (frozen now), upskill revival, Gmail/Notion capability bindings in
guided mode, more seeded companies (`registry.yaml` 8 → more, contribution-driven),
dashboard/web UI (only if non-dev adoption evidence demands it), local-model judgment option.

## P3 — experimental

Browser-side form suggestions (OfferOS-style, quote-verified, never writes), public outcome
ledger (career-ops `HIRED.md` model; conflicts local-first posture — needs explicit revisit),
npm SDK publication (Q6 revisit trigger: external contributor demand).

## Reject (v1)

Auto-submit; email sending; hosted accounts/telemetry/sync backend; multi-language documents;
chasing 55+ providers or 20+ translations; new slash commands; new engines/stores
(no second DB — SQLite/files already serve).

## Explicitly frozen (maintain, no new investment in v1)

`/interview`, `/upskill`, `/gmail-sync`, `/notion-sync`, `/expand`, TS engine features,
global-market portal expansion. Fixes allowed; features wait for P0/P1 metrics.
