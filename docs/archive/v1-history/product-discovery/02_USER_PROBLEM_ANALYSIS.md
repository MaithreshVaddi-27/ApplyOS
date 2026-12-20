# 02 — User Problem Analysis

> Segment and priorities are **decisions** (`10_DECISION_LOG.md`), not surveyed facts.
> No user interviews exist in-repo; treat pain ranking as hypothesis to validate with the
> eval corpus + first external users. Frequency/cost claims from competitor READMEs are
> vendor statements, not measurements.

## Primary user (decided)

Indian graduate — fresher or final-year student — hunting tech roles (India + global-remote),
sharply price-sensitive (free OSS), mostly on Windows, mostly **not** a coding-agent user,
but served by an agent if one is available. Developer-graduates are the early-adopter path;
non-developers are the v1 design constraint (guided CLI).

## Painful problems, ranked by (frequency × consequence) — hypothesis

| # | Problem | Why it hurts | Current ApplyOS cover | Gap |
|---|---|---|---|---|
| 1 | Applying to roles you're ineligible for (batch year, bond, CTC floor, location, work-auth) | Weeks lost; bonds can trap | 9 gates on **scraped snippets** | Gates don't fetch the live posting; fine print truncated. → P0 fetch+verify top-N |
| 2 | Dead/ghost postings | Wasted tailoring effort, false hope | Staleness flag; liveness exists (`rank --liveness`, zero-token) | Not in default spec flow; no open/closed/could-not-tell in shortlist UI |
| 3 | 300 near-identical postings, no trustworthy shortlist | Choice paralysis, spam-applying | Dedupe + explainable rank | Behavioral/career = 0 without agent judgment → non-dev ranking is half-blind |
| 4 | Generic resume rejected by ATS / human skim | Silent rejection | Grounded LaTeX pack + manifest + ATS check | Strong. Non-devs blocked by LaTeX install — pack must have Markdown/HTML fallback |
| 5 | Form questions repeated every application ("never-answered" list) | Hours per application | `question_memory.jsonl` + `applyos questions` | No autofill (by decision: human submits, agent drafts). Answer-pack suggestions exist in engines |
| 6 | Silence after applying; no idea what's stuck or why | Anxiety, repeated follow-up mistakes | Tracker + `/outcome followup` drafts + `patterns` | User chose: invest in outcome intelligence (P1, sequenced after verification) |
| 7 | Skill gaps vs target roles | Stalled prep | `/upskill` | Frozen per wedge-first decision; revisit after P0/P1 |

## Problems ApplyOS should NOT solve in v1 (decided)

Auto-submission, email sending, browser autofill, hosted accounts/sync, multi-language
documents, chasing career-ops' provider count or translations. Each breaks a stated
principle (human submits; local-first; deterministic core) or the solo-maintainer budget.

## Accuracy stakes by problem

Eligibility false-negatives (vetoing a real fit) and false-positives (passing an ineligible
role to `/apply`) are the expensive errors — hence accuracy-metrics-first success criterion
(decided). Resume fabrication is the trust-killer — already engineered against; keep it so.
