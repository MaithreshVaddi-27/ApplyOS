# Competitive Intelligence & Source-Level Audit

> **Audit Date:** `2026-12-20`  
> **Primary Reference Target:** `https://github.com/career-ops-hq/career-ops` (`HEAD` commit `dc0fda7`, release `career-ops-v2.0.0`)  
> **Method:** Direct shallow-clone source inspection of `career-ops` + GitHub API metadata/README review of open-source peers + public pricing/user-feedback review of commercial platforms. Uninspected items are explicitly noted.

---

## 1. Source-Level Audit: `career-ops-hq/career-ops`

### 1.1 Repository Snapshot
| Attribute | Verified Value (`2026-12-20`) |
|---|---|
| **Repository / Homepage** | `career-ops-hq/career-ops` · `https://career-ops.org` |
| **Created / Latest Push** | `2026-04-04` / `2026-12-20` (`dc0fda7`) |
| **Releases** | `career-ops-v2.0.0` ("The Shared Map", `2026-12-16`), `web-v0.20.0` |
| **Community Scale** | `89,564` stars · `16,247` forks · `783` open issues+PRs · ~15+ commits/day |
| **Language Mix (bytes)** | JavaScript `~92%` (`37.5 MB`), TypeScript `1.88 MB`, Go `1.02 MB`, HTML/Shell/CSS/TeX/PS/Nix |
| **Licenses** | Code: **MIT** · `employers/` registry: **CC BY 4.0** (Sui Generis DB Rights) |
| **Trademark** | `"career-ops"™` pending at Spanish Patent & Trademark Office (OEPM), Classes 9 & 42 |
| **Sponsors** | SerpApi (Open Source Collective) |
| **Runtime Floor** | Node.js `^22.19.0 \|\| >=23.4.0` + Playwright `1.65.2` (auto-downloads Chromium) + `pdfjs-dist 6.5.438` |

### 1.2 Architecture & Scale Reality
- **Flat-root layout (204 root `*.mjs` files):** Explicitly kept flat (`ARCHITECTURE.md`, `#1386`) for `update-system.mjs` path stability. Largest scripts: `test-all.mjs` (**20,273 lines / 1.08 MB**), `update-system.mjs` (**8,437 lines**), `scan.mjs` (**7,469 lines**), `verify-cv-facts.mjs` (**6,280 lines**), `generate-pdf.mjs` (**3,110 lines**), `verify-ats.mjs` (**2,268 lines**).
- **`lib/`:** ~109 shared `.mjs` modules.
- **`providers/`:** **207** non-helper provider modules (`*.mjs`).
- **`employers/`:** **60,080** NDJSON rows (**15 MB uncompressed** across 28 ATS subdirectories), CI warns at 25 MB.
- **`modes/`:** 86 entries — massive English prompt specs (`oferta.md` **99.6 KB / 902 lines**, `apply.md` 64 KB, `pdf.md` 64 KB, `scan.md` 49 KB) + 23+ community locale dirs.
- **`dashboard/` & `web/`:** Standalone Go TUI (`dashboard/`) + experimental Next.js 16.4.6 / React 19.2.5 / Tailwind 4.3.5 alpha web UI (`web/`).
- **`batch/`:** `batch-runner.sh` (`130 KB` Bash) + `batch-prompt.md` (`95 KB`).
- **CI:** 32 GitHub Actions workflows (strong hygiene: CodeQL, SBOM, `no-user-data`, `validate-untrusted-content-coverage`, registry checks).

### 1.3 Subsystem Strengths & Verified Weaknesses

| Subsystem | How `career-ops` Actually Works | Verified Strengths | Verified Weaknesses / Evidence |
|---|---|---|---|
| **Discovery & ATS** | 207 local HTTP/JSON/RSS/HTML providers + 60,080-row `employers/` DB + opt-in `Shared Map` MCP (`mcp.career-ops.org/mcp`, rate-capped 1.1s gap, consent prompt). Playwright fallback for JS shells. Refuses login walls. | Broad ATS & global board coverage; zero-token liveness check; transparent `Shared Map` receipt. | `15 MB` raw DB bloats clones/tarballs; `employers-pick.mjs` skips Rippling/iCIMS/UKG/BambooHR; **2026-11-08 policy shift stopped treating `robots.txt` `Disallow` as a hard stop** in Shared Map (`docs/SOURCE_INDEXING_LOG.md`). |
| **Extraction & Dedup** | `url-key.mjs` (1,042L) conservative RFC 3986 stripping + Workday repost stripping + req IDs + text fingerprints + JSON-LD. | Thoughtful "under-strip on purpose" philosophy prevents silent over-merging. | High churn on location/region regexes (`#9562`, `#9532`) and relative ages (`#9553`); cross-script dedup drift required repeated patches (`#9538`). |
| **Scoring & Eligibility** | Holistic LLM 1–5 rubric (no arithmetic formula) + `lib/score-action.mjs` bands (`4.5/4.0/3.0`) + evidence confidence (`supported`/`partial`/`unknown`) + Block G ghost-job check. | Good qualitative confidence tagging; `culture_screen` caps contradictions at 2/5. | Holistic LLM scores drift across runs/models without arithmetic auditability; **open bug `#3103`**: `compileKeyword` anchors `\b` only for 2–3 char lowercase words (`"Rust Engineer"` matches `"Zero Trust Engineer"`). |
| **Agent Orchestration** | `AGENTS.md` (30 KB) + 11+ CLI adapter dirs + `spend_tier` routing + `batch-runner.sh`. | Wide harness adoption. | Severe prompt bloat (`oferta.md` `99.6 KB`, `batch-prompt.md` `95 KB`); **only `claude` runs in parallel** in `batch-runner.sh`; 23+ locales lag far behind (`#3408`, `#3407`, `#2051`, `#3672`). |
| **CV & ATS Validation** | HTML→PDF via Playwright Chromium (9+ templates) + secondary LaTeX (`build-cv-latex.mjs`) + `verify-cv-facts.mjs` (6,280L regex) + `verify-ats.mjs` (2,268L). | Visual template quality; overflow draft protection; CJK-aware checks. | **Critical blind spot:** `verify-ats.mjs` checks **pre-render HTML only**, NOT extracted text from the final rendered PDF! `verify-cv-facts.mjs` plays reactive word-blocklist whack-a-mole (`#4394`, `#4004`); **open RFC `#1411`** notes faithfulness is still prose, not a fail-closed AST invariant. |
| **Tracking & UI** | Markdown tables (`applications.md`, `pipeline.md`) + `status-log.tsv` + derived `node:sqlite` + Go TUI + Next.js alpha `web/`. | Human-diffable source of truth; zero-dep SQLite index rebuild. | Fragile markdown parsing (`#6754` bullet char breaks parser; `#6782` CV import mis-splits; `#3035` macOS `agent-inbox` lost items despite exit 0); `score-action.mjs` manually duplicated in `web/`; `update-system.mjs` **never updates `web/`** (`#3269`); `/workspace` drops unsaved edits on reload. |
| **Security & Privacy** | `posting-guard.mjs` (MIT port of `ai-job-search`'s `posting_guard.py`) + `validate-untrusted-content-coverage.mjs` + `pii-interceptor.mjs` + IP/egress pinning. | Strong OSS prompt-injection & egress posture; CI checks untrusted-content markers. | Coverage validator skips 91 translated mode files; **privacy UX trap** (`docs/PRIVACY.md`): enabling `auto_detect` blocks evaluations containing your own name/email; `pii-workspace.mjs scrub` mutates `cv.md`/`profile.yml` *in place*; redact mode breaks streaming responses. |
| **Accessibility & i18n** | 371 `aria`/`wcag`/`a11y` mentions in `web/src`; 23+ locales. | Active accessibility work in web UI. | Generated CV templates have virtually no PDF/UA tagging pipeline; `web/` and locale parity lag behind core. |
| **Tech Debt** | Open issue `#7799` explicitly calls for monorepo + npm CLI refactor. | Rapid PR velocity & active maintainers. | Flat-root sprawl, monolithic scripts, dual-copy drift, and doc/code drift (`CONTRIBUTING.md` line 153 claims CV vector sent to Shared Map, while client code sends only filter keywords/dates/country). |

*(Note: REST call to `/issues/9349/comments` returned HTTP 404 because `#9349` is a GitHub Discussion, not an Issue; not fetched.)*

---

## 2. Competing Open-Source Ecosystem (`gh api` Verified, `2026-12-20`)

| Project | Stars / Forks | Lang | License | Last Push | Core Focus | Key Strengths | Key Limitations |
|---|---:|---|---|---|---|---|---|
| [`ai-job-search`](https://github.com/ai-job-search-dev/ai-job-search) *(orig. MadsLorentzen)* | 76,629 / 24,142 | Python | `MIT` | `2026-12-18` | Multi-step CLI job-search workflow + Bun portals + LaTeX + `pypdf` check | Clean pipeline; real PDF text-layer ATS check; originated `posting_guard.py` | Claude Code-centric; requires Python + Bun + LaTeX; no built-in web UI |
| [`Reactive-Resume`](https://github.com/reactive-resume/reactive-resume) | 46,729 / 5,051 | TypeScript | `MIT` | `2026-12-19` | Privacy-first visual resume/cover builder (v6, mobile apps, BYO AI) | Best-in-class OSS editor UX, i18n, templates, self-hosting | No job discovery, ATS scraping, scoring rubric, or multi-agent CLI |
| [`AIHawk`](https://github.com/feder-cr/Jobs_Applier_AI_Agent) | 32,893 / 4,800 | Python | `MIT` | `2026-12-10` | Automated discovery + **Firefox auto-apply bot** (38 public sources) | High adoption; plug-in architecture; screenshot audit | No macOS auto-apply; pushes affiliate API/residential proxies; high ToS/spam/ban risk |
| [`Resume-Matcher`](https://github.com/srbhr/Resume-Matcher) | 29,643 / 5,182 | Python | `Apache-2.0` | `2026-12-19` | Self-hosted FastAPI + Next.js + SQLite tailor + MCP + `pdfminer` ATS | Real `pdfminer` check; 100+ LLMs + Ollama; clean MCP server; patent grant | Tailoring-focused; no multi-ATS crawler or lifecycle CRM |
| [`OpenResume`](https://github.com/xitanggg/open-resume) | 9,024 / 1,048 | TypeScript | **`AGPL-3.0`** | `2024-10-29` | Browser-only Next.js 13 resume builder + PDF.js parser | Zero-backend privacy story; clear parsing heuristic | **Stale >2 yrs**; **AGPL-3.0 network copyleft**; no discovery/AI/tracking |
| [`JobSpy`](https://github.com/speedyapply/JobSpy) | 5,100 / 1,001 | Python | `MIT` | `2026-11-20` | Scraping lib + CLI + `mcp-jobspy` across LinkedIn/Indeed/Naukri/SEEK/Bayt | Strong regional coverage; simple MCP wrapper | Brittle anti-bot scraping; proxy-dependent; no scoring/CV/tracking |

**Notable emerging entrants:** `Paramchoudhary/ResumeSkills` (3,693★, MIT, pure markdown skills — no deterministic code), `pugarte7/spanish-top-tech-companies` (674★, MIT, niche regional MCP), `vaibhavarora14/job-application-agent` (188★, MIT, verified-resume apply workflow), `AkbarDevop/ai-job-agent` (74★, MIT, stale Apr 2026).

---

## 3. Commercial Platforms (Public 2026 Pricing & Documented Pain Points)

| Platform | Public Pricing (2026) | Strengths | Documented User Complaints / Gaps |
|---|---|---|---|
| **Teal** (`tealhq.com`) | Free tier; Teal+ `$13/wk`, `$29/mo`, `$79/qtr`, `$179/yr` | Generous free tracker + Chrome clipper + contact CRM | Generic title-driven AI bullets; rigid export templates; tedious manual loop |
| **Huntr** (`huntr.co`) | Free (100 jobs); Pro `$40/mo`, `$90/qtr`, `$160/6mo` | Polished Kanban CRM + visual timeline + autofill | Weaker tailoring depth; manual board maintenance fatigue |
| **Simplify** (`simplify.jobs`) | Free Copilot; Plus `$19.99/wk`, `$39.99/mo`, `$89.99/qtr` | Fast Chrome autofill across Workday/Greenhouse/Lever | Autofill hallucinations need manual checking; Autopilot encourages spray-and-pray; aggressive upsells |
| **Careerflow** (`careerflow.ai`) | Free (10 jobs); `$23.99/mo` (`₹999/mo` regional) / Plus `$44.99/mo` | Strong LinkedIn optimization niche; regional pricing | Strict free cap; fragmented tier gating |
| **Jobscan** (`jobscan.co`) | Free (~5 scans); `$49.95/mo` or `$89.95/3mo` | Strong ATS-audit brand recognition | **"Score trap"** (chasing 90%+ ≠ callbacks); rigid keyword stuffing; expensive |
| **Kickresume** (`kickresume.com`) | Free (4 templates); Premium `$24/mo`, `$8/mo` yr | 40+ designer templates, mobile apps, portfolio site | Designer templates less ideal for strict ATS; AI writer paywalled |
| **FlowCV** (`flowcv.com`) | Free (1 CV, watermark-free); Pro `$5/mo` billed yearly | Cleanest low-cost typography builder, no dark patterns | No discovery, ATS connectors, email sync, or career intelligence |

---

## 4. Competitive Feature Matrix

Format: **`Existing capability → Implementation quality → Limitation → Proposed improvement → Validation criteria`**

| Capability | Existing Capability (Market / `career-ops`) | Implementation Quality | Limitation | Proposed Improvement (Next-Gen Platform) | Validation Criteria |
|---|---|---|---|---|---|
| **Opportunity Discovery & ATS Registry** | `career-ops`: 207 providers + 60,080-row NDJSON + Shared Map MCP; `JobSpy`: 9 boards w/ proxies. | High breadth; heavy repo bundle (`15 MB`+) & brittle scraping. | Core repo bloat; `career-ops` Shared Map ignores `robots.txt` `Disallow`; `JobSpy` needs proxies; `compileKeyword` substring bug (`#3103`). | Native Rust direct-API connectors + optional fetchable compressed employer index; true word-boundary/tokenized matcher; respect `robots.txt` + rate limits + opt-out. | Zero false positives on `"Rust"` vs `"Zero Trust"`; core repo `<10 MB`; zero login/CAPTCHA bypasses; 100% `robots.txt` compliance in default fetcher. |
| **Normalization, Deduplication & Liveness** | `career-ops`: RFC 3986 `url-key.mjs` (1,042L) + Workday/req-id keys + zero-token liveness. | Strong philosophy; fragmented across scripts. | Cross-script drift (`#9538`); macOS lost writes (`#3035`); location/date regex churn (`#9562`, `#9553`). | Single Rust `normalize`/`dedupe`/`liveness` module shared by CLI/MCP/API/UI; SQLite WAL transactions + atomic file writes with `sync_all`. | Property tests over 500+ ATS URLs; zero lost writes under 10× concurrent workers across macOS/Linux/Windows; stale-posting fixture accuracy ≥95%. |
| **Eligibility & Matching** | `career-ops`: holistic LLM 1–5 + confidence tags; `Jobscan`: opaque % score. | Good confidence framing; poor determinism. | Holistic LLM scores drift across runs/models; `Jobscan` score trap; ApplyOS v1 hardcodes English-only gate & `"technical"` label. | Hybrid engine: deterministic configurable weighted rubric (`scoring.json` v2 — role/domain/language agnostic) + LLM-extracted quoted evidence + explicit `verified`/`inferred`/`unknown` badges. | Identical inputs yield bit-identical numeric scores; every deduction/flag links to exact quoted JD/profile span; non-SWE & non-English fixture tests pass. |
| **Career Profile & Document Import** | `career-ops`: Markdown `cv.md` + `career-profile.mjs`; `OpenResume`: PDF.js parser. | Simple & diffable; brittle parsing. | `#6782` mis-splits `cv-example.md`; unapproved silent profile overwrites risk. | Typed Master Career Profile JSON/SQLite schema with human-diffable export; import staging + explicit diff/approval gate before committing profile changes. | Round-trip import tests (PDF/MD/DOCX/JSON) preserve dates/metrics accurately; zero profile mutation without explicit confirmation event. |
| **CV Generation & Fact Verification** | `career-ops`: HTML→PDF + LaTeX + 6,280L regex `verify-cv-facts.mjs`; `Reactive-Resume`: visual SPA. | High visual polish; reactive regex fact gate. | Reactive blocklist churn (`#4394`); prose-only faithfulness (RFC `#1411`). | Structured CV AST + **fail-closed verifier**: every claim must be verbatim from master profile, declared reversible term-swap, or explicitly user-approved addition; 4-state provenance (`source-backed`, `user-stated`, `derived-unverified`, `user-cannot-confirm`). | Mutation suite injecting fabricated numbers/tools/titles/dates fails 100% of runs with exact offending span cited. |
| **ATS PDF Verification** | `career-ops`: `verify-ats.mjs` (HTML only); `Resume-Matcher`: `pdfminer`; `ai-job-search`: `pypdf`. | Strong rubric in `career-ops`, **wrong artifact**. | Pre-render HTML checks miss broken PDF ToUnicode maps, ligatures, font subsetting, and multi-column reading-order scrambling. | Mandatory post-render text-layer extraction & verification on the **final PDF artifact** (plus section/contact/reading-order/charset/page-count checks). | Image-only, scrambled-column, and ligature-corrupted PDF fixtures fail 100%; clean CV PDFs achieve ≥98% token round-trip recall. |
| **Prompt Injection & Outbound Privacy** | `career-ops`: `posting-guard.mjs` + `pii-interceptor.mjs` + CI marker check. | Best-in-class OSS intent; flawed UX & Rust v2 bugs. | `career-ops` mutates user CV in place & breaks streams; ApplyOS v2 `integrity.rs` has UTF-8 slicing panic risks & case-sensitive fence escaping. | Char-boundary-safe `integrity` scanner + case-insensitive typed `UntrustedText` wrapper + **non-destructive in-memory PII redaction** with session map (never touches on-disk CV); CI checks all locales/ingestors. | 100% catch rate on injection corpus (zero-width, bidi, Cyrillic/Latin homoglyphs, hidden CSS, role delimiters); zero UTF-8 panics on fuzz corpus; disk CV checksum unchanged after AI call. |
| **AI Cost, Local Models & Provider Abstraction** | `career-ops`: `openrouter-runner.mjs` + Ollama/Gemini/OpenAI scripts; ApplyOS v2: `applyos-ai` stub. | Flexible in `career-ops`; incomplete in ApplyOS v2. | ApplyOS v2 lacks `pub trait`, Ollama/Gemini HTTP impls, CAS budget atomicity, and CLI/MCP wiring. | Real `AiProvider` trait (`offline`, `ollama`, `openai-compat`, `gemini`), shared pooled `reqwest::Client`, validated base URLs, CAS-atomic `BudgetGuard` with failure refunds & actual-usage reconciliation. | Concurrency stress test (100 parallel reservations) never exceeds cap; failure path refunds 100%; offline mode performs zero network calls. |
| **Application Tracking, Deadlines & UI** | `career-ops`: MD tables + derived SQLite + Go TUI + Next.js alpha; `Teal`/`Huntr`: Kanban SaaS. | Good visual polish in SaaS; split-brain & fragile parsers in OSS. | `career-ops` `#3269` (`web/` never updated), unsaved `/workspace` edits; ApplyOS v2 `deadlines` split-brain (SQLite vs `seen_jobs.json`). | Single authoritative SQLite WAL/FTS5 store with crash-safe human-readable JSON/CSV/MD export; unified versioned CLI/TUI/Web UI consuming one core API; autosaved drafts. | Zero split-brain queries (`deadlines` matches DB & export); atomic upgrade updates CLI + UI together; reload preserves draft state. |
| **Agent Orchestration & Context Cost** | `career-ops`: 20+ adapters, `oferta.md` (99.6 KB); `Resume-Matcher`: MCP. | Broad harness compatibility. | Huge prompts waste tokens & break small-context/local models; non-Claude batch runs serially. | Small, composable `SKILL.md` specs + deterministic Rust CLI/MCP returning compact typed JSON; harness-independent bounded concurrency pool. | Typical evaluation prompt payload <25% of `career-ops` `oferta.md` bytes; full parity across Claude Code, Codex, OpenCode, Antigravity, Factory Droid, and standalone mode. |

---

## 5. Licensing, Attribution & Clean-Room Boundaries

| Upstream Source | License | Mandatory Rules for Our Platform |
|---|---|---|
| `career-ops-hq/career-ops` (code) | `MIT` | Keep attribution in `NOTICE` for any adapted ideas/code; never copy proprietary branding. |
| `career-ops-hq/career-ops` (`employers/`) | **`CC BY 4.0`** (incl. Sui Generis DB Rights) | Separate from MIT code! Do **not** bundle substantial portions without explicit CC BY 4.0 attribution + preserving `employers/THIRD_PARTY_NOTICES.md`. Prefer building/refreshing our own clean connector registry or opt-in external reference. |
| `career-ops` brand (`"career-ops"™`) | Pending Trademark (OEPM, Classes 9 & 42) | Never use "career-ops" in naming, domains, handles, endorsements, or copy `@santifer`'s personal search metrics. |
| `ai-job-search` & `mikkelkrogsholm/skills` | `MIT` | Preserve lineage credit in `NOTICE` (already present in ApplyOS `v2`). |
| `srbhr/Resume-Matcher` | `Apache-2.0` | Permissive with patent grant; preserve `LICENSE`/`NOTICE` if any code is ever reused. |
| `Reactive-Resume`, `JobSpy`, `AIHawk` | `MIT` | Permissive; keep independent implementation and avoid auto-apply/proxy patterns. |
| `xitanggg/open-resume` | **`AGPL-3.0`** | **DO NOT COPY** any code into our MIT-licensed repository (network copyleft incompatibility). |

**Clean-room posture:** All new subsystems are designed and implemented independently in our own Rust/TypeScript modules, informed by public behavior and architectural lessons — never copying competitor assets, trademarked names, or AGPL code.
