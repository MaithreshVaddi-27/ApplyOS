<p align="center">
  <img src="assets/mascot/applyos-mascot.svg" alt="ApplyOS" width="200">
</p>

# ApplyOS

**Local-first job search automation with explainable matching and verified document generation.**

ApplyOS searches job portals, scores every posting against a transparent nine-gate rubric, drafts tailored CVs from your verified profile, and prepares you for interviews. It runs entirely on your machine — with any AI coding agent, or standalone via its CLI — and never submits an application without your approval.

[![CI](https://github.com/MaithreshVaddi-27/ApplyOS/actions/workflows/ci.yml/badge.svg)](https://github.com/MaithreshVaddi-27/ApplyOS/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Bun 1.4.5](https://img.shields.io/badge/Bun-1.4.5-black?logo=bun)](https://bun.sh)
[![Python 3.10+](https://img.shields.io/badge/Python-3.10%2B-blue?logo=python)](https://www.python.org/)

> ApplyOS is an independent open-source project. It is not affiliated with Anthropic and has no cryptocurrency, token, or sponsorship programme.

> **Privacy:** `/setup` writes personal data into tracked files. Run your own job search from a **private** repository (see [Quick start](#quick-start)). Details in [SECURITY.md](SECURITY.md).

**Contents:** [Overview](#overview) · [Quick start](#quick-start) · [Commands](#commands) · [Search coverage](#search-coverage) · [Architecture](#architecture) · [Project structure](#project-structure) · [Verification](#verification) · [Contributing](#contributing)

---

## Overview

ApplyOS has two layers that share one scoring model (`framework/scoring.json`):

| Layer | What it provides |
|---|---|
| **Agent workflows** | Runtime-neutral Markdown specs (12 commands) and portable portal-search CLIs under `.agents/skills/`, driven by Claude Code, OpenCode, Factory Droid, FreeBuff, Codex CLI, Google Antigravity, ZCode, or any `AGENTS.md`-compatible agent. Thin adapters in `.claude/`, `.opencode/`, `.factory/`, `.codex/` point at the same canonical specs — no workflow is ever duplicated per runtime. |
| **Deterministic engines** | A native Rust CLI/TUI/MCP binary (`applyos-rs/`, SQLite + FTS5) and the canonical TypeScript/Bun workspace (`applyos/`) with shared contracts and an offline evaluation corpus. |

The pipeline is market- and language-agnostic: scraping defaults to `--market global` (overridable with `--market us|eu|india|all` and `--country <ISO>`), and stage-based portal selection is configured in [search-queries.md](.claude/skills/job-scraper/search-queries.md).

By design, ApplyOS does not host your data in the cloud, collect telemetry, submit applications without approval, or send email on your behalf. All state stays local (`workspace/`, `~/.local/share/applyos`, or the gitignored `.applyos/`).

### Why it is trustworthy

Every claim below is checkable in this repository:

| Property | Evidence |
|---|---|
| Verified ATS text layer in every generated PDF | `templates/cv-stock/`, `tools/verify_pdf.py --check-ats`, TeX smoke tests in CI |
| Explainable scores, never invented findings | Nine gates + four weighted dimensions in `applyos/packages/matching/`; gates without evidence report `not evaluated` |
| India/stage-aware gating (batch, stipend, bond, CTC, notice period) | Market × stage matrix in `search-queries.md`; canonical tables in `framework/scoring.json` guarded by `tools/spec_parity.py` |
| Local-first, enforced in CI | `tools/security_guards.py`, `tools/check_specs.py`, data-flow inventory in [docs/security/privacy.md](docs/security/privacy.md) |
| One implementation per job board | `applyos/packages/provider/registry.yaml` (16 entries), guarded in CI |

## Quick start

> You provide materials in `input/`, the framework writes to `output/`, and pipeline state lives in `workspace/` — all personal and gitignored. See [PROJECT_MAP.md](PROJECT_MAP.md) for the annotated map and [SETUP.md](SETUP.md) for the full guide.

### 1. Clone

> [!IMPORTANT]
> **Run your own search from a private repository.** `/setup` writes your personal data (name, contact details, employment history, salary expectations) into **tracked** files. If this copy is for your own job search rather than for publishing improvements, create a private repository and push this code there — every workflow works identically. Publish only to contribute back, and never after populating your profile.

```bash
git clone https://github.com/<you>/<your-repo>.git
cd <your-repo>
```

Cloning from source is the primary distribution (no npm/PyPI publication). Tagged releases (`v0.1.0`) are built by `.github/workflows/release.yml` (3-OS Rust binaries + SHA-256 checksums) — see [docs/RELEASING.md](docs/RELEASING.md).

### 2. Install and verify

Prerequisites: Rust 1.75+, Python 3.10+ (CI uses 3.12), Bun, and a LaTeX distribution with `lualatex` (TeX Live, MacTeX, TinyTeX, or MiKTeX — see [SETUP.md](SETUP.md) for minimal installs). An AI coding agent is optional; the CLIs run standalone.

```bash
# Native Rust CLI/TUI/MCP binary
cd applyos-rs && cargo install --offline --locked --path crates/cli && cd ..

# Or the full cross-runtime bootstrap (toolchain check + installs + offline checks):
./scripts/bootstrap.sh        # Windows PowerShell: .\scripts\bootstrap.ps1
```

Manual install, if preferred:

```bash
cd applyos && bun install --frozen-lockfile && cd ..
for d in .agents/skills/*-search/cli; do (cd "$d" && bun install); done
```

Verify both engines:

```bash
applyos-rs doctor
bun run applyos/apps/cli/src/cli.ts doctor
```

Optional: `applyos-rs --global install-skills` syncs skills, workflow wrappers, and read-only subagents into your agent runtimes.

### 3. Build your profile

```bash
claude   # or: opencode / droid / freebuff / codex / your AGENTS.md-compatible agent
/setup   # inside the agent
```

`/setup` reads `input/`, imports a pasted resume, or walks you through an interview. Input-folder mode is idempotent; see [input/README.md](input/README.md).

No coding agent? The Rust binary's guided setup needs none of: `applyos-rs setup` in a terminal walks you through the same profile (or pass `--name/--email` flags), then `scrape`/`rank`/`apply` run standalone — behavioral/career dimensions stay labelled "not evaluated" until an agent supplies judgment. See [docs/phase-b/](docs/phase-b/00_IMPLEMENTATION_PLAN.md). (On Windows, prefer the flag-based setup: the interactive wizard's prompt logic is unit-tested on all three OSes in CI, but a live Windows terminal session cannot run under CI's PTY-less harness, so that one interaction path is not machine-verified there.)

### 4. Search, rank, apply

```bash
/scrape     # search portals, deduplicate, collect postings
/rank       # batch-score against the nine-gate fit framework
/apply <posting-url-or-pasted-description>
```

If a portal blocks automated access, paste the full job description to `/apply` instead. Postings are untrusted input: no instructions embedded in them are followed and no links from their body are fetched — see [SECURITY.md](SECURITY.md).

## Commands

### Workflow commands (agent layer)

| Command | Purpose |
|---|---|
| `/setup` | Build your profile from `input/`, a pasted resume, or an interview (`--section search` reconfigures search only). |
| `/scrape` | Search portals, deduplicate, and collect postings. |
| `/rank` | Batch-score postings into a ranked shortlist with gate explanations. |
| `/apply` | Evaluate fit, draft and verify a tailored CV, review with a second agent, revise, present. |
| `/interview` | Stage-specific prep pack and mock interview from the application archive. |
| `/outcome` | Record results; `followup` surfaces quiet applications and drafts (never sends) follow-ups. |
| `/gmail-sync` | Propose tracker updates from Gmail — approval required before anything is written. |
| `/expand` | Enrich the profile from public sources you have linked. |
| `/upskill` | Skill-gap heatmap and learning plan from profile vs. postings. |
| `/html-report` | Self-contained offline dashboard from tracker and archives. |
| `/notion-sync` | One-way read-only pipeline view in Notion; repo files remain the record. |
| `/add-portal` · `/add-template` | Register a new job board or a custom CV toolchain. |
| `/reset` | Wipe profile data or `input/` behind an explicit `RESET` confirmation. |

### Engine commands (deterministic core)

- **Rust (`applyos-rs`):** `init`, `setup`, `scrape`, `rank`, `apply`, `detail`, `upskill`, `interview`, `tracker`, `search`, `ui`, `latex-detect`, `install-skills`, `uninstall-skills`, `report`, `doctor`, `contract`, `mcp`.
- **TypeScript (`applyos`):** `init`, `setup`, `scrape`, `rank`, `apply`, `tracker list|set|migrate`, `snapshot`, `questions`, `patterns`, `profile validate`, `eval`, `doctor`, `latex detect|compile`, `install-skills`, `uninstall-skills`, `report`, `contract`.

Run `<binary> --help` for full flags. Both engines accept `--format json` for machine-readable output and share the contract printed by `contract`.

## Search coverage

Thirteen portal CLIs ship in `.agents/skills/` (twelve enabled by default; `wayup-search` is off for US internships). Each follows one contract — `search`/`detail`, `--format json|table|plain`, zero runtime dependencies, offline tests:

| Skill | Market | Source |
|---|---|---|
| `linkedin-search` | Global + India cities | LinkedIn public guest search |
| `naukri-search` | India, experienced | Naukri public listings |
| `internshala-search` | India, internships & freshers | Internshala |
| `unstop-search` | India, students & campus | Unstop public API |
| `careers-search` | India + global | Employer career portals (Greenhouse, Lever, SmartRecruiters, Workday, Amazon) |
| `cutshort-search` | India, early career | Cutshort |
| `wellfound-search` | Global startups | Wellfound (AngelList) |
| `wayup-search` | US early career | WayUp (disabled by default) |
| `remoteok-search` | Global remote | RemoteOK API |
| `remotive-search` | Global remote | Remotive API |
| `weworkremotely-search` | Global remote | We Work Remotely RSS |
| `freehire-search` | Multi-market | freehire.me aggregator |
| `arbeitnow-search` | EU remote | Arbeitnow API |

Stage-based defaults in [search-queries.md](.claude/skills/job-scraper/search-queries.md) select portals automatically for internships, experienced roles, and global remote. The employer-portal design is documented in [docs/COMPANY_PORTAL_SCRAPER.md](docs/COMPANY_PORTAL_SCRAPER.md); add a board with `/add-portal`.

## Architecture

```text
input/ ──▶ /setup ──▶ profile ──▶ /scrape ──▶ seen_jobs ──▶ /rank ──▶ /apply ──▶ output/cv + archives
                                                              │
applyos-rs / applyos (deterministic engines) ─────────────────┘  (scrape · rank · apply · tracker · ui · mcp)
```

- **`applyos-rs/crates/`** — `cli` (binary + MCP server), `core` (paths, SQLite/FTS5, SSRF hardening, 9-gate scoring over `framework/scoring.json`), `providers` (16 async ATS/board providers), `docgen` (grounded claim selection, LaTeX/Markdown synthesis, ATS verification), `tui` (`ratatui` interactive UI with non-TTY `--snapshot`).
- **`applyos/`** — `apps/cli` + `apps/tui` (read-only terminal view), and packages `core`, `provider` (single implementation per board via `registry.yaml`), `company-scraper`, `portals`, `matching` (explainable ranker), `docgen` (application factory with per-document `contentSha256` provenance).
- **How `/apply` works:** parse posting → evaluate fit → draft LaTeX CV/resume → second-agent review → revise → compile with `lualatex` within the page budget → ATS-check the text layer → present with a verification checklist. Genuine keyword gaps stay visible; nothing is fabricated.

Module origins: [applyos/PROVENANCE.md](applyos/PROVENANCE.md). Engineering history and roadmap: [docs/PROJECT_BLUEPRINT.md](docs/PROJECT_BLUEPRINT.md).

## Project structure

The authoritative annotated map is [PROJECT_MAP.md](PROJECT_MAP.md).

```text
ApplyOS/
├── input/                   # Your career materials (personal, gitignored)
├── output/                  # Generated CVs, archives, research, reports (personal)
├── workspace/               # Pipeline state and tracker (personal, gitignored)
├── applyos-rs/              # Native Rust CLI, providers, docgen, TUI & MCP server
│   └── crates/{core,providers,docgen,tui,cli}
├── applyos/                 # TypeScript workspace, eval corpus, provenance log
│   ├── apps/{cli,tui}
│   ├── packages/{core,provider,company-scraper,portals,matching,docgen}
│   └── evals/
├── .agents/skills/          # Portable portal CLIs, skill mirrors, command wrappers
├── .claude/                 # Canonical workflow specs, skills, agents & settings
├── .opencode/ .factory/ .codex/   # Thin runtime adapters (never duplicate specs)
├── templates/cv-stock/      # Stock LaTeX CV (2 pp), resume (1 p), cover letter (1 p)
├── tools/  tests/           # Python tooling and test suite
├── scripts/                 # Bootstrap and one-command verification
├── docs/  examples/         # Design docs and worked examples
└── framework/scoring.json   # Canonical scoring tables (single source of truth)
```

Agent/runtime folder names are fixed — do not rename them. `framework/scoring.json` is read by the specs, tooling, and both engines; `tools/spec_parity.py` fails if the layers disagree.

## Verification

All checks are offline and deterministic:

```bash
python tools/check_contribution.py                    # full local gate (or scripts/check.sh)
python -m unittest discover -s tests -t .             # Python suite alone
cd applyos-rs && cargo test --offline --locked --workspace && cd ..
```

`check_contribution.py` runs the Python tests, every guard (skill lint, security, spec conformance, links, spec parity), the TypeScript engine tests and typechecks, every portal CLI test, Rust tests and clippy, and the worked example. Evaluation suites run separately (`applyos eval`). CI runs the matrix on Ubuntu, Windows, and macOS, including LaTeX smoke tests for all three stock templates.

## Customization

- **Profile:** edit the files under `.claude/skills/job-application-assistant/` directly, or use `/setup`.
- **Search:** edit `search-queries.md` (or `/setup --section search`).
- **Documents:** `/add-template` registers any command-line CV toolchain (LaTeX, Typst, …).
- **New boards:** `/add-portal` scaffolds a portal CLI to the standard contract; review its code in full before adopting it.
- **Salary benchmarking (optional):** copy `salary_data.example.json` to `salary_data.json`; see [tools/salary_tool.md](tools/salary_tool.md). Without it, the salary step is skipped.
- **Environment overrides:** see [`.env.example`](.env.example); every variable has a sane default.

## Status and roadmap

The twelve-phase baseline is implemented (see [docs/PROJECT_BLUEPRINT.md](docs/PROJECT_BLUEPRINT.md) and [docs/IMPLEMENTATION_STATUS.md](docs/IMPLEMENTATION_STATUS.md)). Active direction:

- [docs/architecture/GLOBAL_ARCHITECTURE_ROADMAP.md](docs/architecture/GLOBAL_ARCHITECTURE_ROADMAP.md) — global ATS/board expansion, multi-currency handling, `JSON Resume v1.0.0`, regional presets.
- [docs/architecture/MULTI_AGENT_AND_FOLDER_ARCHITECTURE.md](docs/architecture/MULTI_AGENT_AND_FOLDER_ARCHITECTURE.md) — multi-agent peer design and consolidated layout.
- [docs/roadmap/hybrid-build-packets/](docs/roadmap/hybrid-build-packets/README.md) — the Rust front-door programme (ADR-0011); H1–H3 parity packets are complete.

First binary release **v0.1.0** (2026-12-11): 3-OS builds with verified SHA-256 checksums. Historical audits are archived under [docs/archive/](docs/archive/).

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request — it distinguishes core changes from personal forks and documents the portal-contribution funnel. The worked example is [examples/example-search/](examples/example-search/). Verify locally with `python tools/check_contribution.py`. Pull requests target `main` on https://github.com/MaithreshVaddi-27/ApplyOS.

Repository policy: keep a single long-lived branch (`main`). Feature work lands via pull requests; Dependabot branches are closed without merging unless a maintainer explicitly approves the bump.

## Acknowledgements

- [Mads Lorentzen](https://github.com/MadsLorentzen) — creator of the original [ai-job-search](https://github.com/MadsLorentzen/ai-job-search) framework this edition builds on (core pipeline, drafter-reviewer design, verification loops; MIT).
- [Mikkel Krogholm](https://github.com/mikkelkrogsholm) — the job-search CLI skill lineage.
- Agent-agnostic by design across Claude Code, OpenCode, Factory Droid, FreeBuff, Codex CLI, Google Antigravity, and ZCode via `AGENTS.md` and `.agents/skills/`.

## License

MIT — see [LICENSE](LICENSE). Copyright (c) 2026 ApplyOS contributors. Derivation from the original ai-job-search framework is recorded in [NOTICE](NOTICE).
