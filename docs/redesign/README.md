# Redesign — architecture & agent ecosystem (2026-12-26)

Branch `redesign/architecture-agent-ecosystem` (created from `v2` @ `311dfee`;
`v2` unchanged). This pack is the evidence-backed audit and proposal from the
2026-12-26 mission. **No code restructuring or rename has been applied yet** —
major implementation waits for approval of §"Decision needed" in
[ARCHITECTURE-AND-MIGRATION.md](ARCHITECTURE-AND-MIGRATION.md).

| Mission deliverable | Where it lives |
|---|---|
| 1. Complete repository audit | [AUDIT-2026-12-26.md](AUDIT-2026-12-26.md) |
| 2. Competitor & technology research | [NAMING-AND-RESEARCH.md](NAMING-AND-RESEARCH.md) §1–2; full prior audit: [`docs/strategy/COMPETITIVE-ANALYSIS.md`](../strategy/COMPETITIVE-ANALYSIS.md) (2026-12-20, source-level) |
| 3. Proposed architecture & folder tree | [ARCHITECTURE-AND-MIGRATION.md](ARCHITECTURE-AND-MIGRATION.md) §1–3 |
| 4. Product roadmap & priorities | [ARCHITECTURE-AND-MIGRATION.md](ARCHITECTURE-AND-MIGRATION.md) §5 |
| 5. Naming evaluation (≥10, incl. Vettora) | [NAMING-AND-RESEARCH.md](NAMING-AND-RESEARCH.md) §3 |
| 6. Migration plan & ADRs | [ARCHITECTURE-AND-MIGRATION.md](ARCHITECTURE-AND-MIGRATION.md) §4, §6 (proposed ADR-0014/0015; existing ADR-0001…0013 in [`docs/architecture/adr/`](../architecture/adr/README.md)) |
| 7. Agent compatibility matrix | [ARCHITECTURE-AND-MIGRATION.md](ARCHITECTURE-AND-MIGRATION.md) §3 |
| 8. Implementation & test results | [AUDIT-2026-12-26.md](AUDIT-2026-12-26.md) §6 (baseline, executed) |

Ponytail note: most restructuring this mission asks for (Rust crates, thin
adapters, scoring parity, Candimark audit) already landed in `v2` commits
`524a22f`…`311dfee`. This pack consolidates and verifies it instead of
re-doing it — a second rewrite would be the expensive, risky option.
