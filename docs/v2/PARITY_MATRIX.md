# ApplyOS v2 — Source-to-Target Feature Parity & Prioritization Matrix

Source reference: `career-ops-hq/career-ops` (`main` @ `2390aea0`, MIT).  
Target base: `MaithreshVaddi-27/ApplyOS` (`main` @ `984078a7`, v1.0.0, MIT).

| Capability | ApplyOS v1.0.0 | career-ops | v2 Outcome | Priority |
|---|---|---|---|---|
| 9-gate + 4-dim scoring (4-carrier parity) | Built (spec/Python/TS/Rust) | Model-judged A–H | **Preserved** in `applyos-core` | P0 |
| SSRF per-hop DNS-gated IP-pinned redirects | Built (`security.rs`) | `egress-pin.mjs` | **Preserved** in `applyos-core` + `applyos-providers` | P0 |
| Posting integrity / prompt-injection guard | `integrity.rs` (ZW, HTML, style, phrases) | `posting-guard.mjs` | **Upgraded** with bidi controls, fake role delimiters, mixed-script confusables, extra phrases + `applyos-rs guard` | P0 |
| Claim provenance tracking | Quote-verified answer pack | `story-provenance-check.mjs` | **Implemented** `crates/core/src/provenance.rs` + `applyos-rs provenance` | P0 |
| Human-in-the-loop submit gate | Never submits | Never submits | **Preserved** invariant | P0 |
| MIT attribution | `ai-job-search` + `mikkelkrogsholm/skills` | `Santiago Fernández de Valderrama` | **Updated** `NOTICE` | P0 |
| Multi-agent harness compatibility | `.claude/`, `.opencode/`, `.codex/`, `.factory/`, `.agents/` | `.claude/`, `.antigravitycli/`, `GEMINI.md` | **Added** `.antigravitycli/README.md` + `GEMINI.md` thin pointer | P1 |
| AI layer (zero-key harness-only) | Agent harness / manual JSON only | `gemini`/`ollama`/`openai` `.mjs` scripts | **Implemented** lean `crates/ai` (harness detection, case-insensitive fence, JSON parse) + **MCP (`9` tools + `initialize` instructions)** — zero API keys, no weak small local Ollama models | P1 |
| Local PII scrub / restore | Gitignore guards only | `pii-workspace.mjs` | **Implemented** collision-free `crates/core/src/pii.rs` + `applyos-rs pii` (never mutates CV in place) | P2 |
| Deadlines & RFC-5545 `.ics` export | Deadline field in JSON | `closing-soon.mjs`, `ics-interview.mjs` | **Implemented** unified SQLite (`tracker` + `postings`) `collect_deadline_rows` + `applyos-rs deadlines` + `applyos_deadlines` MCP + `applyos-rs ics` | P2 |
| Next.js `web/` alpha UI | Offline HTML report + Rust TUI | 1,135 files | **Skipped** (keeps RAM & install footprint tiny) | SKIP |
| Go `dashboard/` TUI | Native Rust `ratatui` TUI | 145 files | **Skipped** (eliminates duplicate runtime) | SKIP |
| 204 flat root `.mjs` scripts | Clean modular workspaces | 11 MB root | **Skipped** (zero sprawl) | SKIP |
