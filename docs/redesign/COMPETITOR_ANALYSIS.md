# Competitor Analysis — Deep Comparison & Differentiation Strategy

**Date:** 2026-12-26  
**Primary Reference:** `career-ops-hq/career-ops`  
**Prior Source-Level Audit (preserved):** [`../strategy/COMPETITIVE-ANALYSIS.md`](../strategy/COMPETITIVE-ANALYSIS.md) (2026-12-20, shallow-clone inspection)  
**Live Re-Check (2026-12-26):** Web search verification of `career-ops`, `ai-job-search`, `Resume-Matcher`, `Reactive-Resume`, MCP `2026-07-28`, and `agentskills.io`.

> **Evidence honesty:** Detailed line-count and issue-number citations for `career-ops` come from the dated 2026-12-20 source-level audit in `docs/strategy/COMPETITIVE-ANALYSIS.md`. Live 2026-12-26 web checks confirmed current public positioning, architecture, and star ranges.

---

## 1. Deep-Dive: `career-ops-hq/career-ops`

### 1.1 Snapshot & Architecture
- **[FACT]** Open-source, local-first AI job search agent/command center (MIT code; `employers/` DB separately licensed **CC BY 4.0** with Sui Generis DB rights; pending `"career-ops"™` trademark in OEPM Classes 9 & 42).
- **[FACT]** Stack: Node.js (`>=22.13` / `^22.19+`), Playwright + Chromium PDF rendering, `pdfjs-dist`, flat-root `.mjs` architecture (204 root scripts in 2026-12-20 audit), standalone Go TUI (`dashboard/`), experimental Next.js/React/Tailwind alpha (`web/`).
- **[FACT]** Scale (2026-12-20 audit): ~89.5K stars, 207 providers, 60,080-row `employers/` NDJSON (~15 MB), massive English mode prompts (`oferta.md` ~99.6 KB, `batch-prompt.md` ~95 KB).
- **[FACT]** Shared Map: crowdsourced opt-in registry (`index: on` queries anonymous filters without sending CV data; 2026-12-20 audit flagged a 2026-11-08 policy shift stopping `robots.txt` `Disallow` as a hard stop in Shared Map).

### 1.2 Verified Strengths vs. Architectural Weaknesses

| Dimension | `career-ops` Strength | `career-ops` Verified Weakness | ApplyOS Opportunity |
|---|---|---|---|
| **Discovery & ATS** | 207 providers + 60K-row `employers/` DB + opt-in Shared Map | 15 MB raw DB bloats clones; Playwright Chromium footprint; robots policy relaxation in Shared Map; substring matcher bug (`#3103`: `"Rust"` matching `"Zero Trust"`). | Refreshable/compressed external employer index (never bloating Git core); strict `robots.txt` + SSRF IP pinning; word-boundary tokenized matching (already fixed in ApplyOS working tree). |
| **Scoring & Eligibility** | Evidence confidence framing (`supported`/`partial`/`unknown`), ghost-job Block G | Holistic LLM 1–5 scoring drifts across runs and models; no arithmetic auditability. | Hybrid deterministic rubric (`scoring.json` v2) + quoted-span LLM evidence; bit-identical numeric scores for identical inputs. |
| **CV & ATS Verification** | Polished HTML→PDF templates (9+), `verify-cv-facts.mjs`, `verify-ats.mjs` | **`verify-ats.mjs` inspects pre-render HTML only** (misses PDF ToUnicode/ligature/column-order bugs!); reactive regex blocklist for fact-checking (RFC `#1411`). | Mandatory **post-render final-PDF text-layer verification** (`verify_pdf.py` + Rust wrapper) + fail-closed structured CV AST claim verifier. |
| **Agent Orchestration** | Broad CLI adapter coverage (`AGENTS.md`, Claude, OpenCode, Codex) | Extreme prompt bloat (`oferta.md` ~99.6 KB), wastes context & breaks smaller models; non-Claude batch runs serially; stale translated locales. | Compact `agentskills.io`-compliant `SKILL.md` (<24 KB, progressive disclosure to `references/`) + typed MCP tools returning compact JSON (<25% token footprint). |
| **State & UI** | Human-diffable Markdown tables + derived `node:sqlite` + Go TUI + Next.js alpha | Dual-copy drift (`web/` duplicates `score-action.mjs`, `update-system.mjs` skips `web/`), fragile markdown table parsing, Go + Node + Next.js multi-runtime tax. | Single 6.1 MB Rust core binary + authoritative SQLite/FTS5 store with lossless JSON/MD/CSV export + single versioned API for CLI/TUI/optional future Web UI. |
| **Privacy & Security** | `posting-guard.mjs`, `pii-interceptor.mjs`, egress pinning | Privacy UX traps (in-place CV scrub mutation, `auto_detect` blocking own name/email). | Non-destructive in-memory PII redaction (`pii.rs` session map; never mutates CV on disk) + negation-aware scam guard + zero-key harness-only AI. |

---

## 2. Open-Source Competitor Matrix

| Project | Stars (2026) | License | Core Strength | Critical Limitation | Lesson for ApplyOS |
|---|---:|---|---|---|---|
| **`career-ops`** | ~89.5K | MIT (code) / **CC BY 4.0** (DB) | Huge community, 207 providers, Shared Map, multi-CLI adapters | Pre-render HTML ATS check, LLM score drift, 100 KB prompts, multi-runtime bloat | **Do not clone DB/prompts.** Beat on determinism, final-PDF ATS, compact MCP, and runtime simplicity. |
| **`ai-job-search`** | ~70–77K | MIT | Clean `/setup→/scrape→/rank→/apply` workflow, drafter-reviewer separation, real PDF text-layer ATS check | Claude Code-centric; requires Python + Bun + LaTeX | Preserve drafter-reviewer + PDF text check; expand true harness neutrality + single Rust core. |
| **`Reactive-Resume`** | ~47K | MIT | Best-in-class OSS live WYSIWYG resume editor, multi-format export (PDF/DOCX/MD/JSON), i18n | Zero job discovery, ATS connectors, scoring, or tracking | Benchmark UX for future P2/P3 optional Web UI; adopt JSON Resume/structured profile portability. |
| **`AIHawk`** | ~32.9K | MIT | High adoption, plugin discovery | Auto-apply bot (Firefox), spam/account-ban/ToS risk, affiliate proxy pushes | **Explicit anti-pattern.** Keep strict human-in-the-loop submit gate. |
| **`Resume-Matcher`** | ~29.6K | Apache-2.0 | Local FastAPI+Next.js+SQLite, `pdfminer` ATS check, 100+ LLMs/Ollama, clean MCP, strict grounding | Tailoring-focused only; no multi-ATS crawler or lifecycle CRM | Validate MCP-first UX; avoid shipping mandatory FastAPI+Next.js dual server for core CLI. |
| **`OpenResume`** | ~9.0K | **AGPL-3.0** | Zero-backend browser PDF.js parser | Stale (>2 yrs); **AGPL network copyleft** | **Clean-room boundary: never copy code.** |
| **`JobSpy`** | ~5.1K | MIT | Broad board scraping + `mcp-jobspy` | Brittle anti-bot scraping; proxy-dependent; no scoring/docs/tracking | Favor direct public ATS APIs + robots-respecting fetch over proxy scraping. |

---

## 3. Commercial Platform Comparison (2026)

| Platform | Positioning | Strengths | Documented User Complaints | ApplyOS Advantage |
|---|---|---|---|---|
| **Teal** | Free tracker + Teal+ subscription | Chrome clipper, contact CRM | Generic AI bullets, tedious manual loops | Local-first, evidence-grounded tailoring, no subscription |
| **Huntr** | Kanban CRM + autofill | Polished visual pipeline | Weak tailoring depth, manual maintenance | Automated discovery + explainable gates + outcome analytics |
| **Simplify** | Autofill copilot | Fast Workday/Greenhouse/Lever fill | Autofill hallucinations, spray-and-pray incentives | Truthful claim provenance, human approval gate |
| **Jobscan** | ATS keyword % SaaS | High brand recognition | Expensive (~$50/mo), "score trap" keyword stuffing | Free, deterministic, post-render PDF text verification |
| **Kickresume / FlowCV** | Visual resume builders | Strong typography, mobile UX | No discovery, ATS sync, or career intelligence | End-to-end discovery → verified CV → tracking → interview prep |

---

## 4. Defensible Differentiation Matrix (What Users Actually Feel)

| Proposal | Existing Market Standard | ApplyOS Differentiator | Feasibility | Complexity | Priority |
|---|---|---|---|---|---|
| **Evidence-Backed Eligibility Record** | Regex/LLM guess on snippet | Re-fetch official posting (robots/SSRF gated), store quoted fields + 4-state provenance (`verified`/`inferred`/`unknown`/`not-evaluated`) | High (uses existing `providers` + `store`) | Medium | **P0/P1** |
| **Final-PDF ATS Verification** | HTML check (`career-ops`) or paid `%` (`Jobscan`) | Mandatory post-render text extraction + section/contact/reading-order/ligature checks | High (`verify_pdf.py` already exists) | Low | **P0** (preserve & surface in Rust) |
| **Fail-Closed Claim Provenance AST** | Regex blocklists (`verify-cv-facts.mjs`) | Structured CV claims linked to master profile IDs; mutation suite rejects fabricated numbers/titles/dates | High | Medium | **P1** |
| **Configurable Domain/Language Rubric (`scoring.json` v2)** | English/SWE-only assumptions | Pluggable discipline competencies, selectable working languages, optional regional gates | High | Low–Medium | **P1** |
| **Compact MCP + Portable Skills (<24 KB)** | 100 KB `oferta.md` prompts | Typed JSON tools (`readOnlyHint: true` annotations) + `agentskills.io` progressive disclosure | High | Low | **P0** |
| **Single-Binary Low-RAM Core** | Node + Chromium + Go + Next.js | 6.1 MB stripped Rust binary, ~18 MB RSS, zero API keys | Already proven (`applyos-rs`) | Medium (convergence) | **P1/P2** |

---

## 5. Clean-Room, Licensing & Attribution Guardrails

1. **[FACT]** `career-ops` code is MIT; its `employers/` directory is **CC BY 4.0** (Sui Generis DB rights). Do **not** bundle substantial portions of `employers/` into ApplyOS without explicit CC BY 4.0 attribution and separate notice tracking — prefer a refreshable, independently maintained public ATS index.
2. **[FACT]** `"career-ops"™` is a pending trademark (OEPM Classes 9 & 42). Never use it in product branding, handles, or domains.
3. **[FACT]** `OpenResume` is **AGPL-3.0**. Zero code copied.
4. **[FACT]** Existing MIT attributions in `NOTICE` (MadsLorentzen / `ai-job-search`, `mikkelkrogsholm/skills`, Santiago Fernández de Valderrama / `career-ops`) must be preserved verbatim.
