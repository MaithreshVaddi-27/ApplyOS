# Agent Ecosystem — Portable Skills, MCP & Multi-Harness Support

**Date:** 2026-12-26  
**Branch:** `redesign/architecture-agent-ecosystem`  
**Status:** Proposal — awaiting explicit approval before modifying skills or harness configs  
**Standards Verified (2026-12-26):** [agentskills.io/specification](https://agentskills.io/specification) · [MCP Specification (`2025-11-25` / `2026-07-28`)](https://modelcontextprotocol.io/)

---

## 1. Verified Installed Environment (2026-12-26)

### 1.1 CLI Harnesses & Runtimes Found on This Machine
| Binary / Harness | Status | Version | Project Adapter Present? |
|---|---|---|---|
| `claude` (Claude Code CLI) | **[FACT] Installed** | `2.1.352` | `.claude/` (commands, skills mirror, agents, `settings.json`), `CLAUDE.md` — **no root `.mcp.json`** |
| `codex` (OpenAI Codex CLI) | **[FACT] Installed** | `0.180.0` | `.codex/agents/` (3 TOML) — reads `.agents/skills/` |
| `opencode` (OpenCode CLI) | **[FACT] Installed** | installed | `.opencode/{agent,command}/`, `opencode.json` (**permissions only — no `mcp` entry**) |
| `agy` (Google Antigravity) | **[FACT] Installed** | `1.6.4` | `.antigravitycli/README.md`, `GEMINI.md` thin pointer — reads `.agents/skills/` |
| `droid` (Factory Droid) | **[FACT] Not installed** | — | `.factory/droids/` (3 files) — reads `AGENTS.md` + `.agents/skills/` |
| `applyos` / `applyos-rs` | **[FACT] Not on `$PATH`** | built in `applyos-rs/target/` | `.agents/mcp.json` calls bare `applyos-rs mcp` — **fails if not installed on `$PATH`** |
| `bun` / `cargo` / `python3` | **[FACT] Installed** | `1.4.5` / `1.100.1` / `3.13.18` | `PyYAML` missing locally (`tools/lint_skills.py` cannot run locally) |

### 1.2 Global vs. Project Reuse Inventory (Avoid Duplication)
- **[FACT] Project canonical hub:** `.agents/skills/` (**45 directories**):
  - **13** zero-dep portal-search CLIs (`arbeitnow`, `careers`, `cutshort`, `freehire`, `internshala`, `linkedin`, `naukri`, `remoteok`, `remotive`, `unstop`, `wayup`, `wellfound`, `weworkremotely`).
  - **19** methodology skills (byte-mirrored into `.claude/skills/`, incl. 3 untracked: `application-followup`, `career-switcher-map`, `non-swe-cv-check`; `tests/test_skill_mirrors.py` passes).
  - **12** `source-command-*` thin wrappers.
  - **1** non-skill code directory: `cli-shared` (no `SKILL.md` — keep out of skill indexes).
  - *(Note: `job-scraper` is counted inside the 19 methodology skills above.)*
- **[FACT] Global skill libraries:** `~/.gemini/config/skills/` contains **310** skills (personal machine installs). `~/.agents/skills`, `~/.config/opencode/skills`, `~/.claude/skills`, `~/.codex/skills` were not present/accessible in the sandboxed check.
- **[REC] Policy:** **Never vendor global skills into the repo.** Keep ApplyOS skills self-contained under `.agents/skills/` so clones are reproducible and avoid ID collisions across harnesses.
- **[FACT] Home MCP configs checked:** `~/.claude.json`, `~/.codex/config.toml`, `~/.config/opencode/opencode.json`, `~/.gemini/antigravity-cli/settings.json` were missing/not accessible in the sandboxed check. **Zero repo-managed MCP registrations exist in root `.mcp.json` or `opencode.json`.**

---

## 2. Verified `agentskills.io` Conformance Audit (All 45 Dirs)

Executed directly against every `.agents/skills/*/SKILL.md` on 2026-12-26:

| Finding | Exact Evidence | Impact | Priority |
|---|---|---|---|
| **F-SK1: `job-scraper` name mismatch** | `name: scrape` ≠ directory `job-scraper` | Violates `agentskills.io` ("`name` MUST match parent directory"). Claude derives `/scrape` from `name`; OpenCode derives path ID `job-scraper` — divergent invocation! | **P1** |
| **F-SK2: `job-scraper` exceeds Antigravity preload cap** | **349 lines / 29,100 bytes** (> 24 KB Antigravity preloaded-body limit) | Silent body truncation on load in Antigravity. | **P1** |
| **F-SK3: `allowed-tools` in 24 skills** | Experimental, Claude-Code-specific YAML field present in 24/44 `SKILL.md` files (13 portal CLIs + 11 methodology skills incl. `job-scraper`, `upskill`, `posting-guard`, etc.) | Harnesses outside Claude Code ignore or warn on experimental `allowed-tools`. Needs explicit portability check per harness. | **P1** |
| **F-SK4: `cli-shared` lives inside `.agents/skills/`** | No `SKILL.md` (shared TS helper code) | Naive skill scanners log a broken skill warning. Move/document exclusion in `lint_skills.py` & `skills-ref` ignores. | **P2** |
| **F-SK5: Local validator gap** | `tools/lint_skills.py` fails with `PyYAML` missing; `skills-ref` not installed locally | Contributors cannot validate frontmatter offline before pushing to CI. | **P1** |

*(All other 43 `SKILL.md` files passed: `name` matches directory, `description` present and ≤1024 chars, body ≤500 lines and ≤24 KB!)*

---

## 3. First-Class Harness Compatibility Matrix

| Surface | OpenCode | Claude Code (`2.1.352`) | Codex (`0.180.0`) | Antigravity (`1.6.4`) | Factory Droid |
|---|---|---|---|---|---|
| **Entry instructions** | `AGENTS.md` + `opencode.json` | `CLAUDE.md` + `AGENTS.md` | `AGENTS.md` | `AGENTS.md` + `GEMINI.md` | `AGENTS.md` |
| **Canonical skills path** | `.agents/skills/` (compat) | `.claude/skills/` (mirror) | `.agents/skills/` | `.agents/skills/` (default) | `.agents/skills/` |
| **Invocation** | `@skill-id` / skill tool | `/skill-name` + auto | `$skill` explicit (2% budget, name-only list) | `/skill-name` + auto | host-defined |
| **Subagents** | `.opencode/agent/*.md` | `.claude/agents/*.md` | `.codex/agents/*.toml` | native subagents | `.factory/droids/*.md` |
| **MCP registration** | **MISSING** in `opencode.json` | **MISSING** root `.mcp.json` | manual / plugin config | `.agents/mcp.json` | `.agents/mcp.json` |
| **Action needed** | Add `mcp` block in `opencode.json`; align `job-scraper` | Add root `.mcp.json`; decide `/scrape` alias | Document explicit `$skill` routing in `AGENTS.md` | Trim `job-scraper/SKILL.md` <24 KB (`references/`) | Keep thin `.factory/droids/` |

---

## 4. MCP Server Evolution (`applyos-rs mcp`)

- **[FACT] Current state (`applyos-rs/crates/cli/src/mcp.rs`):** 9 stdio JSON-RPC tools (`applyos_doctor`, `applyos_rank`, `applyos_detail`, `applyos_tracker_list`, `applyos_upskill`, `applyos_interview_prep`, `applyos_guard`, `applyos_provenance`, `applyos_deadlines`). Hardcodes `"protocolVersion": "2024-11-05"`. **Zero `annotations`** (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`, `title`) on any tool.
- **[FACT] Spec reality (2026-12-26):**
  - `2025-11-25` (stable stdio + annotations + capability negotiation).
  - **`2026-07-28`** (latest: stateless core, no `initialize` handshake/session ID, `server/discover`, `ttlMs`/`cacheScope`, `Mcp-Method`/`Mcp-Name`/`MCP-Protocol-Version` headers, JSON Schema 2020-12, `x-mcp-header`).
- **[REC] Two-phase upgrade (zero new server, zero new crates):**
  1. **P0:** Negotiate `2025-11-25` (echo supported client version), add `title` + `annotations` (`readOnlyHint: true`, `destructiveHint: false`, `idempotentHint: true`, `openWorldHint: false`) on all 9 read/pure tools, and add thin `.mcp.json` + `opencode.json` `mcp` entry pointing to `applyos-rs mcp`. Document `$HOME/.cargo/bin` or release install path so `applyos-rs` resolves cleanly.
  2. **P1:** Add `ttlMs`/`cacheScope` hints + stateless request dispatcher adapter compatible with `2026-07-28` while preserving stdio backwards compatibility.
  - **Security note:** Per MCP `2026-07-28`, tool annotations are *hints*, never standalone authorization; keep server-side read-only invariants and `initialize`/response safety `instructions` marking external postings as untrusted data.

---

## 5. Independent Review Status & Ready-to-Run Handoff Prompts

During this session, two built-in `research` subagents were launched for independent reviews (`Independent Architecture Reviewer` and `Agent Ecosystem Auditor`), but both failed immediately due to a **transient DNS/network error** (`dial tcp: lookup daily-cloudcode-pa.googleapis.com: no such host`). Their core file/line/metric checks were executed directly in-session instead.

To obtain **cross-harness independent sign-off** before approving implementation, run either prompt below directly in `claude`, `codex`, or `opencode`:

### Handoff Prompt A — Claude Code / Codex Architecture Critique
```text
You are reviewing the ApplyOS redesign proposal on branch redesign/architecture-agent-ecosystem (read-only — do NOT edit files).
Read:
- docs/architecture/adr/0016-rust-canonical-engine-convergence.md
- docs/redesign/ARCHITECTURE_PROPOSAL.md
- docs/redesign/PRODUCT_RESEARCH.md
- applyos-rs/crates/cli/src/mcp.rs
- framework/scoring.json
Verify independently:
1. Is the deletion gate for TS units sufficient given applyos/ has 929 passing tests vs Rust's 82 #[test]?
2. Which single state migration step (SQLite WAL/FTS5 vs seen_jobs.json) has the lowest regression risk?
3. Are there any hidden edge cases in MCP 2025-11-25 negotiation + 2026-07-28 readiness for stdio-local tools?
Return a bulleted critique separating blockers, disagreements, and recommended edits to docs/redesign/.
```

### Handoff Prompt B — OpenCode / Antigravity Skill Portability Check
```text
Audit .agents/skills/ (read-only) for portability across OpenCode, Claude Code, Codex 0.180, and Antigravity 1.6.4.
Verify:
1. Should job-scraper be renamed to scrape or keep folder job-scraper with name: job-scraper (breaking /scrape vs OpenCode path ID)?
2. Does moving deep content out of job-scraper/SKILL.md (29,100B) into references/ break any existing tests in tests/test_skill_mirrors.py or tools/spec_parity.py?
3. Should experimental allowed-tools remain in SKILL.md frontmatter or move behind thin harness adapters?
Return a concise decision table.
```
