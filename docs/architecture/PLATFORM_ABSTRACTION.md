# ApplyOS Platform Abstraction Layer (PAL) Specification

**Date:** 2026-12-06  
**Parent Doc:** [CROSS_PLATFORM_ARCHITECTURE.md](CROSS_PLATFORM_ARCHITECTURE.md)  
**Target Package:** `@applyos/platform` (new internal workspace package under `applyos/packages/platform/`) + shared Python parity guards in `tools/`.

---

## 1. Abstraction Boundaries

All OS-dependent behavior MUST live behind `@applyos/platform` (TypeScript) and a tiny stdlib helper module `tools/_platform.py` (Python). Business logic in `@applyos/core`, `company-scraper`, `portals`, `matching`, `docgen`, and `rank_state.py` must never call raw `process.platform`, hardcoded `~/.` strings, `rm -rf`, or OS-specific env vars directly.

### 1.1 `PlatformPaths` (Configuration, Data, Cache & Workspace Resolution)
```ts
export interface ResolvedPaths {
  mode: "explicit" | "workspace-local" | "os-user";
  configDir: string;   // config.yaml, optional LLM provider settings
  dataDir: string;     // profile, seen_jobs.json, job_search_tracker.csv, input/, output/
  cacheDir: string;    // company_research/, robots cache, temp TEXMFVAR
  systemDir: string;   // bundled templates/cv-stock/, registry.yaml, skills
}
```
- **Resolution Rules (Deterministic across OSs):**
  1. `--home <path>` flag or `APPLYOS_HOME` env var -> all 3 (`config`, `data`, `cache`) live under `<APPLYOS_HOME>/{config,data,cache}` (ideal for CI, portable USB, multi-profile testing).
  2. Repo/project checkout detection -> if `cwd` (or ancestor) contains `.applyos/` or legacy `workspace/seen_jobs.json` / `workspace/job_search_tracker.csv`, keep project-local paths for zero-surprise backward compatibility.
  3. Standard OS user directories:
     - **macOS (`darwin`):** `~/Library/Application Support/applyos/{config,data}` (or `$XDG_CONFIG_HOME`/`$XDG_DATA_HOME` if explicitly exported) and `~/Library/Caches/applyos`.
     - **Linux (`linux`):** `$XDG_CONFIG_HOME/applyos` (`~/.config/applyos`), `$XDG_DATA_HOME/applyos` (`~/.local/share/applyos`), `$XDG_CACHE_HOME/applyos` (`~/.cache/applyos`).
     - **Windows (`win32`):** `%APPDATA%\applyos\config`, `%LOCALAPPDATA%\applyos\data`, `%LOCALAPPDATA%\applyos\cache` (falling back to `os.homedir()` if env vars are unset).
- **Path Safety:** All user-supplied or archive-derived path segments (`<company>_<role>`, template names) pass through `sanitizePathSegment()` rejecting Windows reserved device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`), trailing dots/spaces, path separators (`/` and `\`), `..`, and `~<digit>` 8.3 collision forms.

### 1.2 `AtomicFS` & Advisory File Locking
Fixes `PERF-09` (concurrent `rank_state.py` race), `ARCH-13` (manual CSV corruption), and Windows `os.replace` contention:
- **`atomicWriteFile(targetPath, content, { mode?: 0o600 })`:**
  1. Ensures parent directory exists (`mkdir(..., { recursive: true })`).
  2. Creates temp file **in the same directory** (avoiding cross-filesystem `EXDEV` on rename) with unique PID+random suffix.
  3. Flushes and closes handle before renaming (`renameSync` / `os.replace`).
  4. **Windows retry loop:** On `win32`, retries `EACCES`/`EPERM`/`EBUSY` up to 5 times with exponential backoff (10, 20, 40, 80, 160 ms) to survive brief Windows Defender / editor locks.
  5. **Permissions:** Sets `0o600` on sensitive PII files (`profile.*`, `config.yaml`, `gmail_sync/state.json`) on POSIX (`darwin`/`linux`); no-op on Windows (documenting NTFS user-profile ACL inheritance).
- **`withFileLock(lockPath, fn, timeoutMs = 5000)`:**
  - Uses exclusive lockfile creation (`O_CREAT | O_EXCL` with `{ pid, startedAt }` metadata and stale-lock TTL detection) OR native advisory locks (`fcntl.flock` on POSIX, `msvcrt.locking` on Windows in Python) so concurrent `/scrape`, `/rank`, and `applyos track` commands serialize cleanly instead of overwriting each other.

### 1.3 `ProcessRunner` & Signal Handling
Fixes `ARCH-15` (POSIX-only shell commands), `SEC-06` (shell interpolation), and `SEC-13` (missing `verify_pdf` timeouts):
- **`execTool(bin, args, opts)`:**
  - Always passes `args: string[]` with **`shell: false`** (never string interpolation).
  - Never uses `sh -c`, `&&`, `;`, or `$VAR` expansion.
  - Defaults `cwd` to workspace/temp dir, enforces `timeoutMs` (kills child process tree on timeout: `SIGKILL` on POSIX, `taskkill /T /F` or Bun `proc.kill()` on Windows), and sets `PYTHONUTF8=1` + `LC_ALL=C.UTF-8` (when invoking Python helpers).
- **Signal Cleanup Registry:**
  - Registers `SIGINT` and `SIGTERM` (and Windows `SIGBREAK` / `beforeExit`) handlers to abort in-flight `AbortController`s, remove temporary `.aux`/`.log`/`.tmp` build files, and release active locks before exiting with standard status (`130` for SIGINT).

### 1.4 `ToolDetector` (Optional Native Binary Discovery)
Replaces blind PATH assumptions (`SETUP.md`, `verify_pdf.py`, `apply.md`):
- **`detectLatexEngine()`:** Probes `lualatex --version` (timeout 5s). On restricted environments where default `$HOME` TeX font cache fails (`luaotfload-init.lua:301`, observed in P0), retries/runs with `TEXMFVAR` and `TEXMFCONFIG` pointed at `cacheDir/texmf`! On Windows MiKTeX, detects non-interactive support and surfaces exact `initexmf` remediation if missing packages trigger GUI prompts.
- **`detectTypst()`:** Probes `typst --version` as lightweight PDF fallback.
- **`detectPdfExtractor()`:**
  1. Checks `pypdf` availability via `python` / `python3`.
  2. Iterates **every** `pdftotext` binary on `PATH` (using `;` separator on Windows, `:` on POSIX) and probes `pdftotext -h` for `-bbox` and `-enc` support — automatically skipping Git for Windows's legacy xpdf `pdftotext` (matching `ai-job-search`'s proven cross-OS strategy).
- **`detectPython()`:** Probes `["python3", "python", "py -3"]` in order and caches the first working Python `>= 3.10` executable.

### 1.5 `TerminalAndEncoding`
- **Python scripts:** Every entrypoint (`tools/*.py`, `tools/salary_lookup.py`) calls:
  ```python
  if hasattr(sys.stdout, "reconfigure"):
      sys.stdout.reconfigure(encoding="utf-8", errors="replace")
  if hasattr(sys.stderr, "reconfigure"):
      sys.stderr.reconfigure(encoding="utf-8", errors="replace")
  ```
  eliminating Windows `cp1252` `UnicodeEncodeError` crashes when printing non-ASCII JSON/tables (`—`, `₹`).
- **ANSI / Control-char safety (`SEC-13`):** Shared `sanitizeTerminalText()` strips ESC/CSI sequences and normalizes `\r\n`/`\n`/`\t` in untrusted job fields before rendering `table` or `plain` output across macOS, Linux, and Windows terminals.
- **Line-ending normalization:** All text readers parsing Markdown frontmatter or YAML (`lint_skills.py`, `check_framework_version.py`, `registry.ts`) normalize `\r\n` → `\n` prior to parsing (`CRLF` tolerant on Windows even if local editors alter `.gitattributes` defaults).

### 1.6 `NetworkGuard` (Unified SSRF & Egress Layer)
Consolidates `SEC-05`, `SEC-10`, `PERF-03`, and `PERF-06` into one cross-platform module:
- Rejects any URL whose scheme is not `http:` or `https:` or contains embedded `user:pass@`.
- Resolves DNS / checks IP literal against IPv4/IPv6 loopback (`127.0.0.0/8`, `::1`), RFC1918 private (`10/8`, `172.16/12`, `192.168/16`), link-local/metadata (`169.254.0.0/16`, `fe80::/10`), and IPv4-mapped IPv6 (`::ffff:127.0.0.1`) before connecting and on every manual redirect hop (`redirect: "manual"`, max 5 hops).
- Enforces `timeoutMs` across **both** headers and `res.text()`/`res.json()` body reads (`PERF-03`), cancels unread bodies on errors (`PERF-06`), and honors `Retry-After` on `429`/`503` while never retrying `400/401/403/404/410`.

---

## 2. Architecture Compatibility Rules for Contributors

1. **No platform branches outside PAL:** Feature modules (`matching`, `docgen`, `portals`, `company-scraper`) must remain 100% pure/cross-platform.
2. **No shell-string command construction:** Neither TS (`Bun.spawn`/`spawnSync`) nor Python (`subprocess.run`) nor Markdown specs may instruct OS-specific shell syntax (`rm -rf`, `&&`, `$SCRATCHPAD`, `python3 -c`). Everything invokes `applyos <cmd>` or `python tools/<script>.py`.
3. **Every PAL adapter requires 3-OS CI coverage:** Path resolution, locking, atomic write retries, line endings, and `cp1252` UTF-8 output must pass in `ubuntu-latest`, `macos-latest`, and `windows-latest` CI legs.
