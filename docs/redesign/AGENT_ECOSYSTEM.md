# Agent Ecosystem — Portable Skills, MCP & Multi-Harness Support

**Date:** 2026-12-26 (Updated @ HEAD `91c96d5`)  
**Branch:** `redesign/architecture-agent-ecosystem`  
**Status:** Verified read-only — awaiting explicit approval before further config/skill edits  
**Standards Verified (2026-12-26):** [agentskills.io/specification](https://agentskills.io/specification) · [MCP Specification (`2025-11-25` / `2026-07-28`)](https://modelcontextprotocol.io/)

---

## 1. Verified Installed Environment & Harness State (`91c96d5`)

### 1.1 CLI Harnesses & Project Adapters
| Harness | Default Role | Project Adapter Present? | MCP Config Present? |
|---|---|---|---|
| **OpenCode** | **Default recommended** (`AGENTS.md`, `opencode.json`) | `.opencode/{agent,command}/`, `opencode.json` | Yes (`opencode.json:4`, key still `"applyos"` → `["koorpu","mcp"]`) |
| **Claude Code** | First-class peer | `.claude/` (commands, 19 skill copies, agents, `settings.json`), `CLAUDE.md` | Yes (`.mcp.json:3`, key still `"applyos"` → `["koorpu","mcp"]`) |
| **Codex CLI** | First-class peer | `.codex/agents/` (3 TOML) — reads `.agents/skills/` | Manual / plugin config |
| **Google Antigravity** | First-class peer | `.antigravitycli/README.md`, `GEMINI.md` thin pointer — reads `.agents/skills/` | Yes (`.agents/mcp.json:3`, key still `"applyos"` → `["koorpu","mcp"]`) |
| **Factory Droid** | First-class peer | `.factory/droids/` (3 files) — reads `AGENTS.md` + `.agents/skills/` | Yes (`.agents/mcp.json:3`) |

*(Note: `koorpu` is defined as the sole `[[bin]]` target in `koorpu-rs/crates/cli/Cargo.toml:7-9` — no `applyos` binary alias exists, though several docs/tests still cite `applyos`. Ensure `koorpu` is installed on `$PATH`.)*

### 1.2 Reuse Policy (Project vs. Global)
- **Canonical hub:** `.agents/skills/` (**45 dirs** = 13 zero-dep portal-search CLIs + 19 methodology skills + 12 `source-command-*` thin wrappers + `cli-shared` code-only dir).
- **19 byte-identical copies** in `.claude/skills/` (`tests/test_skill_mirrors.py` passes; note: copies, not symlinks, so CI guard enforces parity).
- **Never vendor personal global skills** (e.g. `~/.gemini/config/skills/`). Keep Koorpu skills self-contained under `.agents/skills/` for reproducible clones and zero ID collisions.
- **No repo-bundled plugins needed:** keep plugins optional personal harness tooling; expose Koorpu cleanly through portable Agent Skills + `koorpu mcp`.

---

## 2. Verified `agentskills.io` Conformance Audit @ `91c96d5`

| Check | Result @ `91c96d5` | Priority |
|---|---|---|
| `name == parent dir` (44 `.agents/skills/` + 19 `.claude/skills/`) | **PASS** (0 mismatches; `job-scraper` fixed in `31c3397`) | Done |
| Body size `< 24 KB` (`24,576 B`) Antigravity preload cap | **PASS** (`job-scraper/SKILL.md` = **23,812 B**, ~764 B headroom; `references/details.md` = 3,600 B) | Done (watch headroom) |
| `allowed-tools` consistency | **OPEN (MEDIUM):** missing on 7 substantive skills (`application-form-filler`, `interview-prep-generator`, `job-description-analyzer`, `offer-comparison-analyzer`, `resume-tailor`, `salary-negotiation-prep`, `tech-resume-optimizer`) + 12 `source-command-*` wrappers | **P1** |
| `cli-shared/` non-skill dir inside `.agents/skills/` | **OPEN (LOW):** lacks `SKILL.md` (shared TS library); exclude cleanly in scanner configs / `lint_skills.py` | **P2** |
| Local `PyYAML` / `skills-ref` availability | **OPEN (LOW):** `lint_skills.py` cannot run locally without `PyYAML` installed | **P1** |

---

## 3. First-Class Harness Compatibility Matrix

| Surface | OpenCode (default) | Claude Code | Codex | Antigravity | Factory Droid |
|---|---|---|---|---|---|
| **Entry instructions** | `AGENTS.md` + `opencode.json` | `CLAUDE.md` + `AGENTS.md` | `AGENTS.md` | `AGENTS.md` + `GEMINI.md` | `AGENTS.md` |
| **Skills path** | `.agents/skills/` | `.claude/skills/` (copy mirror) | `.agents/skills/` | `.agents/skills/` | `.agents/skills/` |
| **Invocation** | `@skill-id` / skill tool | `/skill-name` + auto | `$skill` explicit (2% budget) | `/skill-name` + auto | host-defined |
| **Subagents** | `.opencode/agent/*.md` | `.claude/agents/*.md` | `.codex/agents/*.toml` | native subagents | `.factory/droids/*.md` |
| **MCP key & command** | `"applyos"` → `["koorpu","mcp"]` | `"applyos"` → `["koorpu","mcp"]` | manual | `"applyos"` → `["koorpu","mcp"]` | `"applyos"` → `["koorpu","mcp"]` |
| **Action needed** | Rename key→`"koorpu"`; scope `koorpu *` allowlist | Rename key→`"koorpu"`; scope `Bash(koorpu:*)` | Document `$skill` routing + MCP snippet | Monitor `job-scraper` 764 B headroom | Keep thin `.factory/droids/` |

---

## 4. MCP Server Status & Security Findings (`koorpu-rs/crates/cli/src/mcp.rs`)

- **Done (`5925a8b`, `ac9c205`):** Negotiates `["2025-11-25", "2025-03-26", "2024-11-05"]` (fallback `2025-11-25`). All **10 tools** (`koorpu_doctor`, `koorpu_rank`, `koorpu_detail`, `koorpu_tracker_list`, `koorpu_upskill`, `koorpu_interview_prep`, `koorpu_guard`, `koorpu_provenance`, `koorpu_deadlines`, `koorpu_analytics`) declare `title` + read-only `annotations`.
- **Remaining security/hardening items (Independent Security Review):**
  1. **MEDIUM:** Constrain caller-supplied `profile` arg in `koorpu_rank`/`koorpu_upskill` (`mcp.rs:64,102,224-228,303-307`) to `paths.profile_dir` / workspace root (block arbitrary file read).
  2. **LOW:** Add `untrustedExternalContent: true` + `integrityFindings` framing to `koorpu_rank` (`mcp.rs:265-272`), matching `koorpu_detail` and `koorpu_guard`.
  3. **LOW:** Replace `std::process::exit(1)` inside `find_scoring_model(cwd)` (`main.rs:510-516`) with a returned `Result` so MCP never crashes on a missing model.
  4. **LOW:** Clamp `maxAgeDays` with `.clamp(1, 365)` in `koorpu_rank` (`mcp.rs:219`) and add byte-length caps on `query`, `text`, `markdown`.
  5. **MEDIUM:** Narrow `koorpu *` (`opencode.json:34`) and `Bash(koorpu:*)` (`.claude/settings.json:29`) to explicit read-only subcommands instead of pre-approving `setup`, `init`, `tracker set/import/export`, `apply --compile`, `scrape`.
- **Future (`P1-7`):** Add stateless request handling + `ttlMs`/`cacheScope` metadata aligned with MCP **`2026-07-28`** while keeping stdio `2025-11-25` compatibility.

---

## 5. Independent Reviews Executed (2026-12-26)

Both built-in `research` subagents completed read-only reviews on HEAD `91c96d5`:
- **Independent Architecture Reviewer** (`60036501`): verified `applyos/` rename breakage, partial wiring (`analytics.rs`, `eligibility.rs`, `export_seen_json`, `working_languages`), ADR-0016 blockers, and Rust monoliths.
- **Independent Security & Agent Reviewer** (`f5b196b3`): verified MCP `2025-11-25` + 10-tool annotations, `profile` path read, `koorpu *` allowlist scope, `robots.rs` UTF-8 panic + cache bounds, and `integrity.rs` hidden-CSS bypasses.
