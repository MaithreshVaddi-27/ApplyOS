# Product Roadmap — Prioritised Phases (P0 / P1 / P2)

**Date:** 2026-12-26  
**Branch:** `redesign/architecture-agent-ecosystem`  
**Status:** Proposal — awaiting explicit approval before starting P0 edits  
**Guiding Principle:** Correctness, trustworthy sources, privacy, and measurable user value over feature quantity.

---

## P0 — Trust, Protocol Conformance & Single Source of Truth (Must Land First)

*(Note: Previous P0 baseline failures `F1` integrity scam negation, `F2` spec-parity, and `F3` 5 stale Python tests are **[FACT] already green** in the working tree: 693 Python tests OK, 929 TS tests OK, Rust non-network crates OK. First action after approval is cleanly committing/preserving that baseline!)*

| ID | Initiative | Evidence / Problem | Measurable Acceptance Criteria | Effort |
|---|---|---|---|---|
| **P0-1** | **MCP `2025-11-25` negotiation + tool `annotations`** | `mcp.rs` hardcodes `2024-11-05`; 0 `annotations` on 9 tools. | Live stdio probe negotiates `2025-11-25`; all 9 tools declare `title` + `readOnlyHint: true`, `destructiveHint: false`, `idempotentHint: true`, `openWorldHint: false`; `cargo test -p applyos-cli` green. | Small |
| **P0-2** | **Repo-managed harness MCP configs** | No root `.mcp.json` (Claude Code); no `mcp` entry in `opencode.json`. | Root `.mcp.json` + `opencode.json` `mcp` block point to `applyos-rs mcp`; `security_guards.py` & `test_opencode_config.py` pass; documented `$PATH`/binary install check. | Small |
| **P0-3** | **Commit/lock truthful green baseline & refresh stale docs** | `AUDIT-2026-12-26.md` / `RUST-TS-PYTHON-DECISION.md` still show stale counts (663 vs 929 TS tests, F1–F3 red). | One clean status note linking new counts; `python3 -m unittest discover`, `bun test`, `security_guards.py`, `spec_parity.py`, and `cargo test` (excl. sandbox loopback) all green. | Small |
| **P0-4** | **Authoritative state decision (end split-brain)** | SQLite (`store.rs`) vs `workspace/seen_jobs.json` (`rank_state.py`) drift; `deadlines` merges both. | Architecture decision recorded + `applyos-rs export`/`import` round-trip byte-identical; 10× concurrent write test = 0 lost records; `deadlines` reads SQLite only. | Medium |

---

## P1 — Domain Inclusion, Skill Portability, Verifiable Claims & Maintainability

| ID | Initiative | Evidence / Problem | Measurable Acceptance Criteria | Effort |
|---|---|---|---|---|
| **P1-1** | **Skill portability conformance (ADR-0015)** | `job-scraper`: `name: scrape != job-scraper`, 29,100 B (>24 KB Antigravity cap); 24 skills use experimental `allowed-tools`; `cli-shared` has no `SKILL.md`. | `job-scraper/SKILL.md` <24 KB with deep prose in `references/`; `name` = directory decision implemented; `skills-ref` / `lint_skills.py` passes in CI; Claude/OpenCode/Codex/Antigravity invocation smoke passes. | Small–Med |
| **P1-2** | **`scoring.json` v2 (domain, language & market generalization)** | Hardcodes `"technical"`, English-only `language` FAIL, India-only `stipend`/`bond`, `compensation` vs `ctc` drift. | Non-SWE (PM/Finance) & non-English (German/French) fixtures pass; existing India/SWE parity suite unchanged; `spec_parity.py` OK. | Medium |
| **P1-3** | **Evidence-backed `EligibilityRecord` (re-fetch & quote)** | Gates run regex on scraped snippet only; no structured official-page verification record. | Re-fetch official URL (robots + SSRF IP-pinned) → store `field`, `status` (`verified`/`inferred`/`unknown`/`not-evaluated`), `evidence_quote`, `source_sha256`, `checked_at`; surfaced in `/rank` & MCP `applyos_detail`. | Medium–Lg |
| **P1-4** | **Structured CV AST + fail-closed claim verifier** | Provenance checks markdown text heuristics only (not linked claim IDs). | Every CV bullet/cover-letter metric traces to a `MasterProfile` claim ID; mutation suite injecting fake numbers/titles/dates fails 100%; final-PDF `verify_pdf.py` remains mandatory. | Medium–Lg |
| **P1-5** | **Rust monolith splits + `.unwrap()` reduction** | `scoring.rs` 81 KB, `main.rs` 73 KB, `providers/src/lib.rs` 47 KB; 149 `.unwrap`/`.expect` calls in `src/`. | Opportunistic splits (`scoring/`, `commands/`) strictly in touched hunks; zero non-test `.unwrap()` in split modules; binary ≤6.5 MB; `clippy -D warnings` green. | Medium |
| **P1-6** | **ADR-0016 convergence wave 1 (store + matching parity)** | 929 TS tests across 74 files vs 82 Rust `#[test]` functions. | Triage TS `matching` & `core/store` tests into `tests/fixtures/parity/*.json` + `cargo test`; delete TS unit **only** in a separate commit after 3-OS CI parity green. | Large |
| **P1-7** | **MCP `2026-07-28` stateless readiness** | `2026-07-28` spec introduces `server/discover`, `ttlMs`/`cacheScope`, JSON Schema 2020-12. | Add `ttlMs`/`cacheScope` metadata + stateless dispatcher while keeping stdio `2025-11-25` compatibility. | Small–Med |

---

## P2 — Career Intelligence Depth, Scale & Optional Accessible UI

| ID | Initiative | Problem / Opportunity | Measurable Acceptance Criteria | Effort |
|---|---|---|---|---|
| **P2-1** | **Refreshable compressed employer & ATS index** | Avoid `career-ops`'s 15 MB raw NDJSON Git bloat while expanding verified direct ATS coverage (Greenhouse, Lever, Ashby, Workday, SmartRecruiters, Rippling/iCIMS evaluation). | Core repo stays <10 MB; index fetched/refreshed opt-in with checksum + robots compliance + CC BY 4.0 clean-room discipline. | Medium |
| **P2-2** | **Local application outcome & funnel analytics** | No deterministic feedback loop on conversion rate by source, role family, or CV version. | Strictly local SQLite queries + `applyos-rs analytics` / MCP tool showing response latency, stage funnel, and top-performing CV versions (zero telemetry). | Medium |
| **P2-3** | **Dedupe, liveness & injection fuzz/property suite** | Edge-case churn in URL canonicalization, reposts, and multi-byte/homoglyph injection. | ≥500 ATS URL property fixtures + adversarial injection corpus with 0 panics and ≥95% stale-detection fixture accuracy. | Medium |
| **P2-4** | **Optional accessible localhost Web UI / desktop shell** | Non-CLI students/freshers/non-SWE users face terminal friction. | Thin UI consuming the single Rust core API (`--format json` / localhost API with CSRF+auth token); WCAG 2.2 AA keyboard nav; autosaved drafts; CLI/TUI unaffected. | Large |
| **P2-5** | **Scheduled supply-chain security audits in CI** | No automated `cargo audit` / `bun audit` schedule. | Weekly CI job running `cargo audit`, `bun audit`, and Python dependency checks without breaking offline PR CI. | Small |
| **P2-6** | **Brand clearance & atomic rename (external gate)** | Working brand `Candimark` pending counsel (Vettora rejected — 22 GH collisions + TLDs taken). | Formal IP India / WIPO / USPTO Nice 9/35/42 search + counsel sign-off before any rename commit. | External |

---

## Explicit Non-Goals (Never Build)
- Auto-apply / mass-submit bots or autonomous recruiter email blasts.
- Login-wall scraping, session-cookie harvesting, or CAPTCHA/anti-bot bypasses.
- Mandatory cloud accounts, telemetry, or paid API-key lock-in.
- Bundling 15+ MB raw employer databases or 100 KB agent prompts into core.
- Copying AGPL (`OpenResume`) code or trademarked `"career-ops"` branding.
