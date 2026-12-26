# Product Roadmap — Prioritised Phases (P0 / P1 / P2 @ `91c96d5`)

**Date:** 2026-12-26  
**Branch:** `redesign/architecture-agent-ecosystem` (**HEAD `91c96d5`**)  
**Status:** Proposal — awaiting explicit approval before starting remaining P0 edits  
**Guiding Principle:** Correctness, trustworthy sources, privacy, and measurable user value over feature quantity.

---

## Completed Foundation (`5925a8b`…`91c96d5`)
- ✅ Python baseline (`693 pass, 0 fail, 7 skip`), `security_guards.py`, `spec_parity.py`, `check_links.py`.
- ✅ MCP `2025-11-25` negotiation + read-only `annotations` + `title` on all **10 tools** (incl. `koorpu_analytics`) + `.mcp.json` / `opencode.json` registered.
- ✅ `job-scraper/SKILL.md` made spec-compliant (`name == dir`, **23,812 B** < 24 KB, `references/details.md` split).
- ✅ Core modules added: `analytics.rs`, `eligibility.rs` (SHA-256 provenance), `working_languages` gate, `store.rs::export_seen_json` + 10-worker WAL test.
- ✅ Brand rename to **Koorpu** (`koorpu-rs/`, `koorpu/`, `koorpu_*` MCP tools, `koorpu` binary).

---

## P0 — Fix Rename Regressions, Security Edge Cases & Truthful Wiring (Must Land First)

| ID | Initiative | Evidence / Problem | Measurable Acceptance Criteria | Effort |
|---|---|---|---|---|
| **P0-1** | **Fix broken `applyos/` paths after `91c96d5`** | `.github/workflows/ci.yml:139-142,391-401`, `scripts/bootstrap.{sh,ps1}`, `boards.rs:793`, `enterprise.rs:682`, `main.rs:522-523` (silent fallback!), `skills.rs:51`, `tests/test_bootstrap_scripts.py:24,77`. | `cargo test -p koorpu-providers --lib registry_yaml` passes; CI `eval`/`applyos-checks` run on `koorpu/`; bootstrap works on fresh clone; no silent fallback masking missing files. | Small |
| **P0-2** | **Fix `koorpu/apps/cli/tests/lifecycle.test.ts:183`** | Only failing TS test (928/929 pass): asserts deleted engineering skills (`tdd`, `security-review`, `systematic-debugging`, `karpathy-guidelines`). | Owner decision (update test vs restore contract); `cd koorpu && bun test` → **929/929 pass**. | Tiny |
| **P0-3** | **Security hardening (`robots.rs`, `integrity.rs`, `mcp.rs`)** | `robots.rs:76` UTF-8 panic + unbounded cache/overshoot (`:159-162,203-209`); `integrity.rs` hidden-CSS bypasses (`:95-134,240-249`); `mcp.rs` unconstrained `profile` path + `exit(1)` crash (`main.rs:510-516`) + `koorpu_rank` untrusted framing + `.clamp(1,365)`. | Targeted regression tests for every bug; zero panics on crafted non-ASCII/CSS; `profile` constrained to workspace/profile dir; MCP never exits on missing model. | Small–Med |
| **P0-4** | **Tighten harness allowlist & MCP key drift** | `opencode.json:34` & `.claude/settings.json:29` pre-approve `koorpu *` (incl. mutating cmds); `.mcp.json:3`, `.agents/mcp.json:3`, `opencode.json:4` still use key `"applyos"`. | Read-only subcommands pre-approved explicitly; MCP key renamed to `"koorpu"`; `security_guards.py` passes. | Small |
| **P0-5** | **Fix `export_seen_json` schema drift & CLI wiring** | `store.rs:620-668` emits `"verdict"` (contract requires `"rank_verdict"`) and omits fields; unwired. `analytics.rs` & `eligibility.rs` MCP-only; `working_languages` unpopulated. | `export_seen_json` validates against `framework/contract.json` + `seen_store.schema.json`; CLI surfaces `export`/`import`/`analytics`/`eligibility`; `working_languages` loaded from profile. | Medium |

---

## P1 — Domain Inclusion, Skill Portability, Verifiable Claims & Convergence

| ID | Initiative | Evidence / Problem | Measurable Acceptance Criteria | Effort |
|---|---|---|---|---|
| **P1-1** | **Skill portability polish** | `allowed-tools` missing on 7 substantive skills + 12 `source-command-*` wrappers; `job-scraper` has only 764 B headroom under 24 KB; `cli-shared/` lacks `SKILL.md`. | Consistent `allowed-tools` policy; `lint_skills.py` passes locally/CI; `cli-shared` explicitly excluded in scanner docs. | Small–Med |
| **P1-2** | **`scoring.json` v2 (domain, language & market generalization)** | Hardcodes `"technical"`, English-only note, India-only `stipend`/`bond`, `compensation` vs `ctc` drift. | Non-SWE (PM/Finance) & non-English (DE/FR) fixtures pass; existing India/SWE parity suite unchanged; `spec_parity.py` OK. | Medium |
| **P1-3** | **Live `EligibilityRecord` re-fetch & quoted verification** | `koorpu_rank` currently passes `verified_official_fetch = false`. | Re-fetch official URL (robots + SSRF IP-pinned) → store `verified`/`inferred`/`unknown`/`not-evaluated`, `evidence_quote`, `source_sha256`, `checked_at` in SQLite. | Medium–Lg |
| **P1-4** | **Structured CV AST + fail-closed claim verifier** | Provenance checks markdown heuristics only (not linked claim IDs). | Every CV bullet/metric traces to a `MasterProfile` claim ID; mutation suite catches 100% fake metrics/dates; `verify_pdf.py` remains mandatory post-render gate. | Medium–Lg |
| **P1-5** | **Rust monolith splits + `.unwrap()` reduction** | `scoring.rs` 2,026 L, `main.rs` 1,684 L (`main()` ~995 L), `providers/src/lib.rs` 1,057 L, `docgen/src/lib.rs` 1,025 L; **172** `.unwrap()`/`.expect()`. | Opportunistic splits in touched hunks; zero non-test `.unwrap()` in split modules; binary ≤6.5 MB; `clippy -D warnings` green. | Medium |
| **P1-6** | **ADR-0016 convergence wave 1 (929-test gate + eval corpus)** | Rust has **106 tests** vs TS **929**; no Rust runner for `koorpu/evals/corpus/`. | Build Rust eval-corpus runner; triage TS `matching` & `core/store` tests into shared fixtures + `cargo test`; delete TS unit **only** in separate commit after 3-OS CI green. | Large |
| **P1-7** | **MCP `2026-07-28` stateless readiness** | `2026-07-28` introduces stateless core, `server/discover`, `ttlMs`/`cacheScope`, JSON Schema 2020-12. | Add `ttlMs`/`cacheScope` hints + stateless dispatcher keeping stdio `2025-11-25` compatibility. | Small–Med |

---

## P2 — Career Intelligence Depth, Scale & Optional Accessible UI

| ID | Initiative | Problem / Opportunity | Measurable Acceptance Criteria | Effort |
|---|---|---|---|---|
| **P2-1** | **Refreshable compressed employer & ATS index** | Expand verified direct ATS coverage without Git repo bloat (avoid `career-ops` 15 MB NDJSON). | Core repo stays <10 MB; opt-in checksummed refresh with robots compliance + CC BY 4.0 clean-room discipline. | Medium |
| **P2-2** | **Outcome & funnel analytics dashboards** | Build on `analytics.rs` once wired to unified SQLite store. | Strictly local conversion rates by source, role family, CV version, and response latency (zero telemetry). | Medium |
| **P2-3** | **Dedupe, liveness & injection fuzz/property suite** | Edge-case churn in URL canonicalization, reposts, homoglyphs, CSS tricks. | ≥500 ATS URL property fixtures + adversarial injection corpus with 0 panics and ≥95% stale-detection fixture accuracy. | Medium |
| **P2-4** | **Optional accessible localhost Web UI / desktop shell** | Non-CLI students/freshers/non-SWE users face terminal friction. | Thin UI consuming `koorpu --format json` / localhost API (CSRF + token); WCAG 2.2 AA; CLI/TUI unaffected. | Large |
| **P2-5** | **Scheduled supply-chain security audits in CI** | No automated `cargo audit` / `bun audit` schedule. | Weekly CI job running `cargo audit`, `bun audit`, and Python dependency checks. | Small |
| **P2-6** | **Brand trademark clearance (external gate)** | `Koorpu` won live handle availability (7/8 free: GH/crates/npm/PyPI/`.dev/.org/.app` 404). | Formal IP India / WIPO / USPTO Nice 9/35/42 search + counsel sign-off; decide `applyos` binary alias deprecation timeline. | External |

---

## Explicit Non-Goals (Never Build)
- Auto-apply / mass-submit bots or autonomous recruiter email blasts.
- Login-wall scraping, session-cookie harvesting, or CAPTCHA/anti-bot bypasses.
- Mandatory cloud accounts, telemetry, or paid API-key lock-in.
- Bundling 15+ MB raw employer databases or 100 KB agent prompts into core.
- Copying AGPL (`OpenResume`) code or trademarked `"career-ops"` branding.
