# ApplyOS v2 — Folder Structure & Multi-Agent Compatibility

ApplyOS v2 preserves the clean workspace boundaries of v1.0.0 while organizing v2 documentation under `docs/v2/` and keeping zero flat-root script sprawl.

## Top-Level Layout

```text
ApplyOS/
├── applyos-rs/                # PRIMARY low-RAM native Rust workspace (single binary)
│   ├── Cargo.toml             # Workspace manifest (core, ai, providers, docgen, tui, cli)
│   └── crates/
│       ├── core/              # Scoring, 9 gates, SSRF security, integrity, provenance, PII, deadlines/ICS, SQLite+FTS5
│       ├── ai/                # Harness-only status/detection (`opencode`, `claude-code`, `codex`, `antigravity`, `droid`), untrusted-text fencing, JSON parse
│       ├── providers/         # Concurrent ATS/board ingestion, robots.txt gate, per-hop DNS-pinned redirects, liveness
│       ├── docgen/            # LaTeX CV/resume/cover generation + ATS check + contentSha256 provenance
│       ├── tui/               # Optional native ratatui terminal UI
│       └── cli/               # `applyos-rs` CLI + guided setup wizard + MCP stdio server + skill installer
├── applyos/                   # Canonical TypeScript/Bun reference workspace & parity corpus
├── framework/                 # Canonical scoring.json, contract.json, seen_store.schema.json
├── templates/                 # ATS-safe LaTeX templates
├── tools/                     # Python CI verification, spec parity, and security guards
├── docs/
│   ├── strategy/              # Product vision, Candimark naming audit, competitive analysis
│   ├── architecture/          # System architecture, repo structure, tech stack, agent/skill design
│   ├── quality/               # Accuracy/evaluation, security & privacy architecture
│   ├── roadmap/               # P0–P4 implementation roadmap
│   ├── v2/                    # ApplyOS v2 ADRs, parity matrix, security, licensing, benchmarks
│   └── archive/v1-history/    # Archived v1 phases, audits, and release history
├── input/                     # User-provided resumes, diplomas, postings (gitignored)
├── output/                    # Generated CVs, packs, reports, archives (gitignored)
├── workspace/                 # Local canonical state (seen_jobs.json, tracker CSV) (gitignored)
├── AGENTS.md                  # Canonical instructions for ALL coding-agent harnesses
├── CLAUDE.md                  # Claude Code entry wrapper
├── GEMINI.md                  # Antigravity / Gemini CLI thin pointer (no duplicate loading)
├── opencode.json              # OpenCode configuration
├── .agents/
│   ├── mcp.json               # MCP stdio server entry (`applyos-rs mcp`)
│   └── skills/                # Open Agent Skills hub (portable across runtimes)
├── .claude/                   # Claude Code commands, skills, read-only agents
├── .opencode/                 # OpenCode thin adapters
├── .antigravitycli/           # Antigravity CLI thin adapter
├── .codex/                    # Codex CLI agent mirrors
└── .factory/                  # Factory Droid thin adapters
```

## Supported Agent Harnesses

Every harness consumes the **same canonical rules and specs** (`AGENTS.md` + `.agents/skills/` + `applyos-rs mcp`) with zero prompt duplication:

| Harness | Entry / Adapter | MCP Support |
|---|---|---|
| **Claude Code** | `CLAUDE.md` + `.claude/` | `.agents/mcp.json` |
| **OpenCode** | `opencode.json` + `.opencode/` | `.agents/mcp.json` |
| **Antigravity CLI** | `AGENTS.md` + `GEMINI.md` + `.antigravitycli/` | `.agents/mcp.json` |
| **Codex CLI** | `AGENTS.md` + `.codex/` | `.agents/mcp.json` |
| **Factory Droid** | `AGENTS.md` + `.factory/` | `.agents/mcp.json` |
| **Any Agent Skills / MCP host** | `AGENTS.md` + `.agents/skills/` | `applyos-rs mcp` (JSON-RPC 2.0 stdio) |
| **Standalone (no agent)** | `applyos-rs` CLI & TUI | Not required |
