# Architecture Proposal — Koorpu Redesign (ADR-0016 Re-Evaluated @ `91c96d5`)

**Date:** 2026-12-26  
**Branch:** `redesign/architecture-agent-ecosystem` (**HEAD `91c96d5`**)  
**Status:** Proposal — awaiting explicit approval before any code edits, schema changes, or module deletions  
**Accepted Baseline:** [ADR-0016 (Option B: Rust canonical engine convergence)](../architecture/adr/0016-rust-canonical-engine-convergence.md)  
**Prior Snapshot:** [ARCHITECTURE-AND-MIGRATION.md](ARCHITECTURE-AND-MIGRATION.md) · [RUST-TS-PYTHON-DECISION.md](RUST-TS-PYTHON-DECISION.md)

---

## 1. Challenging ADR-0016 with Live Evidence (Keep Option B, Fix the Gate & Broken Paths)

ADR-0016 (Option B: Rust canonical engine, unit-by-unit) is **sound in direction** — keeping the ~6.1 MB single binary, the only MCP server (`koorpu mcp`), and the only native TUI, while eliminating the 2× change tax on scoring/gate/store changes.

**However, live verification @ `91c96d5` found three facts that must govern execution:**
- **[FACT]** TypeScript (`koorpu/`) has **929 tests across 74 files** (**928 pass, 1 fail** @ `apps/cli/tests/lifecycle.test.ts:183`), NOT the 663 tests cited in ADR-0016.
- **[FACT]** Rust (`koorpu-rs/`) now has **106 `#[test]`/`#[tokio::test]`** functions (up from 82), **no Rust runner for `koorpu/evals/corpus/`**, and **172 `.unwrap()`/`.expect()`** occurrences inside `koorpu-rs/crates/*/src/` (`providers/src/lib.rs` 38, `store.rs` 36, `scoring.rs` 28, `mcp.rs` 16).
- **[FACT]** The `applyos/` → `koorpu/` rename (`91c96d5`) left **broken hard-coded `applyos/` paths** in `.github/workflows/ci.yml:139-142,391-401`, `scripts/bootstrap.sh`, `scripts/bootstrap.ps1`, `koorpu-rs/crates/providers/src/{boards.rs:793,enterprise.rs:682}`, `koorpu-rs/crates/cli/src/{main.rs:522-523,skills.rs:51}`, and `tests/test_bootstrap_scripts.py:24,77`. Notably, `main.rs:520-529` **silently falls back** to `EMBEDDED_REGISTRY` when the stale path fails.

### Recommendation [REC] — Keep Option B, Tighten the Convergence Contract
1. **Keep Rust (`koorpu-rs`) as the canonical engine** — do *not* reverse ADR-0016.
2. **Raise the deletion gate:** No TS engine unit may be deleted until its **929-test behavior surface** is triaged into shared JSON parity fixtures (`tests/fixtures/parity/*.json` + `koorpu/evals/corpus/` runner in Rust), Rust tests (`cargo test --locked`), or explicitly waived tests.
3. **Fix broken rename paths & partial wiring FIRST:** Fix `applyos/` → `koorpu/` refs before retiring anything, and align `store.rs::export_seen_json` with `framework/contract.json` (`"rank_verdict"` vs `"verdict"`).
4. **Keep TypeScript & Python where they genuinely win:**
   - **TypeScript/Bun stays permanently** for the 13 zero-runtime-dep portal-search skill CLIs (ADR-0006) + `cli-shared`.
   - **Python stays permanently** for `verify_pdf.py` (final-PDF text extraction), `security_guards.py`, `lint_skills.py`, `spec_parity.py`, and `check_links.py`.

---

## 2. Target Architecture & Responsibility Boundaries

```text
┌────────────────────────────────────────────────────────────────────────────┐
│  Agent Harnesses (optional)          Direct Users (standalone)             │
│  OpenCode · Claude Code · Codex      CLI · ratatui TUI · HTML report       │
│  Antigravity · Factory Droid         (P2/P3: optional localhost Web UI)    │
└───────────────┬───────────────────────────────────┬────────────────────────┘
                │ SKILL.md (<24 KB, progressive)    │
                │ AGENTS.md + thin adapters         │ applyos-rs <cmd> --format json
                │ MCP stdio (2025-11-25 + annot.,   │
                │ 2026-07-28 stateless-ready)       │
                ▼                                   ▼
┌────────────────────────────────────────────────────────────────────────────┐
│  applyos-rs — Single Canonical Rust Engine (6.1 MB, zero API keys)         │
│  ├─ cli/       CLI commands, MCP server, ops, wizard, skills installer     │
│  ├─ core/      scoring (scoring.json v2), gates, integrity/guard,          │
│  │             provenance, pii, deadlines/ics, liveness, store (SQLite)    │
│  ├─ providers/ direct ATS APIs, boards, robots gate, SSRF IP-pinned fetch  │
│  ├─ docgen/    LaTeX pack, structured CV AST, claim manifest               │
│  ├─ ai/        harness detection, untrusted-text fencing (zero billing)    │
│  └─ tui/       native ratatui dashboard                                    │
└───────────────┬───────────────────────────────────┬────────────────────────┘
                │                                   │
                ▼                                   ▼
┌──────────────────────────────┐     ┌───────────────────────────────────────┐
│  Canonical Contracts         │     │  Specialist Runtimes (Keep!)          │
│  framework/scoring.json (v2) │     │  TS/Bun: .agents/skills/*-search CLIs │
│  framework/contract.json     │     │  Python: verify_pdf.py, CI guards,    │
│  framework/seen_store.schema │     │          spec_parity.py, lint_skills  │
│  tests/fixtures/parity/      │     │  LaTeX:  lualatex / xelatex           │
└──────────────────────────────┘     └───────────────────────────────────────┘
                │
                ▼
┌────────────────────────────────────────────────────────────────────────────┐
│  Local-Only User Vault (gitignored, CI-guarded, never leaves machine)      │
│  SQLite WAL/FTS5 (authoritative) ⇄ JSON/MD/CSV exports (git-diffable)      │
│  input/ · workspace/ · output/ (or .applyos/ project mode)                 │
└────────────────────────────────────────────────────────────────────────────┘
```

### Layer-by-Layer Ownership

| Layer | Owner | Current Issue & Evidence | Proposed Improvement | Priority |
|---|---|---|---|---|
| **Scoring & Gates** | Rust `core::scoring` (reading `framework/scoring.json`) | `scoring.rs` is **2,026 L**; `working_languages` exists (`scoring.rs:163,493-532`) but is **never populated by any loader/CLI/MCP**. `scoring.json` v1 still hardcodes `"technical"`, English-only note, India-only `stipend`/`bond`. | Wire `working_languages` end-to-end; split into `scoring/{model,gates,explain,normalize}.rs` (opportunistic); evolve `scoring.json` to **v2**. | **P1** |
| **State & Persistence** | Rust `core::store` (SQLite WAL/FTS5) | `export_seen_json` (`store.rs:620-668`) is **unwired** and **diverges from `framework/contract.json`** (`"verdict"` vs `"rank_verdict"`; omits `status`, `rank_date`, `scores`, `location_verdict`, `language_gate`, `explanation`). | Fix `export_seen_json` schema parity + wire `koorpu export/import`; make SQLite WAL/FTS5 single write source of truth. | **P0/P1** |
| **Discovery & Fetching** | Rust `providers/` + TS `*-search` skill CLIs | `boards.rs:793` & `enterprise.rs:682` fail on stale `applyos/` path. `robots.rs:76` has UTF-8 slice panic; `robots.rs:159-162,203-209` has unbounded cache & chunk overshoot. | Fix stale `applyos/` paths + `robots.rs` panic/bounds; keep TS portal CLIs (ADR-0006); reduce 38 `.unwrap` in `providers/src/lib.rs`. | **P0** |
| **Integrity & Security** | Rust `core::{integrity,security,pii,provenance}` | `integrity.rs:95-134,240-249` misses `display:  none`, `opacity:0`, `rgb(255,255,255)`, `text-indent:-9999px`, unclosed `<!--`; homoglyph table covers only 13 Cyrillic chars. | Normalize CSS whitespace/comments + broaden homoglyphs + add adversarial fuzz/property corpus. | **P0/P1** |
| **MCP Server** | Rust `cli::mcp` (564 L) | **Done:** negotiates `2025-11-25`, 10 tools with read-only `annotations`. **Remaining:** caller `profile` unconstrained (`mcp.rs:64,102,224-228,303-307`), `find_scoring_model` calls `exit(1)` (`main.rs:510-516`), `koorpu_rank` lacks untrusted framing & `.clamp(1,365)`, server key still `"applyos"`. | Harden `profile` path check + return `Result` + add untrusted framing + rename key to `"koorpu"`; plan **`2026-07-28`** stateless adapter in P1. | **P0** |
| **CLI & Monolith** | Rust `cli/src/main.rs` (**1,684 L**) | `async fn main()` spans ~995 L (`:580–1574`); `analytics.rs` & `eligibility.rs` are **MCP-only** (not wired to CLI); `main.rs:522-523` silently falls back to `EMBEDDED_REGISTRY`; `skills.rs:51` checks `applyos/skills`. | Fix stale paths + surface `analytics`/`eligibility` in CLI + extract `commands/{rank,tracker,guard,docs,mcp}.rs` in touched hunks. | **P0/P1** |
| **Documents & ATS** | Rust `docgen/` + Python `verify_pdf.py` | `docgen` (1,025 L) generates packs; Python verifies final PDF. | Add structured CV AST + fail-closed claim verifier before LaTeX compile; keep `verify_pdf.py` mandatory post-render gate. | **P1** |

---

## 3. Data Model Upgrades (Proposal — Do Not Modify Schema Until Approved)

1. **`EligibilityRecord` (new, per posting × profile)**
   - Fields: `posting_id`, `profile_version`, `field` (`work_auth` | `citizenship` | `degree` | `batch` | `experience_years` | `language` | `stipend` | `bond` | `location` | `notice` | `compensation`), `status` (`verified` | `inferred` | `unknown` | `not_evaluated`), `verdict` (`PASS` | `FLAG` | `FAIL`), `evidence_quote`, `source_url`, `source_sha256`, `checked_at`.
   - **Why:** Turns black-box regex verdicts into auditable, timestamped evidence.
2. **`MasterProfile` (versioned JSON + MD export)**
   - Single canonical home for contact, education, experience, bullets (with stable IDs like `exp.acme.b1`), quantified metrics, skills, languages, and preferences.
   - All tailored CVs, cover letters, and form answers reference claim IDs; unlinked claims fail closed.
3. **Unifying `scoring.json` v2 (backwards-compatible)**
   - Keep `scoringVersion: "2.0.0"` alongside a `1.0.0` compatibility reader during migration.
   - Replace hardcoded `"technical"` with configurable `competencies` label (default `"role_competency"`, alias `"technical"` for SWE).
   - Replace English-only `language` FAIL with `candidate.workingLanguages: string[]` intersection check.
   - Scope regional gates (`stipend`, `bond`) via profile market config instead of hardcoded `india` assumptions.

---

## 4. Detailed Proposal Evaluation (Required Rubric)

### Proposal A — MCP Protocol Upgrade + Tool Annotations + Harness Config
- **Existing problem:** `mcp.rs` hardcodes `2024-11-05`, omits `annotations`, and is unregistered in root `.mcp.json` / `opencode.json`.
- **Competitor comparison:** `career-ops` Shared Map uses remote MCP with opt-in rate caps; `Resume-Matcher` ships MCP; neither combines local-only zero-key stdio + strict read-only annotations + `guard`/`provenance` tools.
- **Proposed solution:** Negotiate `2025-11-25` (echo supported version), add `annotations` + `title` to all 9 tools, add thin root `.mcp.json` + `opencode.json` `mcp` entry pointing to `applyos-rs mcp`. Plan `2026-07-28` stateless `server/discover` + `ttlMs`/`cacheScope` adapter.
- **Alternatives:** (1) Keep `2024-11-05` (causes consent-UX friction & deprecation risk); (2) Run HTTP MCP daemon (adds port/auth surface unnecessarily for local tool).
- **Feasibility & deps:** Very high; pure `serde_json` edit in `mcp.rs`, zero new crates.
- **Complexity & maintenance:** Low (~100 LOC + tests).
- **Security & privacy:** Strictly improves consent UX; remember MCP `2026-07-28` note that annotations are *hints*, never standalone authorization.
- **Acceptance criteria:** Live stdio probe confirms `2025-11-25` negotiation, `annotations` present on all 9 tools, `cargo test -p applyos-cli` green, `security_guards.py` passes with `.mcp.json`/`opencode.json`.
- **Priority:** **P0**.

### Proposal B — Unified Authoritative Store (End Split-Brain)
- **Existing problem:** SQLite (`store.rs`) vs `workspace/seen_jobs.json` (`rank_state.py`) drift; `deadlines` merges both.
- **Competitor comparison:** `career-ops` uses Markdown tables + derived `node:sqlite`, which suffered `#6754` parse breaks and `#3035` macOS lost writes.
- **Proposed solution:** Flip to **SQLite WAL/FTS5 authoritative** with atomic, deterministic JSON/MD/CSV snapshot exports (`applyos-rs export`/`import`) for git-diffability.
- **Alternatives:** (1) Keep JSON authoritative (poor concurrent writes & query speed); (2) Dual-write permanently (guaranteed split-brain).
- **Feasibility & deps:** High (`rusqlite` bundled already in workspace).
- **Complexity & maintenance:** Medium (requires parity fixtures across `seen_store_cases.json` and `tracker_status_cases.json`).
- **Security & privacy:** WAL + `atomic_write` + strict gitignore on DB and exports.
- **Acceptance criteria:** 10× concurrent write test = zero lost records; export→import round-trip byte-identical; `deadlines` queries SQLite only.
- **Priority:** **P0/P1**.

### Proposal C — `scoring.json` v2 (Domain/Language/Market Generalization)
- **Existing problem:** Hardcoded `"technical"`, English-only FAIL, India-only `stipend`/`bond`, `compensation` vs `ctc` drift.
- **Competitor comparison:** `career-ops` uses holistic LLM prompts (works across domains, fails auditability); `Jobscan` optimizes English SWE keywords.
- **Proposed solution:** `scoring.json` v2 schema with configurable competency labels, `workingLanguages` array, and market-profile gate selection + v1 compatibility shim.
- **Alternatives:** Fork separate scoring files per role (violates ADR-0009 single-source-of-truth).
- **Feasibility & deps:** High.
- **Complexity & maintenance:** Low–Medium (must update `spec_parity.py` + parity fixtures simultaneously).
- **Security & privacy:** None negative; strictly deterministic.
- **Acceptance criteria:** Non-SWE (PM/Finance) and non-English (German/French) fixtures pass alongside existing India/SWE parity suites; `spec_parity.py` OK.
- **Priority:** **P1**.

### Proposal D — Monolith Splits & Panic Reduction
- **Existing problem:** `scoring.rs` (81 KB), `main.rs` (73 KB), 149 `.unwrap`/`.expect` occurrences in `crates/*/src/`.
- **Proposed solution:** Split touched modules opportunistically (no big-bang rewrite); ban new `.unwrap()` in non-test code via `clippy::unwrap_used` incrementally per module.
- **Acceptance criteria:** Zero non-test `.unwrap()` in newly split modules; `cargo clippy --workspace --all-targets -- -D warnings` green; binary ≤6.5 MB.
- **Priority:** **P1**.

---

## 5. Folder Structure (End-State — Zero Gratuitous Renames)

Keep all harness discovery paths intact (`.agents/skills/`, `.claude/`, `.opencode/`, `.codex/`, `.factory/`, `.antigravitycli/` — renaming breaks harnesses):

```text
applyos-rs/crates/
  core/src/{scoring/,store/,integrity.rs,provenance.rs,pii.rs,liveness.rs,deadlines.rs,security.rs}
  providers/src/{lib.rs,ats.rs,boards.rs,enterprise.rs,robots.rs}
  docgen/src/{lib.rs,ast.rs,claims.rs}
  ai/src/lib.rs
  tui/src/lib.rs
  cli/src/{main.rs,ops.rs,mcp.rs,wizard.rs,skills.rs,commands/}
framework/{scoring.json,contract.json,seen_store.schema.json}
.agents/skills/        ← canonical portable skills (TS portal CLIs STAY here)
.claude/ .opencode/ .codex/ .factory/ .antigravitycli/  ← thin pointers only
.mcp.json              ← NEW (thin Claude Code config → applyos-rs mcp)
opencode.json          ← UPDATE (add thin mcp entry → applyos-rs mcp)
tools/                 ← Python verify_pdf, security_guards, spec_parity, lint_skills
tests/fixtures/parity/ ← shared canonical parity corpus (Rust + TS + Python)
koorpu/               ← TS engine retired UNIT-BY-UNIT only after full parity gate
```
