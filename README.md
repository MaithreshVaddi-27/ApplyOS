<p align="center">
  <img src="assets/mascot/applyos-mascot.svg" alt="ApplyOS" width="200">
</p>

# ApplyOS — Your job search, run locally and well

<p align="center">
  <a href="https://github.com/MaithreshVaddi-27/ApplyOS/actions/workflows/ci.yml"><img src="https://github.com/MaithreshVaddi-27/ApplyOS/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-yellow.svg" alt="License: MIT"></a>
  <a href="https://bun.sh"><img src="https://img.shields.io/badge/Bun-1.4.5-black?logo=bun" alt="Bun"></a>
  <a href="https://www.python.org/"><img src="https://img.shields.io/badge/Python-3.10%2B-blue?logo=python" alt="Python"></a>
</p>

**Job searching is tedious. ApplyOS makes it systematic — without handing your career data to anyone.** Set up your profile once, and ApplyOS searches job portals for you, scores every posting against a transparent rubric (so you can see *why* something fit or didn't), drafts a tailored CV you can verify line by line, and helps you prepare for the interview. It runs locally, works with any AI coding agent — **Claude Code**, **OpenCode**, **Factory Droid**, **FreeBuff**, **Codex CLI**, **Google Antigravity**, **ZCode** — or entirely on its own via the `applyos` CLI/TUI. No vendor is treated as primary, and nothing leaves your machine.

> This is an independent open-source project, not affiliated with Anthropic. It has no cryptocurrency, token, or paid sponsorship program — anything claiming otherwise is unauthorized.

> **Privacy notice:** `/setup` writes personal data into tracked files. For your own job search, clone into a **private** repository. Publish only to contribute back, and never after populating your profile. See [SECURITY.md](SECURITY.md).

**Jump to:** [Quick start](#quick-start) · [Applications](#applications) · [Command reference](#command-reference) · [Search coverage](#search-coverage) · [Project structure](#project-structure) · [Verification](#verification) · [Contributing](#contributing)

---

## Overview

ApplyOS is two layers sharing one scoring model — a deterministic engine you can run anywhere, and agent workflows that drive it:

- **The workflow & agent layer** — Runtime-neutral Markdown specs, portable [`agentskills.io`](.agents/skills/) packages (12 workflow commands + 13 portal CLIs), [`.agents/mcp.json`](.agents/mcp.json), and thin per-agent adapters (`.claude/`, `.opencode/`, `.factory/droids/`, `.codex/`).
- **The deterministic engine (`applyos-rs/` + `applyos/`)** —
  - **`applyos-rs/` (Native Rust CLI / TUI / MCP)**: single fast binary with SQLite + FTS5, 16 native ATS/board providers (`Greenhouse`, `Lever US/EU`, `Ashby`, `Workday`, `SmartRecruiters`, `RemoteOK`, `Remotive`, `WeWorkRemotely`, `Arbeitnow`, etc.), global `--market` / `--country` / multi-currency gating, `moderncv` LaTeX compilation & ATS check, interactive `ratatui` UI (`applyos-rs ui`), and native `stdio` MCP server (`applyos-rs mcp`).
  - **`applyos/` (Bun workspace)**: canonical TypeScript reference contracts, offline eval corpus (`applyos/evals/`), and portal SDK packages.

The core pipeline is language- and market-agnostic. Scraping defaults to `--market global` (overridable via `--market us|eu|india|all` and `--country <ISO>`), with regional defaults configurable in [search-queries.md](.claude/skills/job-scraper/search-queries.md).

What ApplyOS deliberately does **not** do: host your data in the cloud, collect telemetry, submit applications without your approval, or send email on your behalf. Everything stays on your machine — under `workspace/`, `~/.local/share/applyos`, or the gitignored `.applyos/`.

## Applications

This is the executable surface of the repository. Every path below exists as tracked code.

### Native Rust engine (`applyos-rs/crates/`)

| Crate | Purpose |
|---|---|
| [`crates/cli`](applyos-rs/crates/cli) | The `applyos-rs` binary: `init`, `setup` (`--from-profile`, `--ctc-floor`, `--stipend-floor`), `scrape` (`--market`, `--country`), `rank` (`--max-age`), `apply` (`--compile` on URL, `--batch`, or pasted `--title`/`--description`), `detail`, `upskill`, `interview`, `tracker`, `search`, `ui`, `latex-detect`, `install-skills`, `uninstall-skills`, `report`, `doctor`, `contract`, and `mcp`. |
| [`crates/core`](applyos-rs/crates/core) | Cross-platform paths, LaTeX discovery (`LuaLaTeX`/`XeLaTeX`/`pdfLaTeX`), SQLite + FTS5 persistence, SSRF URL hardening, multi-currency/city 9-gate scoring over `framework/scoring.json` (ADR-0012 canonical-weight semantics), and 6-runtime target resolution. |
| [`crates/providers`](applyos-rs/crates/providers) | 16 native async providers (Greenhouse, Lever US/EU, Ashby, SmartRecruiters, Workday, Amazon, Salesforce, Darwinbox, Keka, Eightfold, RemoteOK, Remotive, Arbeitnow, WeWorkRemotely, Unstop, freehire) + HTML fetcher & external plugin runner. |
| [`crates/docgen`](applyos-rs/crates/docgen) | Grounded `ClaimTrace` selector, stop-word-filtered keyword gap extractor, `moderncv` + standalone LaTeX/Markdown synthesis, interview prep generator, and `pdftotext` ATS verification. |
| [`crates/tui`](applyos-rs/crates/tui) | Interactive `ratatui` TUI (`applyos-rs ui`) with live FTS5 search, pipeline/shortlist/analytics views, and non-TTY `--snapshot` mode. |

### Reference TypeScript workspace (`applyos/apps/` & `applyos/packages/`)

| Application | Purpose |
|---|---|
| [`apps/cli`](applyos/apps/cli) | The `applyos` binary: `init`, `setup`, `scrape`, `rank`, `apply` (with `--batch`, `--judgment`, `--answers`, `--cover`), `rank` (`--judgment`, `--liveness`), `tracker list|set|migrate`, `snapshot`, `questions`, `patterns`, `profile validate`, `eval`, `doctor`, `latex detect|compile`, `install-skills`, `uninstall-skills`, `report`, `contract`, `--version`. Its surface is stable and additive-only; it never branches on which agent calls it. |
| [`apps/tui`](applyos/apps/tui) | `applyos-tui`, a read-only terminal view. `pipeline` groups applications by status from the tracker snapshot; `shortlist` and `detail` read `/rank`'s own output (`workspace/seen_jobs.json`) and show score, band and gaps, with `detail` addressed by posting URL. A caller can inject its own `scoreSource` instead. A workspace with nothing ranked says so and points at `applyos rank` rather than showing an empty table. No framework, no write path. |

### Engine packages (`applyos/packages/`)

| Package | Purpose |
|---|---|
| [`provider`](applyos/packages/provider) | The single provider implementation per board, backed by one `registry.yaml` with 16 entries — six aggregators and ten ATS providers. Both portal CLIs and engine commands are thin surfaces over it. |
| [`core`](applyos/packages/core) | Shared contracts and utilities: `JobPosting` types, polite fetch, robots gate, deduplication, fair-slice interleave, snapshot, byte-preserving tracker writer, and output formatters. |
| [`company-scraper`](applyos/packages/company-scraper) | Employer career-site adapters (Greenhouse, Lever, SmartRecruiters, Workday, Amazon) with eight seeded companies, including a live-verified Workday tenant. |
| [`portals`](applyos/packages/portals) | Six thin aggregator adapters (RemoteOK, Remotive, We Work Remotely, Unstop, freehire, Arbeitnow) over the provider SDK. |
| [`matching`](applyos/packages/matching) | The explainable ranker: nine gates, four weighted dimensions, five verdict bands. Gates that lack evidence report `not evaluated` instead of inventing a finding. |
| [`docgen`](applyos/packages/docgen) | The application factory and Document Manifest (with per-document `contentSha256` provenance): keyword gaps are listed, never stuffed; the evidence-verified answer pack, the default-off cover mode, and posting-integrity findings also live here. |

### Other components

| Component | Purpose |
|---|---|
| `.agents/skills/*-search/`, `source-command-*` | Portable `agentskills.io` portal CLIs + thin workflow wrappers discovered natively by Droid, FreeBuff, Codex, Antigravity, OpenCode, and Claude Code. |
| `.claude/` | Workflow command specs, skills, and Claude Code permissions. |
| `.opencode/`, `.factory/`, `.codex/` | Thin runtime adapters and read-only subagent descriptors (never duplicate workflow logic). |
| `applyos/evals/` | A redacted, provenance-tagged corpus and four offline deterministic runners with a committed baseline and a CI tolerance gate. |
| `tools/` | Python tooling for verification, scoring parity, PDF/ATS checks, link checks, and security guards. |
| `templates/cv-stock/` | The stock LaTeX templates `/apply` tailors and compiles: moderncv CV (2 pp), resume (1 p), and the governed cover-letter template (1 p, cover mode default-off). |

Module origins are recorded in [applyos/PROVENANCE.md](applyos/PROVENANCE.md) and the engineering history in [docs/PROJECT_BLUEPRINT.md](docs/PROJECT_BLUEPRINT.md).

## Why ApplyOS

These are repository facts you can verify, not aspirations:

| Claim | Where to verify |
|---|---|
| LaTeX documents with a verified ATS text layer | `templates/cv-stock/`, `tools/verify_pdf.py --check-ats`, two TeX Live CI legs |
| India-specific job intelligence | The market × stage matrix in [search-queries.md](.claude/skills/job-scraper/search-queries.md) and the batch, stipend, CTC, and notice-period gates |
| Local-first, enforced by CI | `tools/security_guards.py`, `tools/check_specs.py`, and the data-flow inventory in [docs/security/privacy.md](docs/security/privacy.md) |
| A deterministic core with an explainable score | `applyos/packages/matching/`, the nine gates, the `not evaluated` discipline, and [docs/engineering/evaluation.md](docs/engineering/evaluation.md) |
| One implementation per board | `applyos/packages/provider/registry.yaml`, guarded in CI |
| Runtime-agnostic | The thin-pointer design and ADR-0001/ADR-0002 in [docs/architecture/adr](docs/architecture/adr) |

## Runtime support

ApplyOS treats **every agent runtime as an equal peer** over one CLI contract (`applyos <command> [flags] --format json`), the open [`agentskills.io`](.agents/skills/) layout, and [AGENTS.md](AGENTS.md) — **no OpenCode-only or Claude-only assumptions**.

| Runtime | Loads | Workflow Discovery |
|---|---|---|
| Claude Code | `CLAUDE.md` + `AGENTS.md` + `.claude/` | Native `.claude/commands/*.md`, `.claude/skills/`, `.claude/agents/` |
| OpenCode | `AGENTS.md` + `.agents/skills/` + `opencode.json` | `.opencode/command/*.md`, `.opencode/agent/*.md`, `.agents/skills/` |
| Factory Droid (`droid`) | `AGENTS.md` + `.agents/skills/` + `.factory/droids/` | `.agents/skills/source-command-*` + `AGENTS.md` routing table |
| FreeBuff | `AGENTS.md` + `.agents/skills/` | `.agents/skills/source-command-*` + `AGENTS.md` routing table |
| Codex CLI | `AGENTS.md` + `.agents/skills/` + `.codex/agents/` | `.agents/skills/source-command-*` + `AGENTS.md` routing table |
| Google Antigravity / ZCode | `AGENTS.md` + `.agents/skills/` | `.agents/skills/source-command-*` + `AGENTS.md` routing table |
| Standalone (Zero-Agent) | `applyos` CLI (`applyos-rs` or Bun) | `applyos scrape \| rank \| apply \| tracker \| ui` directly |

A CI parity suite enforces that every canonical workflow is reachable from `AGENTS.md`, `.opencode/command/`, `.claude/commands/`, and `.agents/skills/source-command-*`, and that subagents stay aligned across `.claude/agents/`, `.opencode/agent/`, `.factory/droids/`, and `.codex/agents/`.

## Prerequisites

- **An AI coding agent (optional)** — works equally with **Claude Code**, **OpenCode**, **Factory Droid (`droid`)**, **FreeBuff**, **Codex CLI**, **Google Antigravity**, **ZCode**, or standalone via the `applyos-rs` CLI/TUI.
- **Rust / Cargo 1.75+** — builds the native `applyos-rs` CLI, TUI (`ratatui`), and `mcp` server.
- **Python 3.10+** (CI uses 3.12).
- **[Bun](https://bun.sh)** — for the `.agents/skills/*-search/` portal CLIs, TypeScript engine, and evals.
- **A LaTeX distribution with `lualatex`** — [TeX Live](https://tug.org/texlive/), [MacTeX](https://tug.org/mactex/), [TinyTeX](https://yihui.org/tinytex/), or [MiKTeX](https://miktex.org/). See [SETUP.md](SETUP.md) for minimal installs.
- **Optional:** `pypdf` for the ATS parseability check (Poppler `pdftotext` is a fallback).
- **Optional env overrides** (config/data roots, LaTeX engine, binary path): see [`.env.example`](.env.example) — copy to `.env` only if you need them; every variable has a sane default.

## Quick start

> You provide materials in `input/`, the framework writes to `output/`, and pipeline state lives in `workspace/` — all personal and gitignored. The annotated map is [PROJECT_MAP.md](PROJECT_MAP.md).

### 1. Clone

> [!IMPORTANT]
> **Run your own search from a private repository.** `/setup` writes your personal data (name, contact details, employment history, salary expectations) into **tracked** files. If this copy is for your own job search rather than for publishing improvements, create a private repository and push this code there — every workflow works identically. Publish only to contribute back, and never after populating your profile.

```bash
git clone https://github.com/<you>/<your-repo>.git
cd <your-repo>
```

Today, cloning **is** the distribution (no npm/PyPI publication). Tagged binary releases are wired in `.github/workflows/release.yml` (3-OS Rust builds + SHA-256 checksums) but the first tag has not been cut yet — build from source or clone until then. Contributors add the canonical remote with `git remote add upstream https://github.com/MaithreshVaddi-27/ApplyOS.git`; see [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/RELEASING.md](docs/RELEASING.md).

### 2. Install and verify the toolchain

```bash
# Install native Rust CLI/TUI/MCP binary (adds applyos-rs to ~/.cargo/bin)
cd applyos-rs && cargo install --offline --locked --path crates/cli && cd ..

# Or run the full cross-runtime bootstrap script:
./scripts/bootstrap.sh          # PowerShell: .\scripts\bootstrap.ps1
```

It checks the toolchain, installs dependencies, and runs offline checks without touching `input/`, `output/`, `workspace/`, or `.applyos/`. To install workspace packages manually:

```bash
cd applyos && bun install --frozen-lockfile && cd ..
for d in .agents/skills/*-search/cli; do (cd "$d" && bun install); done
```

Verify both runtimes:

```bash
applyos-rs doctor
bun run applyos/apps/cli/src/cli.ts doctor
```

(Optional) Sync ApplyOS skills, `source-command-*` workflow wrappers, and read-only subagents into Claude Code, OpenCode, Factory Droid (`droid`), Codex, and `~/.agents/skills`:

```bash
applyos-rs --global install-skills
```

### 3. Build your profile

```bash
claude          # or: opencode / droid / freebuff / codex / your AGENTS.md-compatible agent
# inside the agent:
/setup
```

`/setup` reads `input/`, imports a pasted resume, or walks you through an interview. Input-folder mode is idempotent; see [input/README.md](input/README.md).

### 4. Search and shortlist

```bash
/scrape
/rank
```

`/scrape` searches the configured portals, deduplicates, and presents matches by fit. `/rank` batch-scores a large result set into a shortlist.

### 5. Apply

```bash
/apply https://jobs.lever.co/cred/<posting-id>
```

If a portal blocks automated access, paste the full job description instead (`/apply <description>`). Postings are untrusted input: the workflow follows no instructions embedded in them and fetches no links from their body — see [SECURITY.md](SECURITY.md).

## Command reference

### Workflow commands

| Command | Purpose |
|---|---|
| `/setup` | Build your profile from `input/`, a pasted resume, or an interview. `--section search` reconfigures only the search. |
| `/scrape` | Search portals, deduplicate, present ranked matches. |
| `/rank` | Batch-score postings against the nine-gate fit framework. |
| `/apply` | Evaluate fit, draft and verify a tailored CV, review with a second agent, revise, present. |
| `/interview` | Build a stage-specific prep pack from the application archive, with a mock interview. |
| `/outcome` | Record an application result; `followup` surfaces quiet applications and drafts follow-ups (never sends). |
| `/gmail-sync` | Propose application status updates from Gmail for approval before anything is written. |
| `/expand` | Enrich the profile from public sources you have linked. |
| `/upskill` | Produce a skill-gap heatmap and a learning plan from your profile and postings. |
| `/html-report` | Generate a self-contained offline dashboard from the tracker and archives. |
| `/notion-sync` | Publish a one-way read-only pipeline view to Notion; repo files stay the system of record. |
| `/add-portal`, `/add-template` | Register a new job board or a custom CV toolchain. |
| `/reset` | Wipe profile data or `input/` behind an explicit `RESET` confirmation. |

### Engine commands

- **Native Rust CLI (`applyos-rs`):** exposes `init`, `setup` (`--from-profile`, `--ctc-floor`, `--stipend-floor`), `scrape` (`--market all|global|us|eu|india`, `--country <ISO>`), `rank` (`--max-age <days>`, `--judgment`, `--liveness`), `apply` (`<ref_url>`, `--batch`, `--judgment`, or pasted `--title`/`--company`/`--description` + `--compile`), `detail`, `upskill`, `interview`, `tracker`, `search`, `ui` (`--snapshot`), `latex-detect`, `install-skills`, `uninstall-skills`, `report`, `contract`, `doctor`, and `mcp` (JSON-RPC 2.0 stdio server declared in [`.agents/mcp.json`](.agents/mcp.json)).
- **Bun CLI (`applyos`):** exposes `init`, `setup`, `scrape`, `rank`, `apply` (including `--batch`), `tracker list|set|migrate`, `snapshot`, `profile validate`, `eval`, `doctor`, `latex detect|compile`, `install-skills`, `uninstall-skills`, `report`, and `contract`. Run `--help` on either binary for full flags.

## Search coverage

Thirteen portal CLIs ship in `.agents/skills/` (twelve enabled by default; `wayup-search` is off for US internships). All follow one contract: a `search`/`detail` Bun CLI, `--format json|table|plain`, zero runtime dependencies, offline tests.

| Skill | Market | Source |
|---|---|---|
| `linkedin-search` | Global + India cities | LinkedIn public guest search |
| `naukri-search` | India, experienced | Naukri public listings |
| `internshala-search` | India, internships & freshers | Internshala |
| `unstop-search` | India, students & campus | Unstop public API |
| `careers-search` | India + global | Employers' own career portals (Greenhouse, Lever, SmartRecruiters, Workday, Amazon) |
| `cutshort-search` | India, early career | Cutshort |
| `wellfound-search` | Global startups | Wellfound (AngelList) |
| `wayup-search` | US early career | WayUp (disabled by default) |
| `remoteok-search` | Global remote | RemoteOK API |
| `remotive-search` | Global remote | Remotive API |
| `weworkremotely-search` | Global remote | We Work Remotely RSS |
| `freehire-search` | Multi-market | freehire.me aggregator |
| `arbeitnow-search` | EU remote | Arbeitnow API |

Stage-based defaults in [search-queries.md](.claude/skills/job-scraper/search-queries.md) pick the right portals automatically for internships, experienced roles, and global remote. To use another market, change the `market:` line to `us`, `uk`, `eu`, or `other`; run `/add-portal` to add a local board. See [docs/COMPANY_PORTAL_SCRAPER.md](docs/COMPANY_PORTAL_SCRAPER.md) for the employer-portal design.

## Project structure

The authoritative annotated map is [PROJECT_MAP.md](PROJECT_MAP.md).

```text
ApplyOS/
├── input/                  # Your career materials (personal, gitignored)
├── output/                 # Generated CVs, archives, research, reports (personal)
├── workspace/              # Pipeline state and tracker (personal, gitignored)
├── applyos-rs/             # Native Rust CLI, providers, docgen, TUI & MCP server
│   ├── crates/core/        #   paths, SQLite+FTS5, 9-gate scoring (ADR-0012)
│   ├── crates/providers/   #   16 async ATS & global board providers
│   ├── crates/docgen/      #   LaTeX/Markdown pack builder & ATS check
│   ├── crates/tui/         #   ratatui interactive pipeline & search TUI
│   └── crates/cli/         #   applyos-rs binary (`cli` + `mcp` + `install-skills`)
├── applyos/                # Deterministic TypeScript workspace & eval corpus
│   ├── apps/cli/           #   applyos Bun CLI
│   ├── apps/tui/           #   read-only terminal snapshot view
│   ├── packages/           #   core, provider, company-scraper, portals, matching, docgen
│   ├── evals/              #   redacted corpus + offline runners
│   └── PROVENANCE.md       #   clean-room origin log
├── .agents/skills/         # Portable agentskills.io CLIs, skill mirrors & command wrappers
├── .claude/                # Canonical workflow specs, skills, agents & Claude settings
├── .opencode/ .factory/ .codex/ # Thin adapters & read-only subagents (OpenCode/Droid/Codex)
├── templates/cv-stock/     # Stock LaTeX CV, resume, and cover-letter templates
├── tools/  tests/          # Python tooling and the test suite
├── scripts/                # bootstrap + one-command verification
├── docs/  examples/        # Design docs, guides, worked examples
└── framework/scoring.json  # Canonical scoring tables (single source of truth)
```

Agent and runtime folders have fixed names — do not rename them. The scoring tables in `framework/scoring.json` are read by the specs, the tooling, and the engine; `tools/spec_parity.py` fails if they disagree.

## How `/apply` works

1. **Parse** the posting (URL or pasted text).
2. **Evaluate fit** against your profile across skills, experience, behaviour, and career alignment.
3. **Draft** a tailored CV or resume in LaTeX.
4. **Review** with a second agent that researches the company and critiques the draft.
5. **Revise** from that feedback.
6. **Compile and inspect** the PDF with `lualatex`, iterating until it meets the page limit with no orphaned titles.
7. **ATS-check** the embedded text layer the way a parser sees it, then score keyword coverage — genuine gaps stay visible and are never stuffed.
8. **Present** the final output with a verification checklist.

Every claim is checked against your actual profile; the system never fabricates skills or experience.

## Verification

The Rust, Python, and TypeScript checks are offline and deterministic:

```bash
cd applyos-rs && cargo test --offline --locked --workspace && cargo clippy --offline --locked --workspace --all-targets -- -D warnings && cd ..
python tools/check_contribution.py    # or scripts/check.sh / scripts/check.ps1
```

It runs the Python tool tests, every guard (skill lint, security, spec conformance, links, spec parity incl. Rust semantics), the TS engine tests and typechecks, every portal CLI's tests, the Rust tests and clippy, and the worked example. The evaluation suites run as a separate CI job (`applyos eval`), not inside `check_contribution`. The Python suite alone is `python -m unittest discover -s tests -t .`. CI runs the full matrix on Ubuntu, Windows, and macOS.

## Customization and extension

- **Profile files** live under `.claude/skills/job-application-assistant/`; edit them directly or use `/setup`. `CLAUDE.md` holds the full profile.
- **Search configuration** is isolated in `search-queries.md`; `/setup --section search` re-runs just that interview.
- **Document templates** — `/add-template` registers any CV toolchain that compiles to PDF from the command line (LaTeX, Typst, or other).
- **Portal skills** — `/add-portal` scaffolds a new board with the standard contract. Read a portal CLI's code in full before adopting it; the copy step is deliberately manual.
- **Evaluation criteria** — deal-breakers and preferences are free-form profile lines that carry real weight in `/rank` and `/apply`.

Salary benchmarking is optional: copy `salary_data.example.json` to `salary_data.json` and see [tools/salary_tool.md](tools/salary_tool.md). Without the file the salary step is skipped.

## Status and roadmap

The twelve-phase baseline in [docs/PROJECT_BLUEPRINT.md](docs/PROJECT_BLUEPRINT.md) and [docs/IMPLEMENTATION_STATUS.md](docs/IMPLEMENTATION_STATUS.md) is complemented by the native Rust engine (`applyos-rs/`) and two active architecture roadmaps:

- [docs/architecture/GLOBAL_ARCHITECTURE_ROADMAP.md](docs/architecture/GLOBAL_ARCHITECTURE_ROADMAP.md) — global ATS/board expansion, multi-currency FX engine, `JSON Resume v1.0.0`, and regional `RuleSet` presets.
- [docs/architecture/MULTI_AGENT_AND_FOLDER_ARCHITECTURE.md](docs/architecture/MULTI_AGENT_AND_FOLDER_ARCHITECTURE.md) — multi-agent peer design (`Claude Code`, `OpenCode`, `Factory Droid`, `FreeBuff`, `Codex CLI`, `Antigravity`), `applyos mcp` server, policy compiler, and target consolidated repository layout.
- [docs/roadmap/hybrid-build-packets/](docs/roadmap/hybrid-build-packets/README.md) — the Rust front-door programme (ADR-0011): H1–H3 parity packets are done and merged, so the standalone binary shares fixtures, gates, contract, profile validation, and score explanations with the TypeScript core. Historical audits are archived under [docs/archive/](docs/archive/audit/MASTER_AUDIT.md).

**Next up:** cut the first binary release tag (workflow ready, unexecuted — see `docs/strategy-audit/16_RELEASE_READINESS.md`). The Windows PowerShell smoke twin (`scripts/hybrid-smoke.ps1`) now runs in CI on all three OSes; the remote-CI evidence-transfer gate (committed tree → green CI → executed tag) is the remaining release blocker. (Score parity landed 2026-12-08: the Rust binary's scores now match the TypeScript canonical implementation exactly on shared fixtures, and each score is derived from its own explanation.)

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a PR: it separates core changes from personal forks. To add a board, follow the worked example in [examples/example-search/](examples/example-search/) and the contribution funnel. Verify locally with `python tools/check_contribution.py`; PRs target `https://github.com/MaithreshVaddi-27/ApplyOS` (`main`).

## Acknowledgements

- [Mads Lorentzen](https://github.com/MadsLorentzen) — creator of the original [ai-job-search](https://github.com/MadsLorentzen/ai-job-search) framework this edition builds on (core pipeline, drafter-reviewer design, verification loops; MIT).
- [Mikkel Krogholm](https://github.com/mikkelkrogsholm) — the job-search CLI skill lineage.
- Designed to be **agent-agnostic** across [Claude Code](https://anthropic.com), [OpenCode](https://opencode.ai), [Factory Droid](https://factory.ai), [FreeBuff](https://freebuff.com), Codex CLI, Google Antigravity, and ZCode via `AGENTS.md` and `.agents/skills/`.

## License

MIT — see [LICENSE](LICENSE), Copyright (c) 2026 ApplyOS contributors. The derivation from the original ai-job-search framework is recorded in [NOTICE](NOTICE).
