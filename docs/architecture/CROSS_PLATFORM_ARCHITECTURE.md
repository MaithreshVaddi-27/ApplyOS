# ApplyOS Cross-Platform Architecture (P4)

**Date:** 2026-12-06  
**Inputs:** [BASELINE.md](../archive/audit/BASELINE.md), [MASTER_AUDIT.md](../archive/audit/MASTER_AUDIT.md), [COMPETITOR_ANALYSIS.md](../archive/audit/COMPETITOR_ANALYSIS.md), [RESOURCE_INVENTORY.md](../archive/audit/RESOURCE_INVENTORY.md)  
**Status:** Proposed Architecture (Planning only — no code changes made)

---

## 1. Cross-Platform Audit (Evidence-Backed)

### 1.1 OS-Specific APIs & Native Commands
- **Python tooling (`tools/*.py`, `tools/salary_lookup.py`):** Mostly stdlib (`pathlib`, `json`, `csv`, `os.replace`, `tempfile.mkstemp`), **but**:
  - `tools/robots_check.py:38-41` shells out directly to `curl` (absent or aliased differently on minimal Windows/containers; handled via `FileNotFoundError` catch, returning `UNCONFIRMED`).
  - `tools/verify_pdf.py:30-35, 72-77` shells out to `pdfinfo` / `pdftotext` when `pypdf` is absent. On Windows, Git for Windows bundles an older xpdf `pdftotext` lacking `-bbox` and sometimes `-enc UTF-8` priority on `PATH` (see `ai-job-search`'s `verify_layout.py` discovery).
  - No Python tool checks `sys.platform` or uses `fcntl`/`msvcrt` file locking (`tools/rank_state.py:71-108` has an unsynchronized read-modify-write race; `PERF-09`).
- **LaTeX (`templates/cv-stock/*.tex`):** Depends on `lualatex` + `moderncv` + `fontawesome5`/`fontawesome6`/`academicons` + `lm` fonts. Confirmed locally on macOS TeX Live 2026 (`TEXMFVAR`/`TEXMFCONFIG` must be writable; `luaotfload-init.lua:301` aborts in sandboxed/read-only `$HOME` environments). Windows Basic MiKTeX requires `initexmf --set-config-value=[MPM]AutoInstall=1` to avoid GUI popups blocking headless runs (`SETUP.md:92-97`).

### 1.2 Shell Assumptions (Bash, Zsh, PowerShell, CMD)
- **Verified POSIX-only assumptions breaking Windows (`ARCH-15`):**
  - `.claude/commands/reset.md:258-263`: `rm -f input/.../*` and `rm -rf output/applications/*/` (fails in Windows PowerShell where `rm` aliases `Remove-Item`, rejecting `-rf`/`-f`).
  - `.claude/skills/job-application-assistant/09-web-research.md:38, 50-53, 66-75`: `cd "$SCRATCHPAD"`, `python3 -c "..."`, `'...'` single-quoted URLs (PowerShell treats `'...'` literally or fails on unset `$SCRATCHPAD`, `python3` alias missing on stock Windows Python).
  - `.claude/commands/rank.md:31, 110, 140`: hardcodes `python3` instead of `python` or launcher abstraction.
  - `.claude/commands/setup.md:26` & `SETUP.md:250, 255`: `&&` chains fail on Windows PowerShell 5.1 (inbox Windows 10/11); `SETUP.md:82-85, 112-115` `cd ..` leaves the shell in `templates/` or `output/` instead of repo root.
  - `CLAUDE.md:73`: `for skill in .agents/skills/*/cli; do (cd $skill && bun install); done` is POSIX-only.
- **Standalone TypeScript code (`applyos/` & `.agents/skills/*-search/cli/`):** Clean of shell assumptions (`spawnSync(process.execPath, ...)` in `applyos/` tests, `node:path` joins). However, `.agents/skills/*/cli/tests/helpers.ts:16` calls `spawn("bun", ...)` via `PATH` rather than `process.execPath`.

### 1.3 File Paths, Permissions & Environment Variables
- **Hardcoded POSIX home path:** `applyos/apps/cli/src/apply.ts:127` references `~/.applyos/profile.yaml` (unimplemented and POSIX-only; Windows uses `%APPDATA%` / `%LOCALAPPDATA%` / `%USERPROFILE%`).
- **Relative path assumptions:** `tools/rank_state.py:49-51` anchors `STATE` and `TRACKER` relative to `__file__` (`ROOT / "workspace"`), coupling user data to the code checkout directory instead of an OS-appropriate user data directory or explicit `--workspace` / `APPLYOS_HOME`.
- **Case sensitivity & Windows path tricks:** macOS APFS (default case-insensitive) and Windows NTFS (case-insensitive, 8.3 short names, trailing dots/spaces) differ from Linux ext4 (case-sensitive). `tools/security_guards.py` guards `.gitignore` and `.claude/settings.json` but does not yet enforce Windows 8.3/case-variant `.claude` path guards (observed in `ai-job-search` `v2.2`).
- **CRLFs & Line Endings:** `.gitattributes` sets `* text=auto eol=lf`. `tools/lint_skills.py:37` and `tools/check_framework_version.py:59` check `text.startswith("---\n")` without `\r\n` normalization if a user edits files with a Windows editor producing CRLF.

### 1.4 Process Execution, Signal Handling & Terminal Encoding
- **Windows `cp1252` stdout hazard:** None of the Python CLIs (`tools/rank_state.py:192,242,400`, `tools/salary_lookup.py`, `tools/verify_pdf.py`) set `sys.stdout.reconfigure(encoding="utf-8")`. Printing `ensure_ascii=False` JSON containing `—` or `₹` to a piped stdout on Windows under `cp1252` risks `UnicodeEncodeError`.
- **Missing timeouts / cleanup:** `tools/verify_pdf.py:22-29` runs `subprocess.run` without a `timeout`, and `applyos/packages/core/src/robots.ts:42-44` clears its abort timer before `await res.text()` (`PERF-03`).
- **Signals:** Neither `applyos/` nor `tools/*.py` registers `SIGINT`/`SIGTERM` handlers to clean up temporary compile files or release locks cleanly on interruption.

### 1.5 Filesystem Operations & File Locking
- `tools/rank_state.py:98-108` (`save_state`) uses `tempfile.mkstemp(..., dir=path.parent)` + `os.replace(tmp, path)`. On Windows, `os.replace` can raise `PermissionError` (`WinError 5`/`32`) if an antivirus indexer, editor, or concurrent process briefly holds the target open; no retry backoff or advisory lock exists.
- `workspace/job_search_tracker.csv` has zero programmatic locking or atomic writer (`ARCH-13`).

### 1.6 Runtime, Dependencies & Native Binaries
- **Current runtime sprawl:**
  - `Bun` (`1.4.5` pinned in `applyos/.bun-version` and installed locally; `cli-checks` unpinned).
  - `Python 3.10+` (`3.12` in CI; optional `PyYAML`, `pypdf`, `openpyxl`, `reportlab`).
  - `LaTeX` (`lualatex` + ~15 CTAN packages).
  - `Poppler` (`pdftotext`, `pdfinfo`) and `curl`.
- **Blocker for standalone use (`TEST-01`):** `applyos/` fails 11/22 test files and all `typecheck` runs without `bun install --frozen-lockfile`. Core workflows (`/setup`, `/outcome`, `/interview`, `/html-report`, `/upskill`, `/reset`) currently cannot execute without an external AI coding agent.

### 1.7 Browser Automation & SQLite Compatibility
- **Browser automation:** ApplyOS currently uses **zero** Playwright/Puppeteer browser runtime (unlike `career-ops`), keeping installs light (~0 MB browser binary). Optional MCPs (`playwright`, `brave-devtools`) are external dev/QA tools only.
- **SQLite:** Not currently used. If adopted later as a *derived* read/query index (matching `career-ops`'s Phase 1 pattern), Bun ships `bun:sqlite` built-in on macOS (arm64/x64), Linux (x64/arm64), and Windows (x64) with zero native C++ compilation (`node-gyp` avoided).

### 1.8 CI/CD, Installation, Updates & Uninstallation
- **CI coverage gaps (`ci.yml`):** `python-tests` and `applyos-checks` run on Ubuntu, Windows, and macOS, **but** `cli-checks` (12 portal CLIs) and `latex-smoke` run **only on `ubuntu-latest`**. Native Windows/macOS portal execution and MiKTeX/MacTeX compiles are unverified in CI.
- **Installation / Updates / Uninstallation:** Currently `git clone` + manual `bun install` loops; zero `init`/`doctor`/`update`/`uninstall` command; updating via `git pull` conflicts with `/setup` PII written into tracked `.claude/skills/` and `templates/cv-stock/` (`ARCH-01`).

---

## 2. Target Standalone Platform Architecture

### Design Principle: Agent-Optional Standalone Core
ApplyOS must run **100% end-to-end from a single CLI (`applyos`) without OpenCode, Claude Code, Codex, or any AI agent installed**. AI coding agents become an optional enhancement layer that invokes `applyos` for deterministic tasks and supplies semantic intelligence (conversational onboarding, nuanced bullet rewriting, STAR coaching, Gmail/Notion triage) when present.

```mermaid
flowchart TB
    subgraph Interface["1. Entry & Presentation Layer"]
        CLI["applyos CLI (Standalone Binary / Bun)"]
        Agents["Optional AI Agent Layer (.claude/, .opencode/, AGENTS.md)"]
        Report["Offline HTML Dashboard (output/reports/*.html)"]
    end

    subgraph Core["2. Platform-Independent Core (@applyos/*)"]
        Cmds["Commands: init, doctor, setup, scrape, rank, apply, track, interview, upskill, report, update, uninstall"]
        Discovery["Discovery: portals + company-scraper + liveness + dedupe"]
        Match["Matching: 7 deterministic gates + stage scorer + outcome calibration"]
        DocGen["DocGen: profile loader, claim tracer, LaTeX/Typst renderer, ATS & layout verify"]
        State["State Engine: seen_jobs.json, tracker.csv, status-log.tsv, applications archive"]
        Security["Security: posting_guard, SSRF-pinned fetch, CSV/LaTeX/terminal sanitizers"]
    end

    subgraph PAL["3. Platform Abstraction Layer (@applyos/platform)"]
        Paths["OS Paths (XDG / macOS AppSupport / Windows AppData + APPLYOS_HOME)"]
        Proc["Process & Tool Runner (no shell, timeout, SIGINT/SIGTERM)"]
        FS["Atomic FS + Advisory Locks (flock / msvcrt / Win32 retry)"]
        Detect["Tool Detector (lualatex, typst, pdftotext -bbox, pypdf/python)"]
    end

    subgraph Optional["4. Optional External Providers"]
        LLM["Optional LLM Provider (BYOK API / Ollama / Coding Agent)"]
        MCP["Optional MCPs (Gmail / Notion via Agent)"]
        TeX["TeX Live / MacTeX / TinyTeX / MiKTeX or Typst"]
    end

    CLI --> Cmds
    Agents -.->|delegates deterministic ops| CLI
    Cmds --> Discovery & Match & DocGen & State & Security
    Discovery & Match & DocGen & State & Security --> PAL
    Cmds -.->|optional| LLM & MCP
    DocGen -.->|PDF compile| TeX
    State --> Report
```

### Layer Responsibilities (Zero Unnecessary Rewrites)
1. **Reuse & harden `applyos/` (`apps/cli` + `packages/*`) as the unified standalone core:**
   - Consolidate the duplicate logic between the 12 `.agents/skills/*-search/cli/` packages and `applyos/packages/{portals,company-scraper}` over time so portal CLIs become thin wrappers (or share `@applyos/core` / `cli-shared`), preserving the agent skill contract without maintaining 12 copies.
   - Port/integrate proven Python deterministic guards (`security_guards.py`, `verify_pdf.py`, `rank_state.py`, `robots_check.py`) or invoke them cleanly through the PAL until unified—never rewriting working Python guards unnecessarily while closing P1 defects (`SEC-01`–`SEC-14`).
2. **Standalone Non-Agent Core Commands (New / Completed in `applyos` CLI):**
   - `applyos init` / `applyos doctor`: Initializes portable user data directory, detects `lualatex`/`typst`/`pdftotext`/`python`, validates config & permissions.
   - `applyos setup [--from-cv <file> | --interactive | --profile <yaml|json>]`: Deterministic structured profile builder (stores PII in **user data dir**, never tracked git files).
   - `applyos scrape` / `applyos rank`: Already partially present; connect directly to `seen_jobs.json` + `job_search_tracker.csv` state management (`scrape_state` + `rank_state` semantics) with deterministic 7-gate + stage-weight scoring.
   - `applyos apply <url|id> [--batch]`: Deterministic profile-grounded selection + claim-traced `.tex` (or `.typ`) generation + `lualatex`/`typst` compilation + ATS/layout verification (`verify_pdf` + `-bbox`), optionally calling an LLM provider if configured, otherwise producing a clean deterministic tailored CV/resume from tagged profile bullets and keywords.
   - `applyos track` (replaces manual CSV edits for `/outcome`): Atomic CSV + `status-log.tsv` updates, follow-up due list, stale 60d sweep.
   - `applyos report`: Deterministic self-contained HTML/SVG dashboard (offline, WCAG AA compliant, Portal Yield table).
   - `applyos upskill`: Deterministic skill-gap frequency & score-impact report from `seen_jobs.json` + `tracker.csv`.
   - `applyos update` / `applyos uninstall`: Safe system-only upgrade preserving User Layer data, plus clean removal of binaries/caches (with explicit `--purge-data` flag to protect user career data).

---

## 3. Portable Configuration, Data & State Directories

To eliminate `ARCH-01` (PII written into tracked `.claude/skills/` breaking mirrors and upgrades) and `ARCH-15` (POSIX-only paths), ApplyOS enforces a strict **System Layer vs. User Layer** split (conceptually aligned with `career-ops`'s `DATA_CONTRACT.md`):

| Layer | Purpose | Default Path Resolution (Precedence Order) |
|---|---|---|
| **Override (Highest)** | Portable workspace / CI / multi-profile testing | 1. `--home <dir>` CLI flag<br>2. `APPLYOS_HOME` env var<br>3. Local `.applyos/` directory if present in `cwd` (project-scoped workspace mode) |
| **User Config** | `config.yaml` (market, stage, optional LLM provider config, active template pointers) | **macOS:** `~/Library/Application Support/applyos/config/` (or `$XDG_CONFIG_HOME/applyos` if set)<br>**Linux:** `$XDG_CONFIG_HOME/applyos` (default `~/.config/applyos`)<br>**Windows:** `%APPDATA%\applyos\config` |
| **User Data (PII)** | `profile.yaml`/`profile.json`, `salary_data.json`, `workspace/` (`seen_jobs.json`, `job_search_tracker.csv`, `status-log.tsv`), `input/`, `output/`, custom `templates/` | **macOS:** `~/Library/Application Support/applyos/data/`<br>**Linux:** `$XDG_DATA_HOME/applyos` (default `~/.local/share/applyos`)<br>**Windows:** `%LOCALAPPDATA%\applyos\data` |
| **Cache / Temp** | `company_research/` 14–30d cache, `robots.txt` disk cache, `TEXMFVAR` sandbox fallback, atomic temp files | **macOS:** `~/Library/Caches/applyos`<br>**Linux:** `$XDG_CACHE_HOME/applyos` (default `~/.cache/applyos`)<br>**Windows:** `%LOCALAPPDATA%\applyos\cache` |
| **System Layer** | Immutable binaries, `.claude/` specs, `.agents/skills/`, stock `templates/cv-stock/`, `tools/` | Install location (read-only at runtime; never stores user PII) |

**Backward compatibility:** If an existing repo checkout contains populated `workspace/` or `input/` or `output/` at the repo root, `applyos` auto-detects project-local mode (or provides `applyos migrate --to-user-dir`) so existing users experience zero silent data loss.

---

## 4. Installation, Distribution & Update Strategy

### Evaluated Options Based on Existing Stack
1. **Standalone Prebuilt Executables (`bun build --compile`) — Recommended Primary Distribution:**
   - Bun natively compiles `applyos/apps/cli/src/cli.ts` (including embedded stock templates & `registry.yaml`) into single native binaries with zero runtime deps:
     - `applyos-darwin-arm64` (macOS Apple Silicon)
     - `applyos-darwin-x64` (macOS Intel)
     - `applyos-linux-x64` & `applyos-linux-arm64` (Linux glibc; static/musl note in `PLATFORM_DECISIONS.md`)
     - `applyos-windows-x64.exe` (Windows 10/11)
   - *Distribution channels:* GitHub Releases (`curl | sh` / PowerShell `irm | iex` installer with SHA256 verification), Homebrew tap (`brew install ...` for macOS/Linux), and Winget/Scoop manifest (Windows).
   - *Trade-off:* Binary size (~55–95 MB per target embedding Bun runtime) vs zero Bun/Python/Node prerequisite for core CLI execution.
2. **Developer / Package-Manager Install (Bun / Git checkout) — Secondary:**
   - `bun install -g @applyos/cli` or `git clone` + `bun install --frozen-lockfile` (for contributors and AI-agent workspace users).
3. **Why NOT Playwright/Electron/Docker/Go+Next.js:**
   - Adding Chromium (~170 MB), Electron, or Go+Next.js multiplies install size, native build complexity, and security surface without solving core job-search problems. Keep ApplyOS HTTP-first and CLI + offline HTML report driven.

### Updates & Uninstallation
- **Updates (`applyos update`):** Checks GitHub Releases (checksum-verified) or git tag; updates only the System Layer binary/skills while leaving `User Data` and `User Config` untouched; creates a pre-update backup snapshot of `config` + schema version and runs idempotent migrations on startup.
- **Uninstallation (`applyos uninstall`):** Removes installed binary, PATH shim/package link, and cache directory cleanly; **preserves User Data (`profile`, `tracker.csv`, `output/`) by default** unless `--purge-data` is explicitly passed with typed confirmation.

---

## 5. Graceful Capability Degradation Matrix (Summary)

| Missing Optional Dependency | Core ApplyOS Behavior (Never Crashes) |
|---|---|
| **No AI coding agent / No LLM key** | `scrape`, `rank` (gates + skill/title/stage scoring), `track`, `report`, `upskill`, and deterministic template `apply` (profile bullet selection + keyword gap report) all run offline/locally. Only conversational phrasing and email/Notion MCP syncs prompt for an optional agent/LLM. |
| **No `lualatex` (TeX Live/MiKTeX)** | Falls back to `typst` if installed, or emits tailored `.tex` + structured Markdown/JSON application pack + warns clearly with OS-specific install instructions (`applyos doctor`). |
| **No Poppler `pdftotext`/`pdfinfo`** | Uses `pypdf` (if Python/`pypdf` present) or pure-JS PDF text inspection where needed; skips `-bbox` layout geometry check with explicit `"skipped (poppler missing)"` warning instead of failing silently. |
| **No `curl` (e.g., stripped Windows)** | Engine uses Bun native `fetch` with SSRF/IP-pinning; Python helper (`fetch_page.py` / `robots_check.py`) uses `urllib`/Bun bridge cleanly. |
