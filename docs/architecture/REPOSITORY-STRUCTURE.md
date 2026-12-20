# Proposed Repository Structure & Migration Strategy

> **Status:** Target layout proposal — **do NOT restructure files until approved.**  
> **Goal:** Replace 3–4× cross-language duplication and monolithic files with a crisp, navigable modular monorepo preserving Git history via `git mv`.

---

## 1. Current `v2` Layout Audit (`135d901`)

| Area | Current Reality | Primary Issue |
|---|---|---|
| `applyos-rs/` | 6 crates, 24 `.rs` files, **13,188 lines** | Good crate split, but 5 files are oversized (`scoring.rs` 1,864L, `cli/main.rs` 1,785L, `providers/lib.rs` 1,057L, `docgen/lib.rs` 1,025L, `wizard.rs` 875L) and `applyos-ai` is unwired |
| `applyos/` | TS/Bun workspace, 252 files, **24,741 lines** `.ts` + heavy JSON fixtures (e.g., 1.22 MB) | Duplicates Rust core + internal overlap (`packages/portals` + `packages/company-scraper` + `packages/provider`) |
| `tools/` | 16 Python scripts, **4,648 lines** | Duplicates parts of scoring, robots, and schema logic alongside CI security/link/PDF checks |
| `.agents/skills/` | 39 dirs (13 portal Bun CLIs + 13 byte-identical skill mirrors + 12 `source-command-*` + `cli-shared`) | 13 portal CLIs duplicate native Rust providers; byte-identical skill mirrors require CI guard (`test_skill_mirrors.py`) |
| `.claude/` `.opencode/` `.codex/` `.factory/` `.antigravitycli/` | Multi-runtime adapters | Clean thin-pointer concept, though `.claude/commands/` alone is 2,909L (e.g., `setup.md` 454L, `apply.md` 414L) |
| `docs/` | 10+ subdirs (`v2/`, `architecture/`, `roadmap/`, `security/`, `archive/v1-history/`, etc.) + 9 root markdown files | Overlapping docs (`docs/v2/ARCHITECTURE.md` vs `docs/architecture/*`) |

---

## 2. Proposed Target Modular Monorepo Tree

> *Note:* Crate prefixes and binary name intentionally remain generic (`<brand>` or `applyos` until the permanent name from [`../strategy/BRAND-NAMING-AUDIT.md`](../strategy/BRAND-NAMING-AUDIT.md) is approved).

```text
<repo-root>/
├── Cargo.toml                     # Rust workspace manifest (edition 2021+, shared deps, release profile)
├── Cargo.lock                     # Locked reproducible dependency graph
├── LICENSE                        # MIT License
├── NOTICE                         # Upstream lineage & attribution (ai-job-search, skills, career-ops)
├── SECURITY.md                    # Vulnerability reporting & threat-model summary
├── CONTRIBUTING.md                # Contributor workflow, PR rules, licensing & clean-room rules
├── CHANGELOG.md                   # SemVer release history
├── AGENTS.md                      # Canonical runtime-agnostic agent instructions (compact!)
├── CLAUDE.md                      # Thin pointer -> AGENTS.md
├── GEMINI.md                      # Thin pointer -> AGENTS.md
├── README.md                      # Concise product overview, quick start, verified benchmarks
├── .gitignore / .editorconfig / .gitattributes
│
├── crates/                        # Primary Rust workspace (strict DAG, zero cycles)
│   ├── domain/                    # Pure types, IDs, provenance enums, scoring v2 model, errors (NO I/O)
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── opportunity.rs     # Opportunity, WorkMode, OpportunityType, Compensation, LanguageReq
│   │       ├── profile.rs         # MasterCareerProfile, Claim, Education, Project, Experience
│   │       ├── evaluation.rs      # GateResult, DimensionScore, MatchReport, ConfidenceTier
│   │       ├── application.rs     # Lifecycle state machine, events, deadlines, QuestionAnswer
│   │       ├── document.rs        # CvAst, FactDiff, AtsReport
│   │       └── approval.rs        # Explicit user-approval tokens & mutation proposals
│   │
│   ├── security/                  # Zero-trust defenses (pure + minimal DNS/IP helpers)
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── integrity.rs       # Char-safe prompt-injection scanner (zero-width, bidi, CSS, homoglyphs)
│   │       ├── fence.rs           # Typed UntrustedText + case-insensitive delimiter neutralization
│   │       ├── pii.rs             # Non-destructive in-memory PII redactor + reversible session map
│   │       ├── secret.rs          # Zeroize/Debug-redacted SecretString wrapper
│   │       └── url_policy.rs      # SSRF IP range classifier, HTTPS downgrade & host allowlist checks
│   │
│   ├── storage/                   # Single authoritative SQLite (WAL + FTS5) + exports/backups
│   │   ├── migrations/            # Versioned SQL migrations (0001_init.sql, ...)
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── db.rs              # Pool/connection setup, WAL, pragmas, migration runner
│   │       ├── opportunities.rs   # Opportunities + snapshots + FTS5 search
│   │       ├── evaluations.rs     # Rubric results + evidence spans
│   │       ├── profile.rs         # Master profile, claims, staged change proposals
│   │       ├── tracker.rs         # Applications, events, deadlines (unified!)
│   │       ├── documents.rs       # Document manifests, hashes, QA memory
│   │       ├── ai_ledger.rs       # AI usage & budget reconciliation log
│   │       └── export.rs          # Deterministic JSON/CSV (formula-safe)/MD/.ics exports + backup/restore
│   │
│   ├── discovery/                 # Concurrent HTTP ingestion, ATS connectors, robots, liveness
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── transport.rs       # Shared pooled Client, DNS-gated IP-pinned redirects, Retry-After
│   │       ├── robots.rs          # robots.txt parser, cache, per-hop checker
│   │       ├── scheduler.rs       # Bounded Semaphore concurrency + per-host politeness limiter
│   │       ├── liveness.rs        # Zero-token freshness & closed-listing verification
│   │       ├── plugin.rs          # Sandboxed external connector JSON protocol
│   │       └── connectors/        # One focused module per ATS / public board family
│   │           ├── mod.rs
│   │           ├── greenhouse.rs
│   │           ├── lever.rs
│   │           ├── ashby.rs
│   │           ├── workday.rs
│   │           ├── smartrecruiters.rs
│   │           ├── enterprise.rs
│   │           ├── boards.rs      # RemoteOK, Remotive, WWR, Arbeitnow, regional APIs
│   │           └── json_ld.rs     # Schema.org JobPosting structured extractor
│   │
│   ├── intelligence/              # Extraction, canonicalization, dedup, ghost signals, scoring v2
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── extract.rs         # HTML→text + structured field extraction (with provenance)
│   │       ├── normalize.rs       # Location, work mode, comp/currency, date, language, role level
│   │       ├── dedupe.rs          # Conservative RFC 3986 URL key, req-id, repost/content fingerprint
│   │       ├── legitimacy.rs      # Stale, duplicate, repost & ghost-job evidence signals
│   │       ├── matcher.rs         # Tokenized word-boundary / phrase / negation-aware matcher
│   │       └── scoring/           # Split from monolithic scoring.rs (1,864L)
│   │           ├── mod.rs
│   │           ├── rubric.rs      # scoring.json v2 loader + v1 compatibility adapter
│   │           ├── gates.rs       # Configurable eligibility, language, market-pack gates
│   │           ├── weights.rs     # Stage/track weights & band mapping
│   │           └── explain.rs     # Traceable evidence-backed match explanations
│   │
│   ├── ai/                        # Trait-based AI runtime (offline default)
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── provider.rs        # AiProvider trait + request/response/usage types
│   │       ├── config.rs          # Env/config loader, URL validation, safe status summary
│   │       ├── budget.rs          # CAS-atomic BudgetGuard + failure refunds + usage reconciliation
│   │       ├── schema.rs          # Structured JSON extraction + validation retry
│   │       └── providers/
│   │           ├── mod.rs
│   │           ├── offline.rs     # Zero-network deterministic fallback
│   │           ├── openai_compat.rs # Pooled client (OpenAI, OpenRouter, Groq, vLLM, LM Studio)
│   │           ├── ollama.rs      # Local loopback provider
│   │           └── gemini.rs      # Google Gemini REST provider
│   │
│   ├── docgen/                    # Document generation, fact gate, post-render PDF ATS validation
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── import.rs          # Resume/MD/JSON import -> staged ProfileChangeProposal
│   │       ├── ast.rs             # Structured CV & cover-letter AST builders
│   │       ├── fact_gate.rs       # Fail-closed verifier (verbatim / term-swap / approved)
│   │       ├── provenance.rs      # Upgraded 4-state claim parser (LPA, K/M/B, file-exists check)
│   │       ├── render_latex.rs    # Safe LaTeX escaping + bounded-timeout compiler runner
│   │       ├── render_typst.rs    # Optional P2 Typst renderer adapter
│   │       ├── ats_pdf.rs         # Post-render final PDF text-layer ATS verifier
│   │       └── cover_qa.rs        # Grounded cover letter & quote-verified Q&A checker
│   │
│   ├── app/                       # Orchestrator layer (single home of all workflows)
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── discover.rs        # Discovery + verification + ingest pipeline
│   │       ├── evaluate.rs        # Scoring + optional redacted AI evidence enrichment
│   │       ├── profile.rs         # Profile view, staged import, approval commit
│   │       ├── prepare.rs         # Tailoring, fact gate, PDF build, ATS check, archive
│   │       ├── tracker.rs         # Applications, deadlines, follow-ups, ICS
│   │       ├── career.rs          # Interview prep, role research, skill-gap roadmaps, analytics
│   │       └── doctor.rs          # Diagnostics (workspace, DB, LaTeX, AI, runtimes)
│   │
│   ├── api/                       # P3 optional localhost Axum server (127.0.0.1, CSRF/Origin guard)
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── auth.rs            # Per-launch token + Host/Origin/CSP middleware
│   │       └── routes/            # Thin REST + SSE handlers delegating to `app`
│   │
│   ├── mcp/                       # Native JSON-RPC 2.0 stdio MCP server (extracted from cli/mcp.rs)
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── protocol.rs        # JSON-RPC 2.0 framing, error codes, schema export
│   │       └── tools.rs           # Typed read + approval-gated tools (incl. guard/provenance/deadlines)
│   │
│   ├── tui/                       # Native ratatui terminal UI (thin over `app`)
│   │   └── src/
│   │       └── lib.rs
│   │
│   └── cli/                       # Single native binary (thin clap front door)
│       └── src/
│           ├── main.rs            # Minimal entry point & dispatch (<150L target)
│           ├── commands/          # One file per command group
│           │   ├── mod.rs
│           │   ├── init_setup.rs  # init, setup wizard, doctor
│           │   ├── discover.rs    # scrape, verify, connectors
│           │   ├── match_eval.rs  # rank, detail, evaluate
│           │   ├── profile.rs     # profile import/diff/approve
│           │   ├── apply.rs       # apply, draft, cover, ats-check
│           │   ├── tracker.rs     # tracker, deadlines, ics, outcome, report
│           │   ├── career.rs      # interview, research, upskill, analytics
│           │   ├── trust.rs       # guard, provenance, pii, ai-status
│           │   └── integrations.rs # mcp, tui, serve, install-skills
│           └── output.rs          # Consistent JSON / table / plain formatters
│
├── contracts/                     # Single source of truth for cross-language schemas & rules
│   ├── scoring.v2.json            # Configurable tracks, languages, market packs, weights, gates
│   ├── scoring.v1.json            # Preserved legacy fixture compatibility
│   ├── opportunity.schema.json    # Canonical Opportunity JSON Schema
│   ├── profile.schema.json        # Master Career Profile JSON Schema
│   ├── mcp-tools.schema.json      # Generated/pinned MCP tool schemas
│   └── connector-plugin.schema.json # External connector JSON protocol schema
│
├── skills/                        # Canonical open Agent Skills (SINGLE copy — no drift!)
│   ├── core/                      # Slim, versioned SKILL.md workflows (setup, discover, evaluate, prepare, interview, upskill, outcome)
│   └── connectors/                # Optional zero-dep portal CLI plugins (kept only where native Rust isn't preferred)
│
├── adapters/                      # Thin harness wrappers generated/synced from skills/ + AGENTS.md
│   ├── claude/                    # Thin settings & agent descriptors (symlinked or generated to .claude/)
│   ├── opencode/
│   ├── codex/
│   ├── factory/
│   └── antigravity/
│
├── web/                           # P3 accessible responsive frontend (Vite + React + TS + Design System)
│   ├── package.json
│   ├── src/
│   │   ├── design-system/         # Tokens, accessible primitives, keyboard focus utilities
│   │   ├── api-client/            # Generated types from contracts/*.schema.json
│   │   └── features/              # onboarding, discover, opportunities, profile, applications, career, analytics
│   └── tests/                     # Playwright a11y (axe) + critical flow E2E
│
├── templates/                     # Document rendering templates (strictly clean-room / MIT)
│   ├── latex/                     # Single-column ATS-safe CV, resume & cover-letter templates
│   └── typst/                     # Optional P2 Typst templates
│
├── evals/                         # Reproducible accuracy, security & regression datasets
│   ├── injection/                 # Adversarial prompt-injection JDs (HTML/CSS/bidi/homoglyphs/role tags)
│   ├── hallucinations/            # Mutation fixtures (fabricated metrics, tools, titles, dates)
│   ├── ats_pdf/                   # Clean, image-only, ligature-broken, scrambled-column PDFs
│   ├── matching/                  # Word-boundary traps, non-SWE roles, multilingual & eligibility fixtures
│   ├── dedupe/                    # 500+ ATS URLs, Workday reposts, req-id cross-listings
│   └── parity/                    # Legacy v1 parity fixtures (migrated from tests/fixtures/parity/)
│
├── benches/                       # Reproducible benchmark harnesses (Criterion + hyperfine scripts)
│   ├── corpus_gen.rs              # Synthetic 10k / 100k opportunity generator
│   └── run_benchmarks.sh
│
├── tools/                         # Minimal developer & CI enforcement scripts (Python, zero bloat)
│   ├── security_guards.py         # Gitignore, permission allowlists, manifest, no-auto-submit checks
│   ├── check_schemas.py           # Contract/schema compatibility & drift checks
│   ├── check_links.py             # Docs & cross-reference link verifier
│   ├── lint_skills.py             # SKILL.md frontmatter, size budgets, untrusted-data markers
│   └── verify_pdf.py              # Independent PDF text-layer cross-check helper
│
├── scripts/                       # Cross-platform bootstrap, check, smoke scripts (.sh + .ps1)
├── tests/                         # Integration & cross-surface tests (CLI + MCP + tools + smoke)
├── docs/
│   ├── strategy/                  # Product vision, brand naming audit, competitive analysis
│   ├── architecture/              # System architecture, repo structure, tech stack, agents/skills, ADRs/
│   ├── quality/                   # Accuracy/evaluation, security/privacy
│   ├── roadmap/                   # Implementation roadmap, risks
│   ├── guides/                    # User onboarding, contributor guide, connector SDK
│   └── archive/                   # Preserved v1 history (never deleted)
│
└── .github/workflows/             # Cross-platform CI (macOS, Linux, Windows), security, audits, releases
```

*(Note on runtime dot-folders: `.claude/`, `.agents/`, `.opencode/`, `.codex/`, `.factory/`, `.antigravitycli/` remain as thin generated/tracked pointers at repo root where agent harnesses mandate fixed discovery paths — never duplicating full prompt text!)*

---

## 3. Monolithic File Decomposition Plan

| Existing File (`v2` @ `135d901`) | Lines | Split Destination |
|---|---:|---|
| `applyos-rs/crates/core/src/scoring.rs` | 1,864 | `crates/intelligence/src/scoring/{mod,rubric,gates,weights,explain}.rs` + `matcher.rs` + `dedupe.rs` |
| `applyos-rs/crates/cli/src/main.rs` | 1,785 | `crates/cli/src/main.rs` (<150L) + `crates/cli/src/commands/*.rs` |
| `applyos-rs/crates/providers/src/lib.rs` | 1,057 | `crates/discovery/src/{transport,scheduler,plugin}.rs` + `connectors/*` |
| `applyos-rs/crates/docgen/src/lib.rs` | 1,025 | `crates/docgen/src/{import,ast,fact_gate,render_latex,ats_pdf,cover_qa}.rs` |
| `applyos-rs/crates/cli/src/wizard.rs` | 875 | `crates/cli/src/commands/init_setup.rs` (thin UI) + `crates/docgen/src/import.rs` |
| `applyos-rs/crates/cli/src/mcp.rs` | 327 | `crates/mcp/src/{protocol,tools}.rs` (expanded with `guard`, `provenance`, `deadlines`, approval-gated write tools) |

---

## 4. Lifecycle Plan for `applyos/` (TypeScript), `tools/` (Python) & Portal CLIs

1. **`applyos/` (TypeScript/Bun, 24,741 lines):**
   - **Do NOT delete abruptly.** Extract golden parity fixtures into `evals/parity/`, verify every contract passes against Rust, then archive or remove redundant TS engine packages (`packages/portals`, `packages/company-scraper`, duplicate `packages/matching`, `packages/docgen`) once Rust parity is 100% proven.
   - Keep `tools/security_guards.py` and CI guards active throughout migration.
2. **13 Bun Portal CLIs (`.agents/skills/*-search/`):**
   - Audit each against `crates/discovery/src/connectors/`. Keep Bun CLIs **only** as optional external connector plugins where JS ecosystem parsing genuinely adds value or for fast community-contributed connectors — eliminate duplicate maintenance for boards already natively implemented in Rust.
3. **`tools/` (Python, 4,648 lines):**
   - Retain focused CI enforcement tools (`security_guards.py`, `lint_skills.py`, `check_links.py`, `check_schemas.py`, `verify_pdf.py` cross-check).
   - Retire duplicated state-engine logic (`rank_state.py`, `robots_check.py`, `seen_schema.py`) only after Rust equivalents pass parity fixtures.

---

## 5. Boundary Enforcement Rules (CI-Checked)

- **Cargo dependency DAG check:** Verify `domain` has zero I/O deps; `security` never depends on `ai`/`storage`; `cli`/`tui`/`mcp`/`api` call `app` only.
- **No oversized source files:** Soft warning at 600 lines, hard review trigger at 900 lines (preventing `career-ops`-style 7,000+ line monoliths).
- **Schema single source of truth:** CI fails if `contracts/*.schema.json` disagrees with generated Rust/TS types.
- **Skill size budget:** CI (`lint_skills.py`) enforces concise `SKILL.md` lengths (preventing 99 KB prompt bloat) and checks untrusted-content markers across **all** skills and locales.
- **No personal data in repo:** `security_guards.py` enforces `.gitignore` coverage on `input/`, `output/`, `workspace/`, `*.db`, `salary_data.json`.

---

## 6. Safe Git Migration Strategy

1. **Stay on `v2` initially** (no force-push, never touch `main` or `.git`).
2. **Create a safety checkpoint tag/branch** locally (`backup/v2-pre-restructure`) before moving files.
3. **Commit 0 — P0 Fixes in place:** Fix `integrity.rs` UTF-8 panics, `applyos-ai` trait/TOCTOU/fence bugs, and `deadlines` split-brain *before* moving directories so bug fixes remain trivial to bisect.
4. **Commit 1..N — Phased `git mv` restructuring:** Move one bounded context per commit (`contracts/`, `crates/domain/`, `crates/security/`, etc.), keeping `cargo test --workspace` + `clippy -D warnings` + `security_guards.py` green after every single commit.
5. **Preserve attribution & history:** Never squash/rewrite historical commits; keep `docs/archive/` intact; keep `git log --follow` working on moved files.
6. **Defer branding rename:** Rename GitHub repo, remote URL, Cargo package names, CLI binary name, and assets in **one dedicated atomic commit** *only after* explicit approval and trademark clearance of [`../strategy/BRAND-NAMING-AUDIT.md`](../strategy/BRAND-NAMING-AUDIT.md).
