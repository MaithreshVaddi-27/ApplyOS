# Architecture Proposal — ApplyOS Redesign (ADR-0016 Re-Evaluated)

**Date:** 2026-12-26  
**Branch:** `redesign/architecture-agent-ecosystem`  
**Status:** Proposal — awaiting explicit approval before any structural edits, migrations, or deletions  
**Accepted Baseline:** [ADR-0016 (Option B: Rust canonical engine convergence)](../architecture/adr/0016-rust-canonical-engine-convergence.md)  
**Prior Snapshot:** [ARCHITECTURE-AND-MIGRATION.md](ARCHITECTURE-AND-MIGRATION.md) · [RUST-TS-PYTHON-DECISION.md](RUST-TS-PYTHON-DECISION.md)

---

## 1. Challenging ADR-0016 with New Evidence (Keep Option B, Fix the Gate!)

ADR-0016 (Option B: Rust canonical engine, unit-by-unit) is **sound in direction** — keeping the 6.1 MB single binary, the only MCP server, and the only native TUI, while eliminating the 2× change tax on scoring/gate/store changes.

**However, our independent audit found one major flaw in ADR-0016's risk baseline:**
- **[FACT]** Earlier docs (`RUST-TS-PYTHON-DECISION.md`, `AUDIT-2026-12-26.md`) measured TS as **663 tests** and assumed 23 failed without install.
- **[FACT]** Live execution of `cd applyos && bun test` shows **929 passing tests, 0 failures, 14,689 `expect()` calls across 74 files**!
- **[FACT]** Rust currently has **82 `#[test]`** functions workspace-wide and **149 `.unwrap()`/`.expect()`** occurrences inside `crates/*/src/` (incl. inline tests), with two large monoliths: `scoring.rs` (1,957L / 81 KB) and `main.rs` (1,682L / 73 KB).

### Recommendation [REC] — Keep Option B, Tighten the Convergence Contract
1. **Keep Rust (`applyos-rs`) as the approved canonical engine direction** — do *not* reverse ADR-0016.
2. **Raise the deletion gate:** No TS engine unit may be deleted until its **929-test behavior surface** (not just the original 663-test estimate) is triaged into:
   - shared JSON parity fixtures (`tests/fixtures/parity/*.json`),
   - Rust unit/property/integration tests (`cargo test --locked`), or
   - explicitly waived obsolete tests with maintainer sign-off.
3. **Eliminate dual-state split-brain BEFORE adding new features:** Decide one authoritative runtime store (`SQLite` WAL/FTS5 with atomic, human-diffable JSON/CSV/MD export/import) so `applyos-rs`, MCP, and spec workflows stop drifting between `store.rs` and `workspace/seen_jobs.json`.
4. **Keep TypeScript & Python where they genuinely win:**
   - **TypeScript/Bun stays permanently** for the 13 zero-runtime-dep portal-search skill CLIs (14K LOC, contributor-friendly ADR-0006 contract) + `cli-shared`.
   - **Python stays permanently** for `verify_pdf.py` (final-PDF text extraction via `pypdf`/Poppler), `security_guards.py`, `lint_skills.py`, `spec_parity.py`, and `check_links.py`.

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
| **Scoring & Gates** | Rust `core::scoring` (reading `framework/scoring.json`) | `scoring.rs` is 1,957L / 81 KB; `scoring.json` v1 hardcodes `"technical"`, English-only `language` FAIL, India-only `stipend`/`bond`, and `compensation` vs `ctc` naming drift. | Split into `scoring/{model,gates,explain,normalize}.rs` (opportunistic, behavior-preserving); evolve `scoring.json` to **v2** (domain-neutral competencies, configurable working languages, pluggable regional gates). | **P1** |
| **State & Persistence** | Rust `core::store` (SQLite WAL/FTS5) | Split-brain between SQLite (`store.rs`, 827L) and `workspace/seen_jobs.json` (`rank_state.py`). `deadlines` already merges both! | Make SQLite WAL/FTS5 the single write source of truth; provide deterministic `applyos-rs export` / `import` for git-diffable JSON/CSV/MD snapshots. Retire `rank_state.py` only after full parity. | **P0/P1** |
| **Discovery & Fetching** | Rust `providers/` + TS `*-search` skill CLIs | `providers/src/lib.rs` (1,057L, 38 `.unwrap`/`.expect`). 7 loopback mock tests fail inside restricted sandboxes. | Keep TS portal CLIs as zero-dep skill format (ADR-0006). Harden Rust `providers` error paths (`?` instead of `unwrap`), separate mock-server tests into integration harness, add refreshable compressed employer index (never bloated in Git). | **P1/P2** |
| **Integrity & Security** | Rust `core::{integrity,security,pii,provenance}` | Negation-aware `SCAM_PHRASES` fixed (`F1`), but no property/fuzz corpus for UTF-8/homoglyph/injection edge cases. | Add fuzz/property test corpus (zero-width, bidi, Cyrillic/Latin homoglyphs, hidden CSS, role delimiters, negation windows). Keep `pii.rs` strictly non-destructive in-memory. | **P1** |
| **MCP Server** | Rust `cli::mcp` (449L) | Hardcodes `protocolVersion: "2024-11-05"`, **0 tool annotations**, no `server/discover`, no `ttlMs`/`cacheScope`, no root `.mcp.json` or `opencode.json` `mcp` entry. | **Step 1 (P0):** Negotiate `2025-11-25` + add `annotations` (`readOnlyHint: true`, `destructiveHint: false`, `idempotentHint: true`, `openWorldHint: false`) on all 9 tools + `title` strings. **Step 2 (P1):** Design stateless request handling & caching metadata ready for **`2026-07-28`**. | **P0** |
| **CLI & Monolith** | Rust `cli/src/main.rs` (1,682L / 73 KB) | Holds CLI dispatch, subcommands, JSON formatting, and glue in one file (`ops.rs` extraction started). | Continue extracting cohesive modules (`commands/{rank,tracker,guard,docs,mcp}.rs`) strictly in touched hunks — zero big-bang rewrite. | **P1** |
| **Documents & ATS** | Rust `docgen/` + Python `verify_pdf.py` | `docgen` (1,025L) generates packs, Python verifies final PDF. | Add structured CV AST + fail-closed claim verifier (`applyos-rs verify-claims`) before LaTeX compile; keep `verify_pdf.py` as mandatory post-render gate. | **P1** |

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
applyos/               ← TS engine retired UNIT-BY-UNIT only after full parity gate
```
