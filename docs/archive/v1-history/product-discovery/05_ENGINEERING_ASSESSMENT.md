# 05 — Engineering Assessment

## Architecture today (verified)

Specs (canonical prose) + adapters (thin pointers, test-enforced) + TS engine + Rust binary +
Python tools, all reading `framework/scoring.json`. Providers: one SDK impl per board, two
thin surfaces (portal CLI, engine). State: `seen_jobs.json` (schema-versioned, atomic writes,
compaction dry-run), tracker CSV (byte-preserving writer), `question_memory.jsonl`, Rust
SQLite/FTS5 for `--project` workspaces. Docs: `docs/PROJECT_BLUEPRINT.md`, ADRs 0001–0012.

## Strengths to preserve (do not rewrite)

- Parity harness (`spec_parity.py`, empty manifest, ratchet both ways) — rare and valuable.
- Provider contract + offline contract tests per board; SSRF/robots/fetch hardening in core.
- Eval corpus labelled before code, CI tolerance gate.
- Privacy guards mechanical (`security_guards.py`: allowlists, gitignore negation review).
- Document manifest + PDF text-layer cross-check; LaTeX CI on two TeX legs.

## Debt / risks (ranked)

1. **Triple implementation cost.** Spec+TS+Rust (+Python reader). H3 parity packets done;
   decision taken: Rust core, freeze TS (`10_DECISION_LOG.md`). Remaining risk: TS-only
   surfaces (parts of docgen/evals) need explicit port-or-retire inventory before freeze bites.
2. **Judgment dependency.** 45–55% of score weight needs agent JSON. Guided mode must label,
   not hide, unevaluated dimensions. No LLM in engines (decided) — keep it that way.
3. **Install surface.** 4 toolchains (Rust/Bun/Python/LaTeX). Binary-first (Rust) + optional
   LaTeX fallback pack is the mitigation; Bun/Python remain contributor requirements only.
4. **State sprawl.** Files (JSON/CSV/JSONL) + SQLite project mode. Acceptable at single-user
   scale; do not add another store. `.agents/` (385M incl. node_modules) and `applyos-rs/`
   target (2.4G) are checkout-weight issues, not runtime issues — gitignore already covers.
5. **Portal fragility.** Naukri bot-gated; several boards' filters are client-side or
   endpoint-quirky (documented migrations in `OPEN_QUESTIONS Q5`). Freeze surface (decided).
6. **Salary path unfinished** (`PARTIAL`, no data file) — P1 completion or honest downgrade.

## Security posture

Postings treated as untrusted (integrity gate, no instruction following, no body-link fetch);
SSRF host guards on detail commands; MCP stdio local-only; permission allowlists pinned
across `.claude/settings.json`/`opencode.json` by CI parity. No auth surface exists —
keep it that way (no server, no port) unless dashboard decision revisits.

## What NOT to do

No rewrite of working parity/provider/docgen machinery; no new database/service/agent
runtime; no REST server "for future UI". Consolidation = freeze + port selectively, not big-bang.
