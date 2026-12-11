# ApplyOS Master Technical Audit (P1)

**Audit Date:** 2026-12-06  
**Baseline:** [BASELINE.md](BASELINE.md) (`standalone` @ `add2c23`)  
**Repository:** `https://github.com/MaithreshVaddi-27/ApplyOS.git`  
**Mode:** Read-only deep technical audit (zero code, dependency, config, or Git state changes).

---

## 1. Executive Summary

ApplyOS is a well-documented, disciplined local-first job application framework combining:
1. A canonical markdown workflow engine (`.claude/` specs + `.opencode/`/`.codex/`/`.agents/` adapters),
2. 12 standalone zero-dependency Bun/TypeScript portal CLIs (`.agents/skills/*-search/cli/` + `cli-shared`),
3. A clean-room TypeScript/Bun engine monorepo (`applyos/`: `apps/cli` + 5 packages), and
4. Stdlib-first Python guards/tooling (`tools/`, `tools/salary_lookup.py`), stock `moderncv` LaTeX templates, and multi-OS GitHub Actions CI.

The security posture of `.claude/settings.json`, `opencode.json`, `.gitignore`, and `tools/security_guards.py` reflects strong prior hardening, and the offline Python (`492` tests) and portal CLI (`495` pass / `21` skip) suites are healthy. However, our audit identified **verified defects** across five high-impact themes:

1. **Security & Trust Boundary Holes:** Skill-level `allowed-tools` in `job-application-assistant/SKILL.md:7` grants unrestricted `Bash` (bypassing `.claude/settings.json`); `security_guards.py` has multi-token wildcard (`bun run *`) and case-sensitive `defaultMode` gaps; `/gmail-sync` ingests full external email bodies with zero prompt-injection defenses or CSV formula sanitization; `robots_check.py`, `detectBoard` (`applyos`), and 5 portal `detail` CLIs lack SSRF/scheme/hostname-spoofing validation; and `09-web-research.md` interpolates untrusted URLs into shell commands with an undefined `$SCRATCHPAD` that leaks `page.html` into the repo root.
2. **Runtime & Onboarding Drift:** `/setup` never updates `.agents/skills/` mirrors, immediately breaking `test_skill_mirrors.py` and leaving ZCode/Codex/Antigravity on placeholder profiles; workflow specs still tell `/setup` and `/apply` reviewers to read a `Candidate Profile` section in `CLAUDE.md` that no longer exists.
3. **Engine & Portal Correctness Gaps:** `applyos` Workday `mapWorkday` builds broken URLs that fail `detailWorkday` round-trips; `careers-search` Workday `detectBoards` drops `wd<N>`; `parseWwrRss` wipes `<![CDATA[...]]>` items; `matching/src/gates.ts` fails `"fluent in English"`, drops 2nd years in `"2025/2026 batch"`, misses `"₹25k/month"`, and false-fails `"40 hours per month"`; `dedupe.ts` falsely merges distinct roles via unanchored `reqIdOf`.
4. **Performance & Context Waste:** `/rank` strips cached `description` fields in `rank_state.py cmd_candidates`, nullifying the 14-day description cache while `/scrape`, `/notion-sync`, and `/upskill` read the entire append-only `seen_jobs.json` into LLM context; `robots_check.py` has a ReDoS vector and `robotsAllows` hangs on stalled bodies.
5. **Testing & Build Readiness:** `applyos/` fails 11/22 test files and all `typecheck` scripts locally until `bun install --frozen-lockfile` is run; 4 portal CLI flag-validation test suites hit live external endpoints during default CI runs; portal CLIs lack tracked `bun.lock` files.

---

## 2. Detailed Reports

- [ARCHITECTURE_AUDIT.md](ARCHITECTURE_AUDIT.md) — Topology, dual-layer orchestration, ATS/portal normalization, matching/dedupe/docgen, persistence, cross-OS & accessibility (`ARCH-01`–`ARCH-18`).
- [SECURITY_AUDIT.md](SECURITY_AUDIT.md) — Allowlists, `opencode.json` parity, prompt injection, SSRF, LaTeX/CSV/shell/ANSI injection, `.gitignore` & CI supply-chain (`SEC-01`–`SEC-14`).
- [PERFORMANCE_AUDIT.md](PERFORMANCE_AUDIT.md) — LLM context budgets, broken description cache, ReDoS/timeouts, pacing, retries, redundant regex & disk I/O (`PERF-01`–`PERF-12`).
- [TESTING_AUDIT.md](TESTING_AUDIT.md) — `applyos/` workspace resolution, live-network test leaks, CI matrix/pinning gaps, warnings, stale doc/test pins (`TEST-01`–`TEST-08`).

---

## 3. Master Finding Index (Verified Defects Only)

| ID | Sev | Area | Summary | Primary Evidence | Report |
|---|---|---|---|---|---|
| `SEC-01` | **Critical** | AuthZ / Skills | Skill `allowed-tools` grants bare `Bash`, bypassing `.claude/settings.json` | `.claude/skills/job-application-assistant/SKILL.md:7`, `.claude/settings.json:4` | [SECURITY](SECURITY_AUDIT.md) |
| `SEC-02` | High | Guards / Parity | `opencode.json` multi-token wildcard (`bun run *`) & action parity bypass | `tools/security_guards.py:419-465, 518-550` | [SECURITY](SECURITY_AUDIT.md) |
| `SEC-03` | High | Guards / Mode | Case-sensitive `FORBIDDEN_PERMISSION_MODES` check | `tools/security_guards.py:186-192, 278` | [SECURITY](SECURITY_AUDIT.md) |
| `SEC-04` | High | Prompt / CSV Injection | `/gmail-sync` ingests raw `FULL_CONTENT` emails without trust boundary or CSV formula sanitization | `.claude/commands/gmail-sync.md:53-67, 130-136` | [SECURITY](SECURITY_AUDIT.md) |
| `SEC-05` | High | SSRF / URL | Missing scheme/host allowlists in `robots_check.py`, `detectBoard`, and 5 portal `detail` CLIs | `tools/robots_check.py:122-147`, `applyos/.../detect.ts:17-43`, `5 CLIs detail.ts` | [SECURITY](SECURITY_AUDIT.md) |
| `SEC-06` | High | Shell / Leak | `09-web-research.md` shell-interpolates URLs and leaks `page.html` via unset `$SCRATCHPAD` | `.claude/skills/job-application-assistant/09-web-research.md:38, 50-53, 66-75` | [SECURITY](SECURITY_AUDIT.md) |
| `ARCH-01` | High | Mirrors / Runtimes | `/setup`, `/expand`, `/reset` break `.claude` ↔ `.agents` parity & non-Claude runtimes | `.claude/commands/setup.md`, `tests/test_skill_mirrors.py` | [ARCHITECTURE](ARCHITECTURE_AUDIT.md) |
| `ARCH-02` | High | ATS / Round-trip | `applyos` `mapWorkday` builds broken URLs failing `detectBoard` → `detailWorkday` | `applyos/packages/company-scraper/src/connectors/workday.ts:41` | [ARCHITECTURE](ARCHITECTURE_AUDIT.md) |
| `ARCH-03` | High | ATS / Round-trip | `careers-search` Workday `detectBoards` drops `wd<N>` and rejects hyphens | `.agents/skills/careers-search/cli/src/detect.ts:36-37` | [ARCHITECTURE](ARCHITECTURE_AUDIT.md) |
| `ARCH-04` | High | Portal Parsing | `applyos` `parseWwrRss` wipes `<![CDATA[...]]>` items to `""` | `applyos/packages/portals/src/weworkremotely.ts:15-33` | [ARCHITECTURE](ARCHITECTURE_AUDIT.md) |
| `ARCH-05` | High | Matching Gates | `languageGate` fails `"fluent in English"`; `batchGate` drops 2nd year; `firstMoney` drops `k` & false-fails counts | `applyos/packages/matching/src/gates.ts:92-211` | [ARCHITECTURE](ARCHITECTURE_AUDIT.md) |
| `ARCH-06` | High | Engine CLI | `NaN` numeric floors disable gates silently; `process.argv[3]` breaks flag-first invocations | `applyos/apps/cli/src/cli.ts:14-17, 109-111, 140`, `company-scraper/src/cli.ts:45, 97` | [ARCHITECTURE](ARCHITECTURE_AUDIT.md) |
| `ARCH-07` | High | Validation / Docgen | `loadProfile` leaves optional fields unvalidated, causing `TypeError` in `docgen`/`matching` | `applyos/apps/cli/src/apply.ts:123-169` | [ARCHITECTURE](ARCHITECTURE_AUDIT.md) |
| `ARCH-08` | High | Deduplication | `collapseReqSpread` & unanchored `reqIdOf` falsely merge distinct roles | `applyos/packages/core/src/dedupe.ts:66-112` | [ARCHITECTURE](ARCHITECTURE_AUDIT.md) |
| `ARCH-09` | High | Scrape Fan-in | `runUnifiedSearch` caps `--limit 0` at 50, forces Amazon `IND`, drops `truncated` | `applyos/apps/cli/src/scrape.ts:95, 99-107, 140` | [ARCHITECTURE](ARCHITECTURE_AUDIT.md) |
| `PERF-01` | High | Context Budget | `/scrape`, `/notion-sync`, `/upskill` read full append-only `seen_jobs.json` into LLM context | `.claude/skills/job-scraper/SKILL.md`, `notion-sync.md`, `upskill/SKILL.md` | [PERFORMANCE](PERFORMANCE_AUDIT.md) |
| `PERF-02` | High | Cache / Network | `rank_state.py cmd_candidates` strips cached `description`, breaking `/rank`'s 14d cache | `tools/rank_state.py:176-186`, `.claude/commands/rank.md:70` | [PERFORMANCE](PERFORMANCE_AUDIT.md) |
| `PERF-03` | High | ReDoS / Timeout | `robots_check.py` regex ReDoS & `robotsAllows` hangs on stalled `robots.txt` body | `tools/robots_check.py:108`, `applyos/packages/core/src/robots.ts:42-44` | [PERFORMANCE](PERFORMANCE_AUDIT.md) |
| `TEST-01` | High | Build / Tests | `applyos` fails 11/22 test files & all 18 `typecheck` scripts without `bun install` | `applyos/package.json`, `applyos/*/tests/` | [TESTING](TESTING_AUDIT.md) |
| `TEST-02` | High | Test Hygiene | 4 portal `cli-flag-validation` suites hit live external APIs during default CI runs | `.agents/skills/{freehire,linkedin,naukri,remoteok}-search/cli/tests/` | [TESTING](TESTING_AUDIT.md) |
| `TEST-03` | High | CI Supply Chain | Portal CLIs lack tracked `bun.lock` while `ci.yml` hashes them & runs unpinned `bun install` | `.gitignore:3-5`, `.github/workflows/ci.yml:278-285` | [TESTING](TESTING_AUDIT.md) |
| `ARCH-10`–`18` | Med/Low | Specs / Portals / UX | Stale `CLAUDE.md` refs; deprecated `gemini-research-expert`; custom-template archiving & re-apply collisions; tracker norm/CSV gaps; portal CLI validation/date/salary/HTML bugs; Windows POSIX breaks; `/html-report` WCAG contrast & a11y; Python tool edge cases | See [ARCHITECTURE_AUDIT.md](ARCHITECTURE_AUDIT.md) | [ARCHITECTURE](ARCHITECTURE_AUDIT.md) |
| `SEC-07`–`14` | Med/Low | Hardening | LaTeX injection & missing `--no-shell-escape`; un-fenced workflows; `output/cv/` asset leaks; RFC 9309 edge bugs; CI image digests & `${{ matrix.tool }}`; entity double-decode; ANSI/Poppler guards | See [SECURITY_AUDIT.md](SECURITY_AUDIT.md) | [SECURITY](SECURITY_AUDIT.md) |
| `PERF-04`–`12` | Med/Low | Perf / Reliability | Unbounded fan-out; missing pacing & `Retry-After`; `fetchJson` 4xx retry waste; `runApplyBatch` loop I/O; `detailLever` full board pull; `rank_state.py` lock race; `tools/salary_lookup.py` regex repetition | See [PERFORMANCE_AUDIT.md](PERFORMANCE_AUDIT.md) | [PERFORMANCE](PERFORMANCE_AUDIT.md) |
| `TEST-04`–`08` | Med | Testing / Docs | `SyntaxWarning` in `test_setup_command.py`; CI Python 3.10 gap & `--check-ats` missing; `generate_setup_guide.py` count/version drift; `tsconfig.json` drift; tautological `rank.test.ts:33` | See [TESTING_AUDIT.md](TESTING_AUDIT.md) | [TESTING](TESTING_AUDIT.md) |

---

## 4. 13-Area Coverage Matrix

1. **Architecture, modules, entry points & data flows:** Dual-layer design (`.claude/` specs + `applyos/` clean-room engine + `.agents/skills/*-search` CLIs). Key breaks in mirror parity (`ARCH-01`), Workday round-trips (`ARCH-02`, `ARCH-03`), and stale `CLAUDE.md` references (`ARCH-10`).
2. **Backend, frontend, CLI/TUI & APIs:** No web backend/server; CLI surfaces are `applyos`, `company-scrape`, 12 portal Bun CLIs, and Python tools; static self-contained HTML dashboard via `/html-report`. Issues: `ARCH-06`, `ARCH-09`, `ARCH-14`, `ARCH-17`, `SEC-14`.
3. **AI/LLM integrations, agents & provider abstractions:** Multi-runtime adapters (`AGENTS.md`, `.claude/`, `.opencode/`, `.codex/`, `.agents/skills/`) with thin-pointer enforcement, plus deprecated `gemini-research-expert` subagent and Claude-specific MCP/tool coupling (`ARCH-11`, `PERF-01`).
4. **Job discovery, ATS integrations & data normalization:** 12 portal CLIs + 5 `applyos` ATS boards + 6 `applyos` portal adapters. Defects in Workday URLs/dates, WWR CDATA RSS parsing, Greenhouse double-encoded HTML, Naukri/Internshala/Unstop/Wellfound/RemoteOK filters (`ARCH-02`–`ARCH-04`, `ARCH-14`, `ARCH-16`).
5. **Resume parsing, tailoring & document generation:** `/setup`, `/apply` drafter-reviewer loop, `moderncv` LaTeX templates (`lualatex` + `verify_pdf.py`), and `applyos` `packages/docgen`. Issues: `ARCH-07`, `ARCH-12`, `ARCH-16` (`docgen` keyword length/bullet cap), `ARCH-18`, `SEC-07`, `SEC-09`.
6. **Matching, ranking, deduplication & application tracking:** 7 gates + weighted scoring in `applyos` `packages/matching` and `.claude/commands/rank.md`, `tools/rank_state.py`, `dedupe.ts`, and CSV tracker. Issues: `ARCH-05`, `ARCH-08`, `ARCH-12`, `ARCH-13`, `ARCH-16`, `PERF-02`, `PERF-09`.
7. **Database, persistence, migrations & exports:** Local JSON/CSV/Markdown persistence (`seen_jobs.json`, `job_search_tracker.csv`, `gmail_sync/state.json`, `notion_sync.json`, `salary_data.json`, `output/applications/`). No SQL DB; lacks atomic CSV helper (`ARCH-13`), file locking (`PERF-09`), and non-LaTeX/re-application archive isolation (`ARCH-12`).
8. **Authentication, authorization, secrets & privacy:** Local CLI/MCP-delegated auth (no stored OAuth secrets in repo), strict `.gitignore` + `security_guards.py` PII protection. Breaches in `SKILL.md` bare `Bash` (`SEC-01`), `opencode.json` parity (`SEC-02`), `defaultMode` casing (`SEC-03`), `output/cv/` asset rules (`SEC-09`).
9. **Prompt injection, unsafe automation & external actions:** Threat model documented in `SECURITY.md`, guarded for `/apply`, partially guarded for `/rank`, missing/bypassable in `/gmail-sync` (`SEC-04`), `09-web-research.md` (`SEC-06`), `/scrape`/`/interview`/`/upskill`/`/notion-sync` (`SEC-08`), SSRF (`SEC-05`), LaTeX/CSV/ANSI injection (`SEC-07`, `SEC-12`, `SEC-13`).
10. **Error handling, retries, rate limits & concurrency:** Exponential backoff in portal CLIs and retry in `applyos/packages/core/src/fetch.ts`, with gaps in 4xx retries (`PERF-06`, `PERF-11`), missing `Retry-After` & per-host pacing (`PERF-05`), unbounded fan-out (`PERF-04`), and `robotsAllows` timeout (`PERF-03`).
11. **Performance, memory, dependencies & maintainability:** Zero runtime JS/TS deps; stdlib-first Python. Bottlenecks in LLM context loading of `seen_jobs.json` (`PERF-01`, `PERF-02`), `rank_state.py` (`PERF-09`), `tools/salary_lookup.py` (`PERF-10`), `robots_check.py` ReDoS (`PERF-03`), and `runApplyBatch` repeated disk reads (`PERF-07`).
12. **Testing, CI/CD, installation & cross-platform compatibility:** Strong Python/guard test discipline (`492` Python + `495` portal CLI tests pass), blocked locally on `applyos` (`TEST-01`) without `bun install --frozen-lockfile`, live-network leaks in 4 portal suites (`TEST-02`), unpinned portal installs (`TEST-03`), Windows POSIX shell breaks (`ARCH-15`), CI pinning/matrix gaps (`SEC-11`, `TEST-04`–`TEST-08`).
13. **UX, accessibility & developer experience:** Clean docs (`PROJECT_MAP.md`, `SETUP.md`), but `/html-report` lacks WCAG AA badge contrast, keyboard-accessible notes, filter labels, and responsive scroll wrappers (`ARCH-17`); `/reset`, `SETUP.md`, and `/apply` Step 6 have stale instructions (`ARCH-10`, `ARCH-15`, `ARCH-18`).

---

## 5. Verified Defects vs. Assumptions & Improvement Suggestions

- **Verified Defects (Section 3 & 4 detail files):** Every finding tagged `ARCH-*`, `SEC-*`, `PERF-*`, or `TEST-*` was directly verified in source files, git state, or observed test output during P0/P1.
- **Assumptions & Unverified Areas (Require Live Execution / Maintainer Decision):**
  - OpenCode `"permissions"` array syntax in `opencode.json` was verified against `tools/security_guards.py` and `tests/test_opencode_config.py`, not against an installed OpenCode runtime binary.
  - `applyos` `typecheck` and the 11 failing `applyos` workspace test files were not executed post-install because dependency installation was out of bounds for this read-only audit.
  - Live portal endpoints, Gmail MCP, and Notion MCP integrations were not executed (read-only/offline policy).
  - Improvement suggestions (read-only subagent roles, `applyos` vs `careers-search` Ashby/Salesforce parity, concurrent cross-host `runCompanySearch`, `defusedxml` recommendation, `security_guards.py` extra keys, vendored skill token trimming) are clearly separated in each domain audit report.

---

## 6. Recommended Remediation Order

1. **Immediate Security & Safety (`P0`):** `SEC-01` (remove bare `Bash` in `job-application-assistant/SKILL.md` + guard in `security_guards.py`), `SEC-02`/`SEC-03` (`security_guards.py` wildcard/action/case-insensitive `defaultMode`), `SEC-04` (`/gmail-sync` trust boundary + CSV formula sanitization), `SEC-05` (SSRF/host validation in `robots_check.py`, `detectBoard`, 5 portal `detail` CLIs), `SEC-06` (`tools/fetch_page.py` replacing `$SCRATCHPAD`/`curl` shell interpolation).
2. **Engine & Portal Correctness (`P1`):** `ARCH-02`/`ARCH-03` (Workday URL/instance round-trip), `ARCH-04` (WWR CDATA RSS), `ARCH-05` (matching gates), `ARCH-06`/`ARCH-07` (`applyos` CLI flag & profile validation), `ARCH-08`/`ARCH-09` (dedupe & `runUnifiedSearch`), `PERF-03` (ReDoS & `robotsAllows` body timeout).
3. **Agent Specs, State Helpers & Cross-OS (`P1`):** `ARCH-01` (mirror/profile separation), `PERF-01`/`PERF-02` (`rank_state.py` cache projection & state helpers for `/scrape`/`/notion-sync`/`/upskill`), `ARCH-13` (atomic `tracker_io.py`), `ARCH-10`–`ARCH-12`, `ARCH-15`, `ARCH-17`, `SEC-07`–`SEC-09`.
4. **Testing & CI Hygiene (`P2`):** `TEST-02` (gate live tests in 4 portal suites), `TEST-03`/`SEC-11` (CI Bun pinning, `${{ matrix.tool }}` env var, container digests), `TEST-04`–`TEST-08` (`SyntaxWarning`, Python 3.10 matrix, `--check-ats`, `generate_setup_guide.py` refresh, missing regression tests).
