# 02 — Competitive Analysis

> **Sources (accessed 2026-12-10):** GitHub repository pages + raw
> `ARCHITECTURE.md`/`SECURITY.md` for each benchmark; ApplyOS code/docs in-repo;
> pre-existing `docs/research/competitive-analysis.md` (checked 2026-11-13,
> positioning frozen 2026-11-26) — re-verified and updated here, not copied blindly.
> **Limitation:** web search was unavailable (HTTP 402 on 2026-12-10); no 2026
> standards claims are made beyond what the benchmark repos themselves state.
> Star/fork counts are GitHub-displayed values on access date, not quality evidence.

## 1. The three benchmarks (Verified)

### career-ops — `career-ops-hq/career-ops` (MIT)
87.8k stars · 16k forks · 5,469 commits · 406 open issues (displayed 2026-12-10).
Open-source AI job-search agent by @santifer; the author's own funnel is the
testimonial (740 evaluated → 68 applied → 12 interviews → 1 offer → open-sourced).

- **Architecture (their `ARCHITECTURE.md`):** two layers — *system* (`modes/*.md`
  Markdown prompts + `*.mjs` scripts, shipped by `update-system.mjs`) vs *user*
  (`cv.md`, `data/`, `reports/` — updater never touches). **Files canonical,
  SQLite derived** (settled doctrine #918). Flat root is deliberate (path stability
  for updater/plugins/forks); tests in `tests/` discovered by glob (`test-all.mjs`).
- **Evaluation:** A–H blocks (`modes/oferta.md` + `_shared.md`); 1–5 score with
  per-requirement weight provenance (JD wording / structure / estimate — an
  estimate can never be top-band); Block G liveness/repost legitimacy; Work-Auth
  hard blocker. Below 4.0/5 → "do not apply" (overridable).
- **Generation:** HTML+Playwright ATS PDF (Space Grotesk/DM Sans) *and* LaTeX
  paths; cover letters with 4 angle prompts; formal email drafts (never sends).
- **Discovery:** `scan.mjs` zero-token; **55+ provider modules**, 180+ seeded
  companies, 40+ queries; optional `--verify` Playwright liveness pass.
- **Dashboard:** Go TUI (10 tabs, 8 sorts) + experimental web UI; standalone
  evaluators for Gemini/Ollama/OpenAI-compatible (`RUNNING_ON_A_BUDGET.md`).
- **Distribution:** `npx @santifer/career-ops init` / `npm i -g`; plugins for
  Claude Code, Codex, Cursor, Gemini, Kimi, Qwen, Grok, Antigravity, OpenCode;
  20+ README translations; sponsors (SerpApi) explicitly barred from rankings.
- **Principles:** "Apply better to fewer. Signal over volume. Evidence over
  keywords. A human decides. Local-first." Never submits, never emails, no telemetry.

### ai-job-search — `ai-job-search-dev/ai-job-search` (MIT)
75.4k stars · 23.9k forks · 502 commits (displayed 2026-12-10).
**This is ApplyOS's ancestor** (Mads Lorentzen; ApplyOS NOTICE/README lineage).
Claude-Code-centric original: `/setup /scrape /rank /apply /interview /outcome`
+ 8 more; drafter-reviewer with mandatory `lualatex` compile, exact page budgets
(CV 2 pp, cover letter 1 pp with signature), ATS text-layer check, integrity
gate on postings (hidden text/invisible chars/instruction lines). Portal CLIs
live in a *separate* `community-portals` repo, copied in manually after reading
the code (deliberate security decision: "there isn't an installer… on purpose").
Author's funnel: 69 applications → 20 first interviews → 1 signed contract.
Upstream-update tooling (`check_upstream_updates.py`, `upstream_triage.py`).
**ApplyOS divergences from upstream (Verified in-repo):** India×stage market
model + gates (batch/stipend/CTC/notice), Rust engine + MCP + TUI, TS engine
with eval corpus, 7-runtime thin-pointer enforcement, **cover letters removed**
(upstream keeps a 1-page governed cover letter).

### OfferOS — `averatec0773/offeros` (Apache-2.0, "pre-alpha")
46 stars · 6 forks · 275 commits (displayed 2026-12-10). Small, young, and
technically the most interesting per line: a **product**, not a prompt framework.

- **Architecture:** Next.js web app (`apps/web`, local SQLite `~/.offeros/offeros.db`)
  + Chrome MV3 side-panel extension (`apps/extension`) + npm-workspace packages
  (`core`, `llm`, `autofill` DOM-free fill engine, `pdf`). Localhost-only guard:
  loopback `Host` + `Origin` allowlist in Next middleware (their `SECURITY.md`).
- **Agent:** look→decide→act→verify loop; ≤6 steps/turn, ≤2 writes/turn; writes
  re-read themselves; gates in *tools* not prompts (submit-refusal can't be
  prompt-talked past); harness injects completed writes into the final answer.
- **Anti-hallucination (their strongest idea):** model must quote source text per
  proposed field value; server greps the quote in the named source and discards
  unverifiable values (`field-analysis-service.ts`). Refusal categories decided
  from field text *before* the model runs (`packages/autofill/src/guards.ts`):
  EEO self-ID, work-auth/salary facts, policy acks. "Could not tell" is a
  first-class answer (liveness, résumé checks).
- **Fill:** platform machine-readable field metadata first (37.5%→100% question
  accuracy across 6 live forms, claimed+measured by authors); every field ends
  filled / explicitly-failed / explicitly-yours — never silently dropped.
  Form memory by question content; answer-gap list ordered by frequency (zero AI).
- **Honesty notes:** API keys plaintext in `~/.offeros` (0700/0600 best-effort);
  no-Origin requests allowed by design; auto-submit setting exists but **is not
  wired to anything** and says so; extension requests `<all_urls>` since
  2026-08-12 (stated, with reasons). ~2,500 tests claimed; 7 local gates.

## 2. Feature/architecture comparison (implementation, not marketing)

| Dimension | career-ops | ai-job-search (upstream) | OfferOS | **ApplyOS today** |
|---|---|---|---|---|
| Runtime model | Markdown modes + Node scripts, many CLIs via one router | Claude Code first, others via AGENTS.md | Web app + extension; BYO key (Anthropic/OpenAI) | Specs once + 7 thin adapters + Rust/TS binaries + MCP |
| Scoring | 1–5, A–H, weight-provenance labels, archetypes | 4-dim judgement (spec layer) | Fit badge; deterministic résumé rules (9) | **9 gates + 4 dims + 5 bands, arithmetic published, parity-pinned in 4 carriers** |
| Liveness / ghost | `check-liveness`, repost detector, Block G | Deadline/status handling in scrape | open/closed/could-not-tell via platform API | Partial: expired status, LinkedIn ghost rule; no repost detector |
| Documents | HTML→PDF + LaTeX; CV + cover letter + email drafts | LaTeX CV (2pp) + cover letter (1pp) | Résumé tailor + cover letter workbench (diffs, versions) | **LaTeX only; CV/resume exact pages; no cover letter (deliberate); ATS-verified** |
| Autofill | `prepare-application.mjs` — fills, stops before Submit (no POST) | Guidance only | **Chrome panel fills real ATS forms; per-field evidence; never submits** | Guidance prose only (`application-form-filler`) |
| Portals | 55+ provider modules, 180+ companies | None shipped (community-portals) | ATS form adapters (5 platforms) | 13 CLIs + 16 SDK boards (TS) + 16 Rust providers; 8 seeded companies |
| Dashboard | Go TUI (10 tabs/8 sorts) + alpha web UI | HTML report | Web UI (applications/documents/agent) | HTML report + Rust TUI + read-only TS TUI |
| State | Files canonical, SQLite derived index | Files (tracker CSV, archives) | SQLite primary (`~/.offeros`) | Files canonical (spec layer); SQLite derived (Rust) |
| Distribution | `npx … init`, npm global, 10+ plugins | Clone/fork a release tag | `npm install && dev:web`; unpacked extension | Clone + bootstrap; publish deferred (Q6) |
| Privacy | Local, no telemetry, sponsors firewalled | Local; private-fork warning | Localhost guard; keys server-side-only, plaintext at rest (stated) | **CI-enforced gitignore/allowlist guards; `/notion-sync` filenames-only** |
| Evals/tests | `test-all.mjs` 500+ checks; updater-migration tests | Python tests + CI latex-smoke | ~2,500 tests claimed; agent evals opt-in (need key) | **Python 679 + TS 779 + Rust 35 (verified today); 4-suite offline eval w/ committed baseline** |
| Market focus | Global, Spain-first author story | Country-agnostic (DK origin) | Global ATS forms | **India × stage (student/fresher/experienced/remote-global) + global remote** |

## 3. Where each benchmark genuinely beats ApplyOS

1. **First-run & reach — career-ops.** `npx @santifer/career-ops init`, plugin
   listings for 10+ CLIs, translations, hired-stories wall. ApplyOS Q6 chose
   "publish nothing" for lack of demand evidence; that evidence gap is now the
   product gap. (Verified: no npm/PyPI/crate publishing config in repo.)
2. **Last mile — OfferOS, then career-ops.** A filled form with per-field
   reasons beats a guidance document. ApplyOS `/apply` stops at CV+tracker;
   the candidate still transcribes answers into Greenhouse/Lever/Workday.
3. **Cover letters — both.** career-ops (angle prompts + PDF) and upstream
   (governed 1-page LaTeX) ship them; ApplyOS removed them (positioning call
   in `9eefe04`, reasons in Q3 — English-only, fixed-font documents). Indian
   mass-recruiter reality may justify removal; EU/US experienced hiring usually
   still expects one. *Re-confirm, don't assume* (Q-C).
4. **Portal/company breadth — career-ops.** 55+ modules/180+ companies vs
   ApplyOS 16 boards/8 seeded companies. Quality-over-quantity is defensible
   (each ApplyOS board is contract-tested), but seeded-company breadth is ROS.
5. **Liveness & pattern learning — career-ops.** Zero-token liveness before
   spending evaluation tokens; repost/ghost signals; per-ATS advance rates.
   ApplyOS evaluates first, learns little from outcomes beyond follow-up drafts.
6. **Answer memory — OfferOS.** "Questions forms keep asking that you've never
   answered, ordered by frequency" is a compounding advantage ApplyOS lacks:
   its tracker records outcomes, not form questions.

## 4. Where ApplyOS genuinely beats the benchmarks

1. **India×stage domain model.** Batch year, stipend floor, CTC (fixed/variable/
   ESOP → FLAG never FAIL), bond terms quoted, notice buyout, Indian-city aliases,
   Naukri/Internshala/Unstop/Cutshort/Darwinbox/Keka/Wellfound coverage.
   Neither benchmark models this; it's the edition's stated identity (CONTRIBUTING).
2. **Deterministic, multi-carrier-verified scoring.** career-ops' weight
   provenance is expressive but model-judged; OfferOS fit is a badge. ApplyOS
   publishes arithmetic (`ScoreExplanation`), pins it across Markdown/Python/TS/Rust,
   and measures gate false-reject (0.0000) / dedupe false-merge (0.0000) on a
   labelled corpus — small corpus (§06 F5), but *measured*, which neither rival does publicly.
3. **Mechanical privacy.** `security_guards.py` fails PRs that widen allowlists,
   weaken gitignore (incl. depth-independent twins for cwd hazards), add lifecycle
   scripts, or introduce runtime dependencies. career-ops states privacy;
   OfferOS states accepted plaintext-key risk; ApplyOS *enforces* more of it in CI.
4. **LaTeX ATS determinism.** Exact page budgets on two TeX Live legs + text-layer
   verification. career-ops HTML→Playwright is prettier and riskier (their own
   template-sandbox caveats in OfferOS's SECURITY show the class).
5. **Runtime neutrality with teeth.** Thin-pointer invariant is a *test*
   (`test_runtime_adapters.py`), not a README claim. career-ops has equivalent
   wrappers but no equivalent drift gate visible in its architecture doc.
6. **No-server, no-extension, no-key-storage.** ApplyOS never stores a provider
   key, never opens a port, never asks `<all_urls>`. On an 8 GiB machine that is
   also the lightest possible footprint (§04).

## 5. Differentiation opportunities (prioritised; detail §05)

| Opp | Borrow from | ApplyOS twist (the part that's *ours*) | ROI | Feasibility |
|---|---|---|---|---|
| Evidence-checked answer pack (no browser) | OfferOS quote-verification + guards | Reuse ClaimTrace/gates; refuse EEO/work-auth/salary/policy fields pre-model; output is paste-ready text + reasons, human pastes | **High** | High — no extension, no new trust surface |
| Zero-token liveness + repost signals before `/rank` | career-ops | Deterministic HEAD/status + requisition-spread data already in dedupe; "could not tell" first-class | High | High |
| Outcome learning v2: per-gate/per-portal advance rates + never-answered questions | career-ops patterns + OfferOS answer gaps | Computed from tracker+archives locally (counting, no model); feeds `/upskill` + `/outcome` follow-ups | High | Medium (needs archive completeness) |
| One-command isolated install + CI smoke (Rust binary, Win/mac/Linux) | career-ops `npx init` lesson | Single 9.3 MB binary beats 13×`bun install`; publish *releases* (not npm) if Q-A agrees | High | Medium |
| Cover-letter mode (optional, governed) | upstream + career-ops | Same LaTeX/ATS discipline; default OFF for India mass roles, ON for experienced/global | Medium | Medium — needs Q-C |
| PATTERN: seeded-company breadth via `/add-portal` contributions | career-ops portals.yml liveness | Keep contract gate; add health-check cadence, not just scaffolding | Medium | Medium |

**Finalised positioning (2026-12-10, see §11/§12):** "Shows its arithmetic" —
deterministic explainable matching + evidence-grounded documents + outcome
learning, answer-pack last mile (Q-B), binary distribution (Q-A). The table
above is the evidence; §11 is the commitment.

**Anti-goals (recommendation):** do not copy OfferOS's browser extension or
Next.js server (new attack surface, key-storage problem, 8 GiB cost — §03/§04);
do not copy career-ops' flat-root or plugin-registry sprawl; do not chase
55+ portals without the contract tests that make ApplyOS's 16 trustworthy.
