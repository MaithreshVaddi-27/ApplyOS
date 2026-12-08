# ApplyOS Cross-Platform & Standalone Roadmap (P4)

**Date:** 2026-12-06  
**Baseline & Inputs:** [BASELINE.md](../archive/audit/BASELINE.md), [MASTER_AUDIT.md](../archive/audit/MASTER_AUDIT.md), [PRODUCT_DIFFERENTIATION.md](../archive/audit/PRODUCT_DIFFERENTIATION.md), [CROSS_PLATFORM_ARCHITECTURE.md](../architecture/CROSS_PLATFORM_ARCHITECTURE.md), [PLATFORM_ABSTRACTION.md](../architecture/PLATFORM_ABSTRACTION.md), [PLATFORM_DECISIONS.md](../decisions/PLATFORM_DECISIONS.md)  
**Mode:** Architecture & Planning Only (Requires user approval of `PLATFORM_DECISIONS.md` Q1–Q4 before implementation)

---

## 1. Minimum Requirements & Target Environment

### Minimum Supported OS Versions
- **macOS:** macOS 13.0+ (Ventura or newer) — Apple Silicon (`arm64`) primary; Intel (`x64`) best-effort (validated via x64 CI/Rosetta before GA).
- **Linux:** glibc 2.31+ (`x64` / `arm64`: Ubuntu 22.04+, Debian 12+, Fedora 39+).
- **Windows:** Native Windows 10 (21H2+) and Windows 11 (`x64`), PowerShell 5.1 / 7+ / CMD (zero WSL requirement).

### Runtime & Dependency Requirements
- **End-User Standalone Binary Mode:** Zero JS/Python runtime required (`applyos` single executable); optional `lualatex` (or `typst`) for PDF compilation; optional `pdftotext` (Poppler) or `pypdf` for deep `-bbox` layout/ATS checks.
- **Contributor / Agent Source Mode:** `Bun 1.4.3+` (`applyos/.bun-version`), `Python 3.10+` (`PyYAML` for skill lint, optional `pypdf` / `openpyxl` / `reportlab` for build tools), `lualatex` (`TeX Live 2022+` / `MacTeX` / `TinyTeX` / `MiKTeX` with silent auto-install).
- **AI Coding Agents:** **100% Optional** (OpenCode, Claude Code, Codex CLI, Antigravity, ZCode work as thin layers over `applyos` when present).

---

## 1b. Approved Hybrid Waves (2026-12-08, ADR-0011)

Supersedes the sequencing below where they conflict. Execute via
[hybrid-build-packets](./hybrid-build-packets/README.md) — one packet per
small-model session, gate-checked before the next packet starts.

| Wave | Outcome | Packet(s) | Gate |
|---|---|---|---|
| H1 | Parity measurable: fixtures run under bun test + Python + cargo test; Rust embeds scoring/registry and fails loudly when missing | `H1-01`, `H1-02` | All three suites green on shared fixtures |
| H2 | Distribution proven: isolated-cwd binary smoke (no repo/Bun/Python) | `H2-01` | Smoke PASS on macOS/Linux/Windows CI |
| H3 | Units ported one at a time in `rust-anything analyze` order (contract → dedupe → profile → score → stable portals → Greenhouse/Lever → Workday last) | `H3-UNIT-TEMPLATE` (copy per unit) | Per-unit `record/diff/gate` + maintainer approval |
| H4 | Contract: retire duplicated TS parsers (only after H1–H3 green in 3-OS CI for 2 releases) | new packet at that time | Rollback path (TS) still shipped until this wave |

Prerequisite before H1 counts as Verified: land `rust-app` on `main` via PR so
`rust-checks` actually runs (push trigger is `main`-only today).

---

## 2. Prioritized Implementation Roadmap

Prioritized by **Impact**, **Complexity**, **Risk**, and **Dependencies** (linking P1 audit IDs):

### Phase 0 — Git Sync, Security Hardening & CI Hygiene
*Prerequisites: Confirm Q4 (`origin/main` vs `standalone` sync).*

| Item | Scope & Linked Findings | Impact | Complexity | Risk | Dependencies |
|---|---|---|---|---|---|
| **0.1 Git Branch Alignment** | Inspect/reconcile the 80 commits on `origin/main` ahead of `standalone` (`BASELINE.md`). | High | Low | Low | User confirmation (Q4) |
| **0.2 Security & Guard Hardening** | Remove bare `Bash` in `job-application-assistant/SKILL.md` (`SEC-01`); harden `security_guards.py` multi-token wildcards, action parity, case-insensitive `defaultMode`, and `SKILL.md` guards (`SEC-02`, `SEC-03`); add SSRF/host/IP checks to `robots_check.py`, `detectBoard`, and 5 portal `detail` CLIs (`SEC-05`); add `posting_guard` + cross-platform `fetch_page` replacing `$SCRATCHPAD`/`curl` (`SEC-04`, `SEC-06`, `SEC-08`); add `--no-shell-escape` + full LaTeX escapes (`SEC-07`); fix entity double-decode (`SEC-12`). | **Critical** | Medium | Low | None (0.1 first) |
| **0.3 CI & Test Hygiene** | Gate live HTTP calls in 4 portal `cli-flag-validation` suites behind `APPLYOS_LIVE_TESTS` (`TEST-02`); pin Bun version & lockfiles (`TEST-03`, `SEC-11`); fix `SyntaxWarning` in `test_setup_command.py` (`TEST-04`); add Python 3.10 leg + `--check-ats` (`TEST-05`); refresh `generate_setup_guide.py` & `test_placeholder_integrity.py` (`TEST-06`). | High | Low | Low | None |

### Phase 1 — Cross-Platform Core (`@applyos/platform`) & Engine Correctness
*Prerequisites: Phase 0 complete.*

| Item | Scope & Linked Findings | Impact | Complexity | Risk | Dependencies |
|---|---|---|---|---|---|
| **1.1 Build `@applyos/platform` (PAL) + Python UTF-8 Parity** | Implement `PlatformPaths` (`APPLYOS_HOME`, `.applyos/`, `AppSupport`/`XDG`/`AppData`), `AtomicFS` (same-dir temp + Windows `EACCES`/`EBUSY` retry + `0o600`), `withFileLock` (`O_CREAT\|O_EXCL` / `flock` / `msvcrt`), `ProcessRunner` (`shell: false`, timeouts, `SIGINT`/`SIGTERM`), `ToolDetector` (`TEXMFVAR` cache fallback, Windows xpdf `pdftotext` skip), `TerminalAndEncoding` (`PYTHONUTF8=1` / `reconfigure(encoding="utf-8")`, ANSI/CRLF strip) (`ARCH-15`, `PERF-09`, `SEC-13`). | **High** | Medium | Medium | Phase 0 |
| **1.2 Fix `applyos/` Engine Correctness Bugs** | Fix Workday `mapWorkday` URLs & dates (`ARCH-02`, `ARCH-16`), WWR `<![CDATA[...]]>` RSS (`ARCH-04`), matching gates (`languageGate`, `batchGate`, `firstMoney`, `skillOverlap` boundaries) (`ARCH-05`, `ARCH-16`), `loadProfile` validation (`ARCH-07`), `cli.ts` `NaN` floors & flag-first positional args (`ARCH-06`), `dedupe.ts` `reqIdOf` (`ARCH-08`), `scrape.ts` `--limit 0`/Amazon/`truncated` (`ARCH-09`), `robotsAllows` body timeout & multi-UA (`PERF-03`, `SEC-10`), `fetchJson` 4xx & `Retry-After` (`PERF-05`, `PERF-06`), `runApplyBatch` I/O hoisting (`PERF-07`), `detailLever` single-job endpoint (`PERF-08`), `rank.test.ts:33` & missing unit tests (`TEST-08`). | **High** | Medium | Medium | 1.1 |
| **1.3 Fix Portal CLIs & `cli-shared` Gaps** | Fix `careers-search` Workday `wd<N>` (`ARCH-03`), `greenhouseSearch` double-decode & `linkedin` newlines (`ARCH-14`), UTC-midnight `--jobage` & Naukri `"0"`/single-salary (`ARCH-14`), strict int/enum flags (`ARCH-14`), `cli-shared` tests & `tsconfig.json` consistency (`TEST-07`). | Medium | Medium | Low | 0.3, 1.1 |

### Phase 2 — Standalone Agent-Optional CLI Parity & PII Isolation
*Prerequisites: Phase 1 complete; confirm Q1–Q3.*

| Item | Scope & Linked Findings | Impact | Complexity | Risk | Dependencies |
|---|---|---|---|---|---|
| **2.1 User/System Data Separation & Migration** | Store user profile, `search-queries`, `seen_jobs.json`, `job_search_tracker.csv`, `input/`, `output/` in `PlatformPaths.dataDir` (with backward-compatible repo-local detection + `applyos migrate`). Keep `.claude/`/`.agents/` templates pristine so `test_skill_mirrors.py` always passes (`ARCH-01`, `ARCH-10`, `ARCH-18`, `SEC-09`). | **High** | Medium | Medium | 1.1 |
| **2.2 Standalone CLI Lifecycle Commands** | Implement `applyos init`, `applyos doctor`, `applyos setup` (JSON/YAML/interactive/CV-import), `applyos track` (atomic CSV + `status-log.tsv` + stale/followup + archive collision fix `ARCH-12`, `ARCH-13`), `applyos report` (deterministic WCAG AA offline HTML/SVG + Portal Yield `ARCH-17`), `applyos upskill`, and `applyos apply --compile` (invoking `lualatex`/`typst` + `verify_pdf` + `-bbox` layout check). Wire `seen_jobs.json` state helpers so LLM workflows never load raw state (`PERF-01`, `PERF-02`). | **High** | High | Medium | 1.1, 1.2, 2.1 |
| **2.3 Portal Parity / Wrapper Consolidation & Optional Agent Isolation** | Per Q1 decision: expand `applyos` portal coverage or thin-wrap `.agents/skills/*-search/cli/` onto `@applyos/*`; retire `gemini-research-expert` (`ARCH-11`) and add read-only subagent specs (`posting-fetcher`, `posting-scorer`, `cv-reviewer`); fix `/gmail-sync` & `/notion-sync` runtime-neutral MCP wording (`ARCH-11`). | Medium | Medium | Low | 2.2, Q1 |

### Phase 3 — Packaging, Distribution, Install/Update/Uninstall & 3-OS CI
*Prerequisites: Phase 2 complete.*

| Item | Scope | Impact | Complexity | Risk | Dependencies |
|---|---|---|---|---|---|
| **3.1 Single-Binary Build & Installers** | Add `bun build --compile` pipeline for `darwin-arm64`, `darwin-x64`, `linux-x64`, `linux-arm64`, `windows-x64.exe` with embedded stock templates & `registry.yaml`; ship `install.sh`, `install.ps1`, Homebrew formula, Scoop/Winget manifests. | High | Medium | Medium | 2.2 |
| **3.2 Safe `applyos update` & `applyos uninstall`** | Checksum-verified self-update touching System Layer only + pre-update user-layer backup; clean `uninstall` preserving user data unless `--purge-data` + confirmation. | Medium | Medium | Medium | 2.1, 3.1 |
| **3.3 Full 3-OS CI Expansion** | Expand `.github/workflows/ci.yml`: run `cli-checks` on `ubuntu`, `macos`, `windows`; add Windows `cp1252` Git Bash test run; add Windows/macOS compiled-binary smoke tests (`doctor`, `rank`, `apply`, `track`, `report`) + LaTeX/Typst smoke checks. | High | Low | Low | 3.1 |

---

## 3. Cross-Platform CI Testing Strategy

1. **Fast PR Matrix (Every Push / PR):**
   - `lint` + `security-guards` + `placeholder-integrity` (Ubuntu + Windows path checks).
   - `python-tests`: `[ubuntu-latest, windows-latest, macos-latest]` × Python `3.10` and `3.12` (including explicit Windows `cp1252` stdout test and `-W error::SyntaxWarning`).
   - `applyos-checks` + `cli-checks`: `[ubuntu-latest, windows-latest, macos-latest]` with `--frozen-lockfile`, `bun run --filter '*' typecheck`, and offline `bun run test` (zero live network calls).
2. **Binary & Document Smoke Matrix (PRs touching CLI/templates + Scheduled):**
   - Build compiled `applyos` executables for `linux-x64`, `darwin-arm64`, `darwin-x64`, `windows-x64` and run end-to-end offline fixture tests (`init`, `doctor`, `scrape --offline`, `rank`, `apply`, `track`, `report`, `uninstall --dry-run`) using `APPLYOS_HOME` temp dirs.
   - `latex-smoke` (`texlive/texlive:latest` + `macos-latest` TinyTeX + weekly `debian:bookworm` and optional `windows-latest` MiKTeX) verifying `--check-ats` and `-bbox` layout checks.

---

## 4. Acceptance Criteria for Cross-Platform Release Readiness

A standalone cross-platform release is **Ready** only when **all** of the following pass with observed evidence:
1. **Zero-Agent Core Execution:** A user on a clean macOS (Apple Silicon & Intel), Linux (Ubuntu/Debian), and Windows 10/11 (PowerShell 5.1 & CMD) machine with **no** OpenCode, Claude Code, or coding agent installed can run `applyos init` → `doctor` → `setup` → `scrape` → `rank` → `apply` → `track` → `report` end-to-end and exit 0.
2. **Zero Security Regressions:** `security_guards.py`, `posting_guard`, SSRF/IP-pinned network tests, CSV formula escaping, and LaTeX `--no-shell-escape` tests pass 100% on all 3 OSs.
3. **100% 3-OS CI Green:** `python-tests` (3.10 & 3.12), `applyos-checks`, `cli-checks`, compiled-binary smoke tests, and `latex-smoke` pass across `ubuntu-latest`, `macos-latest`, and `windows-latest` without live network dependencies or `SyntaxWarning`s.
4. **Non-Destructive Upgrades & Uninstall:** `applyos update` and `applyos uninstall` leave `User Data` (`profile`, `tracker.csv`, `seen_jobs.json`, `output/`) intact by default, verified by automated migration/round-trip tests.
5. **Compatibility Ledger Updated:** Every cell in [PLATFORM_COMPATIBILITY.md](../archive/status/PLATFORM_COMPATIBILITY.md) for Core CLI, Config, Storage, Discovery, Resume Gen, Updates, and Uninstallation reaches **Verified** on macOS, Linux, and Windows (with Browser Automation remaining explicitly `Unsupported`/not-in-core by design).
