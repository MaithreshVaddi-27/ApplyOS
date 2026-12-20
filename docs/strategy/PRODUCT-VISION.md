# Product Vision — Next-Generation AI Career Intelligence Platform

> **Status:** Proposal (paused at **APPROVAL** gate on branch `v2` @ `135d901`)  
> **Working Name:** ApplyOS `v2` foundation (permanent brand name pending selection and clearance — see [`BRAND-NAMING-AUDIT.md`](BRAND-NAMING-AUDIT.md))  
> **License:** MIT (preserving upstream attribution in [`../../NOTICE`](../../NOTICE))

---

## 1. Mission & Thesis

Job searching and career development are broken by **two opposite extremes**:

1. **Opaque "spray-and-pray" automation** (auto-apply bots, generic LLM bullet rewriters, keyword-percentage score traps) that flood employers with low-signal applications, fabricate candidate claims, and burn user trust.
2. **Heavyweight, fragmented DIY tooling** (200+ flat scripts, mandatory Chromium/Node stacks, 100 KB agent prompts, paid multi-tier SaaS lock-in, cloud storage of sensitive career history) that intimidates beginners and breaks silently across updates.

**Our mission:** Build a **local-first, open-source, factually rigorous AI career intelligence platform** that helps anyone — **students, freshers, career switchers, and experienced professionals across any discipline** — discover real opportunities, evaluate true fit with traceable evidence, craft verified career documents, manage applications calmly, and grow toward their next role.

**Core thesis:** *The winning product is not the one with the most agents, the biggest scraped database, or the fastest auto-apply bot. It is the one whose findings you can trust, whose documents never lie, whose interface respects beginners, and whose runtime works cleanly on a modest laptop without a mandatory cloud account.*

---

## 2. Strategic Positioning

| Dimension | ApplyOS `v1` Foundation | Current Market (`career-ops`, AIHawk, SaaS) | Target Next-Gen Platform |
|---|---|---|---|
| **Primary User** | Mostly technical / CLI-comfortable job seekers | Software engineers & Claude Code power users; SaaS paywalls | Students, freshers, career switchers & experienced professionals across domains |
| **Trust Model** | Grounded profile + 9 gates + MIT hygiene | Prompt rules, reactive regex fact-checking, opaque ATS % | Deterministic verification + 4-state claim provenance + fail-closed CV AST gates |
| **Runtime Footprint** | Rust core (`6.1 MB`) + TS/Bun + Python | Node + Playwright + Chromium + Go + Next.js (150–400+ MB) | Single native Rust core (`CLI`, `TUI`, `MCP`, optional localhost API) + thin accessible UI |
| **AI Dependency** | Optional (`applyos-ai` still incomplete) | Paid cloud API or specific coding CLI heavily assumed | Deterministic offline core + **harness-only AI (`OpenCode`, `Claude Code`, `Codex`, `Antigravity`, `Factory Droid` via MCP)** — zero API keys, zero in-app billing |
| **Submission Posture** | Human-in-the-loop | Mix of human-in-the-loop and high-risk auto-submit bots | Strictly human-approved — prepares everything, never submits or emails autonomously |
| **Harness Lock-in** | Thin-pointer multi-agent | Heavy Claude Code optimization; large mode prompts | Standalone product first; portable Agent Skills + typed MCP server second |

---

## 3. Audience & Domain Expansion

The `v1` / current `v2` scoring schema ([`../../framework/scoring.json`](../../framework/scoring.json)) still reflects early engineering-centric assumptions:
- The `language` gate is hardcoded as *"non-English working-language requirement → FAIL"*.
- Dimension 1 is named `"technical"` rather than domain-neutral role competencies.
- Regional gates (e.g., `stipend`, `bond`, `batch`) are heavily India-first, though multi-market support already exists.

The redesigned product treats **career stage, discipline, market, and working languages as first-class configurable profiles**:

| Persona | Core Needs | Opportunity Types Prioritized |
|---|---|---|
| **University Student** | Paid/credible internships, apprenticeships, campus drives, skill-gap clarity, first-CV guidance | Internships, co-ops, apprenticeships, research fellowships |
| **Fresher / New Graduate** | Entry-level filtering (no fake "0–2 yr" roles demanding 4 yrs), batch/eligibility checks, interview readiness | Graduate/trainee programmes, fresher & entry-level full-time |
| **Career Switcher** | Transferable-skill mapping, portfolio/project suggestions, honest gap analysis, narrative cover letters | Bridge roles, junior/associate transitions, apprenticeships |
| **Experienced Professional** | Compensation floors, remote/hybrid/onsite constraints, timezone overlap, notice-period flags, negotiation & outcome tracking | Mid, senior, staff, lead, advisory, global-remote roles |
| **Non-SWE Professionals** | Product, design, data, marketing, finance, operations, HR, legal, science, healthcare, engineering (non-software) | Domain-configured competency rubrics, customizable CV layouts & languages |

---

## 4. Five Unified Product Pillars

### Pillar 1 — Opportunity Discovery
- Unified ingestion across full-time, fresher, internship, apprenticeship, graduate/trainee, entry-level, and experienced listings.
- Remote, hybrid, and onsite support across global and country-specific markets.
- Direct public ATS APIs (Greenhouse, Lever, Ashby, Workday, SmartRecruiters, etc.), public job boards, company career pages, and opt-in community/plugin connectors.
- **No login-wall scraping, no CAPTCHA bypassing, no residential proxy farms.**

### Pillar 2 — Opportunity Intelligence
- Structured extraction and normalization preserving raw provenance (source URL, timestamp, extractor version, raw hash).
- Conservative, deterministic deduplication and cross-listing/repost detection (req ID, canonical URL, content fingerprint).
- Zero-token freshness and liveness verification before spending user attention or LLM tokens.
- Transparent eligibility & experience-level checking (work authorization, citizenship/residency, configurable working languages, graduation batch, required years vs. actual text).
- Evidence-backed match explanations pairing deterministic rubric scoring with quoted JD/profile spans and explicit `verified` / `inferred` / `unknown` confidence markers.
- Location, compensation, notice-period, bond, and timezone constraints clearly flagged (hard stop vs. warning flag).

### Pillar 3 — Career Profile
- Reusable, structured master career profile as the single source of truth for facts, skills, credentials, projects, metrics, and preferences.
- Document import (PDF, DOCX, Markdown, LinkedIn export, structured JSON) with **explicit human approval** before modifying profile facts.
- Multiple role/domain-specific CV and resume versions derived from the master profile without creating diverging fact silos.
- Full local ownership: versioned, exportable, diffable, and erasable.

### Pillar 4 — Application Preparation
- ATS-friendly resume generation with **post-render PDF text-layer validation** (catching broken fonts, ligatures, hidden text, and column-order failures — not just pre-render HTML checks).
- Job-specific resume tailoring constrained by a **fail-closed factual consistency gate** against the master profile.
- Evidence-grounded cover letters and quote-verified application-form answers (with reusable question memory).
- Unified application lifecycle tracker (saved → evaluated → drafting → ready → applied → screening → interview → offer/rejected/withdrawn), deadlines, RFC-5545 `.ics` calendar export, and calm follow-up reminders.
- Human-approved application assistance only — pre-fill/draft/copy support, never autonomous submission.

### Pillar 5 — Career Development
- Stage-specific interview preparation and structured mock interviews grounded in the archived posting, company research, and verified story bank.
- Company and role research with source citations and freshness timestamps.
- Technical, domain, and behavioral question banks.
- Skill-gap identification aggregated across *target postings you actually wanted*, producing prioritized learning roadmaps and portfolio/project recommendations.
- Rejection and application-outcome analytics (conversion funnel, response latency, which CV version/source/role family performs best — strictly local, no telemetry).

---

## 5. Non-Negotiable Product Principles

1. **Local-first & private by default.** Your CV, contact info, salary floors, notes, and application history live on your machine. Outbound AI calls are opt-in and non-destructively redacted.
2. **Truthfulness over persuasion.** Never fabricate metrics, titles, tools, degrees, or eligibility. Distinguish verified facts, inferred judgments, and unknowns visibly.
3. **Deterministic core, reasoning AI.** Use Rust code for parsing, canonicalization, deduplication, scoring arithmetic, SSRF checks, PDF verification, and state invariants. Use LLMs strictly for extraction, synthesis, tailoring language, and coaching.
4. **Human agency at every high-stakes boundary.** Profile mutations, external communications, and application submissions require explicit user approval.
5. **Standalone first, agent-friendly second.** Users without Claude Code, Codex, or OpenCode get a complete, cohesive product via CLI, TUI, and (P3) accessible web UI. Agent-harness users get small, composable skills and a typed MCP server.
6. **Calm, honest UX.** Guided onboarding, sensible defaults, progressive disclosure of advanced controls, keyboard navigation, and accessible contrast/semantics — zero dark patterns or AI-generated visual clutter.
7. **Radical maintainability.** Every subsystem earns its complexity. No flat-root sprawl, no duplicated business rules across CLI/Web/TUI, no bloated 100 KB prompt specs.

---

## 6. Explicit Anti-Goals (What We Will NOT Build)

- Autonomous mass-apply / "Easy Apply" bots or automated recruiter cold-email blasts.
- Login-gated scraping, session-cookie harvesting, or CAPTCHA/anti-bot circumvention.
- Cloud-mandatory accounts, telemetry phoning home, or monetized affiliate API-key lock-in.
- Proprietary/opaque "ATS match %" gamification designed to sell credits.
- Shipping huge multi-tens-of-MB raw company databases inside the core Git repository.
- Hardcoding a single AI vendor, coding assistant, programming language, or geography.

---

## 7. Measurable Success Criteria

| Category | Target Metric |
|---|---|
| **Discovery precision** | Word-boundary/structured filtering achieves zero false positives on classic substring traps (e.g., `"Rust"` vs `"Zero Trust"`); verified liveness before evaluation. |
| **Factual integrity** | 100% catch rate on synthetic hallucination mutation suite (fabricated numbers, tools, titles, dates). |
| **ATS PDF reliability** | ≥98% token round-trip recall on extracted text layer of final rendered PDFs; 100% rejection of image-only or scrambled-column fixtures. |
| **Security & privacy** | 100% detection across adversarial prompt-injection corpus (zero-width, bidi, homoglyphs, hidden CSS, role delimiters); zero in-place mutation of user CVs during PII redaction. |
| **Efficiency** | Core Rust binary <10 MB (current baseline: 6.1 MB); cold start <50 ms; peak memory <30 MB for core CLI operations; per-posting LLM prompt budget <25% of `career-ops` `oferta.md` (`99.6 KB`). |
| **Accessibility & UX** | New user completes setup → first ranked shortlist in ≤5 minutes offline; web UI (P3) meets WCAG 2.2 AA with full keyboard navigation. |
| **Maintainability** | Single source of truth for scoring/state/contracts; zero duplicated rule files between engine and UI; 3-OS CI green (`macOS`, `Linux`, `Windows`). |

---

## 8. Related Documents

- Brand discovery & naming shortlist: [`BRAND-NAMING-AUDIT.md`](BRAND-NAMING-AUDIT.md)
- Source-level competitive audit: [`COMPETITIVE-ANALYSIS.md`](COMPETITIVE-ANALYSIS.md)
- System architecture: [`../architecture/SYSTEM-ARCHITECTURE.md`](../architecture/SYSTEM-ARCHITECTURE.md)
- Repository restructuring plan: [`../architecture/REPOSITORY-STRUCTURE.md`](../architecture/REPOSITORY-STRUCTURE.md)
- Implementation roadmap: [`../roadmap/IMPLEMENTATION-ROADMAP.md`](../roadmap/IMPLEMENTATION-ROADMAP.md)
