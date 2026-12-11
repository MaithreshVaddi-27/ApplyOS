# ApplyOS Multi-Agent Architecture, Professional Folder Structure & Roadmap

> **Purpose:** Blueprint for running ApplyOS cleanly as a **runtime-neutral, multi-agent platform** where **Claude Code**, **OpenCode**, **Factory Droid (`droid`)**, **FreeBuff**, **Codex CLI**, **Google Antigravity**, **ZCode**, and standalone terminal users operate as equal peers—without privileging OpenCode or any single vendor harness.

---

## 1. What Was Fixed Now (Equal Peer Parity Baseline)

Prior revisions treated OpenCode (`opencode.json` + `.opencode/`) as the "primary reference runtime", exposed only 2 of 14 slash workflows under portable `.agents/skills/source-command-*`, and omitted Factory Droid custom droids. The following parity upgrades are now live:

| Surface | Before | Now |
|---|---|---|
| **Runtime Positioning** | `AGENTS.md`, `README.md`, and docs named OpenCode "primary reference runtime". | [AGENTS.md](../../AGENTS.md) and [README.md](../../README.md) define **Claude Code, OpenCode, Factory Droid, FreeBuff, Codex CLI, Antigravity, ZCode, and zero-agent CLI (`applyos`)** as equal peers. |
| **Portable Skill Discovery (`.agents/skills/`)** | Only `expand` and `html-report` had `source-command-*` wrappers; 10 workflows were unreachable to `.agents/skills/`-first agents. | All **12** command specs + `job-scraper` (`/scrape`) + `upskill` (`/upskill`) = **14/14 workflows** ship under `.agents/skills/`, auto-discovered natively by **FreeBuff, Factory Droid, Codex, Antigravity, OpenCode, and Claude Code**. |
| **Factory Droid (`droid`) Support** | No `.factory/` integration existed. | Added read-only custom droids in [`.factory/droids/`](../../.factory/droids/posting-fetcher.md) (`posting-fetcher`, `posting-scorer`, `cv-reviewer`) matching `.claude/agents/`, `.opencode/agent/`, and `.codex/agents/`. |
| **CI Enforcement** | `test_runtime_adapters.py` only checked `.opencode/command/` completeness and `len(mirrors) > 0`. | [test_runtime_adapters.py](../../tests/test_runtime_adapters.py) now pins 12/12 `source-command-*` coverage and 4-way subagent parity (`.claude`, `.opencode`, `.factory`, `.codex`). |

---

## 2. Deep Critique of Current Folder Structure & File Names

Moving from prototype to a professional open-source project exposes six concrete structural flaws in the current tree:

1. **Vendor Coupling in Canonical Specs (`.claude/` as Spec Store + Profile Target):**
   - Putting workflow specs inside `.claude/commands/` and `.claude/skills/` makes non-Claude users think `.claude/` is privileged, and forces [test_skill_mirrors.py](../../tests/test_skill_mirrors.py) to police 13 byte-identical directory copies under `.agents/skills/`.
   - **Worse (PII Mixing):** `/setup` historically wrote candidate PII (`01-candidate-profile.md`, [CLAUDE.md](../../CLAUDE.md)) into *tracked* agent config files, forcing every personal user to maintain a private fork rather than simply cloning/updating an open tool.
2. **Dual-Engine Split (`applyos/` vs `applyos-rs/` + `tools/*.py` + root strays):**
   - Business logic currently straddles TypeScript/Bun (`applyos/`), Rust (`applyos-rs/`), Python state scripts (`tools/rank_state.py`, `tools/verify_pdf.py`), and root-level helpers (`tools/salary_lookup.py`, `salary_data.example.json`).
   - `.agents/skills/*-search/` holds 13 separate TypeScript CLIs alongside Rust native providers (`crates/providers`).
3. **Top-Level `docs/` Sprawl:**
   - [docs/](../../docs/README.md) contains 30+ mixed files and directories (dated root snapshots like `AUDIT_2026-10-09.md`, `UPGRADES_2026-10-11.md`, `WEB_RESEARCH_2026-10-10.md`, generated PDFs, phase logs, and blueprints side-by-side).
4. **Inconsistent File-Naming Conventions:**
   - Mixes `UPPER_SNAKE_CASE.md` (`CHANGE_IMPACT_MATRIX.md`), `Pascal` / dated (`AUDIT_2026-10-09.md`), `NN-kebab-case.md` (`01-candidate-profile.md`), and plural/singular folder drift (`.opencode/agent/` vs `.claude/agents/` vs `.codex/agents/` vs `.factory/droids/` — externally mandated by vendors, so kept strictly as thin generated adapters).
5. **Dual Permission Allowlist Maintenance:**
   - Every new CLI tool requires manual synchronized edits across `.claude/settings.json`, `opencode.json`, and custom checks inside `tools/security_guards.py`, with no automated generator for Droid/FreeBuff/Codex permission rules.
6. **Shell-Only Agent Interface (No Native `applyos mcp` Server):**
   - Agents without unconstrained shell execution (or stricter enterprise sandboxes) must parse shell `stdout` JSON instead of calling typed MCP tools (`stdio`).

---

## 3. Professional Target Folder Structure & File Naming Standard

Target layout once consolidated (clean separation of **Source Code**, **Neutral Workflow Specs**, **Thin Runtime Adapters**, **Docs**, and **Zero-PII User Workspace**):

```text
ApplyOS/
├── AGENTS.md                        # Universal runtime-agnostic entrypoint (<150 lines)
├── CLAUDE.md                        # Thin pointer importing AGENTS.md (zero candidate PII)
├── README.md                        # Quick start, supported agents, CLI/TUI & install guide
├── SECURITY.md / CONTRIBUTING.md / LICENSE / NOTICE
│
├── crates/                          # Canonical Rust workspace (single native engine)
│   ├── Cargo.toml
│   └── ... (applyos-core, applyos-providers, applyos-docgen, applyos-mcp, applyos-tui, applyos-cli)
│
├── workflows/                       # NEW: Vendor-neutral canonical specs (replaces .claude/ as SoT)
│   ├── commands/                    # setup.md, scrape.md, rank.md, apply.md, interview.md, ...
│   ├── skills/                      # Domain playbooks (application-assistant, ats-templates, ...)
│   ├── agents/                      # Neutral read-only subagent roles (posting-fetcher, posting-scorer, cv-reviewer)
│   └── policy/
│       └── allowlist.yaml           # Single canonical command allowlist (compiles .claude/settings.json & opencode.json)
│
├── framework/                       # Deterministic machine-readable rubrics & templates
│   ├── scoring.json                 # Weights, bands & gate thresholds
│   ├── regions/                     # global-remote.json, us.json, eu-uk.json, india.json, apac.json
│   └── schemas/                     # JSON Resume v1.0.0 bridge + posting/tracker JSON schemas
│
├── templates/                       # Single-column ATS-safe LaTeX, Typst, and Markdown templates
│   ├── cv-ats-clean/
│   └── cv-stock/
│
├── plugins/                         # Optional external portal CLI extensions (zero core duplication)
│   └── portals/                     # LinkedIn, Naukri, Internshala, etc. (or bundled into crates/providers)
│
├── .agents/                         # Open standard discovery (FreeBuff, Droid, Codex, Antigravity, OpenCode)
│   ├── mcp.json                     # Declarative local `applyos mcp` stdio server entry
│   └── skills/                      # Symlinks or synced build output from workflows/ (never hand-edited)
├── .claude/                         # Generated thin Claude Code shim (settings.json + pointers)
├── .opencode/ & opencode.json       # Generated thin OpenCode shim
├── .factory/                        # Generated thin Factory Droid droids + skill pointers
├── .codex/                          # Generated thin Codex CLI TOML subagents
│
├── scripts/
│   ├── setup/                       # bootstrap.sh, bootstrap.ps1
│   ├── verify/                      # lint_skills.py, security_guards.py, check_links.py, check_specs.py
│   └── adapters/
│       └── sync_adapters.py         # Compiles workflows/ + policy/allowlist.yaml -> .claude, .opencode, .factory, .codex, .agents
│
├── docs/                            # Clean 4-bucket hierarchy (zero dated clutter at docs/ root)
│   ├── architecture/                # System design, multi-agent contract, global roadmap
│   ├── adr/                         # Numbered ADRs (0001-*.md ...)
│   ├── guides/                      # setup, authoring-portals, custom-templates, agent-usage
│   └── audits/                      # Archived audit logs & historical phase notes
│
└── workspace/                       # Strictly .gitignored runtime home (PII NEVER touches tracked repo files!)
    ├── profile/                     # profile.json, resume.json (JSON Resume v1.0.0), search_config.toml
    ├── input/                       # Raw user uploads (CVs, LinkedIn export, saved JDs)
    ├── output/                      # Tailored PDFs, application archives, reports
    └── state/                       # applyos.db (SQLite + FTS5), tracker CSV export, sync cursors
```

### Strict File Naming Conventions
- **Markdown docs, commands, skills, roles, templates:** `kebab-case` (`posting-fetcher.md`, `multi-agent-architecture.md`, `global-remote.json`). Reserve `UPPER_CASE.md` strictly for standard root repository files (`README.md`, `AGENTS.md`, `CLAUDE.md`, `SECURITY.md`, `CONTRIBUTING.md`, `CHANGELOG.md`).
- **Rust & Python code:** `snake_case` (`rank_state.py`, `compensation_gate`, `fx_rates.rs`).
- **Subagent IDs across all runtimes:** Match exact slug `^[a-z0-9-]+$` (`posting-fetcher`, `posting-scorer`, `cv-reviewer`) so Claude Code, OpenCode (`mode: subagent`), Factory Droid (`/droids`), and Codex (`name = "..."`) resolve identical role names.

---

## 4. Target Multi-Agent & System Architecture

```mermaid
flowchart TB
    subgraph Runtimes["Any AI Coding Agent or Human Terminal (Equal Peers)"]
        CC["Claude Code"]
        OC["OpenCode"]
        FD["Factory Droid"]
        FB["FreeBuff"]
        CX["Codex / Antigravity / ZCode"]
        HU["Human Terminal"]
    end

    subgraph Surfaces["Two Parity Surfaces — Zero Vendor Branching"]
        MCP["MCP stdio server: applyos mcp"]
        CLI["Shell JSON CLI: applyos &lt;cmd&gt; --format json"]
        TUI["Interactive TUI: applyos ui"]
    end

    subgraph Specs["Neutral Workflow & Policy Layer"]
        WF["workflows/commands + workflows/skills"]
        POL["workflows/policy/allowlist.yaml"]
        ADP["scripts/adapters/sync_adapters.py"]
    end

    subgraph Engine["Single Rust Binary (applyos)"]
        CORE["core: SQLite+FTS5, Multi-Currency FX, JSON Resume, 9-Gate Scorer"]
        PROV["providers: Greenhouse, Lever US/EU, Ashby+comp, Workday, Adzuna, Reed, USAJOBS"]
        DOC["docgen: Single-column ATS TeX/Typst/MD + ClaimTrace PDF Audit"]
    end

    CC & OC & FD & FB & CX --> MCP
    CC & OC & FD & FB & CX --> CLI
    HU --> TUI & CLI
    WF & POL --> ADP --> CC & OC & FD & FB & CX
    MCP & CLI & TUI --> CORE & PROV & DOC
```

### Core Architectural Shifts
1. **`applyos mcp` (`crates/mcp`) — Native Tool Surface for Every Agent:**
   - Expose deterministic, schema-validated MCP tools over `stdio` alongside `applyos <cmd> --format json`:
     - Read-only tools: `applyos.scrape`, `applyos.rank`, `applyos.detail`, `applyos.upskill`, `applyos.tracker.list`, `applyos.interview.prep`
     - Approval-gated / write tools (returning preview diffs or structured confirmation tokens): `applyos.apply.draft`, `applyos.tracker.set`
   - Declare `applyos mcp` once in `.agents/mcp.json` (discovered natively by FreeBuff and MCP-aware harnesses) and mirror cleanly into Claude Code / OpenCode / Factory Droid configs.
2. **Policy Compiler (`allowlist.yaml` -> Per-Agent Guardrails):**
   - Replace dual hand-edited `.claude/settings.json` + `opencode.json` with a single declarative manifest synced into Claude, OpenCode, and Factory Droid configs so security parity is *generated by construction*, not manually debugged.
3. **Zero-PII Separation:**
   - Stop writing personal names, emails, phones, and work history into `.claude/skills/job-application-assistant/` or `CLAUDE.md`. Store all candidate identity under `~/.config/applyos/` or gitignored `./workspace/profile/profile.json` + `resume.json` (`JSON Resume v1.0.0`), making ApplyOS safe to use straight from a public upstream clone or Cargo/Homebrew binary install!

---

## 5. Multi-Agent & Consolidation Roadmap

| Phase | Target | Key Deliverables |
|---|---|---|
| **v0.2 — Agent Parity Now (Done / Current)** | No OpenCode-first bias | Equal-peer `AGENTS.md` + `README.md`; 14/14 workflows in `.agents/skills/`; `.factory/droids/`; global `--market`/`--country`, Lever EU, multi-currency scoring; fix sample-run docgen & scoring items in [GLOBAL_ARCHITECTURE_ROADMAP.md](GLOBAL_ARCHITECTURE_ROADMAP.md). |
| **v0.3 — Neutral Specs & Generated Shims** | End mirror duplication | Introduce `sync_adapters.py` + `policy/allowlist.yaml`; retire manual byte-identical copying in `.agents/skills/`; move dated root files (`docs/AUDIT_*.md`, `tools/salary_lookup.py`) into clean subdirectories; store candidate PII strictly outside tracked agent folders. |
| **v0.4 — Native `applyos mcp` + JSON Resume** | First-class MCP + portable resumes | Ship `crates/mcp` (`applyos mcp --stdio`) + `.agents/mcp.json`; full bidirectional `JSON Resume v1.0.0` import/export; offline-cached SQLite FX rates; single-column ATS-clean LaTeX/Typst templates verified by `pdfinfo` + `ClaimTrace` PDF text checks. |
| **v0.5 — Global Provider Expansion** | Complete regional coverage | Add `Adzuna`, `Reed.co.uk`, `USAJOBS`, Ashby `?includeCompensation=true`, and pluggable `framework/regions/*.json` presets. |
| **v1.0 — Single-Binary Consolidation** | One binary, one repo core | Archive redundant Bun scraping duplicates in `applyos/` once Rust covers 100% of `evals/`; distribute signed binaries (`macOS`, `Linux`, `Windows`) + Homebrew tap + `cargo install applyos-cli`. |
