# ApplyOS Architecture & Design Audit

**Audit Date:** 2026-12-06  
**Baseline:** [BASELINE.md](BASELINE.md) (`standalone` @ `add2c23`)  
**Mode:** Read-only verification across `.claude/`, `.agents/`, `.opencode/`, `.codex/`, `applyos/`, `tools/`, `templates/`, and root docs.

---

## 1. System Architecture Overview

ApplyOS is a dual-layer local-first job search system:
1. **Agent-Driven Markdown Workflow Layer (Primary Orchestration):**
   - Universal entry point: `AGENTS.md` (`framework_version: 1.3.2`).
   - Canonical specs under `.claude/commands/` (12 command specs) and `.claude/skills/` (10 methodology/vendored skills).
   - Runtime adapters: `.opencode/command/` (14 thin pointers), `opencode.json` + `.claude/settings.json` (allowlists), `.codex/agents/`, `.agents/skills/` (25 dirs: 10 mirrored skills + 12 `*-search` CLIs + `cli-shared` + 2 `source-command-*` wrappers).
2. **Executable Tooling & Clean-Room Engine Layer:**
   - **Portal Search CLIs (`.agents/skills/*-search/cli/`):** 12 standalone TypeScript/Bun CLIs (`search`/`detail`) sharing `.agents/skills/cli-shared/`.
   - **ApplyOS Clean-Room Monorepo (`applyos/`):** Bun workspace (`apps/cli` + `@applyos/core`, `@applyos/company-scraper`, `@applyos/portals`, `@applyos/matching`, `@applyos/docgen`), 55 `.ts` files, zero runtime dependencies.
   - **Python Tooling (`tools/`, `tools/salary_lookup.py`, `docs/generate_setup_guide.py`):** State management (`rank_state.py`), PDF/ATS verification (`verify_pdf.py`), robots gate (`robots_check.py`), skill/security/version checks, and Excel salary conversion.
   - **Document Generation:** LaTeX `moderncv` templates (`templates/cv-stock/main_example.tex`, `resume_example.tex`) compiled via `lualatex`.
   - **Persistence (Local Filesystem, Gitignored):** `workspace/seen_jobs.json`, `workspace/job_search_tracker.csv`, `workspace/gmail_sync/state.json`, `workspace/notion_sync.json`, `output/cv/`, `output/applications/<company>_<role>/`, `output/research/`, `output/reports/`, `salary_data.json`.

---

## 2. Verified Architectural, Contract & Functional Defects

### Critical / High Findings

#### ARCH-01 — `/setup`, `/expand`, and `/reset` break `.claude` ↔ `.agents` mirror parity and non-Claude runtimes
- **Severity:** High
- **Evidence:** `.claude/commands/setup.md:101-106, 355-391`, `.claude/commands/reset.md:41-46, 134-251`, `.claude/commands/expand.md:169-180`, `AGENTS.md:23-26, 55-58`, `tests/test_skill_mirrors.py:20-56`.
- **Actual Impact & Reproduction:** `/setup` writes candidate PII and search configuration only into `.claude/skills/job-application-assistant/*` and `.claude/skills/job-scraper/search-queries.md`, leaving `.agents/skills/*` untouched with `[YOUR_NAME]` and `stage: ask`. Consequently: (1) `tests/test_skill_mirrors.py::test_mirrored_trees_are_byte_identical` fails immediately after onboarding; (2) runtimes auto-discovering `.agents/skills/` (ZCode, Codex CLI, Antigravity) read unpopulated placeholders.
- **Recommended Fix:** Separate user-populated runtime profile/query config into dedicated non-mirrored files (or update `/setup`, `/expand`, `/add-template`, `/interview`, `/scrape`, `/reset` to synchronize `.agents/skills/` mirrors).
- **Acceptance Criteria:** Running `/setup` or `/reset` keeps `test_skill_mirrors.py` green and exposes identical profile/query state across OpenCode, Claude Code, Codex, ZCode, and Antigravity.
- **Status:** Open (verified defect).

#### ARCH-02 — Workday `mapWorkday` emits malformed URLs that break `detectBoard` → `detailWorkday` round-trip (`applyos`)
- **Severity:** High
- **Evidence:** `applyos/packages/company-scraper/src/connectors/workday.ts:41, 85, 93-105`, `applyos/packages/company-scraper/src/detect.ts:31-43`.
- **Actual Impact & Reproduction:** `mapWorkday` constructs `https://${tenant}.myworkdayjobs.com/en-US/${ref}` (omitting `.${instance}` and `/${site}`, and creating `//` when `externalPath` starts with `/`). Feeding a scraped JioStar URL into `applyos apply <url>` causes `detectBoard` to default `instance` to `"3"` (instead of `102`) and misparse `site = "job"`, failing `detailWorkday`.
- **Recommended Fix:** Pass `instance` and `site` into `mapWorkday` and construct `https://${tenant}.${instance}.myworkdayjobs.com/en-US/${site}${path}` identically to `mapWorkdayDetail` (`workday.ts:85`).
- **Acceptance Criteria:** Any URL emitted by `searchWorkday` parses via `detectBoard` back to the exact `tenant/site/instance` tuple and resolves via `detailWorkday`.
- **Status:** Open (verified defect).

#### ARCH-03 — `careers-search` Workday `detectBoards` drops `wd<N>` instance and rejects hyphenated slugs
- **Severity:** High
- **Evidence:** `.agents/skills/careers-search/cli/src/detect.ts:36-37`, `.agents/skills/careers-search/cli/src/connectors/enterprise.ts:266-270, 315-331`, `.agents/skills/careers-search/cli/tests/cli-flag-validation.test.ts:145`.
- **Actual Impact & Reproduction:** `detectBoards("https://flipkart.wd3.myworkdayjobs.com/en-US/Flipkart/job/SDE-2_1234")` emits `slug: "flipkart/Flipkart"`, dropping `wd3`. `workdayDetail` defaults `parts[2] ?? "1"`, querying `flipkart.wd1.myworkdayjobs.com` instead of `wd3`. Hyphenated tenants/sites fail `[a-z0-9]+` / `[a-zA-Z0-9]+`.
- **Recommended Fix:** Capture `wd(\d+)`, include instance in `slug` (`"${m[1]}/${m[2]}/${m[3]}"`), allow `[a-zA-Z0-9_-]+`, and update the test pin at `cli-flag-validation.test.ts:145`.
- **Acceptance Criteria:** `detectBoards` preserves `wd<N>` and hyphenated names; `workdayDetail` hits the matching `wd<N>` host.
- **Status:** Open (verified defect).

#### ARCH-04 — `parseWwrRss` wipes `<![CDATA[...]]>` items and skips attributed tags (`applyos`)
- **Severity:** High
- **Evidence:** `applyos/packages/portals/src/weworkremotely.ts:15-33, 37`, `applyos/packages/core/src/format.ts:17`.
- **Actual Impact & Reproduction:** `parseWwrRss` matches `<${tag}>` literally (missing `<guid isPermaLink="false">`), then passes raw inner XML into `stripHtml`, whose `/<[^>]+>/g` strips `<![CDATA[...]]>` entirely to `""`. When RSS `<title>` or `<link>` is wrapped in CDATA, `mapWwr` drops every item silently.
- **Recommended Fix:** Match `<${tag}(?:\s[^>]*)?>([\s\S]*?)<\/${tag}>`, unwrap `<![CDATA[...]]>` before `stripHtml`, and avoid HTML tag stripping on URL/GUID/date fields.
- **Acceptance Criteria:** RSS items using CDATA and tag attributes parse non-empty `title`, `link`, `guid`, and `pubDate`.
- **Status:** Open (verified defect).

#### ARCH-05 — Matching gates fail valid English/multi-year/shorthand postings (`applyos`)
- **Severity:** High
- **Evidence:** `applyos/packages/matching/src/gates.ts:92-97` (`languageGate`), `111-149` (`sentenceAt`, `batchGate`), `152-211` (`firstMoney`, `stipendGate`, `ctcGate`).
- **Actual Impact & Reproduction:**
  1. `languageGate`: `/fluent\s+([a-z]+)/i` matches `"fluent in English"` as `"in"` → `FAIL`, while `"fluent English and fluent German"` passes because only the first match is checked.
  2. `batchGate`: `matchAll(near)` on `"2025/2026 batch only"` captures `2025` and consumes `"batch"`, dropping `2026` and failing 2026 graduates; `sentenceAt` backward scan omits `\n`.
  3. `firstMoney`: `"₹25k/month"` parses as `25` (ignoring `k`/`K`), failing student stipend floor; `"40 hours per month"` / `"20 days annually"` match `AMOUNT` without currency/pay context, false-failing `stipendGate` / flagging `ctcGate`.
- **Recommended Fix:** Support `fluent(?:\s+in)?\s+([a-z]+)` with `matchAll`; collect all `20\d{2}` years within batch sentences and stop backward scan on `\n`; support `[kK]` multipliers and require currency or compensation context for bare `per month` / `annually` numbers.
- **Acceptance Criteria:** Regression tests pass for `"fluent in English"`, `"fluent English and fluent German"`, `"2025/2026 batch only"`, `"₹25k per month"`, and `"40 hours per month"`.
- **Status:** Open (verified defect).

#### ARCH-06 — Invalid numeric CLI flags & positional argument ordering fail silently or misroute (`applyos`)
- **Severity:** High
- **Evidence:** `applyos/apps/cli/src/cli.ts:14-17, 109-111, 140`, `applyos/packages/company-scraper/src/cli.ts:45, 97`.
- **Actual Impact & Reproduction:**
  1. `--grad-year abc` / `--stipend-floor xyz` produce `NaN` in `floorArg` and `cmdRank`; falsy `NaN` silently disables `batchGate`/`stipendGate`/`ctcGate`.
  2. `cmdApply` (`cli.ts:140`) and `company-scraper` `cmdDetail`/`cmdDiscover` (`cli.ts:45, 97`) read `process.argv[3]` instead of the first non-flag positional argument; placing `--description` or `--board` before `<url|id>` causes `missing-arg` or sends `"--board"` as the job ID.
- **Recommended Fix:** Validate finite positive numbers in `floorArg` (reusing `gateFloors()` in `cmdRank`) and extract the first non-flag positional argument after the subcommand.
- **Acceptance Criteria:** Non-numeric floors exit 1 (`bad-arg`); flags preceding `<url|id>` resolve the positional target accurately.
- **Status:** Open (verified defect).

#### ARCH-07 — `loadProfile` leaves optional `Profile` fields unvalidated (`applyos`)
- **Severity:** High
- **Evidence:** `applyos/apps/cli/src/apply.ts:123-169`, `applyos/packages/docgen/src/pack.ts:128`, `applyos/packages/matching/src/gates.ts:74`.
- **Actual Impact & Reproduction:** If `profile.json` contains `"links": "https://github.com/u"` or `"location": 123`, `loadProfile` accepts it and `buildPack` (`profile.links.map`) or `locationGate` (`s.toLowerCase()`) throws an unhandled `TypeError`.
- **Recommended Fix:** Validate optional fields (`phone`, `location`, `summary` strings; `links` `string[]`; `stage` enum; `gradYear`, `stipendFloor`, `ctcFloor` finite numbers).
- **Acceptance Criteria:** Malformed optional profile fields reject loudly with `profile invalid: ...`.
- **Status:** Open (verified defect).

#### ARCH-08 — `collapseReqSpread` & `reqIdOf` falsely merge distinct roles (`applyos`)
- **Severity:** High
- **Evidence:** `applyos/packages/core/src/dedupe.ts:66-112` (`collapseReqSpread`, `reqIdOf`), `21` (`normalizeUrl`).
- **Actual Impact & Reproduction:** When `reqIdOf` returns `null`, `collapseReqSpread` falls back to `${company}|${title}` across distinct URLs/cities; `reqIdOf` uses unanchored `[0-9a-f-]{8,}` which matches English slug substrings like `"edded-de"` in `embedded-developer`; `[null, "Bengaluru"]` formats `" (+1 cities: Bengaluru)"`; `normalizeUrl` fails to strip `/` before `?query`.
- **Recommended Fix:** Require anchored numeric/hex ID segments containing at least one digit (`\d`), avoid collapsing distinct URLs solely on `company|title` without matching location, filter empty cities in spread labels, and normalize `parsed.pathname` before serializing.
- **Acceptance Criteria:** Distinct URLs like `.../embedded-developer` and `.../embedded-designer` never collapse; `normalizeUrl("https://x.com/job/?utm_source=a")` strips the trailing slash.
- **Status:** Open (verified defect).

#### ARCH-09 — `runUnifiedSearch` caps `--limit 0`, forces Amazon `IND`, and drops `truncated` signals (`applyos`)
- **Severity:** High
- **Evidence:** `applyos/apps/cli/src/scrape.ts:95, 99-107, 140`, `applyos/packages/company-scraper/src/search.ts:93, 118`.
- **Actual Impact & Reproduction:** `limit === 0` is capped at `fetchCap = 50`; `runUnifiedSearch` never passes `country` to `runCompanySearch`, so `--stage remote-global` or `-l Seattle` still filters Amazon to `"IND"`; `meta.truncated` ignores `notes.some(n => n.truncated)`.
- **Recommended Fix:** Respect `limit === 0` without a 50-row ceiling (or cap explicitly with `truncated: true`), clear Amazon's `IND` default for non-India/remote-global queries, and propagate `notes.some(n => n.truncated)` into `meta.truncated`.
- **Acceptance Criteria:** `meta.truncated` reflects per-source truncation; non-India searches do not force `country: "IND"`.
- **Status:** Open (verified defect).

#### ARCH-10 — Stale `CLAUDE.md` Candidate Profile & contradictory `/apply` Step 6 instructions across specs
- **Severity:** Medium
- **Evidence:** `CLAUDE.md:1-84`, `.claude/commands/setup.md:243, 359-360, 405`, `.claude/commands/apply.md:11, 96, 115, 153, 158, 333-337, 368`, `.claude/skills/upskill/SKILL.md:251`, `.claude/skills/job-scraper/SKILL.md:48, 78`.
- **Actual Impact & Reproduction:** Specs instruct `/setup` to populate `[PLACEHOLDER]`s in `CLAUDE.md` and instruct the `/apply` reviewer to read `CLAUDE.md`'s non-existent `Candidate Profile` section; `apply.md:337` tells the user to review before compiling even though Step 5 already compiled; `upskill/SKILL.md:251` prints a stale `upskill/` path; ~15 lines across specs contain broken `"input/"` grammar from a global `documents` → `input/` replace.
- **Recommended Fix:** Point all profile/truth references strictly to `01-candidate-profile.md` and `templates/cv-stock/main_example.tex`; fix `apply.md` Step 6 wording, `upskill` confirmation path, and `input/` typos.
- **Acceptance Criteria:** Zero references to `CLAUDE.md` Candidate Profile or `upskill/<filename>.md` remain; Step 6 reflects post-compile state.
- **Status:** Open (verified defect).

### Medium & Low Findings

#### ARCH-11 — Deprecated `gemini-research-expert` is the sole registered subagent; `.agents/skills/source-command-*` is incomplete; MCP specs are Claude-coupled
- **Severity:** Medium
- **Evidence:** `.claude/agents/gemini-research-expert.md`, `.opencode/agent/gemini-research-expert.md`, `.codex/agents/gemini-research-expert.toml`, `AGENTS.md:21-26, 64-65`, `.claude/commands/gmail-sync.md:13`, `.claude/commands/notion-sync.md:30-33`, `.claude/commands/html-report.md:107`.
- **Actual Impact:** Only 2 of 12 commands have `source-command-*` wrappers; `gmail-sync.md` and `notion-sync.md` hardcode Claude-specific MCP tool names/UI paths (`mcp__claude_ai_Gmail__*`, `claude mcp add`); all 3 agent directories still expose the non-functional `gemini -p` agent.
- **Recommended Fix:** Retire `gemini-research-expert` from live agent dirs, generalize MCP/tool instructions in `gmail-sync.md`/`notion-sync.md`, and align `AGENTS.md` with `source-command-*` coverage.
- **Status:** Open (verified defect).

#### ARCH-12 — Custom non-LaTeX templates break `/outcome` & `/interview` fallback archiving; re-applications collide on `<company>_<role>/`
- **Severity:** Medium
- **Evidence:** `.claude/commands/add-template.md:3, 163`, `.claude/commands/outcome.md:97, 118`, `.claude/commands/interview.md:26, 28`, `.claude/commands/apply.md:349, 366`, `input/README.md:121-126`.
- **Actual Impact:** `/outcome` and `/interview` hardcode `cv_draft.tex` / `*.tex`, missing `.typ` or other custom extensions; applying twice to the same company+role collides on `output/applications/<company>_<role>/`, keeping the old `job_posting.md` and `outcome.md`.
- **Recommended Fix:** Preserve the tracker `cv_file` extension (`cv_draft<ext>`) and suffix archive directories (`<company>_<role>_YYYY-MM-DD`) when the prior archive holds a final status.
- **Status:** Open (verified defect).

#### ARCH-13 — Tracker normalization, `channel` vocabulary, and CSV editing diverge across commands (no atomic CSV helper)
- **Severity:** Medium
- **Evidence:** `tools/rank_state.py:122-123` (`[^a-z0-9]` strip) vs `.claude/skills/upskill/SKILL.md:57` (keeps punctuation) vs `.claude/commands/html-report.md:24`; `html-report.md:50` vs `113` (Step 3 drops `portal` channel); `apply.md:343-366`, `outcome.md:150`, `gmail-sync.md:130` (manual LLM CSV edits).
- **Actual Impact:** `"Acme, Inc."` matches in `/rank` but misses in `/upskill`; `/html-report` channel chart omits `portal`; manual LLM CSV edits risk unquoted commas/newlines.
- **Recommended Fix:** Extract a shared Python `tools/tracker_io.py` helper using `csv` + `os.replace` and shared `norm()`, and align `html-report.md:113` with `portal`.
- **Status:** Open (verified defect).

#### ARCH-14 — Portal CLI parsing, filtering, and normalization inconsistencies across `.agents/skills/*-search`
- **Severity:** Medium
- **Evidence:**
  - Loose `parseInt` / silent flag defaults: `internshala`, `naukri`, `remoteok`, `remotive`, `unstop`, `wayup`, `wellfound`, `weworkremotely`, `careers`, `cutshort`, `linkedin` `cli.ts` (details in [TESTING_AUDIT.md](TESTING_AUDIT.md) & code lines cited below).
  - `careers-search/cli/src/connectors/ats.ts:42` (`greenhouseSearch` skips `decodeHtmlEntities` before `stripHtmlTags`, leaving literal HTML tags in descriptions).
  - `linkedin-search/cli/src/helpers.ts:101-103, 191` (`parseJobDetail` calls `stripTags` which runs `.replace(/\s+/g, " ")`, collapsing all `\n` line breaks).
  - `internshala-search`, `naukri-search`, `unstop-search` `--jobage` UTC-midnight cutoff drops N-day-old postings; `naukri-search` `expStr.includes("0")` (`search.ts:124`) rejects `"10-15 Yrs"` for `--experience >= 1` and single-number `--salary 10` (`search.ts:162`) is a no-op.
  - `wellfound-search/cli/src/commands/search.ts:183` (`includes('k')` matches `"stock"`), `remoteok-search/cli/src/helpers.ts:64` (`toLocaleString()` without `"en-US"`), `wayup-search/cli/src/commands/search.ts:137, 150-164` (`limit` applied before location/pagination and score-0 rows not dropped), `cutshort-search` (`search.ts:94` emits `_id` while `detail.ts:17` expects slug), `careers-search` Workday `toIsoDate` returns `null` for `"Posted N Days Ago"`.
  - `weworkremotely-search/cli/src/helpers.ts:124-127` (`extractTagContent` leaves `<![CDATA[...]]>` raw); `wellfound-search/cli/src/commands/detail.ts:49` (reads only first JSON-LD script); `wellfound-search/cli/src/helpers.ts:193` (fabricates `"Remote"` when `locationNames` is empty).
- **Recommended Fix:** Centralize strict int/enum flag validation, UTC-day `--jobage` comparison, and CDATA/entity-safe text helpers in `.agents/skills/cli-shared/`, and fix per-CLI filters/parsers listed above.
- **Status:** Open (verified defect).

#### ARCH-15 — Cross-platform POSIX shell failures on Windows (`SETUP.md`, `reset.md`, `rank.md`, `setup.md`, `CLAUDE.md`)
- **Severity:** Medium
- **Evidence:** `.claude/commands/reset.md:258-263` (`rm -rf`), `.claude/commands/rank.md:31, 110, 140` (`python3`), `.claude/commands/setup.md:26` (`&&`), `CLAUDE.md:73` (`for ...; do ...`), `SETUP.md:82-85, 112-115, 250, 255` (`cd ..` lands in `templates/` or `output/`, not repo root).
- **Recommended Fix:** Use Python helpers for file deletion/fetching, avoid `&&` in shared commands, and fix `cd ../..` depths in `SETUP.md`.
- **Status:** Open (verified defect).

#### ARCH-16 — `applyos` connector, matching & docgen precision defects (`rank_state.py`, `tools/salary_lookup.py`, `applyos`)
- **Severity:** Medium
- **Evidence:**
  - `applyos/packages/company-scraper/src/connectors/workday.ts:20-29` (`"Posted 30+ Days Ago"`, `"Posted Today"`, `"Posted Yesterday"` return `null`), `smartrecruiters.ts:25` (unvalidated `.slice(0,10)`), `lever.ts:21` (unsafe `new Date(createdAt)`), `greenhouse.ts:55` (`company: slug`), `company-scraper/src/cli.ts:44-84` (omits `workday` detail, requires `--company` for SmartRecruiters URLs), `remoteok.ts:30-37` (slices before filtering), `unstop.ts:24` / `freehire.ts:21` (empty company / unguarded `.slice` on non-string date), `core/src/stages.ts:25` (omits `LOCATION_ALIASES`).
  - `applyos/packages/matching/src/score.ts:26-40, 67` (`skillOverlap` substring match `"go"` in `"going"`, `"ai"` in `"maintain"`; `gaps.slice(0, 4)` hides gate flags).
  - `applyos/packages/docgen/src/pack.ts:50-74, 109` (`w.length > 3` drops `sql`/`aws`/`gcp`/`c++`; unblocked JD prose crowds out technical keywords; `selectBullets` drops >4 bullets).
  - `tools/rank_state.py:262, 265, 305` (`bool` accepted as numeric; `Infinity` raises unhandled `OverflowError`; non-string `key` raises `TypeError` in `seen.get(key)`).
  - `tools/salary_lookup.py:120, 126, 324, 340` (`metadata.index_baseline: null` causes `TypeError` in `format_entry`; `bool` passes `--validate`).
  - `tools/convert_salary_excel.py:57, 265, 388` (`bool`/`NaN`/`Infinity` written to JSON; whitespace-only company emits `""`; non-atomic output file open).
  - `tools/lint_skills.py:57` (skips YAML-list `allowed-tools`); `tools/check_framework_version.py:76` (rejects newly added framework `.md` files).
- **Recommended Fix:** Fix type/boundary guards in Python tools, add word-boundary skill matching and tech-keyword weighting in `applyos`, and standardize connector date/company fallbacks.
- **Status:** Open (verified defect).

#### ARCH-17 — `/html-report` accessibility, contrast, and layout defects
- **Severity:** Medium
- **Evidence:** `.claude/commands/html-report.md:80, 89-94, 101-106, 120`.
- **Actual Impact:** Status colors (`#f59e0b`, `#22c55e`, `#3b82f6`) against white fail WCAG AA contrast (<4.5:1); truncated `Notes` rely on `title`-only tooltips (inaccessible to keyboard/touch/screen-reader users); filters lack `<label>`/`aria-label` and `aria-live="polite"` status; 9-column table lacks `overflow-x: auto` wrapper.
- **Recommended Fix:** Mandate dark-text/light-tint badge pairs (`>= 4.5:1`), expandable `<details>`/`<button>` notes, explicit filter labels + live region, and responsive table scroll wrapper.
- **Status:** Open (verified defect).

#### ARCH-18 — `/reset` & `/setup` leave `templates/cv-stock/*.tex` and `workspace/` inconsistent; empty `\address{}{}{}` aborts `moderncv`
- **Severity:** Low
- **Evidence:** `.claude/commands/reset.md:79-80, 287`, `.claude/commands/setup.md:382-383`, `templates/cv-stock/main_example.tex:47-50`, `.claude/skills/job-application-assistant/05-cv-templates.md:69-73`.
- **Recommended Fix:** Instruct `/setup` to delete `\address{...}` when location is empty and to overwrite prior personal details in `templates/cv-stock/*.tex` cleanly; clarify `/reset` scope vs `workspace/` and `templates/`.
- **Status:** Open (verified defect).

---

## 3. Assumptions & Improvement Suggestions (Non-Defects)

- **Ashby & Salesforce in `applyos/`:** Legacy `.agents/skills/careers-search` supports Ashby and Salesforce, whereas `applyos/packages/company-scraper` intentionally covers 5 boards (`amazon`, `greenhouse`, `lever`, `smartrecruiters`, `workday`). Confirm if parity is desired before adding connectors.
- **Portal Schema Unification:** `.agents/skills/*-search` outputs vary slightly (`date` ISO vs RFC2822, `location` `null` vs `""`, `meta.total`/`truncated`). Standardizing on `@applyos/core` contract or `cli-shared` schema helpers is an improvement if the 12 CLIs remain active alongside `applyos/`.
- **Unknown CLI Flag Rejection:** `applyos` (`cliArg`) silently ignores misspelled flags (e.g. `--qurey`). Adding a per-subcommand allowlist check would improve DX.
- **`opencode.json` Syntax Verification:** Audited statically (`permissions` array format matches `tools/security_guards.py` and `tests/test_opencode_config.py`); live execution under the target OpenCode binary was outside this read-only audit.
