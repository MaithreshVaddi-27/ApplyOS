# ApplyOS Testing, CI/CD & Quality Audit

**Audit Date:** 2026-12-06  
**Baseline:** [BASELINE.md](BASELINE.md) (`standalone` @ `78813db`)  
**Observed Suite Totals:**
- Python unit suite (`python3 -m unittest discover -s tests -t .`): **492 tests** across 36 files (`491 pass, 1 skipped`, `7.74s`).
- Portal CLIs (`bun run test` across `.agents/skills/*-search/cli`): **495 pass, 21 skip, 0 fail** across 47 files.
- `applyos/` monorepo (`bun run test`): **67 pass, 11 fail (11 errors)** across 22 files (164 static `test()`/`it()` declarations) due to missing `node_modules/`.
- `tsc --noEmit` (`applyos` and portal CLIs): **exit 127 (`tsc: command not found`)** due to missing `node_modules/`.

---

## 1. Verified Testing, CI/CD & Build Defects

### High Findings

#### TEST-01 — `applyos/` engine tests (11/22 files) and all 18 `typecheck` scripts fail out-of-the-box without `bun install`
- **Severity:** High
- **Evidence:** `applyos/package.json`, `applyos/apps/cli/tests/*.test.ts`, `applyos/packages/*/tests/*.test.ts`, `applyos/*/tsconfig.json`, `.agents/skills/*/cli/tsconfig.json`.
- **Actual Impact & Reproduction:** Without running `bun install --frozen-lockfile` inside `applyos/` (and `bun install` inside each of the 12 `.agents/skills/*-search/cli` directories), `bun run test` in `applyos/` fails 11 test files with `Cannot find module '@applyos/...'` (workspace symlinks live only in `node_modules/@applyos/*`), and `tsc --noEmit` fails with exit 127 across all 6 engine packages + 12 portal CLIs. Notably, `bun run` resolves `workspace:*` without `node_modules/`, whereas `bun test` does not, and `tsconfig.json` lacks `compilerOptions.paths` mappings.
- **Recommended Fix:** Document `cd applyos && bun install --frozen-lockfile` prominently alongside the portal-CLI install step in `SETUP.md` and `AGENTS.md`, and optionally add workspace `paths` in `applyos/` `tsconfig.base.json` if zero-install resolution is desired (though `typescript`/`@types/bun` still require `bun install`).
- **Acceptance Criteria:** After `bun install --frozen-lockfile`, `cd applyos && bun run test` passes all 164 tests and `bun run --filter '*' typecheck` exits 0; after `bun install` in `.agents/skills/*-search/cli`, all 12 `typecheck` scripts pass.
- **Status:** Open (verified on this checkout).

#### TEST-02 — 4 portal CLI test suites execute live external network requests during default offline CI runs
- **Severity:** High
- **Evidence:**
  - `.agents/skills/freehire-search/cli/tests/cli-flag-validation.test.ts:62-65, 151-159, 191-194, 214-219`
  - `.agents/skills/linkedin-search/cli/tests/cli-flag-validation.test.ts:31-35, 204-207, 227-234`
  - `.agents/skills/naukri-search/cli/tests/cli-flag-validation.test.ts:91-97, 109-115, 125-131`
  - `.agents/skills/remoteok-search/cli/tests/cli-flag-validation.test.ts:95-101, 114-120` (measured `7.46s` in P0 test run vs `0.16–0.85s` for offline suites)
  - `.github/workflows/ci.yml:10-14` & `CONTRIBUTING.md:54` ("CI deliberately makes no live portal requests")
- **Actual Impact & Reproduction:** Running `bun run test` inside those 4 CLIs spawns real CLI searches without `APPLYOS_LIVE_TESTS` gating or `fetch` mocking. In CI, this violates the repo's explicit no-live-CI policy (including LinkedIn ToS boundary) and turns external portal outages/rate-limits into flaky CI failures.
- **Recommended Fix:** Gate valid-filter acceptance cases in `cli-flag-validation.test.ts` behind `APPLYOS_LIVE_TESTS=1` (or test flag acceptance via mocked/in-process `parseFlags`/search runner) while keeping invalid-flag exit-1 tests offline.
- **Acceptance Criteria:** Running `bun run test` across all 12 portal CLIs with no network access (or `APPLYOS_LIVE_TESTS` unset) makes zero outbound HTTP requests and completes in `<1s` per CLI.
- **Status:** Open (verified defect).

#### TEST-03 — Portal CLI dependencies are unpinned (no `bun.lock`) while `ci.yml` hashes non-existent `bun.lock` files
- **Severity:** High
- **Evidence:** `.gitignore:3-5` (`bun.lock`, `!applyos/bun.lock`), `.github/workflows/ci.yml:278-285` (`hashFiles('.agents/skills/*/cli/bun.lock', ...)` and unpinned `bun install`).
- **Actual Impact:** None of the 12 portal CLIs have a `bun.lock` file, so `ci.yml`'s cache key partially hashes missing files and `bun install` resolves `"typescript": "^5.9.3"` unpinned, without `--frozen-lockfile` or `bun-version-file`.
- **Recommended Fix:** Either generate and track `bun.lock` for portal CLIs (matching `applyos/bun.lock`) or consolidate devDependencies, and pass `bun-version-file: applyos/.bun-version` to `cli-checks` in `ci.yml`.
- **Acceptance Criteria:** `cli-checks` pins Bun version via `applyos/.bun-version` and installs deterministically.
- **Status:** Open (verified defect).

### Medium Findings

#### TEST-04 — `SyntaxWarning` in `tests/test_setup_command.py` under Python 3.12+
- **Severity:** Medium
- **Evidence:** `tests/test_setup_command.py:14` (`\phone{...}` / `\namesection{...}` in non-raw module docstring).
- **Actual Impact:** Emits `SyntaxWarning: invalid escape sequence '\p'` on Python 3.12+, fails under `python3 -W error`, and silently turns `\n` in `\namesection` into a newline.
- **Recommended Fix:** Prefix the docstring with `r"""` (or escape `\\phone` and `\\namesection`).
- **Acceptance Criteria:** `python3 -W error -m unittest discover -s tests -t .` runs with zero warnings.
- **Status:** Open (verified defect).

#### TEST-05 — CI omits Python 3.10/3.11 despite claiming `Python 3.10+`, skips 7 tests, and omits `--check-ats` / 2-pass compile in `latex-smoke`
- **Severity:** Medium
- **Evidence:** `.github/workflows/ci.yml:68-90, 143-181`, `README.md:11, 78, 358`, `tests/test_setup_guide_pdf.py:34`, plus 6 `test_lint_skills_passes` tests (`_HAVE_YAML`).
- **Actual Impact:** Python 3.10 compatibility is documented but untested in CI; stdlib-only `python-tests` skips 7 tests (including PDF cover readability); `latex-smoke` compiles once instead of twice and omits `--check-ats` on stock templates (leaving `resume_example.tex` unverified by `placeholder-integrity` email check and both PDFs unchecked for ATS traps in CI).
- **Recommended Fix:** Add Python `3.10` to the `python-tests` matrix, pass `--check-ats` in `latex-smoke` / `latex-smoke-bookworm`, run `lualatex` twice, and add one CI leg with `pyyaml` + `pypdf` installed so no tests skip silently.
- **Status:** Open (verified defect).

#### TEST-06 — Stale/contradictory counts, version, and paths in `docs/generate_setup_guide.py`, `resume_example.tex`, and `test_placeholder_integrity.py`
- **Severity:** Medium
- **Evidence:**
  - `docs/generate_setup_guide.py:77, 251` (`Framework v1.3.1` vs `AGENTS.md` `1.3.2`)
  - `docs/generate_setup_guide.py:444` vs `452` (`# 78 tests` vs `158 tests`, actual `applyos/` declarations: `164`)
  - `docs/generate_setup_guide.py:532` (`456-test suite` vs actual `492`)
  - `templates/cv-stock/resume_example.tex:5, 96` (references dead `cv/main_example.tex`)
  - `tests/test_placeholder_integrity.py:41-42` (`personalize_cv()` checks stale `"[Your Address, City, Country]"` and `"[+XX XXXXXXXXXX]"` instead of `"[City, State]"` and `"+91 XXXXX XXXXX"` in `main_example.tex:50, 56`)
- **Recommended Fix:** Read `framework_version` from `AGENTS.md` (or update constants) in `generate_setup_guide.py` and regenerate PDF, fix `templates/cv-stock/main_example.tex` comments in `resume_example.tex`, and update `personalize_cv()` strings.
- **Status:** Open (verified defect).

#### TEST-07 — `tsconfig.json` drift across portal CLIs and missing `cli-shared` config/tests
- **Severity:** Medium
- **Evidence:** `careers-search`, `remoteok-search`, `remotive-search`, `weworkremotely-search` `tsconfig.json` (`"types": ["bun-types"]` vs `@types/bun` in `package.json`); `weworkremotely-search/cli/tsconfig.json` omits `"noEmit": true`; `.agents/skills/cli-shared` has no `tsconfig.json` and no `tests/`.
- **Recommended Fix:** Standardize `"types": ["bun"]` and `"noEmit": true` across all 12 CLIs, add `tsconfig.json` + unit tests for `cli-shared` (`flags.ts` 4 modes, `repeatableKeys`, `entities.ts`).
- **Status:** Open (verified defect).

#### TEST-08 — Tautological assertion in `applyos/apps/cli/tests/rank.test.ts` and missing regression tests for verified bugs
- **Severity:** Medium
- **Evidence:** `applyos/apps/cli/tests/rank.test.ts:33` (`expect(r.ranked[0].score).toBeGreaterThanOrEqual(r.ranked[0].score)`), plus absence of tests for `runUnifiedSearch` end-to-end, `detailGreenhouse`/`Lever`/`SmartRecruiters`/`Workday`, `searchWorkday`, `parseWwrRss` CDATA, `languageGate` `"fluent in English"`, `batchGate` `"2025/2026 batch"`, and `stipendGate` `"25k/month"`.
- **Recommended Fix:** Fix `rank.test.ts:33` to assert descending score order across ≥2 postings and add mocked unit tests for all missing connector/gate/RSS paths.
- **Status:** Open (verified defect).

---

## 2. Assumptions & Improvement Suggestions (Non-Defects)

- **Python Test Coverage Gaps (Non-Failing Today):**
  - `tests/test_verify_pdf.py`: lacks tests for `--dump-text`, `main()`, `(cid:\d+)` rejection, `< 2` ATS section headings, raw LaTeX macros (`\cventry`), and real `_extract_pypdf` behavior.
  - `tests/test_lint_skills.py`: mocks `yaml`; does not test malformed YAML frontmatter, YAML-list `allowed-tools`, or glob `allowed-tools` entries.
  - `tests/test_check_framework_version.py`: strips `GITHUB_*` env vars, leaving `GITHUB_BASE_REF` and `GITHUB_ACTIONS` branches untested.
  - `tests/test_convert_salary_excel.py`: mocks `openpyxl`; `main()` happy path with a real `.xlsx` is untested.
  - `tests/test_rank_state.py`: lacks tests for 5-entry `rank_history` cap and `load_state` root-dict fallback.
- **Portal CLI `detail` Parser Coverage Gaps:** `internshala-search`, `naukri-search`, `unstop-search`, `wellfound-search` (JSON-LD), `weworkremotely-search` (RSS/CDATA), and `careers-search` (`ats.ts` / `enterprise.ts`) lack offline fixture unit tests for HTML/JSON parsing.
- **Local `lualatex` Sandbox Cache Behavior:** Observed locally during P0: `lualatex` requires a writable TeX cache (`TEXMFVAR`/`TEXMFCONFIG`); restricted environments that block `$HOME` writes fail at `luaotfload-init.lua:301` unless `TEXMFVAR` points to a writable temp directory.
