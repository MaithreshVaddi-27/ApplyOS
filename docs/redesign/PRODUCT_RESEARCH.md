# Product Research — ApplyOS Redesign & Independent Re-Analysis

**Date:** 2026-12-26  
**Branch:** `redesign/architecture-agent-ecosystem` (base `v2` @ `311dfee`, uncommitted P0 fixes preserved)  
**Status:** Proposal — awaiting explicit approval before implementation  
**Related:** [AUDIT-2026-12-26.md](AUDIT-2026-12-26.md) · [P0-2-FINDINGS.md](P0-2-FINDINGS.md) · [COMPETITOR_ANALYSIS.md](COMPETITOR_ANALYSIS.md) · [ARCHITECTURE_PROPOSAL.md](ARCHITECTURE_PROPOSAL.md)

> **Evidence legend used across all 6 documents**
> - **[FACT]** Verified directly by execution, file inspection, or live web fetch on 2026-12-26 (or explicitly dated prior source audit).
> - **[ASSUMPTION]** Inferred constraint or projection that must be validated before committing large effort.
> - **[REC]** Independent recommendation with trade-offs and measurable acceptance criteria.

---

## 1. Executive Re-Analysis: What Changed Since Earlier Docs

Independent verification on 2026-12-26 uncovered **four material discrepancies** between earlier `docs/redesign/` snapshots and the actual live repository state:

| Topic | Claimed in Earlier Docs | Verified Reality (2026-12-26) | Impact |
|---|---|---|---|
| **Python suite & baseline** | `AUDIT-2026-12-26.md`: 691 tests, 5–8 failures (`F1`/`F2`/`F3`). | **[FACT]** `python3 -m unittest discover -s tests -t .` → **693 tests, 0 failures, 7 skipped** (8.87s). `check_links: OK`, `security_guards: OK`, `spec_parity: OK (0 known difference(s))`. | All prior P0 Python/spec-parity/baseline fixes are **already applied** in the working tree. |
| **TypeScript (`applyos/`) test mass** | `AUDIT-2026-12-26.md` & `RUST-TS-PYTHON-DECISION.md`: "663 tests, 23 fail without `bun install`". | **[FACT]** `cd applyos && bun test` → **929 pass, 0 fail, 14,689 `expect()` calls across 74 files** (16.84s). `node_modules` is installed locally. | **+40% larger safety net** than ADR-0016 assumed! Retiring TS units without porting test depth is riskier than documented. |
| **Rust workspace tests** | `AUDIT-2026-12-26.md`: `integrity` failing (`F1`). | **[FACT]** `cargo test --locked -p applyos-core -p applyos-cli -p applyos-docgen -p applyos-ai -p applyos-tui` → **all pass, 0 failures**. `applyos-providers`: 17 pass / 7 fail strictly from loopback socket blocking inside the macOS sandbox (`error sending request for url http://pub-a.ssrf-test.invalid:...`). | `F1` is fixed in the working tree. Network-mock tests in `applyos-providers` need non-loopback CI verification. |
| **MCP specification target** | `ARCHITECTURE-AND-MIGRATION.md` (proposed ADR-0014): target `2025-11-25`. | **[FACT]** Official MCP spec advanced to **`2026-07-28`** (stateless core, `server/discover`, `ttlMs`/`cacheScope`, `Mcp-Method`/`Mcp-Name`/`MCP-Protocol-Version` headers, JSON Schema 2020-12, `x-mcp-header`). `mcp.rs` still hardcodes **`2024-11-05`** with **0 tool annotations**. | Target dual-mode: immediate `2025-11-25` negotiation + tool `annotations` for stdio hosts, designed for `2026-07-28` stateless readiness. |

---

## 2. Independent Product Critique: Current Strengths vs. Real Gaps

### 2.1 Verified Strengths (Protect — Do Not Rewrite)
1. **[FACT] Single scoring table + multi-layer parity:** `framework/scoring.json` (`1.0.0`) feeds spec prose, Python `tools/spec_parity.py`, TS engine, and Rust `applyos-core` — currently 0 known differences.
2. **[FACT] Real PDF text-layer ATS checking:** `tools/verify_pdf.py` inspects the **final rendered PDF** (unlike `career-ops`, whose `verify-ats.mjs` checks pre-render HTML only).
3. **[FACT] Zero-key, harness-only AI posture:** `applyos-rs` requires no API keys and bills zero tokens (`ai-status` reports `mode: "harness"`).
4. **[FACT] Local-first privacy & security baseline:** `security_guards.py` passes (allowlist parity, gitignore protection, zero-dep portal contract). `integrity.rs` detects zero-width, bidi, homoglyphs, hidden CSS, fake role delimiters, and negation-aware scam phrases.
5. **[FACT] Thin-pointer multi-agent layout:** `.agents/skills/` (45 dirs) with byte-mirrored `.claude/skills/` (19) and thin `.opencode/.codex/.factory/.antigravitycli/GEMINI.md` pointers.

### 2.2 Verified Product & Domain Gaps (Evidence-Backed)
| # | Problem & Evidence | Why It Hurts Users | Priority |
|---|---|---|---|
| G1 | **Domain & geography lock-in in `framework/scoring.json`** [FACT: `dimensions: ["technical", "experience", "behavioral", "career"]`; `language` gate hardcoded to *"A non-English working-language requirement → FAIL"*; `stipend`/`bond` scoped to `"markets": ["india"]`; `compensation` vs internal `ctc` naming drift]. | Blocks non-SWE roles (product, design, finance, operations, research, healthcare) and multilingual/non-English seekers (EU/LATAM/APAC). | **P1** |
| G2 | **Eligibility & liveness verification is regex-on-snippet, not source-verified** [FACT: `scoring.rs` gates evaluate scraped description text only; no persisted structured eligibility record with quoted official-page evidence + verification timestamp]. | Students/freshers/career-switchers waste applications on stale, ghost, or mis-parsed roles (e.g., hidden citizenship/batch/experience vetoes). | **P0/P1** |
| G3 | **Dual state split-brain risk** [FACT: `applyos-rs/crates/core/src/store.rs` (SQLite/FTS5) vs `workspace/seen_jobs.json` + Python `tools/rank_state.py` + `applyos-rs` `deadlines` merging both]. | Silent divergence between CLI/MCP (`applyos-rs`) and spec workflows (`/rank` via `rank_state.py`). | **P0** |
| G4 | **MCP pre-2025-11-25, missing tool annotations, unconfigured in harnesses** [FACT: `mcp.rs:380-390` hardcodes `2024-11-05`; 0 `annotations` on 9 tools; no root `.mcp.json`; no `mcp` key in `opencode.json`]. | Every host defaults to worst-case caution (`readOnlyHint: false`, `openWorldHint: true`), causing friction prompts or manual setup failures. | **P0** |
| G5 | **Skill spec drift & size truncation** [FACT: `job-scraper/SKILL.md` is 349L / **29,100 B** (> Antigravity's 24 KB preload cap) with `name: scrape != job-scraper`; 24 skills carry experimental `allowed-tools`; `PyYAML` missing locally so `lint_skills.py` cannot run]. | Broken/divergent invocation (`/scrape` in Claude vs `job-scraper` in OpenCode); silent truncation in Antigravity. | **P1** |
| G6 | **Monoliths & panic surface in Rust** [FACT: `scoring.rs` 1,957L (81 KB), `main.rs` 1,682L (73 KB), `providers/src/lib.rs` 1,057L (47 KB), `docgen/src/lib.rs` 1,025L (42 KB); **149** `.unwrap()`/`.expect()` occurrences in `crates/*/src/` (incl. inline tests)]. | Slower safe edits, higher review burden, and elevated panic risk on malformed external postings. | **P1** |
| G7 | **No reusable typed Master Career Profile schema with approval-gated imports** [FACT: profile lives across markdown files `01-*…09-*` + ad-hoc `profile.json`]. | Hard to derive role-specific CVs/cover letters/form answers without fact drift across versions. | **P1** |
| G8 | **No local outcome analytics or calm follow-up engine wired to unified store** [FACT: `application-followup` skill exists untracked, but tracker/funnel analytics (response rate by source, CV version, role family) are not computed deterministically]. | Users get no feedback loop on *which* strategy actually earns interviews. | **P2** |
| G9 | **No accessible localhost Web UI / desktop shell** [FACT: CLI + `ratatui` TUI + static `html-report` only]. | Limits adoption among non-CLI students, freshers, and non-SWE professionals. | **P2** |
| G10 | **Documentation drift & sprawl** [FACT: `AUDIT-2026-12-26.md`, `RUST-TS-PYTHON-DECISION.md`, `ARCHITECTURE-AND-MIGRATION.md` hold outdated counts (663 vs 929 TS tests; F1/F2/F3 still listed as failing; `2025-11-25` vs `2026-07-28` MCP); 352+ `.md` files with overlapping architecture docs]. | Wastes contributor/agent context and causes decisions on stale facts. | **P1** |

---

## 3. Target User Personas & Defensible Product Value

| Persona | Biggest Unmet Need Today | ApplyOS Differentiator vs. Competitors |
|---|---|---|
| **University Student / Apprentice** | Filtering fake "internships" (unpaid/pay-to-apply scams, wrong graduation batch) and building a truthful first CV. | Negation-aware scam detector (`integrity.rs`), batch/stipend gates, zero-fabrication provenance, zero-API-key cost. |
| **Fresher / New Graduate** | Detecting hidden experience/citizenship vetoes and avoiding "spray-and-pray" rejection loops. | Evidence-quoted eligibility verification + deterministic rubric + final-PDF ATS check. |
| **Career Switcher** | Translating prior experience honestly without hallucinated keywords. | `career-switcher-map` + fail-closed CV fact verifier (4-state provenance). |
| **Experienced & Global-Remote Professional** | Multi-market comp/timezone/notice comparison without handing CV data to SaaS clouds. | Local-first SQLite/JSON vault, non-destructive PII scrubbing, zero telemetry. |
| **Non-SWE Professionals** | Rubrics and CV checks that don't assume software engineering or English-only markets. | Configurable `scoring.json` v2 (domain-neutral competencies + selectable working languages + pluggable regional gates). |

---

## 4. Product Research Conclusions: Where to Differentiate

**[REC] Core Positioning — "Trustworthy, Agent-Native, Local-First Career Intelligence."**  
Do **not** compete with `career-ops` on raw scraped DB size (60K rows) or prompt length (99.6 KB `oferta.md`). Do **not** compete with Simplify/AIHawk on auto-apply spam. Win on **five defensible moats**:

1. **Verifiable Truthfulness:** Fail-closed claim provenance (every bullet/metric traced to a source file) + post-render final-PDF ATS verification.
2. **Deterministic + Explainable Intelligence:** Same posting + profile = bit-identical score, every pass/flag/fail backed by exact quoted spans (`verified` / `inferred` / `unknown` / `not-evaluated`).
3. **Zero-Key, Harness-Agnostic Native Core:** 6.1 MB single Rust binary with first-class MCP + portable `agentskills.io` skills across OpenCode, Claude Code, Codex, Antigravity, and Factory Droid.
4. **Honest Safety & Privacy:** Robots-respecting fetch, SSRF per-hop IP pinning, prompt-injection defense (`guard`), non-destructive in-memory PII scrubbing, and mandatory human submit gate.
5. **Multi-Stage, Multi-Domain, Multi-Language Inclusion:** First-class internships, apprenticeships, fresher, switcher, experienced, and non-SWE profiles — without India-only or English-only hardcoding.

---

## 5. Sources & Citations

- Repository inspection & test execution (2026-12-26): `applyos-rs/`, `applyos/`, `framework/scoring.json`, `tests/`, `.agents/skills/`, `opencode.json`, `.agents/mcp.json`.
- Prior dated audits (preserved): [AUDIT-2026-12-26.md](AUDIT-2026-12-26.md), [P0-2-FINDINGS.md](P0-2-FINDINGS.md), [RUST-TS-PYTHON-DECISION.md](RUST-TS-PYTHON-DECISION.md), [../strategy/COMPETITIVE-ANALYSIS.md](../strategy/COMPETITIVE-ANALYSIS.md).
- External standards (fetched live 2026-12-26):
  - Agent Skills specification: https://agentskills.io/specification
  - Model Context Protocol specification (`2025-11-25` & `2026-07-28`): https://modelcontextprotocol.io/specification/2025-11-25 and https://modelcontextprotocol.io/
  - `career-ops-hq/career-ops`: https://github.com/career-ops-hq/career-ops / https://career-ops.org
  - `ai-job-search`: https://github.com/ai-job-search-dev/ai-job-search
  - `Resume-Matcher`: https://github.com/srbhr/Resume-Matcher
  - `Reactive-Resume`: https://github.com/reactive-resume/reactive-resume
