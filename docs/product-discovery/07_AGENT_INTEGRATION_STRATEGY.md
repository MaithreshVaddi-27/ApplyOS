# 07 — Agent Integration Strategy

## Principle (decided)

ApplyOS must remain **independently usable without any coding agent** (guided CLI), and
agents are an accelerant (judgment, drafting, review), never a runtime dependency of the
deterministic core. Smallest useful surface wins.

## Integration layers (all exist; keep, don't multiply)

| Layer | Surface | Notes |
|---|---|---|
| CLI contract | `applyos-rs <cmd> --format json` (+ TS frozen reference) | One vocabulary: doctor/scrape/rank/detail/apply/tracker/report/contract/mcp. Exit codes + stderr JSON errors |
| MCP | Rust stdio server, 6 tools (doctor, rank, detail, tracker_list, upskill, interview_prep) | Local-only; add tools only for P0/P1 ops (e.g. verify/liveness) behind same write-gates |
| Specs | `.claude/commands/*.md` via thin adapters (OpenCode/Claude Code/Codex/Antigravity/Droid/FreeBuff/ZCode) | Invariant: adapters never copy workflow text (test-enforced) |
| Portal skills | `.agents/skills/<portal>-search` contract | Frozen surface in v1 |

## Approval & safety gates (non-negotiable)

Writes that mutate tracker/profile require the spec's approval step; guidance never sends
email/submits (decided). Postings = untrusted data: integrity gate first, no instructions
followed, no body links fetched. MCP tools follow same gates as CLI — no tool may bypass
a gate the CLI enforces (precedent: OfferOS "gates live in tools, not prompt" — adopt pattern).

## What NOT to build

REST/HTTP server, hosted sync, plugin marketplace, per-runtime workflow forks, LLM client
in engines (decided: agent supplies judgment). If a future dashboard lands, it consumes
`snapshot`/CLI JSON — it must not become a second write path (precedent Q10).

## Agent-readable contract

`applyos contract` publishes field shapes; `AGENTS.md` routing table is the entry point;
`docs/developer/agent-facing.md` documents bindings. Keep these generated/checked, not hand-drifted.
