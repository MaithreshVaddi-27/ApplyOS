# Agent & Skill Architecture

> **Core Engineering Principle:** *Prefer deterministic Rust tools for deterministic tasks. Use LLMs strictly for reasoning, extraction under ambiguity, synthesis, and language generation. Never create 11 "agents" when 6 of them should be reliable functions.*

---

## 1. Anti-Patterns We Explicitly Reject

1. **The "giant single prompt" trap:** `career-ops` loads `modes/oferta.md` (`99.6 KB` / `902` lines) and `batch-prompt.md` (`95 KB`) repeatedly, wasting tokens and failing on smaller/local models.
2. **Fake multi-agent theater:** Wrapping deterministic URL normalization, deduplication, robots checks, arithmetic scoring, or PDF checks inside LLM agents adds latency, cost, and hallucination risk.
3. **Uncontrolled agent-to-agent chatter:** Free-form peer messaging burns tokens and hides who authorized mutations. Every workflow uses **explicit typed inputs/outputs coordinated by the deterministic `app` orchestrator** (or the user's host agent via MCP).
4. **Harness lock-in:** The platform must work end-to-end **without** Claude Code, Codex, or OpenCode.

---

## 2. Evaluation of the 11 Requested Capabilities

Instead of 11 oversized autonomous agents, we classify every role honestly into **Deterministic Tool**, **Hybrid (Tool + Scoped LLM Reasoning)**, or **LLM Synthesis Agent** — exposing them cleanly through `app` / CLI / MCP.

### Complete Agent & Responsibility Matrix

| Role | Execution Mode | Primary Responsibility | Inputs | Structured Outputs | Allowed Tools / Crates | Permissions | Failure Handling | Human Approval Gate | Evaluation Criteria |
|---|---|---|---|---|---|---|---|---|---|
| **1. Opportunity Discovery** | **Deterministic Tool** *(optional LLM query expansion)* | Fetch ATS APIs, boards, career pages; paginate; obey robots/rate limits | Search profile, connector list, market packs | `OpportunityRaw[]` + fetch provenance | `discovery` (SSRF/robots/bounded HTTP), optional plugin CLIs | Network read-only (public endpoints only); **no logins/CAPTCHAs** | Exponential backoff, `Retry-After`, partial-board failure isolation | None (read-only discovery) | Yield, latency, robots compliance (100%), zero SSRF leaks |
| **2. Job Verification** | **Deterministic Tool** *(+ optional LLM legitimacy review)* | Liveness probe, canonical dedup, repost/stale detection, prompt-injection scan, ghost-job signal scoring | `OpportunityRaw`, history DB | `VerificationReport` (`live`/`closed`/`unknown`, `dup_of`, `integrity_findings`, `legitimacy_signals`) | `discovery::liveness`, `intelligence::{dedupe,legitimacy}`, `security::integrity` | Read-only network (`HEAD`/`GET` pinned) + local DB | Unknown status never falsely deletes; flagged injection quarantined | User confirms override of flagged/suspicious posting | Stale/dup accuracy ≥95%; injection catch rate 100%; 0 panics |
| **3. Eligibility Intelligence** | **Hybrid** (Deterministic gates + LLM ambiguous-clause extractor) | Evaluate citizenship/residency, work auth, configurable languages, batch, years, location, timezone, comp floor, bond/notice | `Opportunity`, `MasterCareerProfile`, `scoring.v2.json` | `EligibilityReport` (`PASS`/`FLAG`/`FAIL` + quoted JD span + `verified`/`inferred`/`unknown`) | `intelligence::{matcher,scoring::gates}`, optional `ai` (fenced) | Read-only profile & posting; **no network** | Ambiguous clause defaults to `FLAG`/`unknown` (never silent `FAIL` or silent `PASS`) | User can override `FLAG` items with recorded note | Hard-stop precision/recall; zero substring traps (`"Rust"` vs `"Zero Trust"`) |
| **4. Candidate Profile** | **Hybrid** (Deterministic parser/diff + LLM structuring) | Parse PDF/MD/DOCX/LinkedIn exports into structured claims; manage versions & 4-state provenance | Uploaded/local documents | `ProfileChangeProposal` (diff vs current profile + source citations) | `docgen::{import,provenance}`, optional `ai` | Read local `input/`; **writes only to staged proposals** | Unparseable sections marked `needs_review`; never drops prior facts | **MANDATORY** explicit approval before mutating Master Profile | Field extraction accuracy; zero unapproved profile mutations |
| **5. Resume Engineering** | **Hybrid** (LLM tailoring within AST + deterministic fail-closed gates) | Select relevant verified profile bullets, tailor phrasing to target role, compile PDF, run post-render ATS check | `MasterCareerProfile`, `Opportunity`, template | `CvAst` + PDF + `FactDiffReport` + `AtsPdfReport` | `docgen::{ast,fact_gate,render_*,ats_pdf}`, optional `ai` | Read profile/posting; write draft inside `output/applications/` | Fail-closed: any unsupported claim or failed ATS PDF check blocks `ready` status | **MANDATORY** review of fact diff & final PDF before marking `ready` | 0% hallucination on mutation suite; ≥98% PDF token round-trip |
| **6. Cover Letter** | **LLM Synthesis Agent** + Deterministic Fact Gate | Draft concise, role-specific cover letter anchored strictly in verified profile facts & cited company research | `MasterCareerProfile`, `Opportunity`, `CompanyBrief` | Draft cover letter + claim-to-source citation map | `ai` (fenced), `docgen::cover_qa` | Read-only profile/research; write draft only | Rejects draft containing ungrounded metrics/claims; falls back to structured outline offline | **MANDATORY** user edit/approval before use | Zero unsupported claims; factual citation coverage 100% |
| **7. Company Research** | **Hybrid** (Tool fetch + LLM synthesis) | Gather verified public company facts (product, stage, domain, recent news, team signals) with URLs & timestamps | Company name, domain, posting | `CompanyBrief` (cited facts, `as_of` date, unknowns) | `discovery` (SSRF-pinned read-only), optional host search via MCP, `ai` | Public HTTP read-only (no logins, no scraping private profiles) | Missing sources marked `unknown`; stale cache expires (e.g., 30 days) | None (read-only research; user reviews notes) | Citation validity 100%; zero unsourced financial/culture claims |
| **8. Application Preparation** | **Deterministic Orchestrator** + **LLM Q&A Draft** | Assemble complete review pack: tailored CV, cover letter, quote-verified form answers, checklist, deadline, `.ics` | `Opportunity`, approved docs, `question_memory` | `ApplicationPack` (ready-for-human-review bundle) | `app::prepare`, `docgen::cover_qa`, `storage::tracker` | Local workspace write only; **NO browser submit / NO email send** | Missing required question marked `needs_user_input` (never guessed!) | **MANDATORY** — user submits externally & confirms status | 100% human-in-the-loop compliance; zero guessed form answers |
| **9. Interview Intelligence** | **LLM Synthesis Agent** + Deterministic Archive Loader | Generate stage-specific prep packs, technical/domain/behavioral question banks, mock interview rubric & feedback grounded in story bank | `ApplicationPack`, `CompanyBrief`, interview stage, verified stories | `InterviewPrepPack` + mock scoring rubric + story provenance flags | `storage`, `docgen::provenance`, `ai` | Local read/write under application archive | Flags unmarked story-bank metrics as `derived-unverified` | User verifies stories before rehearsal | Question relevance; 0 fabricated candidate stories |
| **10. Career Development** | **Hybrid** (Deterministic gap aggregation + LLM roadmap) | Aggregate missing/weak skills across *high-interest target roles*, propose learning roadmap & portfolio projects | Target postings, `MasterCareerProfile`, applications | `SkillGapReport` + prioritized learning roadmap + project specs | `storage::analytics`, `intelligence::matcher`, optional `ai` | Read-only local DB + draft report output | Low sample size (<5 roles) explicitly displays confidence warning | None (advisory) | Gap counts match SQL ground truth 100%; actionable milestones |
| **11. Application Analytics** | **Deterministic Tool** *(optional LLM narrative summary)* | Funnel metrics, response latency, conversion by source/CV version/role track, rejection pattern breakdown | `applications` + `application_events` + `evaluations` | `AnalyticsReport` (JSON + charts data + optional narrative) | `storage::tracker`, optional `ai` | Read-only local DB | Suppresses misleading % claims when `n < 5` | None (read-only) | Exact arithmetic parity with SQLite ledger; zero telemetry |

---

## 3. Reusable Skill System Design

Skills package reusable *domain procedure + prompt guidance + output schema* cleanly across every supported AI coding harness.

### 3.1 Anatomy of a Canonical Skill (`skills/core/<name>/`)

```text
skills/core/<skill-name>/
├── SKILL.md           # Compact frontmatter + step-by-step procedure (<12 KB target, <20 KB hard CI cap)
├── schema.json        # Expected structured input/output contract (linked to contracts/)
├── references/        # Optional progressive-disclosure deep guides (loaded ONLY when needed)
└── evals/             # Golden test cases & adversarial prompt checks
```

### 3.2 `SKILL.md` Frontmatter Contract
```yaml
---
name: evaluate-opportunity
version: 2.0.0
description: Explainable eligibility & fit evaluation using deterministic scoring + quoted evidence.
execution: hybrid
mcp_tools: [opportunity_detail, evaluate_opportunity, guard_text]
untrusted_input: true
requires_approval: false
max_context_tokens: 4000
---
```

### 3.3 Key Properties
- **Single source of truth:** Canonical `skills/core/` files are never hand-duplicated. Runtime folders (`.agents/skills/`, `.claude/`, `.opencode/`, `.codex/`, `.factory/`, `.antigravitycli/`) are **thin pointers or CI-verified generated sync artifacts** (`install-skills`).
- **Progressive disclosure:** Agents load compact `SKILL.md` first and pull `references/` only when a specific edge case arises — keeping typical evaluation prompts **<25% of `career-ops` `oferta.md` (`99.6 KB`)**.
- **Versioned & regression-tested:** `lint_skills.py` checks frontmatter schema, size budgets, broken references, and **mandatory untrusted-content policy markers across ALL skills and locales** (closing `career-ops`'s locale gap).
- **Composable, not tangled:** Skills call **deterministic MCP/CLI tools** rather than instructing the LLM to re-implement sorting, scoring arithmetic, or file mutations in prose.

---

## 4. Cross-Harness Compatibility & Standalone Mode

| Environment | Discovery / Entry | Tool Access | Sub-agent / Skill Experience |
|---|---|---|---|
| **Standalone (No AI harness)** | Native CLI (`<brand>`), TUI (`ratatui`), P3 Web UI | In-process Rust `app` crate | Complete offline workflow — zero coding agent required |
| **Claude Code** | `CLAUDE.md` → `AGENTS.md` + `.claude/` thin pointers | Native `applyos-rs mcp` (stdio) | Slim skills + read-only reviewer descriptors |
| **Codex CLI** | `AGENTS.md` + `.codex/agents/*.toml` | Native MCP | Identical canonical skills & tool contracts |
| **OpenCode** | `AGENTS.md` + `opencode.json` + `.opencode/` | Native MCP | Symmetric narrow permission allowlists |
| **Google Antigravity** | `AGENTS.md` + `GEMINI.md` + `.antigravitycli/` | Native MCP (`.agents/mcp.json`) | Auto-discovers portable `SKILL.md` hub |
| **Factory Droid (`droid`)** | `AGENTS.md` + `.factory/droids/*.md` | Native MCP | Read-only droids + portable skills |
| **Any MCP-capable Host** | Standard MCP `stdio` server | JSON-RPC 2.0 `tools/list` + `tools/call` | Self-describing JSON Schemas & safe error codes |

---

## 5. MCP Server Specification (`crates/mcp`)

Current `v2` (`crates/cli/src/mcp.rs`) now exposes **9 read-only/pure tools** (`doctor`, `rank`, `detail` w/ untrusted-content & integrity metadata, `tracker_list`, `upskill`, `interview_prep`, `guard`, `provenance`, `deadlines`). Target `crates/mcp` expands this with typed approval-gated staged write tools:

> **Harness-only AI policy:** Reasoning runs strictly through your existing coding agent (**OpenCode** incl. free options, **Claude Code**, **Codex CLI**, **Antigravity CLI**, **Factory Droid**, or any MCP host) — zero paid API keys inside the repo and no weak small local Ollama models.

| Tier | Tool Name | Access | Notes |
|---|---|---|---|
| **Read (Safe)** | `doctor`, `opportunities_search`, `opportunity_detail`, `opportunity_evaluate`, `deadlines_list`, `tracker_list`, `analytics_summary`, `profile_summary`, `skill_gaps`, `interview_prep_context` | Read-only | Returns compact, provenance-annotated JSON; strips raw secrets/PII if configured |
| **Trust / Check (Pure)** | `guard_text`, `check_provenance`, `verify_fact_diff`, `check_pdf_ats` | Pure local | Deterministic zero-LLM safety checks callable by any agent |
| **Staged Write (Approval-Gated)** | `propose_profile_update`, `save_draft_application`, `log_application_event`, `export_ics` | Scoped local write | Never mutates Master Profile directly (`propose_*` creates a staged proposal awaiting explicit user approval); never submits applications or sends emails |

**Security rule for MCP:** All external text returned inside MCP tool responses is wrapped in explicit untrusted-data metadata (`"untrusted": true`, `"security_findings": [...]`). No MCP tool accepts arbitrary shell commands or performs unpinned HTTP requests.

---

## 6. Budget, Context & Approval Guardrails

1. **Zero in-app billing & API keys:** No paid provider SDKs or key storage live inside the CLI binary — every reasoning call runs inside the user's chosen coding harness.
2. **Offline-first fallback:** When no provider is configured or budget is exhausted, workflows degrade gracefully to deterministic outputs (`OfflineProvider`) instead of crashing.
3. **Hard Approval Tokens:** High-impact actions (`commit_profile_proposal`, `mark_application_submitted`) require a typed user-confirmation token generated by the interactive CLI/TUI/Web UI — never satisfiable silently by an LLM tool call.
