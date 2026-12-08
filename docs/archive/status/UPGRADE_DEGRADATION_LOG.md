# ApplyOS Upgrade & Degradation Log

**Maintained Since:** 2026-12-06 (P4 Architecture & Planning Baseline)  
**Policy:** Every historical or proposed architectural/platform change is recorded with **both** gains and negative trade-offs, regressions, or capability downgrades. Positive upgrade descriptions must never conceal breaking changes, binary size increases, or removed conveniences.

---

## 1. Historical & Current-Baseline Changes Observed in Repo (Verified)

### `UDL-001` — Removal of Cover Letters & `06-cover-letter-templates.md` in Favor of 1-Page Resume + 2-Page CV
- **Date:** Historical (pre-`1.8.0`, verified on `standalone` @ `78813db`)
- **Affected Component:** `templates/cv-stock/`, `.claude/commands/apply.md`, `.claude/skills/job-application-assistant/`, `.claude/commands/setup.md`
- **Previous Behavior:** Upstream `ai-job-search` generated both a 2-page CV (`lualatex`) and a 1-page cover letter (`xelatex`, `cover.cls`).
- **New Behavior:** ApplyOS ships `main_example.tex` (2pp CV) and `resume_example.tex` (1pp Resume); cover letter generation removed (`cover_letter_file` stays empty legacy column in `job_search_tracker.csv`).
- **Reason:** Indian tech & global-remote workflows prioritize 1-page resumes/2-page CVs and portal text pitches over formal `xelatex` cover letters.
- **Impact (incl. Trade-offs / Degradation):** **Positive:** Drops `xelatex` dependency and Lato/Raleway font setup. **Negative / Residual Bugs:** Users applying to EU/academic roles needing formal cover letters lose built-in cover letter templates; `setup.md:243` still references "seven skill files" (`ARCH-10`), and `apply.md:347` retains a dead CSV column.
- **Platforms Affected:** macOS, Linux, Windows.
- **Evidence:** `apply.md:347`, `README.md:325`, `tests/test_setup_command.py:9-10`.
- **Status:** Shipped (residual doc drift `ARCH-10` Open).

### `UDL-002` — Removal of Cline, Cursor, and Gemini CLI Adapters
- **Date:** 2026-10-07 (verified in `README.md:257`, `tests/test_runtime_adapters.py`)
- **Affected Component:** Runtime adapters, `.claude/agents/gemini-research-expert.md`, `.opencode/agent/`, `.codex/agents/`
- **Previous Behavior:** Shipped Cline, Cursor, and Gemini CLI (`gemini -p`) adapter files and subagent definitions.
- **New Behavior:** Only OpenCode, Claude Code, Codex CLI, Antigravity, ZCode, and FreeBuff are supported via thin pointers; `gemini-research-expert` marked deprecated.
- **Reason:** Embedded copies drifted from canonical `.claude/` specs.
- **Impact (incl. Trade-offs / Degradation):** **Positive:** Eliminates multi-copy drift across unsupported harnesses. **Negative / Residual Bug:** Users on Cursor/Cline/Gemini CLI lose native adapter files; `gemini-research-expert` remained registered in `.claude/agents/`, `.opencode/agent/`, and `.codex/agents/` as a broken non-functional subagent (`ARCH-11`).
- **Platforms Affected:** macOS, Linux, Windows.
- **Evidence:** `README.md:257`, `CONTRIBUTING.md:21`, `.claude/agents/gemini-research-expert.md:1-13`.
- **Status:** Partially shipped (`ARCH-11` Open).

### `UDL-003` — Clean-Room `applyos/` Engine Coexisting Alongside 12 Portal CLIs
- **Date:** 2026-10-07 – 2026-10-12 (`1.8.0`, verified on `standalone` @ `78813db`)
- **Affected Component:** `applyos/` monorepo (`apps/cli` + 5 packages) vs `.agents/skills/*-search/cli/`
- **Previous Behavior:** Only the 12 standalone `.agents/skills/*-search/cli/` Bun scripts existed.
- **New Behavior:** Added `applyos/` TypeScript workspace (`scrape`, `rank`, `apply --batch`) with 7 deterministic gates and clean-room adapters.
- **Reason:** Consolidate discovery, gating, and batch packing into a typed, tested engine.
- **Impact (incl. Trade-offs / Degradation):** **Positive:** Enables programmatic `applyos` CLI execution and 3-OS CI (`applyos-checks`). **Negative / Trade-offs:** Creates **two parallel implementations** of portal/ATS scraping (`applyos/packages/{portals,company-scraper}` vs `.agents/skills/*-search/cli/`), omits Ashby/Salesforce/Eightfold from `applyos/`, breaks 11/22 `applyos` test files if `bun install` hasn't run (`TEST-01`), and introduced Workday/WWR/gate/dedupe regressions (`ARCH-02`–`09`).
- **Platforms Affected:** macOS, Linux, Windows.
- **Evidence:** `applyos/PROVENANCE.md`, `docs/audit/BASELINE.md`, `docs/audit/ARCHITECTURE_AUDIT.md`.
- **Status:** Shipped with open defects (`ARCH-02`–`09`, `TEST-01`).

### `UDL-004` — `pypdf` Primary PDF Extractor with Poppler `pdftotext` Fallback
- **Date:** Pre-`1.8.0` (verified in `tools/verify_pdf.py`, `tests/test_setup_guide_pdf.py`)
- **Affected Component:** `tools/verify_pdf.py`, `SETUP.md`
- **Previous Behavior:** Required Poppler `pdftotext`/`pdfinfo`.
- **New Behavior:** Uses `pypdf` first, falling back to `pdftotext` / `pdfinfo` if `pypdf` is missing.
- **Reason:** Reduce native Poppler installation friction on Windows/macOS.
- **Impact (incl. Trade-offs / Degradation):** **Positive:** Works without Poppler when `pypdf` is installed. **Negative / Trade-offs:** `pypdf` is not in a Python requirements file and is absent by default (observed locally: `test_pdf_has_readable_cover_and_body` skips); `verify_pdf.py` lacks `timeout` and path-dash hardening (`SEC-04`/`SEC-13`), and Windows Git Bash ships an incompatible xpdf `pdftotext`.
- **Platforms Affected:** macOS, Linux, Windows.
- **Evidence:** `tools/verify_pdf.py:1-77`, P0 `unittest` output (`skipped=1`).
- **Status:** Shipped (`TEST-02`, `SEC-13` Open).

### `UDL-005` — Portal CLI `bun.lock` Files Excluded by `.gitignore`
- **Date:** Historical (verified in `.gitignore:3-5`, `.github/workflows/ci.yml:282-284`)
- **Affected Component:** `.agents/skills/*-search/cli/`, CI `cli-checks`
- **Previous Behavior / Intent:** CI cache key hashes `.agents/skills/*/cli/bun.lock`.
- **New Behavior / Reality:** Root `.gitignore:3` ignores `bun.lock` globally (only `!applyos/bun.lock` is negated); 0 portal CLIs have lockfiles.
- **Reason:** `applyos/bun.lock` was explicitly negated while portal CLIs were left unpinned.
- **Impact (incl. Trade-offs / Degradation):** **Negative:** Unpinned `bun install` on `"typescript": "^5.9.3"` in CI `cli-checks` (`TEST-03`) and non-deterministic CI cache keys.
- **Platforms Affected:** Linux CI (and local macOS/Linux/Windows installs).
- **Evidence:** `.gitignore:3-5`, `.github/workflows/ci.yml:282-284`.
- **Status:** Open defect (`TEST-03`).

---

## 2. Proposed P4 Architectural & Cross-Platform Changes (Planned — Pending Approval)

### `UDL-101` — Agent-Optional Standalone `applyos` CLI Parity (`setup`, `track`, `report`, `upskill`, `doctor`)
- **Date:** 2026-12-06 (Proposed)
- **Affected Component:** `applyos/apps/cli/`, `@applyos/core`, `@applyos/docgen`, `.claude/commands/*`
- **Previous Behavior:** Only `scrape`, `rank`, `apply` run via `applyos` CLI; `setup`, `outcome`, `interview`, `upskill`, `html-report`, `reset` require an AI coding agent (Claude Code, OpenCode, etc.).
- **New Behavior:** `applyos` executes full core lifecycle standalone (`init`, `doctor`, `setup`, `scrape`, `rank`, `apply`, `track`, `report`, `upskill`, `update`, `uninstall`), while `.claude/` / `.opencode/` AI agents become optional enhancers.
- **Reason:** Primary P4 objective — ApplyOS must work reliably without depending on OpenCode, Claude Code, or any coding agent.
- **Impact (incl. Trade-offs / Degradation):** **Positive:** Zero agent/subscription required; deterministic CSV/JSON state (`PERF-01`, `ARCH-13`); scriptable on Windows/macOS/Linux. **Negative / Trade-offs:** In **agent-free mode**, tailored CV bullet rewriting and STAR interview generation fall back to deterministic rule-based bullet selection/templating rather than semantic LLM prose rewriting (unless an optional LLM API/Ollama provider is configured). Increases `applyos/` codebase surface slightly (~3–4 internal modules).
- **Platforms Affected:** macOS, Linux, Windows.
- **Evidence:** `CROSS_PLATFORM_ARCHITECTURE.md` §2, `PRODUCT_DIFFERENTIATION.md`, `applyos/apps/cli/src/cli.ts`.
- **Status:** Partially Implemented on `feat/applyos-standalone-skills` (`init`, `setup`, `install-skills`, `uninstall-skills`, `latex`, `report`, `doctor`, `tracker` implemented in `applyos/apps/cli`; `upskill` / interactive interview remain agent-driven workflows).

### `UDL-102` — Strict System/User Data Separation (Move PII Out of Tracked `.claude/` & `templates/`)
- **Date:** 2026-12-06 (Proposed)
- **Affected Component:** `PlatformPaths`, `.claude/skills/job-application-assistant/*`, `search-queries.md`, `templates/cv-stock/*`
- **Previous Behavior:** `/setup` overwrites tracked files inside `.claude/skills/` and `templates/cv-stock/` with candidate PII, breaking `.agents/skills/` mirrors (`ARCH-01`) and risking accidental commits/merge conflicts on `git pull`.
- **New Behavior:** Tracked repo templates stay immutable placeholders; user profiles, `search-queries`, tracker, and outputs live in OS user directories (`AppSupport` / `XDG` / `%APPDATA%`+`%LOCALAPPDATA%`) or `APPLYOS_HOME` / `.applyos/`.
- **Reason:** Fixes `ARCH-01`, enables safe `applyos update`, prevents PII leaks, and provides consistent Windows/macOS/Linux paths.
- **Impact (incl. Trade-offs / Degradation):** **Positive:** Zero PII in git-tracked files; `test_skill_mirrors.py` never breaks post-setup; non-destructive updates. **Negative / Breaking Change:** Existing users who populated `.claude/skills/` or root `workspace/` must either run `applyos migrate` or keep workspace-local mode; editing profile files moves from `.claude/skills/...` to the resolved `dataDir`.
- **Platforms Affected:** macOS, Linux, Windows.
- **Evidence:** `CROSS_PLATFORM_ARCHITECTURE.md` §3, `PLATFORM_ABSTRACTION.md` §1.1, `ARCH-01`, `applyos/packages/core/src/platform.ts`.
- **Status:** Implemented (`--global` AppSupport/XDG/AppData + `--project` `.applyos/` isolation; repo checkout layout preserved when inside ApplyOS root).

### `UDL-103` — Standalone Single-File Binaries (`bun build --compile`) as Primary Distribution
- **Date:** 2026-12-06 (Proposed)
- **Affected Component:** Build/release pipeline, installers (`install.sh` / `install.ps1` / Homebrew / Scoop)
- **Previous Behavior:** Requires manual `git clone` + installing Bun + 13× `bun install` commands.
- **New Behavior:** Release prebuilt native binaries (`darwin-arm64`, `darwin-x64`, `linux-x64`, `linux-arm64`, `windows-x64.exe`) compiled via `bun build --compile`, alongside optional Bun source install.
- **Reason:** Eliminates multi-step Node/Bun installation friction on macOS, Linux, and Windows.
- **Impact (incl. Trade-offs / Degradation):** **Positive:** Zero JS/TS runtime prerequisite for end users; single-command install/update/uninstall. **Negative / Trade-offs:** Each compiled binary embeds the Bun runtime (~55–95 MB per platform artifact vs <1 MB source scripts); increases GitHub Release artifact storage and requires code-signing consideration (macOS Gatekeeper quarantine / Windows SmartScreen warnings for unsigned binaries).
- **Platforms Affected:** macOS (arm64/x64), Linux (x64/arm64), Windows (x64).
- **Evidence:** `CROSS_PLATFORM_ARCHITECTURE.md` §4, `PLATFORM_DECISIONS.md` ADR-006.
- **Status:** Proposed (awaiting approval).

### `UDL-104` — Security & Isolation Hardening (`SKILL.md` Bash Removal, `posting_guard`, `fetch_page` SSRF Pinning, `lualatex --no-shell-escape`)
- **Date:** 2026-12-06 (Proposed)
- **Affected Component:** `job-application-assistant/SKILL.md`, `tools/security_guards.py`, `tools/robots_check.py`, `09-web-research.md`, `applyos` `detectBoard` & `robots.ts`
- **Previous Behavior:** `SKILL.md:7` pre-approved bare `Bash`; raw `curl` retried 403s into `$SCRATCHPAD`; `lualatex` ran without `--no-shell-escape`; `robots_check.py` / `detectBoard` / 5 CLIs lacked SSRF/host checks.
- **New Behavior:** Remove bare `Bash`, enforce `posting_guard` + `fetch_page` SSRF/IP pinning, pass `--no-shell-escape` to `lualatex`, enforce case-insensitive/multi-token `security_guards.py` checks.
- **Reason:** Remediate `SEC-01`–`SEC-14`.
- **Impact (incl. Trade-offs / Degradation):** **Positive:** Eliminates critical/high prompt-injection, SSRF, and allowlist-bypass surfaces. **Negative / Trade-offs:** Agents running `lualatex` or un-allowlisted shell commands may trigger an explicit user approval prompt instead of running silently; custom LaTeX templates requiring `--shell-escape` (e.g., `minted`) will be blocked by default unless explicitly opted in.
- **Platforms Affected:** macOS, Linux, Windows.
- **Evidence:** `docs/audit/SECURITY_AUDIT.md` (`SEC-01`–`SEC-14`), `.claude/skills/job-application-assistant/SKILL.md`, `.claude/skills/posting-guard/SKILL.md`.
- **Status:** Implemented (`SKILL.md` bare `Bash` removed + scoped, `--no-shell-escape` enforced in `compileLatex`, `detectBoard` domain guards expanded to Ashby/Darwinbox/Keka).

### `UDL-105` — Existing LaTeX Auto-Detection (`lualatex`, `xelatex`, `pdflatex`) Replacing Forced App Requirement
- **Date:** 2026-12-06 (Implemented)
- **Affected Component:** `applyos/packages/core/src/platform.ts`, `applyos/apps/cli/src/latex.ts`, `applyos/apps/cli/src/doctor.ts`, `scripts/bootstrap.sh`, `scripts/bootstrap.ps1`
- **Previous Behavior:** Hardcoded requirement on `lualatex` + `moderncv.cls`; earlier P4 draft considered Typst.
- **New Behavior:** Auto-detects whichever existing LaTeX engine is already installed (`lualatex`, `xelatex`, `pdflatex` across MacTeX, TeX Live, TinyTeX, MiKTeX, or `APPLYOS_LATEX_CMD`), automatically adapts `fontspec`/`unicode-math` preambles for `pdflatex`, uses a minimal `article` class fallback if `moderncv.cls` is absent, tries fallback engines if an engine fails (e.g. sandbox cache restrictions), and emits `.tex` + Markdown cleanly when no LaTeX is installed.
- **Reason:** User requirement — reuse the candidate's existing LaTeX application instead of introducing a separate PDF renderer (Typst/Chromium).
- **Impact (incl. Trade-offs / Degradation):** **Positive:** Zero new third-party PDF app needed; works across full TeX Live/MacTeX/MiKTeX and minimal TinyTeX/BasicTeX setups. **Negative / Trade-offs:** Without any installed TeX distribution, PDF rendering is deferred (`.tex` + `.md` still produced); `pdflatex` adaptation disables `fontspec` custom system fonts.
- **Platforms Affected:** macOS, Linux, Windows.
- **Evidence:** `applyos/packages/core/src/platform.ts`, `applyos/apps/cli/src/latex.ts`, CLI smoke check (`lualatex` cache error -> auto fallback to `xelatex`).
- **Status:** Implemented on `feat/applyos-standalone-skills`.

### `UDL-106` — Branch Consolidation Reality Check (2026-12-08)
- **Date:** 2026-12-08 (verified in [BRANCH_VERIFICATION_2026-12-08.md](../audit/BRANCH_VERIFICATION_2026-12-08.md))
- **Affected Component:** Git refs `main`, `origin/main`, `origin/standalone`, `origin/rust-app`
- **Previous Behavior:** UDL-101/105 referenced branch `feat/applyos-standalone-skills`; P0 audit treated a local `standalone` checkout as a live branch.
- **New Behavior:** No such ref exists. `origin/standalone@46213a8` and local `main@5fde3bf` are strict ancestors of `origin/main@233e269`, which is a strict ancestor of `origin/rust-app@5003e7f` (+12 commits, additive only). `feat/applyos-standalone-skills` work landed via `237769d`.
- **Impact (incl. Trade-offs / Degradation):** **Positive:** Nothing to merge — `rust-app` is a superset of `main`. **Negative:** `rust-app` has never run GitHub CI (push trigger is `main`-only), and `main` CI is red on one eval-baseline hash test; the Rust `rust-checks` job is therefore unproven until a PR lands.
- **Platforms Affected:** macOS, Linux, Windows.
- **Evidence:** `git rev-list --count`, `gh run list/view 47824283575`, [BRANCH_VERIFICATION_2026-12-08.md](../audit/BRANCH_VERIFICATION_2026-12-08.md).
- **Status:** Recorded; branch deletion/consolidation pending explicit approval.

### `UDL-107` — Hybrid Front-Door Adoption (ADR-0011, 2026-12-08)
- **Date:** 2026-12-08 (maintainer-approved)
- **Affected Component:** `applyos-rs/` (distribution shell), `docs/architecture/`, `docs/roadmap/hybrid-build-packets/`, `docs/decisions/PLATFORM_DECISIONS.md` (ADR-001/003/006 amended)
- **Previous Behavior:** ADR-001 position was TS-canonical with Rust only as a rejected rewrite alternative; `applyos-rs` existed hand-written with no parity-gate discipline.
- **New Behavior:** Rust is the distribution front door (9.2 MB binary, SQLite/FTS5 derived store, TUI/MCP) and earns units via recorded parity gates (H1 harness → H2 isolated smoke → H3 per-unit record/diff/gate → H4 contraction only after 2 green releases). Execution is packetized for small models in `docs/roadmap/hybrid-build-packets/`.
- **Impact (incl. Trade-offs / Degradation):** **Positive:** standalone install path that Bun compile (measured 84 MB, fails standalone today) does not provide. **Negative / Trade-offs:** until H4, scoring/provider logic lives in up to three implementations; drift control depends entirely on the H1 parity harness and on removing the Rust silent `ScoringModel::default()` fallback (H1-02). Rust has never run GitHub CI (push trigger is `main`-only) until `rust-app` lands via PR.
- **Platforms Affected:** macOS, Linux, Windows.
- **Evidence:** [ADR-0011](../../architecture/adr/0011-hybrid-rust-front-door.md), [HYBRID_UPDATE_PROPOSAL_2026-12-08.md](../../architecture/HYBRID_UPDATE_PROPOSAL_2026-12-08.md), [BRANCH_VERIFICATION_2026-12-08.md](../audit/BRANCH_VERIFICATION_2026-12-08.md).
- **Status:** Approved; implementation pending per-packet (no code changed by this entry).
