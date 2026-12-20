# 01 — Architecture Audit

> **Mode:** Verified = read/run on 2026-12-10 at `a66a4cc`. Observation = auditor
> interpretation of verified code. Hypothesis = needs reproduction.
> **Post-audit note:** ADR-0012 (spec-wins semantics) TS slice implemented in
> working tree after this audit — TS `explain.ts`/`gates.ts`/`score.ts` now match
> §2.1's spec semantics; Rust findings (A1/A1b) remain open pending Phase 0.1c.
> Target state: `11_TARGET_ARCHITECTURE.md`.

## 1. System shape (Verified)

ApplyOS is **four implementations of one workflow**, deliberately converged
(ADR-0007, ADR-0009, ADR-0011), not one codebase with adapters:

| Layer | Path | Role | Size (verified) |
|---|---|---|---|
| **Spec layer (canonical)** | `.claude/commands/*.md` (12) + `.claude/skills/` (14, incl. `job-application-assistant/01–05,07–09`) + `CLAUDE.md` profile | The workflow *is* Markdown. `/setup→/scrape→/rank→/apply→/interview→/outcome` + `/expand /upskill /gmail-sync /notion-sync /html-report /add-portal /add-template /reset` | 40 files in `.claude/` |
| **Portal CLIs** | `.agents/skills/*-search/cli/` (13) + `cli-shared/` | Bun+TS `search`/`detail`, `--format json\|table\|plain`, `{meta,results}` envelope, zero runtime deps | 234 files, ~24.6k lines incl. SKILL.md |
| **TS engine (canonical core)** | `applyos/apps/{cli,tui}`, `applyos/packages/{core,provider,company-scraper,portals,matching,docgen}`, `applyos/evals/` | Deterministic engine: `applyos` CLI, provider SDK (one impl/board), matching, docgen, evals | 232 files excl. `node_modules`; 779 bun tests pass |
| **Rust engine (front door)** | `applyos-rs/crates/{core,providers,docgen,tui,cli}` | Single binary `applyos-rs` (9.3 MB release, verified): CLI+TUI+MCP, SQLite+FTS5, 16 native providers, LaTeX compile, mirror scoring | 27 files, ~8.6k lines, 45 cargo tests pass, clippy clean |
| **Python tooling** | `tools/*.py` (15) + `tools/salary_lookup.py` | Guards/checks the other three layers: `rank_state.py`, `verify_pdf.py`, `security_guards.py`, `spec_parity.py`, `lint_skills.py`, `check_specs.py`, `check_links.py`, `check_contribution.py` | 691 unittest pass |
| **Thin adapters** | `.opencode/{command,agent}`, `.factory/droids`, `.codex/agents`, `.agents/skills/source-command-*`, `.agents/mcp.json` | Pointers to specs; never copies (CI-enforced) | `.opencode` 18 files |
| **Shared truth tables** | `framework/scoring.json`, `framework/contract.json`, `framework/seen_store.schema.json`; `applyos/packages/provider/registry.yaml` | One scoring model, one contract, one provider registry | Verified by `spec_parity.py`: 0 known differences |

Execution path (Verified, `PROJECT_MAP.md:17-43` + specs):
`input/ → /setup (profile files 01,02,04,05,07 + CLAUDE.md + templates) →
/scrape (portal CLIs → workspace/seen_jobs.json) → /rank (rank_state.py →
9 gates + 4 dimensions) → /apply (drafter→reviewer→drafter, lualatex,
verify_pdf ATS) → output/cv + output/applications/<co>_<role>/ +
workspace/job_search_tracker.csv → /interview, /outcome, /html-report, /upskill`.
Engine path mirrors it: `applyos scrape|rank|apply|tracker|snapshot|eval|doctor|contract`
and `applyos-rs` equivalents + `ui` + `mcp` (6 tools, `crates/cli/src/mcp.rs:12-83`).

State: **files are canonical** in the spec layer (`seen_jobs.json`, tracker CSV);
Rust adds a derived SQLite+FTS5 store (`crates/core/src/store.rs`, 704 lines).
This matches career-ops' settled doctrine ("files canonical, DB derived") —
ApplyOS arrived independently; the convergence is a strength, not a copy.

## 2. Module findings

### 2.1 Scoring — one table, four carriers, divergent semantics (Verified, deep audit)

`framework/scoring.json`: dimensions `[technical, experience, behavioral, career]`;
stage weights (student 30/15/15/40 … experienced 30/25/15/30); bands
Strong 75 / Good 60 / Moderate 45 / Weak 30; 9 gates with `verdictOnFail` FAIL vs FLAG.
**Weights/bands/gate-names agree** (spec markdown = JSON = Python = TS;
`spec_parity.py` OK, exit 0 — verified). **Score semantics do not:**

- **Markdown+Python** require all 4 dimensions; missing dimension → full-weight
  `unattributed` (`rank.md:81`; `rank_state.py:513-521` raises on missing dim).
- **TS** treats empty evidence as `not evaluated` and **removes its weight from the
  denominator** (`matching/src/explain.ts:64-69`); behavioural/career are empty
  without a judgment input (`score.ts:99-107`). **No production caller passes
  judgment** — `apps/cli/src/rank.ts:73` and `apply.ts:236` both call
  `scorePosting(gated, candidate)` (auditor-verified). Engine scores therefore
  renormalize over technical+experience only, silently dropping 45–55% of weight.
- **Rust mirrors TS renormalization** and hardcodes behavioural/career unevidenced
  (`crates/core/src/scoring.rs:1257-1258, 210-238`), *plus* divergences TS/spec don't have:
  seniority FAIL inside eligibility (student ≥2 yrs / fresher ≥3 yrs,
  `scoring.rs:441-463` — spec eligibility is citizenship/clearance only,
  `gates.ts:121-129`); optional 10th `stale` gate (`scoring.rs:1173-1177` vs TS
  explicitly excluding stale, `gates.ts:284-289`); bidirectional city-split location
  (`scoring.rs:317-340` vs TS one-way substring); default stage `fresher`
  (`cli/src/main.rs:662`) vs TS `experienced` (`rank.ts:42`).
- **Gate-id drift:** canonical `notice-period`/`timezone-overlap` vs emitted
  `notice`/`timezone` (TS `gates.ts:258,272`, Rust same), masked by `GATE_ALIASES`
  in `spec_parity.py:257-264`; schema gate name is a free string, so persisted
  engine gates won't match canonical-id readers.
- **Why parity didn't catch it:** `spec_parity.py:45-46` parses TS `score.ts`/`gates.ts`
  only — it never parses Rust, and its engine check is weights/bands/gate-names +
  a delegation string (`:158-160, 287-338`), blind to denominator/judgment semantics.
  `docs/parity-known-differences.json` claims empty/closed. H1–H3 packets closed
  *fixture* parity (35 gate cases, score math on shared fixtures) — production
  callers were not on that path. Status vocab also drifts: schema allows
  `scored|unattributed|not evaluated`, TS `DimensionStatus` has only 2 values.
**Observation:** this is the audit's most important correction to the repo's own
"score parity landed exactly" claim (README:316). Fix direction (§07 Phase 0):
either pass judgment from both CLI callers (spec is reference — preferred) or
formally amend the spec to renormalized scoring and update Python/Markdown to match.
Either way, extend `spec_parity.py` (or a Rust-side twin) to parse Rust semantics
and pin denominator behaviour with a production-path test, not only fixtures.

### 2.2 Providers — the cleanest boundary in the repo (Verified)

TS SDK: `registry.yaml` lists 16 boards (6 aggregators + 10 ATS incl. Darwinbox,
Keka, Eightfold, Salesforce) each with **one** `implementation:` path; portal
CLIs and `packages/portals`/`company-scraper` are surfaces over it (ADR-0008).
Rust: `crates/providers/src/{lib,boards,ats,enterprise}.rs` re-implements the
same 16 natively (parity-tested against registry fixtures) — full parser
duplication TS↔Rust by design (ADR-0011 front-door), costed in §06.
**Verified coverage hole:** TS engine scrape (`apps/cli/src/scrape.ts:100-137`)
pools only company boards + 6 aggregators; company fan-out is 5 boards
(`company-scraper/src/search.ts:80-107`). LinkedIn/Naukri/Internshala/Cutshort/
Wellfound/WayUp exist **only** as standalone `.agents/skills/*-search` CLIs — no
`packages/provider/src/{linkedin,naukri,internshala,cutshort,wellfound,wayup}.ts`,
no Rust equivalents. Spec `/scrape` portal sets (`search-queries.md:45-51`) include
them, and `engine:on` delegates collection to TS scrape (job-scraper SKILL Step 1b)
— so engine mode **silently drops** those portals. The SKILL text is also stale
(`:90-92` still says engine scoring "differs… until Phase 5 closes them" while the
parity manifest is empty). **Rust robots gap (Verified):** `grep robots crates/` = 0
hits — TS gates every source (`scrape.ts:61-76`), Rust scrape can fetch
robots-disallowed boards.
**Gap (Verified):** `ashby.ts` (156 LOC) and `salesforce.ts` (186 LOC) have zero
mentions in provider tests; `eightfold.ts` only in `registry.test.ts`.
Effort S, priority P2 — add contractSuite cases, don't rewrite.

### 2.3 Document generation (Verified)

TS `packages/docgen` selects/reorders profile claims only (manifest + gaps);
Rust `crates/docgen/src/lib.rs` (857 lines) mirrors it with `ClaimTrace`.
LaTeX stock templates (`templates/cv-stock/`: 2-page CV + hard 1-page resume)
compile in CI on TeX Live latest **and** Bookworm/2022 legs with exact page
assertions — a real differentiator vs career-ops' HTML+Playwright PDFs.
**Observation:** cover letters are absent by decision (`9eefe04`), not by omission.
The legacy `cover_letter_file` CSV column is retained positionally
(`apply.md:357`) — correct backward-compat call; any reintroduction must reuse it.

### 2.4 Tooling (Verified)

`tools/` is stdlib-only Python (CI installs `pyyaml` for lint). `rank_state.py`
(791 lines) keeps the seen-store out of model context (`candidates` projection,
`sweep`, `compact` dry-run-first per Q9). `security_guards.py` (620 lines) and
`spec_parity.py` (466) are CI gates, not utilities — treat edits to them as
security-sensitive (see §03).

### 2.5 Largest modules (Verified `wc -l`)

Rust/TS/Python hotspots: `crates/core/src/scoring.rs` 1434, `crates/cli/src/main.rs` 1228,
`crates/docgen` 857, `providers/boards.rs` 798, `tools/rank_state.py` 791,
`providers/enterprise.rs` 702, `crates/core/src/store.rs` 704,
`packages/core/src/platform.ts` 747, `apps/cli/src/cli.ts` 656.
**Observation:** none is alarming individually; `scoring.rs` + `main.rs` are the
two files where a bug is most expensive. They are also (per §06) among the
least-covered Rust files relative to size.

## 3. Architectural weaknesses

| ID | Weakness | Evidence | Severity | Effort | Priority | Confidence |
|---|---|---|---|---|---|---|
| A1 | **Score semantics diverge across carriers** (renormalization vs require-4-dims; Rust seniority FAIL + stale gate + fresher default) — `spec_parity.py` checks weights only, never parses Rust | §2.1 evidence (`rank.ts:73`, `explain.ts:64-69`, `scoring.rs:441-463,662`) | **High** | M | **P0** | High |
| A1b | **Engine scrape drops 6 spec portals silently; Rust has no robots gate** | `scrape.ts:100-137`; `grep robots crates`=0 | **High** | M | **P0** | High |
| A1c | CLI surface drift TS↔Rust (Rust-only detail/upskill/interview/search/ui/mcp; TS-only snapshot/profile/eval) + third `company-scrape` bin duplicating careers-search/apply dispatch | `apps/cli/src/cli.ts:463-656` vs `crates/cli/src/main.rs:90,491-1120` | Medium | M | P1 | High |
| A1d | `ScoringModel::default()` hardcoded weights fallback in Rust (test-only callers today, `scoring.rs:73-92`) — pub API permits silent substitution H1/H2 tried to remove; embedded `include_str!` copy goes stale without rebuild | `scoring.rs:70-104,114-129` | Medium | S | P1 | High |
| A2 | `docs/architecture/current-state.md` describes the *pre-ADR-0007* world (engine "not invoked by any spec", 3-factor scoring) — contradicted by ADR-0009/Phase 5 and today's parity=0 | `current-state.md:197-228` vs `OPEN_QUESTIONS Q2` resolution | Medium | S | P2 | High |
| A3 | Skill/agent surface duplication is pointer-based but *count-heavy*: 39 `.agents/skills` entries, 14 `.claude/skills`, 14 `.opencode/command`, 12 `source-command-*`, 3 `.factory`, 3 `.codex` — each new command needs ~5 files + routing rows | Inventory §08; CONTRIBUTING runtime-adapter contract | Medium | M | P2 | High |
| A4 | TS fetch core (`packages/core/src/fetch.ts`) lacks Rust's SSRF/private-IP validation; Rust validates literal IPs + redirect targets but neither resolves DNS (rebinding) | grep: no private-IP logic in TS core; `security.rs:66-86`, `providers/lib.rs:75-88` | Medium | M | P2 | Medium (Hypothesis for rebinding) |
| A5 | Eval baseline freezes defects (`ungroundedRate 0.333` on n=3 documents; `falseAcceptRate 0.2`) — improvements that move metrics >tol *fail CI* until baseline regenerated | `applyos/evals/baselines/current.json`, `runners/*` | Medium | S | P1 | High |
| A6 | No coverage measurement → cannot distinguish "tested" from "dead" in Rust providers/cli/tui or `cli-shared` (no tests dir, excluded from CI discovery) | Subagent inventory §07; `cli-shared/` has no `tests/` | Medium | M | P2 | High |
| A7 | Bootstrap friction: 13 per-skill `bun install`s, Bun pin WARN (1.4.5 vs 1.4.5), doctor FAIL on template profile — all verified live today | `doctor` output 2026-12-10 | Medium | M | P1 | High |

## 4. What to preserve (do not "fix")

- Spec-as-implementation + thin pointers (ADR-0001/0002). The alternative
  (duplicate workflow prose per runtime) is the known failure mode.
- Files-canonical state; SQLite derived (matches career-ops doctrine, §02).
- FAIL-vs-FLAG gate discipline and "not evaluated" semantics (`gates.ts`).
- Zero-runtime-dependency provider CLIs/SDK; stdlib-only Python tools.
- Two-TeX-Live CI legs; SHA-pinned actions; `contents: read` token.

## 5. Hypothesis register

- **H-A1:** DNS-rebinding bypass of `validate_public_url` (literal-IP only).
  *Test before acting:* point a provider at a hostname resolving to 127.0.0.1
  behind a local stub; observe Rust + TS behaviour. Effort S.
- **H-A2:** `seen_jobs.json` wholesale reads grow token cost linearly with
  search history despite `candidates` projection, if any spec reads raw.
  *Test:* grep specs for direct reads (partially verified: `/rank` goes through
  `rank_state.py`; `/scrape` dedupe path needs tracing).
