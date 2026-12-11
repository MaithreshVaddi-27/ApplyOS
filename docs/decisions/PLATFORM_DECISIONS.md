# ApplyOS Cross-Platform Architectural Decisions (P4)

**Date:** 2026-12-06  
**Status:** Proposed ADRs + Open Questions for User Approval (No implementation started)

> **Amendment 2026-12-08 (approved):** the hybrid front-door approach is adopted —
> [ADR-0011](../architecture/adr/0011-hybrid-rust-front-door.md) amends ADR-001/003/006 below:
> TS/Python stays canonical, Rust is the distribution shell earning units through parity
> gates. Execution packets: [hybrid-build-packets](../roadmap/hybrid-build-packets/README.md).
> Where this file and ADR-0011 disagree, ADR-0011 wins.

---

## 1. Architectural Decision Records (ADRs)

### ADR-001: Standalone Core Stack — Extend `applyos/` (TypeScript + Bun) Instead of Rewriting in Python/Go/Rust
> **Amended by ADR-0011 (2026-12-08):** TS remains canonical; Rust `applyos-rs` is the distribution front door. The "instead of rewriting in Rust" position now means "no big-bang rewrite" — gated per-unit ports are approved.
- **Decision:** Use the existing clean-room `applyos/` Bun/TypeScript monorepo (`apps/cli` + `@applyos/*`) as the canonical standalone core binary, adding `@applyos/platform` (PAL) and completing `setup`/`track`/`report`/`upskill`/`doctor`/`init`/`update`/`uninstall`.
- **Alternatives Considered:**
  1. Rewrite everything in Python 3.12 (`PyInstaller` / `uv`): duplicates 55 already-tested TS files in `applyos/` and 12 Bun portal CLIs.
  2. Rewrite in Go or Rust: high rewrite cost with zero reuse of existing `applyos/` packages.
- **Trade-offs:** Reuses 100% of `applyos/` (`core`, `company-scraper`, `portals`, `matching`, `docgen`) with zero new runtime dependencies. Requires fixing `applyos/` defects (`ARCH-02`–`09`, `TEST-01`) and shipping compiled executables (`ADR-006`) so end users don't need Bun preinstalled.

### ADR-002: Role of Python Tools (`tools/`, `tools/salary_lookup.py`)
- **Decision:** Keep existing Python tools (`security_guards.py`, `lint_skills.py`, `check_framework_version.py`, `convert_salary_excel.py`) as repo/CI/optional helper utilities (patching P1 bugs `SEC-02/03/05`, `PERF-09/10`, `TEST-04`, and adding `reconfigure(encoding="utf-8")`), while **not** requiring Python on the user's machine for core standalone `applyos` execution (`scrape`, `rank`, `apply`, `track`, `report`, `upskill`).
- **Rationale:** Requiring both Bun *and* Python *and* LaTeX for core standalone CLI commands creates fragile multi-runtime failure modes on Windows. Python remains supported for repo CI guards and Excel salary conversion (`openpyxl`).

### ADR-003: Canonical Storage & Optional Derived SQLite (`bun:sqlite`)
> **Amended by ADR-0011 (2026-12-08):** the derived SQLite index is implemented in the Rust shell (`rusqlite`, bundled) rather than `bun:sqlite`; canonical files unchanged.
- **Decision:** Keep human-readable, git-diffable files (`seen_jobs.json`, `job_search_tracker.csv`, `status-log.tsv`, `profile.json`/`yaml`) as the **canonical source of truth**, protected by atomic writes + advisory locking (`PLATFORM_ABSTRACTION.md` §1.2). Defer `bun:sqlite` strictly as an optional derived read/analytics cache if tracker/seen-job scale (`>10k` rows) demands it.
- **Rationale:** Matches the simplicity principle and avoids schema-migration lock-in while remaining 100% portable across macOS, Linux, and Windows (`bun:sqlite` is built into Bun without native `node-gyp` builds).

### ADR-004: Portable User Data & Config Resolution (System vs. User Layer)
- **Decision:** Decouple tracked system files (`.claude/`, `.agents/`, `templates/cv-stock/`, binaries) from mutable user PII (`profile`, `search-queries`, `workspace/`, `input/`, `output/`) using `APPLYOS_HOME` / workspace-local `.applyos/` override, falling back to OS-native directories (`~/Library/Application Support/applyos`, `$XDG_*_HOME/applyos`, `%APPDATA%` / `%LOCALAPPDATA%\applyos`).
- **Trade-offs:** Fixes `ARCH-01` (mirror breakage) and enables clean `applyos update`, at the cost of a one-time migration path for existing repo checkouts (`workspace/` auto-detected for backward compatibility).

### ADR-005: Document & PDF Generation (`lualatex` Primary + Optional `typst` Fallback, No Playwright Chromium)
- **Decision:** Retain `lualatex` (`moderncv`) as primary CV/resume renderer with `TEXMFVAR` cache safety (`PLATFORM_ABSTRACTION.md` §1.4) and `--no-shell-escape` (`SEC-07`); add optional `typst` support for zero-TeX users; do **not** adopt Playwright Chromium HTML→PDF (`~170 MB` browser download + heavy runtime).
- **Trade-offs:** Keeps distribution lean and avoids browser management headaches across Windows/macOS/Linux, while accepting that headless PDF compilation still requires either `lualatex` or `typst` (or gracefully emits `.tex`/Markdown when neither is installed).

### ADR-006: Distribution & Packaging (`bun build --compile` Binaries + Package Managers)
> **Amended by ADR-0011 (2026-12-08):** primary standalone binary is the Rust build (measured 9.2 MB) once packet H2 isolated-smoke passes; Bun compile measured 84 MB and currently fails standalone (framework assets unembedded). `bun install -g` / `git clone` remains the developer path.
- **Decision:** Distribute prebuilt standalone executables via GitHub Releases (`applyos-{darwin-arm64,darwin-x64,linux-x64,linux-arm64,windows-x64.exe}`) with SHA256 checksums, plus Homebrew formula (macOS/Linux), Scoop/Winget manifest (Windows), and `bun install -g` / `git clone` for developers.
- **Trade-offs:** Larger per-binary download (~55–95 MB) and unsigned binaries trigger macOS Gatekeeper / Windows SmartScreen warnings unless signed in future releases, vs immediate standalone execution with zero dependency setup.

### ADR-007: Optional AI Integrations (Agent-Optional Core + Optional BYOK LLM / MCP Layer)
- **Decision:** Core CLI workflows must succeed with zero AI agent or API key. AI coding agents (OpenCode, Claude Code, Codex, Antigravity) remain first-class optional interfaces via thin `.claude/`/`.opencode/` adapters calling `applyos`. An optional standalone LLM adapter (OpenAI-compatible / Anthropic / Gemini / Ollama via config/env) may be layered later for users who want semantic CV rewriting outside a coding CLI.

### ADR-008: Minimum Supported OS Matrix
- **macOS:** 13.0+ (Ventura), Apple Silicon (`arm64`) primary + Intel (`x64`) best-effort (requires CI/Intel verification before marking `Verified`).
- **Linux:** glibc 2.31+ (Ubuntu 22.04+, Debian 12+, Fedora 39+), `x64` and `arm64`.
- **Windows:** Native Windows 10 (21H2+) and Windows 11 (`x64`), PowerShell 5.1 / 7+ / CMD.

---

## 2. Unresolved Product & Architectural Questions (Input Needed Before Implementation)

Please review and confirm these **4 open decisions** before implementation begins:

### Q1. How should the 12 `.agents/skills/*-search/cli/` scripts relate to `applyos/` long-term?
- **Option A (Recommended):** Keep `.agents/skills/*-search/cli/` as **thin wrappers delegating to `applyos`** (or sharing `@applyos/core` / `cli-shared`), eliminating dual scraper maintenance (`UDL-003`) while preserving the per-portal Agent Skills CLI contract for AI runtimes.
- **Option B:** Keep both implementations independent (higher maintenance cost; every bug fix like Workday/WWR/SSRF must be ported twice).
- **Trade-off:** Option A eliminates duplication and unifies CI, but requires bringing `applyos/packages/{company-scraper,portals}` to parity with the 12 portal CLIs first (adding Naukri, Internshala, Cutshort, Wellfound, WayUp, LinkedIn, Ashby, Salesforce, Eightfold).

### Q2. Should standalone `applyos` include an optional built-in BYOK LLM client (`OPENAI_API_KEY` / `ANTHROPIC_API_KEY` / Ollama), or remain strictly deterministic when no coding agent is used?
- **Option A (Recommended):** Keep Phase 1–2 standalone `applyos` **100% deterministic and zero-API-key** (template-based CV assembly, deterministic 7-gate + stage-weight ranking, offline HTML dashboard), and optionally add a minimal BYOK OpenAI-compatible/Ollama hook only in Phase 3 behind explicit opt-in flags.
- **Option B:** Build an LLM SDK/provider abstraction immediately into `applyos` core.
- **Trade-off:** Option A honors simplicity, keeps zero runtime dependencies, and avoids duplicating OpenCode/Claude Code's model loop while still fulfilling "standalone without AI coding agents."

### Q3. Which PDF distribution fallback do you prefer when `lualatex` is not installed?
- **Option A (Recommended):** Support **`typst` CLI** as the lightweight optional fallback (single binary, fast, clean templates) + graceful `.tex`/Markdown export when neither `lualatex` nor `typst` is present.
- **Option B:** Require `lualatex` / TinyTeX only (zero new template format to maintain, but keeps TeX installation friction for non-academic users).
- **Option C:** Adopt Playwright HTML→PDF (like `career-ops`).
- **Trade-off:** Option A cuts onboarding friction dramatically without Playwright's ~170 MB Chromium footprint, at the modest cost of maintaining 1 stock Typst template alongside `templates/cv-stock/`.

### Q4. Git Base Branch Alignment (`standalone` vs `origin/main`)
- **Context from P0:** Local `standalone` (`add2c23`) is **80 commits behind `origin/main` (`02666de`)**, **59 commits ahead of `origin/standalone` (`5190d53`)**, and **71 commits ahead of local `main` (`119163e`)**. `origin/main` already contains newer work (`tools/check_specs.py`, `tools/seen_schema.py`, `tools/spec_parity.py`, `tools/fetch_page.py`, `tools/extract_text.py`, `dedupe` fixes).
- **Recommended Action:** Fast-forward/rebase onto **`origin/main` (`02666de`)** (or inspect those 80 commits first) before executing Phase 0/1 code changes so we build on the latest upstream fixes rather than diverging from `origin/main`.
