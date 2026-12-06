# ApplyOS Platform Compatibility Matrix

**Audit Date:** 2026-12-06  
**Baseline:** `standalone` @ `78813db` ([BASELINE.md](../audit/BASELINE.md))  
**Rating Definitions:**
- **Verified:** Directly observed executing cleanly on the target OS in P0/P1 runs or dedicated CI matrix legs.
- **Partial:** Core parts work or pass CI, while documented/observed gaps, unverified legs, or manual/AI-agent prerequisites prevent full standalone support.
- **Unsupported:** Currently requires missing external runtime/manual setup or explicitly fails on the target OS.
- **Not Tested:** Code exists or is intended to be portable, but no test or CI run verified it on that OS.

---

## 1. Capability Compatibility Matrix (Current State vs Target)

| Capability | macOS (Apple Silicon / Intel) | Linux (Ubuntu / Debian / Major Distros) | Windows (Native Windows 10 / 11) | Primary Evidence & Gaps |
|---|---|---|---|---|
| **Installation** | **Partial** | **Partial** | **Partial** | Manual `git clone` + `bun install` in 12 portal CLIs + `applyos/` required; no single-command `init`/`doctor` or binary installer (`TEST-01`, `TEST-03`). `applyos/node_modules` & portal `node_modules` absent on fresh clone. |
| **CLI execution** | **Partial** | **Partial** | **Partial** | `applyos` (`bun run`) and 12 portal CLI unit tests pass on macOS (`495` portal pass; `applyos` fails 11/22 test files & `typecheck` without `bun install`). CI `applyos-checks` covers Ubuntu/Windows/macOS, **but** CI `cli-checks` covers Ubuntu only. Windows PowerShell fails on `reset.md` `rm -rf`, `09-web-research.md` `$SCRATCHPAD`, `rank.md` `python3`, `SETUP.md` `&&`/`cd ..` (`ARCH-15`). |
| **Configuration** | **Partial** | **Partial** | **Partial** | Config/profiles currently live inside tracked git files (`CLAUDE.md`, `.claude/skills/`, `search-queries.md`, `templates/cv-stock/`). `/setup` fails to sync `.agents/skills/` mirrors (`ARCH-01`) and omits `CLAUDE.md` profile mismatch (`ARCH-10`). No OS user config dir (`XDG` / `AppSupport` / `APPDATA`). |
| **Storage** | **Partial** | **Partial** | **Partial** | `tools/rank_state.py` atomic `os.replace` works across OSs, **but** lacks file locking (`PERF-09`), Windows `EACCES`/`EBUSY` rename retry, and Windows `cp1252` stdout protection; `job_search_tracker.csv` uses unsafe LLM edits (`ARCH-13`); `output/cv/` custom assets unignored (`SEC-09`). |
| **Job discovery** | **Partial** | **Partial** | **Partial** | 12 portal CLIs pass offline tests on macOS (`495` pass) and `applyos` has 5 ATS + 6 portal adapters, **but** Workday `mapWorkday` & `careers-search` `detectBoards` break detail round-trips (`ARCH-02`, `ARCH-03`), `parseWwrRss` wipes CDATA (`ARCH-04`), 4 CLI suites leak live network calls (`TEST-02`), and Windows/macOS portal CLIs are not tested in CI. |
| **AI integrations** | **Partial** | **Partial** | **Partial** | **Currently required (not optional)** for `/setup`, `/outcome`, `/interview`, `/upskill`, `/html-report`, `/gmail-sync`, `/notion-sync`. OpenCode/Claude/Codex/Antigravity adapters work for local markdown specs, **but** `SKILL.md` bare `Bash` breaks allowlist (`SEC-01`), `gmail-sync`/`notion-sync` are Claude-coupled (`ARCH-11`), and `gemini-research-expert` is a dead stub. |
| **Browser automation** | **Unsupported** (Not in core) | **Unsupported** (Not in core) | **Unsupported** (Not in core) | By design, ApplyOS has **no** built-in browser automation runtime (Playwright/Chromium is not shipped; optional `playwright`/`brave-devtools` MCPs are external dev tools). Cloudflare/JS-walled boards fail loudly or use WebSearch fallback. |
| **Resume generation** | **Partial** | **Verified** (CI `texlive-latest` + `bookworm`) | **Not Tested** | **macOS:** Verified locally in P0 (`lualatex` TeX Live 2026 compiled 2pp CV & 1pp Resume + `verify_pdf.py` passed when `TEXMFVAR`/`TEXMFCONFIG` pointed to writable `/tmp`, whereas sandboxed `$HOME` failed at `luaotfload-init.lua:301`). **Linux:** Verified in CI `latex-smoke` & `latex-smoke-bookworm`. **Windows:** MiKTeX documented in `SETUP.md`, zero CI or local Windows verification; standalone `applyos apply` outputs Markdown/JSON only (does not invoke `lualatex` itself yet). |
| **Updates** | **Unsupported** (Manual `git pull` only) | **Unsupported** (Manual `git pull` only) | **Unsupported** (Manual `git pull` only) | No `applyos update` command; `git pull` conflicts with `/setup` PII written directly into tracked `.claude/skills/` and `templates/cv-stock/*.tex`. |
| **Uninstallation** | **Unsupported** (Manual `rm` only) | **Unsupported** (Manual `rm` only) | **Unsupported** (Manual `rm` only) | No `applyos uninstall` command; `/reset` wipes `input/` & `output/applications/*/` using POSIX `rm -rf` (breaks on Windows PowerShell `ARCH-15`) and leaves `workspace/` & `templates/cv-stock/*.tex` stale (`ARCH-18`). |

---

## 2. Granular Subsystem Verification Ledger

| Subsystem / Suite | macOS | Linux | Windows | Verification Evidence |
|---|---|---|---|---|
| **Python tool suite (`tests/test_*.py`, 492 tests)** | **Verified** (Apple Silicon, Python 3.12.16: 491 pass, 1 skip [`pypdf` missing]) | **Verified** (CI `ubuntu-latest`, Python 3.12) | **Verified** (CI `windows-latest`, Python 3.12 — note Python 3.10/3.11 untested in CI `TEST-05`) | P0 local run + `.github/workflows/ci.yml:68-90` |
| **ApplyOS engine (`applyos/`, 164 tests + 6× `tsc`)** | **Partial** (67 pass / 11 fail without `bun install`; Apple Silicon checked, **Intel macOS Not Tested**) | **Verified in CI** (CI `ubuntu-latest` runs `bun install --frozen-lockfile && bun run test && typecheck`) | **Verified in CI** (CI `windows-latest` runs `applyos-checks`) | P0 local run + `.github/workflows/ci.yml:300-330` |
| **12 Portal CLIs (`.agents/skills/*-search/cli/`)** | **Partial** (495 pass, 21 skip, 0 fail on `bun run test`; `typecheck` failed exit 127 without `bun install`) | **Verified in CI** (CI `cli-checks` runs `bun install`, `typecheck`, `test` on `ubuntu-latest`) | **Not Tested** (no Windows CI leg for `cli-checks`) | P0 `task-49` + `.github/workflows/ci.yml:267-298` |
| **LaTeX stock templates (`templates/cv-stock/*.tex`)** | **Verified (with writable TeX cache)** (`lualatex` TeX Live 2026 + `pdftotext` `verify_pdf.py`) | **Verified in CI** (`texlive/texlive:latest` + `debian:bookworm`) | **Not Tested** (MiKTeX instructions in `SETUP.md` only; no Windows LaTeX CI) | P0 `task-59` + `.github/workflows/ci.yml:123-248` |
| **ATS & PDF text extraction (`verify_pdf.py`)** | **Verified (Poppler fallback)** (`pdftotext`/`pdfinfo` work; `pypdf` not installed locally) | **Verified in CI** (Poppler in `latex-smoke` + `unittest`) | **Partial** (Unit tests pass via mocks; real Poppler vs Git-for-Windows xpdf `pdftotext` unverified) | P0 run + `tools/verify_pdf.py` |
| **Skill/Guard linters (`lint_skills.py`, `security_guards.py`, `check_framework_version.py`)** | **Verified** (all 3 pass locally) | **Verified in CI** (`lint`, `security-guards`) | **Partial** (No dedicated Windows CI leg for `lint`/`security-guards`; CRLF frontmatter risk in `lint_skills.py:37`) | P0 run + `.github/workflows/ci.yml:42-66` |

---

## 3. Minimum Supported OS Targets (Proposed for Standalone Release Readiness)

- **macOS:** macOS 13 (Ventura) or newer — **Apple Silicon (`arm64`)** primary; **Intel (`x64`)** secondary (supported via `bun build --compile --target=bun-darwin-x64` / Bun x64 builds; must be flagged `Not Tested` until verified on an Intel runner or Rosetta/CI).
- **Linux:** glibc 2.31+ x64 and arm64 (Ubuntu 22.04+, Debian 12+, Fedora 39+). Alpine/musl unsupported unless a dedicated `bun-linux-x64-musl` target is built and tested.
- **Windows:** Native Windows 10 (21H2+) and Windows 11 (x64) running in PowerShell 5.1, PowerShell 7+, or CMD (no WSL requirement).
