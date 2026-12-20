# 01 — Competitive Research

> Checked live 2026-12-11 (GitHub repo pages). Internal prior analysis:
> `docs/research/competitive-analysis.md` (2026-11-13). Stars/forks are point-in-time facts
> below; capability claims are from each project's public README/docs, not source audits.
> Commercial-segment claims are **unverified this session** (web search failed, HTTP 402) —
> marked HYPOTHESIS, do not quote as fact.

## career-ops — `career-ops-hq/career-ops` (87.9k★, 16k forks, ~5,495 commits)

"The open-source AI job search agent": paste a job → liveness check → A–H evaluation
(1–5 score, per-requirement weight provenance labelled JD-wording/structure/estimate;
estimate can never top-band; Block G legitimacy; work-auth hard blocker) → tailored
HTML+Playwright PDF CV + cover letter → tracker. Never submits, never emails, no telemetry.

Strengths ApplyOS lacks: distribution (`npx @santifer/career-ops init`, plugins for
Claude Code/Codex/Cursor/Gemini/etc., 20+ README translations, 900+ contributors);
55+ provider modules, 180+ seeded companies; cover-letter generator (4 angle prompts);
form autofill stopping before Submit (`prepare-application.mjs`); repost/ghost detection
(`detect-reposts.mjs`); pattern analytics (`analyze-patterns.mjs`, `stats.mjs`); Go TUI
(10 filter tabs, 8 sort modes) + experimental web UI; local-model budget modes documented.

Weaknesses vs ApplyOS: HTML PDF has no deterministic page budget or verifiable text-layer
contract; scoring weights partly estimated (labelled, but still judgement); Spain/global
framing, no India stage/gate model (batch, stipend floor, bond, CTC split).

Verdict: wins reach and coverage. Do not chase provider count or translations. Its
autofill + pattern analytics are the features to study, not copy wholesale.

## ai-job-search-dev — `ai-job-search-dev/ai-job-search` (75.5k★, 23.9k forks)

ApplyOS's ancestor (MadsLorentzen, credited in `NOTICE`, MIT). Claude Code workflow:
`/setup → /scrape → /rank → /apply → /interview → /outcome` (+10 extension commands).
LaTeX CV (exactly 2p) + cover letter (exactly 1p), drafter→reviewer→revise→compile→inspect,
ATS text-layer check, posting integrity gate (hidden text/invisible chars/instruction lines),
latent-opportunity discovery framing. Portals live in separate `community-portals` repo;
this repo ships no board CLIs. Requires Claude Code subscription/API — no standalone engine.

What ApplyOS added beyond it: India market×stage gates, deterministic TS+Rust engines,
MCP server, eval corpus, provider SDK with one-impl-per-board, CI privacy guards.
What upstream kept that ApplyOS dropped: default cover letters, `06-*.md` templates file.

Verdict: not a competitor to fight — the lineage to stay compatible with. Divergence risk
is real: upstream moves weekly; ApplyOS deliberately does not track it (`CONTRIBUTING.md`).

## OfferOS — `averatec0773/offeros` (46★, 6 forks, pre-alpha, Apache-2.0)

Local-first AI application agent. Next.js web app + SQLite (`~/.offeros`) + Chrome side-panel
extension that fills real ATS forms (Greenhouse, Lever, Ashby, iCIMS, Workday) and stops at
Submit. Post-apply agent: "which are stuck, and why?" with per-field evidence; agent loop is
look→decide→act→verify with tool-enforced gates (≤2 writes/turn, writes re-read, submit
refuses without user statement). Verbatim-quote field verifier (quote must exist in named
source or value discarded), pre-model refusals (work-auth/salary/EEO never auto-answered),
question/form memory ("never-answered" list = count, zero AI), deterministic resume checkup
(9 rules), job reconnaissance (status codes + platform APIs, open/closed/could-not-tell).

Overlap warning: ApplyOS Phase 1 already built question-memory + `patterns` + liveness —
the same bets, CLI-shaped. OfferOS's edge is the browser surface and post-apply Q&A;
its risk is scope (web app + extension + agent) at pre-alpha maturity.

Verdict: the credible threat for post-apply intelligence; also a guardrail reference
(category refusals, quote verification) worth adopting without adopting its stack.

## Commercial segment — HYPOTHESIS (unverified)

Products in the Rezi/Jobscan/Huntr/Teal/Simplify class plausibly win on zero-setup UX and
ATS keyword scoring, and lose on privacy/local-first. **No pricing, feature, or complaint
claims are asserted here** — verify before any positioning use.

## Underserved problems (cross-project synthesis)

1. **Eligibility truth** — batch year, bond terms, CTC variable split, work-auth, location:
   career-ops flags some; nobody systematically fetches the live posting and re-checks
   gates deterministically. (ApplyOS wedge — see `03_PRODUCT_POSITIONING.md`.)
2. **Ghost/repost/stale-API leakage** — ATS feeds retain closed roles; career-ops detects
   reposts, ApplyOS only dedupes + flags staleness.
3. **Post-apply intelligence** — OfferOS first; ApplyOS `patterns`/followups thinner.
4. **India fresher specifics** — stipend floors, batch cutoffs, service bonds, CTC splits:
   no global competitor models these.

## Copy vs. defensible

Easy to copy (and mostly already competitors have): cover letters, TUI filters, `npx init`.
Defensible for ApplyOS: CI-enforced parity + privacy guards, LaTeX page-budget/text-layer
verification, eval corpus, India gate model, single-binary Rust distribution once TS freezes.
