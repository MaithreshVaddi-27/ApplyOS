# Security, Privacy & Reliability Architecture

> **Status:** Threat model & remediation specification (grounded in verified audit of `v2` @ `135d901`)  
> **Posture:** Local-first, zero-trust toward external job content, strict human-in-the-loop agency, minimal attack surface.

---

## 1. Trust Boundaries & Threat Model

| Trust Boundary | Untrusted Input / Threat | Failure Mode if Breached | Primary Controls |
|---|---|---|---|
| **B1 — External Job Content** | Web pages, ATS JSON, RSS, saved posting files, emails | Prompt injection, Trojan-source bidi attacks, homoglyph spoofing, hidden CSS/HTML instructions, XSS in reports | Char-safe `integrity` scanner, typed `UntrustedText` fence, CSP-hardened HTML reports, ANSI stripping in TUI |
| **B2 — Network / Egress** | Redirect chains, DNS rebinding, private/metadata IPs (`169.254.169.254`, `127.0.0.1`, RFC1918), oversized payloads | SSRF into local/cloud infra, memory exhaustion (zip/page bombs), slow-loris hangs | Per-hop DNS resolution gate + IP pinning (`Policy::none()`), HTTPS downgrade block, body-size caps (4 MB), strict timeouts, per-hop `robots.txt` |
| **B3 — Outbound AI Providers** | Cloud LLM APIs, custom `OPENAI_BASE_URL` | PII leakage, API-key exposure in logs/errors, runaway spend, SSRF via misconfigured base URL | Non-destructive in-memory PII redaction, `SecretString` (no Debug/log print), validated base URLs, CAS-atomic `BudgetGuard` + refunds + ledger |
| **B4 — Local Personal Data** | CVs, diplomas, salary floors, notes, API keys, tracker history | Accidental `git push` to public repo, in-place file corruption, CSV formula injection, disk loss | `.gitignore` + CI `security_guards.py`, SQLite WAL + `atomic_write` (`sync_all` + rename), CSV formula neutralization, encrypted backup roadmap |
| **B5 — Localhost API / Web UI (P3)** | Malicious browser tab visiting another site while `serve` is running | CSRF, DNS rebinding to `127.0.0.1`, XSS | Bind `127.0.0.1` only, per-launch auth token, strict `Host`/`Origin` check, `Content-Security-Policy: default-src 'self'` |
| **B6 — Agent Harnesses & MCP** | Over-broad shell permissions, prompt-injected MCP tool calls | Arbitrary command execution, silent profile overwrite, unauthorized auto-submit | Narrow command allowlists (no wildcards), read-only default MCP tools, approval tokens for mutations, **zero auto-submit/auto-email code paths** |
| **B7 — Supply Chain & Plugins** | Compromised npm/crates/PyPI dep, malicious external connector plugin, copyleft leak | RCE, license contamination (`AGPL-3.0`), hidden exfiltration | `Cargo.lock` (`--locked` CI), `cargo-audit`/`cargo-deny`, SBOM, CodeQL, `dependency-review`, isolated JSON plugin protocol |

---

## 2. Verified `v2` Security Bugs Requiring Immediate P0 Fixes

Our audit of `135d901` found concrete defects that **must be fixed before claiming production security** (and [`../v2/SECURITY_AUDIT.md`](../v2/SECURITY_AUDIT.md) must be corrected to match code reality):

1. **UTF-8 char-boundary panic risk (`crates/core/src/integrity.rs`):**
   - Lines 164, 186, 270 slice `&text[start..end]` with raw byte offsets (`+ 80`, `+ 60`); lines 89–92 & 102–105 index original `text` using byte offsets computed on `text.to_lowercase()`.
   - **Fix:** Replace with char-boundary-safe slicing (`floor_char_boundary` / `ceil_char_boundary` helpers) and match offsets strictly within the same string buffer. Add `proptest` fuzz regression tests (10,000+ Unicode/case-expanding inputs).
2. **Zero-key harness-only AI (`crates/ai`):**
   - Paid API-key HTTP clients, `BudgetGuard`, `OPENAI_API_KEY` handling, `reqwest`, and `tokio` were removed from `applyos-ai` — eliminating secret-leakage, billing-race, and base-URL SSRF attack surfaces entirely.
   - AI reasoning executes solely through the user's chosen coding-agent harness (`OpenCode`, `Claude Code`, `Codex CLI`, `Antigravity CLI`, `Factory Droid`) over `applyos-rs mcp` (9 read-only/pure tools + `initialize` security instructions).
3. **Case-insensitive fence tag escaping (`crates/ai/src/lib.rs`):**
   - Fixed with ASCII case-insensitive closing-tag neutralization (`</job_posting>`, `</Job_Posting>`, etc.).
4. **Scoring UTF-8 char-boundary safety (`crates/core/src/scoring.rs`):**
   - Fixed `contains_word_ascii` stepping by full UTF-8 char width (`char::len_utf8`).
5. **Untracked skill/locale prompt-injection marker gap:**
   - Ensure `tools/lint_skills.py` checks **every** skill and translated locale (learning from `career-ops`, whose validator skips 91 translated files).

---

## 3. Non-Destructive Privacy & PII Design

We explicitly **avoid** `career-ops`'s documented privacy UX traps:
- *Trap 1:* Blocking evaluations whenever `cv.md` contains your own name/email/phone.
- *Trap 2:* `pii-workspace.mjs scrub` mutating `cv.md` and `profile.yml` *in place*.
- *Trap 3:* Streaming redaction leaking raw placeholder tokens to users.

**Our design:**
1. **On-disk files are NEVER mutated during outbound redaction.**
2. **In-memory reversible redaction pipeline:** Before any non-local AI provider request, emails, phones, addresses, government IDs, and user-configured protected tokens are replaced with collision-free nonce placeholders (e.g., `⟦PII_EMAIL_a7f2_1⟧` — fixing `v2` `pii.rs`'s collision with literal `[EMAIL_1]` input!).
3. **Tighter phone/ID extraction:** Avoid false positives on ISO dates/timestamps/order numbers (current `pii.rs` edge case).
4. **Rehydration happens after buffering structured JSON responses** (or via token-safe sliding-window stream rehydrator if streaming is later added).
5. **Local Ollama mode** explicitly displays `"Data stays on loopback 127.0.0.1"` while cloud providers explicitly display `"Outbound call — redacted fields: [count]"` and require explicit opt-in config.
6. **Zero telemetry:** No analytics beacons, crash reporters, update pings, or affiliate API redirects leave the machine without explicit user opt-in.
7. **Easy deletion & portability:** Full workspace lives under one directory; `export` dumps portable archives; `wipe` (with explicit confirmation) removes local DB, maps, and logs.

---

## 4. Human-in-the-Loop & Anti-Bot / ToS Posture

1. **Zero autonomous submissions or outreach:** No Playwright auto-apply bots, no LinkedIn Easy Apply automation, no automated recruiter email sending. The platform prepares verified drafts; the **human** clicks submit.
2. **Respectful discovery rules (stricter than `career-ops` Shared Map's 2026-11-08 change):**
   - Respect `robots.txt` `Disallow` and `Crawl-delay` by default across **all** native fetchers (re-checked on every redirect hop).
   - Transparent User-Agent identifying the open-source tool.
   - Politeness rate limits (default ≤1 req/sec per host) + strict `Retry-After` honoring.
   - **Never** scrape behind logins, harvest cookies, solve/bypass CAPTCHAs, or integrate residential proxy farms.
   - Documented opt-out mechanism for any employer/board maintainer.

---

## 5. Supply Chain, Dependency & License Hygiene

- **Automated CI checks:**
  - `cargo test --locked --workspace` & `cargo clippy --locked --workspace --all-targets -- -D warnings` (3 OSes).
  - `cargo audit` (CVE scanning via RustSec advisory DB).
  - `cargo deny` (enforces allowed licenses: `MIT`, `Apache-2.0`, `BSD-*`, `ISC`, `Unicode-*`, `MPL-2.0` where isolated; **hard-blocks `GPL`/`AGPL`** contamination).
  - GitHub `dependency-review`, `CodeQL`, and release **SBOM** (CycloneDX/SPDX) + `SHA256SUMS`.
  - `tools/security_guards.py` (enforces `.gitignore` personal-data protection, narrow permission allowlists, zero blanket shell wildcards, zero-dep portal CLI manifest checks, parity between `claude` and `opencode` allowlists).
- **Clean-room rule for contributors:** Never paste code from `AGPL-3.0` repos (e.g., `OpenResume`) or unattributed `CC BY 4.0` datasets (`career-ops/employers/`) without explicit license review and `NOTICE` updates.

---

## 6. Reliability, Backups & Recovery

- **Crash-safe persistence:** SQLite WAL + `synchronous = NORMAL` + `busy_timeout = 5000`; file exports always use `atomic_write` (sibling temp file + `sync_all` + atomic rename).
- **Reversible migrations:** Every schema migration runs inside a transaction with pre-migration SQLite online backup (`workspace.db.bak-<version>`) so upgrades never destroy user history.
- **Partial-failure isolation:** One failing/429/malformed job board never aborts a multi-board discovery run; errors are reported per connector with actionable recovery hints.
- **Structured diagnostics:** `tracing` logs redact `SecretString` values and PII by construction; `doctor` verifies DB integrity (`PRAGMA integrity_check`), disk permissions, LaTeX/Typst availability, AI configuration (boolean `api_key_configured` only), and runtime adapters.
- **Cross-platform notes:** Support macOS, Linux, and Windows (`dirs` for platform paths, careful handling of Windows path separators, ConPTY wizard smoke test, atomic rename semantics via `tempfile::NamedTempFile::persist`).

---

## 7. Security Disclosure & Limits Honesty

As already stated in [`../../SECURITY.md`](../../SECURITY.md): **agentic prompt-injection defenses are defense-in-depth, NOT a cryptographic sandbox.** Users running external coding agents against untrusted web content should always keep narrow tool allowlists, review diffs before running commands, and run personal searches inside a private workspace/repo.
