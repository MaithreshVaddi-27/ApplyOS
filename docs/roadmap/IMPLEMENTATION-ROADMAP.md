# Implementation Roadmap & Migration Plan

> **Current Execution Stage:** **`P0/P1 IN PROGRESS`** *(Final brand selected: **`Koorpu`** — renamed across repo, crates, binary, and MCP tools; Homebrew (`brew`) enabled for macOS & Linux)*  
> ```
> RECONNAISSANCE ✓ → COMPETITIVE AUDIT ✓ → BRAND DISCOVERY ✓ → PRODUCT DESIGN ✓ → ARCHITECTURE ✓
>     → [ APPROVAL: Koorpu + Brew + P0 ] → P0 HARDENING → RESTRUCTURING → IMPLEMENTATION → VALIDATION → RELEASE
> ```
> **Safety Rule:** No destructive Git operations, permanent GitHub repo rename, remote URL changes, or `git mv` restructuring occur during P0. All P0 bug fixes happen in place on branch `v2`.

---

## 1. Prioritized Roadmap (P0 → P4)

### P0 — Pre-Restructure Hardening, Decisions & Correctness *(Immediate Gate)*
*Goal: Eliminate verified bugs and drift in place while locks/approvals are finalized — small, easily bisectable commits on branch `v2`.*

- [x] **Decision Gate (Human):** Final brand locked as **`Koorpu`** (`KOOR-poo`, Telugu: కూర్పు — craft, well-assembled composition; formal IP India/WIPO/USPTO Nice 9/35/42 check remains an external follow-up); **Homebrew (`brew`)** enabled for macOS & Linux in `scripts/bootstrap.sh` (`--install-deps` + hints) and planned tap/formula in P4; **harness-only AI** locked in (`OpenCode`, `Claude Code`, `Codex CLI`, `Antigravity CLI`, `Factory Droid` via MCP — no paid API keys, no small local Ollama models).
- [x] **Fix `integrity.rs` UTF-8 panics:** Replaced byte-offset slicing with char-boundary-safe helpers + multi-byte/case-expansion regression tests.
- [x] **Simplify `applyos-ai` to zero-key harness safety layer:** Removed paid API-key HTTP/Ollama plumbing (`reqwest`/`tokio` dropped from `applyos-ai`); kept `harness_status()`, `detect_harnesses()`, case-insensitive `fence_untrusted_text()`, and `parse_structured_json()`.
- [x] **Fix `pii.rs` edge cases:** Collision-free placeholder allocation + ISO date/timestamp false-positive guard + regression tests.
- [x] **Fix `deadlines` split-brain & deduplicate:** Added `deadline` column to SQLite `postings` + unified `list_deadline_rows()` + shared `collect_deadline_rows()` helper used by both CLI and MCP.
- [x] **Fix `scoring.rs` UTF-8 matcher bug & provenance:** Fixed `contains_word_ascii` char-boundary stepping + substring trap tests; upgraded `provenance.rs` (`LPA`, `K`/`M`/`B`, unit phrases, local `source:` file-existence check).
- [x] **Fix all 78 broken doc links & refresh docs:** `check_links.py` OK (0 errors), `PROJECT_MAP.md`, `README.md`, `docs/v2/*`, `docs/guides/HARNESS-SETUP.md`, and 12 `.DS_Store` files removed.

**Exit Gate P0:** All P0 bug fixes green under `cargo test --locked --workspace`, `clippy -D warnings`, `security_guards.py`, and fuzz tests pass with 0 panics.

---

### P1 — Restructuring, Core Intelligence, Profile & Matching
*Goal: Clean modular workspace, single Rust core, domain/language-agnostic matching, real discovery/verification, and reproducible benchmarks.*

- [ ] **Safety checkpoint:** Create local tag/branch `backup/v2-pre-restructure` (no push overwrite, never touch `main`).
- [ ] **Phased `git mv` restructuring:** Move files one bounded context per commit into `crates/{domain,security,storage,discovery,intelligence,ai,docgen,app,mcp,tui,cli}`, `contracts/`, `skills/core/`, `evals/`, `benches/` per [`../architecture/REPOSITORY-STRUCTURE.md`](../architecture/REPOSITORY-STRUCTURE.md). Verify 3-OS CI stays green at every step.
- [ ] **Finish `applyos-ai` trait & providers:** Implement real `AiProvider` trait + `OfflineProvider`, `OllamaProvider`, `OpenAiCompatProvider`, `GeminiProvider`, structured JSON Schema validation, and wire into `app` + `cli` + `mcp`.
- [ ] **Scoring Rubric v2 (`contracts/scoring.v2.json`):** Role/domain-neutral `domain_competencies`, configurable `spoken_languages`, explicit `opportunity_type` & `work_mode`, composable market packs, separate `evidence_confidence`, backward-compatible v1 adapter.
- [ ] **Word-boundary matcher & legitimacy engine:** Tokenized matcher fixing substring traps (`"Rust"` vs `"Zero Trust"`), conservative canonical URL + req-id + repost dedup, zero-token liveness verification, evidence-backed ghost-job/scam signals.
- [ ] **Master Career Profile & staged import:** Structured schema + PDF/MD/JSON import creating `ProfileChangeProposal` diffs requiring explicit user approval before commit.
- [ ] **Benchmark suite (`benches/`):** Run B1–B7 from [`../architecture/TECH-STACK-EVALUATION.md`](../architecture/TECH-STACK-EVALUATION.md); benchmark `lol_html` vs `scraper`; record reproducible median/p95 results.
- [ ] **Build `evals/` corpora:** `injection/`, `matching/`, `dedupe/`, `legitimacy/`, migrated `parity/`.
- [ ] **Brand rename commit *(only once approved & cleared)*:** Single atomic commit updating Cargo package names, CLI binary, assets, README, docs, and migration notes (with maintainer handling GitHub repo rename & redirects).

**Exit Gate P1:** Zero cross-language rule duplication inside Rust workspace; B1–B7 published with real numbers; 0 substring false positives; 100% injection catch rate; 0 unapproved profile mutations; 3-OS CI green.

---

### P2 — Document Engineering, Fact Integrity & Application Workspace
*Goal: Best-in-class factually verified resumes, cover letters, PDF ATS checks, and unified application tracking.*

- [ ] **Upgraded `provenance.rs`:** Support `LPA`, bare `K/M/B`, `users`, `years`, currencies, and artifact file-existence/`sha256` verification.
- [ ] **Structured `CvAst` & fail-closed `fact_gate.rs`:** Enforce verbatim / reversible-term-swap / explicit-approval rule; build `evals/hallucinations/` mutation suite (80+ fixtures).
- [ ] **Post-render PDF ATS validator (`ats_pdf.rs`):** Benchmark Rust PDF extractors vs `pdftotext`/`pypdf` on `evals/ats_pdf/`; enforce ≥98% token round-trip recall, reading order, font/hidden-text checks.
- [ ] **Typst renderer evaluation:** Prototype Typst templates alongside LaTeX (MIT/clean-room); promote as zero-TeX-install option *only* if PDF ATS recall ≥98%.
- [ ] **Grounded cover letters & quote-verified Q&A:** Citation map linking every factual sentence to `profile_claims` or `CompanyBrief`; never guess missing form questions.
- [ ] **Unified tracker & approval pack:** Single SQLite lifecycle state machine + append-only `application_events`, deadlines, RFC-5545 `.ics`, draft autosave, deterministic JSON/CSV/MD exports.
- [ ] **Expanded `crates/mcp`:** Add `guard_text`, `check_provenance`, `verify_fact_diff`, `check_pdf_ats`, `deadlines_list`, and staged write tools (`propose_profile_update`, `save_draft_application`).
- [ ] **Retire redundant legacy duplicates:** Archive/remove superseded TS engine code in `koorpu/` and duplicated Python state logic *only after* `evals/parity/` passes 100%.

**Exit Gate P2:** 100% mutation-suite hallucination catch rate; ≥98% PDF ATS recall on clean LaTeX (& Typst if promoted); zero split-brain tracker/deadline queries; full CLI + TUI + MCP end-to-end test pass.

---

### P3 — Accessible Web UI, Onboarding & Career Development Intelligence
*Goal: Approachable, calm, WCAG 2.2 AA product usable by students, freshers, switchers, and non-SWE professionals without touching a terminal.*

- [ ] **Feature-gated localhost API (`crates/api`, Axum):** Binds `127.0.0.1` only, per-launch token, strict `Host`/`Origin`/CSP guards, SSE scan progress.
- [ ] **Design system & Web UI (`web/`, Vite + React + TS):** Guided 5-minute onboarding, unified dashboard, powerful search/filters, transparent match/eligibility cards, visual profile diff approval, CV/fact-diff/ATS review viewer, Kanban/table tracker with autosaved drafts, empty states & error recovery, full keyboard navigation.
- [ ] **Accessibility audit:** Automated `axe` + manual keyboard/screen-reader pass targeting **WCAG 2.2 AA**.
- [ ] **Company & role research module:** Cited public facts with `as_of` timestamps and TTL caching.
- [ ] **Interview intelligence:** Stage-specific prep packs, technical/domain/behavioral question banks, mock interview rubric grounded in verified story bank.
- [ ] **Career development & outcome analytics:** Skill-gap aggregation from target roles, prioritized learning roadmaps, portfolio project suggestions, local-only funnel/callback analytics (with `n < 5` caution guards).

**Exit Gate P3:** Playwright E2E + `axe` a11y green across critical flows; single binary/release delivers both CLI and static SPA (zero Node runtime required for end users); new-user usability check ≤5 min to first ranked shortlist.

---

### P4 — Extensibility, Ecosystem & Production Release
*Goal: Sustainable open-source community platform with versioned connectors, strong security posture, and 3-OS distribution.*

- [ ] **Versioned connector SDK & plugin sandbox:** JSON protocol schema, `connector-template`, contributor guide, optional out-of-repo community employer index (avoiding core repo bloat & CC BY mixing).
- [ ] **Optional Tauri v2 desktop wrapper:** Evaluate packaging CLI + `api` + `web/` as native macOS/Linux/Windows app (only if demand justifies WebView QA overhead).
- [ ] **Supply-chain hardening:** `cargo audit`, `cargo deny`, CodeQL, CycloneDX/SPDX SBOM, reproducible builds, signed release artifacts + `SHA256SUMS`.
- [ ] **Cross-harness polish:** Slim `skills/core/` (<12 KB each) + automated sync tests across Claude Code, Codex CLI, OpenCode, Antigravity CLI, Factory Droid, and generic MCP hosts.
- [ ] **Public release prep:** Polished docs, migration guide from ApplyOS v1, video/GIF walkthroughs, Homebrew/Scoop/Winget/cargo-binstall packaging, `CONTRIBUTING.md` & `CODE_OF_CONDUCT.md`.

---

## 2. Top Risks & Mitigations

| Risk | Severity | Likelihood | Mitigation |
|---|---|---|---|
| **Trademark / name collision after rebrand** | High | Medium | Do NOT rename until live `crates.io`/`npm`/`PyPI`/GitHub/WHOIS + IP India/WIPO/USPTO (Classes 9, 35, 42) checks & legal review complete |
| **Scope creep (trying to beat every SaaS + OSS tool at once)** | High | High | Strict P0→P4 gates; ship verified core intelligence before Web UI/Tauri; reject auto-apply & massive bundled DBs |
| **Restructuring breaks `v2` CI or loses Git history** | High | Low | Safety checkpoint tag; phased `git mv` one bounded context per commit; CI green after every commit; never rewrite history |
| **License contamination (`AGPL-3.0` / `CC BY 4.0`)** | High | Low | `cargo deny` license gate; clean-room policy in `CONTRIBUTING.md`; explicit `NOTICE` tracking; never copy `OpenResume` or bulk `career-ops/employers/` |
| **ATS/fact-gate false sense of security** | High | Medium | Mutation testing (`evals/hallucinations/`) + final PDF text-layer verification (`evals/ats_pdf/`) + explicit `unknown` states |
| **Prompt injection escaping into tools** | High | Medium | Char-safe `integrity.rs` + nonce fences + narrow allowlists + approval tokens + zero auto-submit code paths |
| **Rust compile-time growth / WebView QA burden** | Medium | Medium | Clean small crates, feature-gate `api`/`server`, keep Tauri optional (P4) |
| **Docs/specs drifting from code again** | Medium | High | Automated `spec_parity.py` / `check_schemas.py` / `lint_skills.py` CI gates; remove overstated prose immediately in P0 |

---

## 3. Approval Checklist (Required Before Proceeding to P0/Restructuring)

Please review all 10 deliverables and confirm the following decisions so execution can begin cleanly:

1. **Brand Direction:** Which candidate(s) should advance to live registry/domain/IP India/WIPO/USPTO clearance (`Faircourse`, `Helmway`, `Helmwright`, `Truekeel`, `Coursewright`, or screen the 5 timed-out names `Steadway`, `Berthline`, `Cairnmark`, `Rhumbway`, `Clearhelm` first)?
2. **Product Scope & Anti-Goals:** Confirm agreement with strict human-in-the-loop (no auto-apply), `robots.txt` compliance, offline-first default, and broad non-SWE/global audience focus.
3. **Architecture & Storage:** Approve SQLite WAL+FTS5 as single authoritative store (JSON/CSV/MD as deterministic exports) and feature-gated localhost Axum API + Vite/React SPA for P3.
4. **Legacy Migration Strategy:** Approve keeping `koorpu/` TS reference until `evals/parity/` passes 100%, then retiring duplicated TS/Python engine logic.
5. **Authorization to Execute P0:** Confirm green light to fix the verified P0 bugs (`integrity.rs` UTF-8 panics, `applyos-ai` trait/TOCTOU/fence bugs, `pii.rs` edge cases, `deadlines` split-brain, version/doc drift) on branch `v2` *before* starting the phased `git mv` restructure.
