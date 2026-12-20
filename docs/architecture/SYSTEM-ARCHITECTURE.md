# System Architecture

> **Status:** Target architecture proposal (paused at **APPROVAL** gate on branch `v2` @ `135d901`)  
> **Scope:** Unified local-first AI career intelligence platform built on the existing ApplyOS `v2` Rust workspace, correcting all verified architectural flaws before restructuring.

---

## 1. Honest Audit of Current `v2` (`135d901`)

### 1.1 Strengths Worth Preserving
- **Lean native Rust core:** 6.1 MB stripped LTO binary (`opt-level = "s"`, `lto = "thin"`, `codegen-units = 1`), ~2.38–2.81 MB measured peak footprint, zero runtime dependencies (`rustls`, bundled SQLite + FTS5).
- **Strong transport & egress defenses:** Per-hop DNS resolution gate with IP pinning (`Policy::none()`), HTTPS downgrade blocking, per-hop `robots.txt` re-checking.
- **Contract-driven parity & CI:** `framework/scoring.json` + `spec_parity.py` + `parity_fixtures.rs` + `security_guards.py` + 16-job 3-OS GitHub Actions matrix.
- **Multi-agent thin-pointer discipline:** Single `AGENTS.md`, portable `.agents/skills/`, and native JSON-RPC 2.0 MCP stdio server (`applyos-rs mcp`).
- **Clean MIT licensing & attribution** in [`../../LICENSE`](../../LICENSE) and [`../../NOTICE`](../../NOTICE).

### 1.2 Verified Flaws & Drift That This Architecture Fixes
1. **UTF-8 char-boundary panic risks (`crates/core/src/integrity.rs`):** Byte-offset slicing (`first + 80`, `first + 60`, `pos + 80`) and slicing `text` with byte offsets from `text.to_lowercase()` can panic on multi-byte UTF-8 or case-expanding characters (e.g., `İ`).
2. **Incomplete & unwired `applyos-ai` crate:** Despite [`../v2/ARCHITECTURE.md`](../v2/ARCHITECTURE.md) (`ADR-2003`), there is **no `pub trait`** in `crates/ai/src/lib.rs`, **no HTTP implementations** for `Ollama` or `Gemini`, `BudgetGuard::try_reserve` has a **TOCTOU race** (`load → check → fetch_add`) without failure refunds or actual-usage reconciliation, `reqwest::Client` is rebuilt per call, `OPENAI_BASE_URL` skips `validate_public_url`, `fence_untrusted_text` uses case-sensitive tag stripping, and `cli` never wires the AI calls.
3. **Storage split-brain (`deadlines`):** SQLite `tracker` has a `deadline` column, `postings` does not, and `Commands::Deadlines` reads only `seen_jobs.json`, bypassing SQLite.
4. **3–4× cross-language duplication:** Scoring, gates, dedup, integrity, liveness, robots, SSRF checks, and 16 providers exist across `applyos-rs/` (Rust), `applyos/` (TS `provider` + `portals` + `company-scraper`), `tools/` (Python), and 13 standalone Bun portal CLIs.
5. **Monolithic Rust files:** `scoring.rs` (1,864L), `cli/src/main.rs` (1,785L), `providers/src/lib.rs` (1,057L), `docgen/src/lib.rs` (1,025L), `wizard.rs` (875L).
6. **Domain-narrow scoring contract:** `framework/scoring.json` hardcodes English-only `language` gate failure and engineering-centric `"technical"` dimension naming.
7. **Version & doc drift:** `applyos-rs/Cargo.toml` is `1.0.0` while `ai` UA and `deadlines` PRODID emit `v2/2.0`; `PROJECT_MAP.md` and `docs/v2/FOLDER_STRUCTURE.md` lag `135d901`; `docs/v2/SECURITY_AUDIT.md` overstates `BudgetGuard` atomicity and `applyos-ai` completeness.

---

## 2. Target Architecture Overview

The redesigned architecture enforces **one authoritative Rust core** powering every surface — CLI, TUI, MCP server, and optional localhost HTTP/WebSocket API for the accessible web UI — with **zero duplicated business rules**.

```mermaid
flowchart TB
    subgraph Surfaces["Presentation & Integration Surfaces"]
        CLI["CLI Binary (clap)"]
        TUI["Terminal UI (ratatui)"]
        WEB["Web UI (P3, Accessible SPA)"]
        MCP["MCP Server (stdio JSON-RPC)"]
        HARNESS["Agent Harnesses (Claude, Codex, OpenCode, Antigravity, Droid)"]
    end

    subgraph API["Localhost Boundary (P3 Optional)"]
        AXUM["Localhost API (Axum, CSRF/Origin Guard, 127.0.0.1 only)"]
    end

    subgraph Core["Rust Core Engine (Single Source of Truth)"]
        APP["Application Orchestrator & Approval Gate"]
        DISC["Discovery & Connectors (ATS, Boards, Plugins, Robots/SSRF)"]
        INTEL["Intelligence & Matching (Normalize, Dedupe, Liveness, Ghost Signals, Rubric v2)"]
        PROF["Career Profile & Provenance (Master Profile, Import Staging, 4-State Claims)"]
        DOC["Document Engineering (CV AST, Fact Gate, LaTeX/Typst, Post-Render PDF ATS)"]
        TRACK["Lifecycle Tracker (Applications, Deadlines, ICS, Analytics)"]
        AI["Harness Safety Layer (crates/ai: detect_harnesses, fence_untrusted_text, parse_structured_json)"]
        SEC["Trust & Security Primitives (Char-Safe Integrity, Non-Destructive PII, Secret Redaction)"]
    end

    subgraph Data["Local-First Persistence"]
        DB["SQLite (WAL + FTS5, Single Writer, Migrations)"]
        EXPORTS["Human-Readable Views / Exports (JSON, CSV, Markdown, .ics, PDF)"]
        SCHEMAS["Shared Contracts & Schemas (JSON Schema, Scoring v2, Skill Specs)"]
    end

    CLI --> APP
    TUI --> APP
    MCP --> APP
    HARNESS --> MCP
    WEB --> AXUM
    AXUM --> APP

    APP --> DISC
    APP --> INTEL
    APP --> PROF
    APP --> DOC
    APP --> TRACK
    APP --> AI
    DISC --> SEC
    INTEL --> SEC
    AI --> SEC
    DOC --> PROF

    INTEL --> DB
    PROF --> DB
    TRACK --> DB
    DISC --> DB
    DB --> EXPORTS
    SCHEMAS -.-> INTEL
    SCHEMAS -.-> PROF
    SCHEMAS -.-> DOC
    SCHEMAS -.-> MCP
```

---

## 3. Bounded Contexts & Strict Dependency Rules

Every crate/module owns one cohesive domain. **Circular dependencies are forbidden** and enforced via Cargo's crate DAG plus CI architecture tests.

| Layer / Bounded Context | Responsibility | May Depend On | Must NOT Depend On |
|---|---|---|---|
| **1. `contracts` / `domain`** | Core types (`Opportunity`, `Provenance`, `CandidateProfile`, `MatchReport`, `ApprovalToken`, `UntrustedText`), JSON schemas, scoring v2 model | `serde`, `chrono`, `url` (no I/O) | `reqwest`, `rusqlite`, `tokio`, `clap`, UI |
| **2. `security`** | Char-safe prompt-injection scanner, typed `UntrustedText` fencing, non-destructive PII redactor, SSRF/DNS/IP-pinning policy, secret wrapper | `domain` | `ai`, `storage`, `cli`, `api` |
| **3. `storage`** | SQLite WAL + FTS5 single-writer store, versioned schema migrations, atomic file export/import, backup/restore | `domain`, `rusqlite` | `providers`, `ai`, `docgen`, `cli`, `api` |
| **4. `discovery`** | Public ATS/board connectors, `robots.txt` cache/gate, bounded concurrency scheduler, rate limiter, liveness probe, plugin bridge | `domain`, `security`, `reqwest`, `tokio` | `docgen`, `tui`, `api`, `cli` |
| **5. `intelligence`** | HTML/JSON-LD extraction, canonical URL & req-id dedup, repost/ghost-job signals, word-boundary matcher, configurable rubric v2 scoring & evidence explainer | `domain`, `security` | `reqwest`, `cli`, `api`, `tui` |
| **6. `ai`** | `AiProvider` trait, `OfflineProvider`, `OllamaProvider`, `OpenAiCompatProvider`, `GeminiProvider`, pooled HTTP client, CAS-atomic `BudgetGuard`, structured-output schema validator | `domain`, `security` | `storage`, `docgen`, `cli`, `api` |
| **7. `docgen`** | Master-profile → CV AST builder, fail-closed factual consistency gate, LaTeX/Typst renderer adapters, **post-render PDF text-layer ATS validator**, cover letter & quote-verified Q&A validator | `domain`, `security` | `providers`, `tui`, `api`, `cli` |
| **8. `app` (Orchestrator)** | Use-case workflows (`discover`, `verify`, `evaluate`, `import_profile_staged`, `draft_application`, `prep_interview`, `analytics`), explicit human-approval gates | `domain`, `security`, `storage`, `discovery`, `intelligence`, `ai`, `docgen` | `cli`, `tui`, `api`, `mcp` |
| **9. Surfaces (`cli`, `tui`, `mcp`, `api`)** | Thin I/O adapters translating args/HTTP/JSON-RPC/keystrokes into `app` calls and rendering responses | `app`, `domain` | Bypassing `app` to read raw files directly |

**Architectural rule:** *No surface (`cli`, `tui`, `mcp`, `api`) may invent business rules or read a side-channel JSON file that contradicts SQLite.*

---

## 4. End-to-End Data Flow (Provenance-Preserving Pipeline)

```mermaid
sequenceDiagram
    actor User
    participant Disc as Discovery (Robots + SSRF)
    participant Sec as Security (Integrity + Fence)
    participant Intel as Intelligence (Dedupe + Rubric v2)
    participant AI as AI Runtime (Optional, Redacted)
    participant DB as SQLite (WAL + FTS5)
    participant Doc as DocGen (AST + PDF ATS)

    User->>Disc: Run discovery (boards / ATS / career URLs)
    Disc->>Disc: Validate public DNS, pin IP, check robots.txt per hop
    Disc->>Sec: Raw HTML / JSON payload wrapped as UntrustedText
    Sec->>Sec: Char-safe scan (zero-width, bidi, homoglyphs, hidden CSS, role tags)
    Sec->>Intel: Sanitized text + injection findings + fetch provenance
    Intel->>Intel: Normalize fields, canonical URL & req-id dedupe, liveness check
    Intel->>Intel: Deterministic rubric v2 (gates + weighted competencies + flags)
    opt AI enrichment enabled & within BudgetGuard
        Intel->>AI: Non-destructively PII-redacted prompt + fenced UntrustedText
        AI-->>Intel: Schema-validated evidence spans (verified / inferred / unknown)
    end
    Intel->>DB: Atomic transaction (opportunity, provenance, score, deadline, flags)
    User->>Doc: Prepare application (explicitly chosen opportunity)
    Doc->>DB: Load approved Master Career Profile + archived posting
    Doc->>Doc: Build CV AST -> Fail-closed fact gate -> Render PDF
    Doc->>Doc: Extract final PDF text layer -> ATS round-trip check
    Doc-->>User: Review pack (CV PDF + fact diff + ATS report + draft cover letter)
    Note over User,Doc: Human reviews & submits externally. Platform never auto-submits.
```

---

## 5. Storage Architecture (Resolving Split-Brain Forever)

Previous designs split state across `seen_jobs.json`, `job_search_tracker.csv`, and SQLite (`applyos.db`), creating sync hazards (exemplified by the `deadlines` split-brain in `v2` and `career-ops`'s `#3035` macOS lost writes and `#6754` markdown-parsing failures).

**Target Storage Decision:**
- **Authoritative Local Store:** **SQLite (WAL mode, `busy_timeout = 5000`, foreign keys ON, versioned SQL migrations)** stored inside the user's workspace directory (e.g., `.app/data/workspace.db` or OS-standard app data dir via `dirs`). Single-writer coordination eliminates race conditions.
- **Tables (normalized, provenance-aware):**
  - `opportunities` (canonical key, source, URL, req ID, content hash, normalized role/location/work-mode/type/comp/languages, `deadline_at`, liveness state, first/last seen, repost count)
  - `opportunity_snapshots` (raw/sanitized extraction provenance: fetch URL, HTTP status, extractor version, sha256, security findings)
  - `evaluations` (scoring rubric version, deterministic gate outcomes, dimension scores, final band, confidence tier, quoted evidence spans JSON)
  - `profile_versions` & `profile_claims` (structured master profile + 4-state provenance: `source-backed`, `user-stated`, `derived-unverified`, `user-cannot-confirm` + supporting artifact refs)
  - `profile_change_proposals` (staged imports awaiting explicit user approval — never auto-applied)
  - `applications` (state machine, CV version/hash, deadline, follow-up date, notes, outcome, salary offered)
  - `application_events` (append-only audit log of status changes, drafts, approvals — never silent overwrites)
  - `documents` (generated CV/cover AST, artifact path, `sha256`, fact-gate report, PDF ATS report)
  - `question_memory` (reusable quote-verified answers with source provenance)
  - `ai_usage_ledger` (provider, model, tokens, estimated USD, timestamp, status — backs budget reporting & reconciliation)
  - `opportunities_fts` (FTS5 virtual table synchronized via SQLite triggers)
- **Human-Readable Export & Git Diffability:** Deterministic export/snapshot commands generate clean `JSON`, `CSV` (formula-neutralized), `Markdown`, and RFC-5545 `.ics` views on demand (or after approved mutations). **Exports are views, never competing sources of truth.**
- **Optional Future Multi-User Backend (P4+):** Repository trait abstraction (`Store`) keeps SQLite embedded as default while allowing PostgreSQL (`sqlx` or dedicated adapter) only if a self-hosted team mode is later justified. Do **not** pay PostgreSQL operational overhead for local single-user setups.

---

## 6. Domain Generalization (Scoring Rubric v2)

To serve students, freshers, career switchers, experienced professionals, and non-SWE disciplines globally, `framework/scoring.json` evolves to **schema v2** (keeping a migration adapter for v1 fixtures):

| Area | Current `v1` (`framework/scoring.json`) | Target `v2` |
|---|---|---|
| **Competency Dimension 1** | Hardcoded `"technical"` | Role-profile-aware `"domain_competencies"` (label configurable per track: Engineering, Product, Design, Analytics, Finance, Ops, Healthcare, etc.) |
| **Language Gate** | Hardcoded *"non-English working-language → FAIL"* | Candidate-configured `spoken_languages` with proficiency levels (e.g., `["en:fluent", "hi:native", "de:b1"]`) |
| **Opportunity Types** | Implicit | Explicit enum: `full_time`, `internship`, `co_op`, `apprenticeship`, `graduate_trainee`, `fellowship`, `contract`, `part_time` |
| **Work Mode** | Remote vs local | Explicit enum: `remote`, `hybrid`, `onsite`, plus timezone window & relocation willingness |
| **Regional Gates** | India-specific gates (`stipend`, `bond`) alongside global | Composable **market packs** (`global`, `india`, `eu`, `us`, `apac`, custom) — never hard-baked |
| **Evidence Confidence** | Numeric score only | Score + **separate** evidence confidence (`high`, `medium`, `low`) + explicit `verified` / `inferred` / `unknown` field markers |
| **Keyword Matching** | Substring hazards in older matchers (`career-ops` `#3103`) | Tokenized word-boundary / phrase / synonym-group matcher with negation awareness (e.g., `"not eligible for"` / `"no sponsorship"`) |

---

## 7. Localhost API & Concurrency Model (P3 Ready)

- **Default mode (CLI / TUI / MCP):** Zero network sockets opened. Everything executes in-process against SQLite.
- **Optional Web UI mode (`serve`):** Binds strictly to `127.0.0.1:<ephemeral-or-configured-port>` (never `0.0.0.0` by default), using:
  - Per-launch random bearer token (or HttpOnly SameSite=Strict session cookie) + strict `Origin`/`Host` header validation to block DNS rebinding & browser CSRF attacks.
  - Content-Security-Policy (`default-src 'self'`, no remote scripts/fonts required).
  - Read/write endpoints mapped cleanly to `app` use cases + SSE/WebSocket progress events for long-running scans.
- **Bounded Concurrency:**
  - `tokio::sync::Semaphore` per discovery worker pool (global cap + per-host politeness cap, e.g., 1 req/sec default).
  - Configurable HTTP timeouts (connect, read, total) and retry with exponential backoff + jitter honoring `Retry-After`.
  - Shared `reqwest::Client` pools (one SSRF-pinned pool for external job sites, one validated pool for AI endpoints — zero per-request client construction).

---

## 8. Key Architecture Decision Records (Summary)

| ADR | Decision | Rationale |
|---|---|---|
| **ADR-3001** | Single Rust core library + thin surfaces (`CLI`, `TUI`, `MCP`, optional `Axum` API) | Eliminates rule drift across CLI/Web/TUI (`career-ops` `#3269`) and cuts 3–4× duplication |
| **ADR-3002** | SQLite WAL + FTS5 as single authoritative store; JSON/CSV/MD as deterministic exports | Eliminates `deadlines` split-brain and markdown parser fragility (`#3035`, `#6754`) while keeping diffable backups |
| **ADR-3003** | Fail-closed CV AST fact gate + post-render PDF text-layer ATS check | Fixes `career-ops`'s HTML-only ATS blind spot and reactive regex blocklist churn (`#1411`, `#4394`) |
| **ADR-3004** | Real `AiProvider` trait (`offline` default) + CAS `BudgetGuard` + non-destructive PII redaction | Replaces current `applyos-ai` stubs/TOCTOU race and avoids `career-ops`'s in-place CV mutation trap |
| **ADR-3005** | Domain- & language-agnostic scoring rubric v2 with separate evidence confidence | Supports students, freshers, career switchers, and non-SWE professionals worldwide |
| **ADR-3006** | Core engine ships **without** a 15+ MB raw employer DB inside Git | Keeps clone/release lean; optional compressed/verified connector indices load out-of-band |
