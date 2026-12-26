# Redesign — architecture & agent ecosystem (2026-12-26)

Branch `redesign/architecture-agent-ecosystem` (**HEAD `91c96d5`**; created from
`v2` @ `311dfee`, `v2` unchanged). This pack is the evidence-backed audit,
competitive analysis, architecture reassessment, and roadmap updated after the
`5925a8b`…`91c96d5` P0 & **Koorpu** brand commits. **Research/planning stop
gate active:** no further code edits, migrations, schema changes, or deletions
will run until the checklist in
[IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) §4 is approved.

| Deliverable | Canonical doc |
|---|---|
| Current-state audit & HEAD `91c96d5` delta | [AUDIT-2026-12-26.md](AUDIT-2026-12-26.md) |
| Competitor comparison & differentiation | [COMPETITOR_ANALYSIS.md](COMPETITOR_ANALYSIS.md) · [PRODUCT_RESEARCH.md](PRODUCT_RESEARCH.md) |
| Naming evaluation (Koorpu selected; Vettora rejected) | [NAMING-AND-RESEARCH.md](NAMING-AND-RESEARCH.md) |
| Target architecture, ADR-0016 re-evaluation & folder tree | [ARCHITECTURE_PROPOSAL.md](ARCHITECTURE_PROPOSAL.md) · [RUST-TS-PYTHON-DECISION.md](RUST-TS-PYTHON-DECISION.md) |
| Agent ecosystem, MCP & multi-harness matrix | [AGENT_ECOSYSTEM.md](AGENT_ECOSYSTEM.md) |
| Prioritised P0/P1/P2 roadmap | [PRODUCT_ROADMAP.md](PRODUCT_ROADMAP.md) |
| Implementation sequence, risks & approval checklist | [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) |
| Prior historical snapshots (preserved) | [ARCHITECTURE-AND-MIGRATION.md](ARCHITECTURE-AND-MIGRATION.md) · [P0-2-FINDINGS.md](P0-2-FINDINGS.md) |

**Headline verdict (HEAD `91c96d5`):** Option B / **ADR-0016** (Rust canonical
engine convergence) remains the right direction, with a **929-test TS deletion
gate** (not 663). Major P0 items (MCP `2025-11-25` + annotations, `job-scraper`
`<24 KB`, `EligibilityRecord`, `analytics.rs`, `working_languages`, Koorpu
rename) are already committed, **but the `applyos/` → `koorpu/` rename left
broken paths** in CI, bootstrap scripts, `boards.rs`, `enterprise.rs`,
`main.rs`, and `skills.rs`, and two independent reviews uncovered targeted
MEDIUM security/wiring issues that must be fixed in P0 before retiring any TS
engine unit.
