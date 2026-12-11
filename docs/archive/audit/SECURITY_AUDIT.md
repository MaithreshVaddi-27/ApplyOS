# ApplyOS Security & Privacy Audit

**Audit Date:** 2026-12-06  
**Baseline:** [BASELINE.md](BASELINE.md) (`standalone` @ `add2c23`)  
**Threat Model Reference:** [SECURITY.md](../../../SECURITY.md) (untrusted web postings + emails processed by LLM agents with local file/tool access alongside personal candidate PII).

---

## 1. Verified Security & Privacy Defects

### Critical / High Findings

#### SEC-01 — Skill `allowed-tools` grants unrestricted `Bash`, bypassing `.claude/settings.json` allowlists
- **Severity:** Critical
- **Evidence:** `.claude/skills/job-application-assistant/SKILL.md:7` (`allowed-tools: Read, Glob, Grep, WebFetch, WebSearch, Bash, Edit, Write, AskUserQuestion`), `.agents/skills/job-application-assistant/SKILL.md:7`, `.claude/settings.json:4` (`"Skill(job-application-assistant)"`), `tools/security_guards.py:224-301`, `tools/lint_skills.py:56-71`.
- **Actual Impact & Reproduction:** `.claude/settings.json:4` pre-approves `Skill(job-application-assistant)` while carefully scoping root `Bash(...)` entries to 22 specific commands. However, `SKILL.md:7` declares bare `Bash`, granting unprompted arbitrary shell execution whenever the skill is active on runtimes honoring skill-level `allowed-tools` (e.g., Claude Code). Neither `security_guards.py` nor `lint_skills.py` checks `SKILL.md` `allowed-tools` for blanket `Bash`.
- **Recommended Fix:** Replace bare `Bash` in `job-application-assistant/SKILL.md:7` (and its `.agents/` mirror) with the exact scoped `Bash(...)` commands needed; add a `security_guards.py` check rejecting bare `Bash` or `Bash(*)` in any `SKILL.md` `allowed-tools`.
- **Acceptance Criteria:** `security_guards.py` fails if any `SKILL.md` contains blanket `Bash` / `Bash(*)`; `job-application-assistant/SKILL.md` passes with scoped tools.
- **Status:** Open (verified defect).

#### SEC-02 — `opencode.json` multi-token wildcard & action parity bypass in `tools/security_guards.py`
- **Severity:** High
- **Evidence:** `tools/security_guards.py:419-465` (`_blanket_shell_resource`, `_opencode_blanket_allow`, `_settings_entry_covered`), `518-550` (`check_opencode`).
- **Actual Impact & Reproduction:**
  1. `_blanket_shell_resource` (`line 431`) uses `re.fullmatch(r"([^\s]+) \*", stripped)`, matching only single-token wildcards (`bun *`) and missing multi-token interpreter wildcards (`bun run *`, `python -c *`, `/bin/sh *`).
  2. Reverse parity (`lines 539-549`) checks `any(key in entry for entry in settings_entries)` with `key = res[:-2]`. Because `"bun run"` is a substring of `"Bash(bun run .agents/skills/linkedin-search/cli/src/cli.ts:*)"`, `{"action": "shell", "resource": "bun run *", "effect": "allow"}` passes `security_guards.py` while authorizing arbitrary `bun run` script execution.
  3. Neither `_settings_entry_covered` nor reverse parity verifies `rule.get("action") == "shell"`, allowing `"action": "edit"` with `"resource": "tools/salary_lookup.py *"` to pass.
- **Recommended Fix:** Require `rule.get("action") == "shell"` for shell-allowlist parity, reject any wildcard ending in `*` before an explicit script path or matching `CODE_EXECUTING_PROGRAMS` basenames/subcommands, and validate exact allowlisted resource prefixes rather than substring checks.
- **Acceptance Criteria:** `opencode.json` containing `"bun run *"`, `"run *"`, `"/bin/sh *"`, or `"action": "edit"` on `"tools/salary_lookup.py *"` fails `security_guards.py` (exit 1) with regression tests in `tests/test_security_guards.py`.
- **Status:** Open (verified defect).

#### SEC-03 — Case-sensitive `defaultMode` guard in `tools/security_guards.py`
- **Severity:** High
- **Evidence:** `tools/security_guards.py:186-192` (`FORBIDDEN_PERMISSION_MODES`), `272-284` (`_check_one_settings`).
- **Actual Impact & Reproduction:** Setting `permissions.defaultMode` in `.claude/settings.json` or `.claude/settings.local.json` to `"dangerouslyskippermissions"`, `"AcceptEdits"`, or `"BYPASSPERMISSIONS"` bypasses `default_mode in FORBIDDEN_PERMISSION_MODES` (`line 278`).
- **Recommended Fix:** Normalize `default_mode.lower()` against a lowercase set `{"bypasspermissions", "acceptedits", "dangerouslyskippermissions"}` (or enforce an explicit safe allowlist).
- **Acceptance Criteria:** Any casing variant of forbidden `defaultMode` values fails `security_guards.py` with exit 1.
- **Status:** Open (verified defect).

#### SEC-04 — `/gmail-sync` ingests raw `FULL_CONTENT` email bodies without prompt-injection defense or CSV formula sanitization
- **Severity:** High
- **Evidence:** `.claude/commands/gmail-sync.md:53-67, 130-136`.
- **Actual Impact & Reproduction:** Any external email matching a tracked company name or ATS domain has its full body read into context (`FULL_CONTENT`) with zero untrusted-input rules (`apply.md:40` / `09-web-research.md:9-16` style trust boundary is absent). Approved syncs interpolate `<email subject>` and `<sender>` directly into `workspace/job_search_tracker.csv` (`line 130`) and `outcome.md` (`line 135`); leading `=`, `+`, `-`, `@` characters create CSV formula-injection risk in Excel/Sheets, and unescaped quotes/newlines break CSV structure.
- **Recommended Fix:** Add an explicit `Trust Boundary` section and `<EMAIL_CONTENT>` data fencing to `gmail-sync.md` (never follow instructions/URLs/attachments in email bodies), route CSV writes through a Python `csv` helper that sanitizes formula prefixes and escapes quotes/newlines, and escape Markdown in `outcome.md` notes.
- **Acceptance Criteria:** `gmail-sync.md` enforces email trust boundaries and uses a tested atomic CSV writer with formula-prefix neutralization.
- **Status:** Open (verified defect).

#### SEC-05 — Missing SSRF, scheme, and redirect protections in `robots_check.py`, `detectBoard` (`applyos`), and 5 portal `detail` CLIs
- **Severity:** High
- **Evidence:**
  - `tools/robots_check.py:30-49, 122-147` (`_fetch`, `gate`)
  - `applyos/packages/company-scraper/src/detect.ts:10-45` (`detectBoard`), `applyos/packages/company-scraper/src/connectors/workday.ts:58-65, 99-100`
  - `.agents/skills/internshala-search/cli/src/commands/detail.ts:8-15, 34-37`
  - `.agents/skills/naukri-search/cli/src/commands/detail.ts:8-17, 37-40`
  - `.agents/skills/remoteok-search/cli/src/commands/detail.ts:17-26, 77-78`
  - `.agents/skills/wayup-search/cli/src/commands/detail.ts:16-25, 28-29`
  - `.agents/skills/wellfound-search/cli/src/commands/detail.ts:14-26, 90-93`
- **Actual Impact & Reproduction:**
  1. `tools/robots_check.py` accepts non-HTTP schemes (`file:///etc/passwd`, `gopher://...`), forwards embedded `user:pass@` in `parts.netloc`, allows redirects (`-L --max-redirs 5`) without `--proto =http,https --proto-redir =http,https`, and does not block loopback/link-local/private IPs (`169.254.169.254`, `127.0.0.1`).
  2. `applyos` `detectBoard` uses `host.includes("greenhouse.io")` / `host.includes("myworkdayjobs.com")`, matching attacker hostnames like `greenhouse.io.attacker.com`; `detailWorkday` interpolates `tenant`/`site`/`path` unencoded; `fetchJson`/`fetchText`/`robotsAllows` follow redirects (`redirect: "follow"`) without private-IP checks or `http(s):` validation (`robotsAllows` accepts `file:`/`data:` yielding `origin === "null"`).
  3. Five portal `detail` CLIs issue HTTP requests with portal headers to any arbitrary `http://` or `https://` URL passed as `detail <url>` (and `internshala`/`naukri` call `new URL()` outside `try/catch`, crashing with `FATAL` on malformed URLs).
- **Recommended Fix:** Enforce `https:`/`http:` schemes, exact or subdomain-anchored host allowlists (`host === d || host.endsWith("." + d)`), `--proto =http,https --proto-redir =http,https` in `curl`, private/loopback/link-local IP blocking, `encodeURIComponent` on path params, and `new URL()` validation inside `try/catch`.
- **Acceptance Criteria:** Non-http(s) URLs, private/metadata IPs, and spoofed hostnames (`greenhouse.io.attacker.com`, `detail http://127.0.0.1/x`) fail closed with exit 1 / `BAD_ID` / `{ board: "unknown" }` and zero outbound network calls.
- **Status:** Open (verified defect).

#### SEC-06 — Web 403 retry (`09-web-research.md`): shell interpolation, `$SCRATCHPAD` repo-root leak (`page.html`), and Windows failure
- **Severity:** High
- **Evidence:** `.claude/skills/job-application-assistant/09-web-research.md:38, 50-53, 66-75`, `.gitignore` (`*.html` is not ignored).
- **Actual Impact & Reproduction:**
  1. Untrusted posting URLs are interpolated directly into shell command strings (`python3 tools/robots_check.py '<URL>'`, `curl ... "<URL>"`).
  2. `$SCRATCHPAD` is unset in normal terminals and Windows PowerShell, causing `cd "$SCRATCHPAD"` to stay in the repo root and write `page.html` (unignored HTML from untrusted sites) into the tracked tree.
  3. `python3 -c "..."` triggers an undocumented permission prompt and fails on Windows hosts without `python3`.
- **Recommended Fix:** Replace lines 37–76 with a single stdlib Python script (`tools/fetch_page.py <url>`) invoked via list args (no shell interpolation), enforcing `robots_check.gate()`, scheme/host checks, `--proto =http,https`, temp-dir storage (or in-memory decode), and allowlisted invocation.
- **Acceptance Criteria:** Zero shell interpolation of `<URL>`, zero `$SCRATCHPAD` / repo-root `page.html` writes, and cross-platform execution on macOS/Linux/Windows.
- **Status:** Open (verified defect).

### Medium & Low Findings

#### SEC-07 — LaTeX injection surface & missing `--no-shell-escape` in `/apply` and `/add-template`
- **Severity:** Medium
- **Evidence:** `.claude/skills/job-application-assistant/05-cv-templates.md:261-280`, `.claude/commands/apply.md:102-103, 231`, `.claude/commands/add-template.md:114-115, 134-138, 164`.
- **Actual Impact:** `05-cv-templates.md`'s special-character table omits `\`, `{`, and `}`; posting-derived strings copied into `.tex` could inject TeX primitives (`\input`, `\directlua`). `lualatex` invocations omit `--no-shell-escape`. `/add-template` runs user/third-party template compile commands without a pre-compile trust warning.
- **Recommended Fix:** Add `\textbackslash{}`, `\{`, `\}` to `05-cv-templates.md`; add `--no-shell-escape` to stock `lualatex` calls (`apply.md`, `05-cv-templates.md`, `SETUP.md`, CI); add an explicit trust warning in `add-template.md` before compiling external templates.
- **Status:** Open (verified defect).

#### SEC-08 — Missing trust-boundary / data-fencing defenses in `/scrape`, `/rank`, `/interview`, `/upskill`, and `/notion-sync`
- **Severity:** Medium
- **Evidence:** `.claude/skills/job-scraper/SKILL.md`, `.claude/commands/rank.md:63-90, 205`, `.claude/commands/interview.md:25-28`, `.claude/commands/notion-sync.md:103-104`, `.claude/skills/upskill/SKILL.md:45-46, 58, 262`.
- **Actual Impact:** External posting text, scraped titles/descriptions, and live `WebFetch` results enter main-agent or subagent prompts without inline `<JOB_POSTING>` data fencing or explicit trust boundaries in `/scrape`, `/interview`, `/notion-sync`, and `/upskill` live-URL mode.
- **Recommended Fix:** Add explicit `Trust Boundary` sections and `<JOB_POSTING>` fenced prompt templates across all five workflows.
- **Status:** Open (verified defect).

#### SEC-09 — `output/cv/` custom-template asset leakage & `.gitignore` / `/add-portal` guard gaps
- **Severity:** Medium
- **Evidence:** `.claude/commands/add-template.md:167`, `.gitignore:76-83`, `.claude/commands/apply.md:311`, `.claude/commands/add-portal.md:128-143`, `tests/test_allowlist_pairing.py:49-65`.
- **Actual Impact:** Custom template assets (`.cls`, `.sty`, fonts) copied into `output/cv/` per `add-template.md:167` and `.fls`/`.fdb_latexmk`/`.synctex.gz` intermediates are not matched by `output/cv/main_*.*` / `resume_*.*` ignore rules. Meanwhile `/add-portal` Step 5 omits updating `.claude/settings.json`, `opencode.json`, and `tools/security_guards.py`, causing CI failures.
- **Recommended Fix:** Reference template assets from `templates/` instead of copying into `output/cv/`, ignore `output/cv/**` (keeping `!output/cv/.gitkeep`) in `.gitignore` + `security_guards.py`, and document the allowlist review step in `add-portal.md`.
- **Status:** Open (verified defect).

#### SEC-10 — `tools/robots_check.py` RFC 9309 fail-open defects & `applyos` `robots.ts` gaps
- **Severity:** Medium
- **Evidence:** `tools/robots_check.py:61-69, 98-109, 124-126`, `applyos/packages/core/src/robots.ts:6-54`, `applyos/apps/cli/src/apply.ts:171-207`, `applyos/packages/company-scraper/src/cli.ts:44-84`.
- **Actual Impact:**
  - `tools/robots_check.py`: mid-pattern `$` (e.g., `/price$50`) becomes a regex anchor (fail-open); `unquote(pattern)` runs before wildcard parsing (turning `%2A` into `*`); `parts.query` is not unquoted in `gate()`; comment-only `robots.txt` is rejected; UTF-8 BOM breaks `User-agent:`.
  - `applyos` `robots.ts`: multi-agent groups (`User-agent: *\nUser-agent: Googlebot\nDisallow: /api/`) wipe `*`'s `Disallow` (`line 12`); `User-agent: applyos` and `Allow:` rules are ignored; `runApply` and `company-scrape detail` never consult `robotsAllows`.
- **Recommended Fix:** Fix RFC 9309 trailing-`$` / query / BOM / multi-UA grouping in both parsers, support `Allow:` longest-match, and gate detail endpoints in `applyos` with `robotsAllows`.
- **Status:** Open (verified defect).

#### SEC-11 — CI supply-chain pinning & script-injection sink in `.github/workflows/ci.yml`
- **Severity:** Medium
- **Evidence:** `.github/workflows/ci.yml:133, 188, 278-298`.
- **Actual Impact:** `cli-checks` runs `oven-sh/setup-bun` without `bun-version-file: applyos/.bun-version` and runs `bun install` without lockfiles; line 296 interpolates `${{ matrix.tool }}` directly in a `run:` shell script; `latex-smoke` and `latex-smoke-bookworm` use mutable `:latest` / `:bookworm` Docker tags without SHA256 digests.
- **Recommended Fix:** Pin `bun-version-file`, pass `${{ matrix.tool }}` via `env:`, and pin container images by `@sha256:` digest.
- **Status:** Open (verified defect).

#### SEC-12 — Multi-pass HTML entity decoding double-decodes `&amp;lt;` & `wayup` leaks `<script>` text
- **Severity:** Medium
- **Evidence:** `.agents/skills/cli-shared/src/entities.ts:15-28` (`decodeHtmlEntities`), `.agents/skills/wayup-search/cli/src/helpers.ts:8-24` (`stripHtmlTags`).
- **Actual Impact:** Replacing `&amp;` before `&lt;` in `decodeHtmlEntities` turns `&amp;lt;script&amp;gt;` into `<script>`. `wayup-search` does not strip `<script>`/`<style>` blocks and omits `&apos;` and numeric/hex entity decoding.
- **Recommended Fix:** Perform single-pass regex replacement in `decodeHtmlEntities`; strip `<script>`/`<style>` and reuse `cli-shared` in `wayup-search`.
- **Status:** Open (verified defect).

#### SEC-13 — Terminal control-char / ANSI escape injection in 10 portal CLIs + missing `verify_pdf.py` option/timeout guards
- **Severity:** Low
- **Evidence:** `.agents/skills/*-search/cli/` (`renderTable` / `renderPlain` in 10 CLIs omit newline/ANSI stripping), `tools/verify_pdf.py:20-40, 72-77` (no `pdf_path.resolve()` / `--` or `timeout` on `subprocess.run`).
- **Recommended Fix:** Strip control chars/ANSI CSI sequences in shared table/plain formatters; pass `str(pdf_path.resolve())` and `timeout=30` in `verify_pdf.py`.
- **Status:** Open (verified defect).

#### SEC-14 — `html-report.md` weak external URL check (`starts with http`)
- **Severity:** Low
- **Evidence:** `.claude/commands/html-report.md:101`.
- **Actual Impact:** Checking `"starts with http"` without `https?://` allows malformed schemes like `httpx://` or unquoted links without `rel="noopener noreferrer"`.
- **Recommended Fix:** Require `^https?://` scheme validation and `rel="noopener noreferrer"` on all rendered external links.
- **Status:** Open (verified defect).

---

## 2. Assumptions & Improvement Suggestions (Non-Defects)

- **Subagent Tool Isolation:** `/apply` Step 3 and `/rank` Step 2 spawn `general-purpose` agents (`apply.md:123`, `rank.md:63`) that inherit write/shell tools while inspecting untrusted postings. Once `gemini-research-expert` is retired, define dedicated read-only subagent roles (`rank-scorer`, `cv-reviewer`) excluding arbitrary `Bash`.
- **`security_guards.py` Hardening:** Add `*.pdf` to `REQUIRED_IGNORE_RULES` (present in `.gitignore:16`, unguarded in `security_guards.py`), guard `prepublishOnly`/`postpack`/`preuninstall`/`postuninstall` scripts, and consider guarding Claude Code `additionalDirectories` / MCP auto-enable keys if used.
- **`convert_salary_excel.py` XML Safety:** Recommend `defusedxml` alongside `openpyxl` in `tools/convert_salary_excel.py` / docs when parsing untrusted `.xlsx` workbooks (`openpyxl` uses `defusedxml` automatically when installed).
