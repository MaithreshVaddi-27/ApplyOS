<p align="center">
  <img src="assets/mascot/applyos-mascot.svg" alt="Koorpu" width="168">
</p>

<h1 align="center">Koorpu <small>(formerly ApplyOS)</small></h1>

<p align="center">
  <strong>One tiny Rust binary. Near-zero RAM. Harness-only AI. Zero API keys.</strong><br>
  Local-first job discovery, explainable 9-gate matching, prompt-injection defense, claim provenance, ATS-checked resumes, and interview prep — for students, freshers, career switchers, and experienced professionals.
</p>

> **Brand note:** **`Koorpu`** (`KOOR-poo`, Telugu: కూర్పు — craft, well-assembled composition) is the final project brand (renamed from ApplyOS; formerly considered `Candimark`). Local-first, evidence-verified career intelligence. Live registry/domain availability was verified (GitHub, crates.io, npm, PyPI, `.dev`, `.org`, `.app` open at check); formal trademark search (IP India, WIPO, USPTO — Nice Classes 9, 35, 42) remains an external check. See [docs/redesign/NAMING-AND-RESEARCH.md](docs/redesign/NAMING-AND-RESEARCH.md).

<p align="center">
  <a href="https://github.com/MaithreshVaddi-27/Koorpu/actions/workflows/ci.yml"><img src="https://github.com/MaithreshVaddi-27/Koorpu/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-yellow.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/Rust-Single%20Binary-orange?logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/MCP-Native%20Stdio-blue" alt="MCP">
  <img src="https://img.shields.io/badge/Offline%20First-No%20API%20Key%20Needed-brightgreen" alt="Offline First">
</p>

---

## Why Koorpu Beats Legacy Job-Search Frameworks

| Dimension | Koorpu | Typical Node/Playwright Frameworks (e.g. `career-ops`) |
|---|---|---|
| **Runtime** | **Single 6.1 MB native Rust binary** (`koorpu`) | Node.js + Playwright + Chromium + Go TUI + Next.js |
| **Memory (peak footprint)** | **~2.4–2.8 MB** (verified on macOS ARM64) | 150–400+ MB with browser/JS runtime |
| **Cold start** | **`0.01 s`** (`--version`), **`0.15 s`** (`doctor`) | Seconds per CLI / browser launch |
| **Repo layout** | Clean modular Rust workspace (`koorpu-rs/crates/*`) | 200+ flat root scripts |
| **API keys / cloud** | **None required** — harness-only AI (OpenCode, Claude Code, Codex, etc.) + offline core | Usually requires paid LLM or Gemini key |
| **AI cost / billing** | **Zero in-app billing** — uses your coding harness (free/included tiers) | Paid per-token API scripts |
| **SSRF protection** | Per-hop DNS-gated **IP-pinned** redirects + `robots.txt` re-check | URL allowlist / proxy |
| **Prompt-injection guard** | `koorpu guard` (zero-width, bidi Trojan-source, Cyrillic confusables, HTML, role delimiters) | Regex / markdown fence |
| **Anti-hallucination** | `koorpu provenance` (4-state claims + local `source:` file check) + `eval_trust` suite | Prompt rule |
| **Ghost / scam vetting** | `ghost-job-vetter` skill + liveness + `guard` + explicit evidence badges | Manual / mixed |
| **MCP server** | **10 read-only/pure tools** + `initialize` safety instructions (`koorpu mcp`) | Varies per host |
| **Privacy & sharing** | Reversible local `koorpu pii scrub/restore` | Optional script |
| **Deadlines & calendar** | Built-in `deadlines` + RFC-5545 `.ics` export | Separate Node scripts |
| **Submit safety** | **Human-in-the-loop invariant** — never auto-submits | Human-in-the-loop |

> Full measured numbers in [docs/v2/BENCHMARKS.md](docs/v2/BENCHMARKS.md). Full comparison in [docs/v2/PARITY_MATRIX.md](docs/v2/PARITY_MATRIX.md).

---

## 3-Step Quick Start

### 1. Clone

> **Run your own search from a private repository.** `koorpu setup`
> (step 4 below; `/setup` in agent runtimes) writes your personal data —
> name, contact details, employment history, salary expectations — into
> **tracked** files in this repo. If this copy is for your own job search,
> create a private repository and push this code there first (or run in a
> local `--global`/`--project` workspace), and never publish to a public
> remote after populating your profile. The sensitive files (tracker,
> salary data, `input/`, application archives) are gitignored either way.
> See [SECURITY.md](SECURITY.md).

```bash
git clone -b v2 https://github.com/MaithreshVaddi-27/Koorpu.git
cd Koorpu
```

### 2. Install system dependencies (Homebrew on macOS & Linux) & build Rust binary

```bash
# macOS & Linux: uses Homebrew (`brew`) when present for python, bun, and poppler
./scripts/bootstrap.sh --install-deps --skip-tests
# the script installs the engine with a frozen lockfile
# (bun install --frozen-lockfile inside koorpu/) plus every portal CLI

# Single native Rust binary (no Node, Bun, Python, or Chromium required for core CLI/TUI/MCP)
cd koorpu-rs
cargo install --locked --path crates/cli
```

### 3. Verify everything works offline

```bash
koorpu doctor
koorpu ai-status
./scripts/check.sh   # tools/check_contribution.py — the full offline gate CI runs
```

### 4. Set up your profile & run your job search

```bash
koorpu setup                                    # guided terminal wizard (or --from-resume cv.pdf)
koorpu scrape --boards remoteok,remotive,arbeitnow
koorpu rank --query "backend rust"
koorpu deadlines --days 14
koorpu ui                                       # native low-RAM ratatui dashboard
```

> **Privacy first:** Run personal job searches inside a **private** repo or with `--global` / `--project` (`.applyos/`). All personal data (`input/`, `output/`, `workspace/`) stays local and gitignored. See [SECURITY.md](SECURITY.md).

---

## Works With Every AI Coding Agent

One canonical instruction file ([AGENTS.md](AGENTS.md)), one portable skills hub (`.agents/skills/`), and one native Rust MCP server (`koorpu mcp`) — zero duplicate prompts.

| Agent / Harness | Entry / Adapter | Native MCP |
|---|---|---|
| **OpenCode (default)** | `AGENTS.md` + `opencode.json` + `.opencode/` | `opencode.json` (`koorpu mcp`) |
| **Claude Code** | `CLAUDE.md` + `.claude/` | `.mcp.json` (`koorpu mcp`) |
| **Antigravity CLI** | `AGENTS.md` + `GEMINI.md` + `.antigravitycli/` | `.agents/mcp.json` (`koorpu mcp`) |
| **Codex CLI** | `AGENTS.md` + `.codex/` | `.agents/mcp.json` (`koorpu mcp`) |
| **Factory Droid** | `AGENTS.md` + `.factory/` | `.agents/mcp.json` (`koorpu mcp`) |
| **Any Agent Skills / MCP Host** | `AGENTS.md` + `.agents/skills/` | `koorpu mcp` (MCP `2025-11-25` stdio) |
| **No agent at all** | Standalone `koorpu` CLI & TUI | Not required |

Sync the **19 portable methodology skills** (including `ghost-job-vetter`, `cover-letter-grounded`, `company-brief`, `career-switcher-map`, `application-followup`, `non-swe-cv-check`, `posting-guard`, `echo-traps`, `resume-tailor`, `interview-prep-generator`, `upskill`, and more) into your installed agent runtimes in one command:

```bash
koorpu --global install-skills
```

---

## CLI Command Reference

| Command | Purpose |
|---|---|
| `koorpu init` | Initialize local SQLite + FTS5 workspace (`--global` or `--project`) |
| `koorpu setup` | Guided profile wizard (`--from-resume` imports local PDF via `pdftotext`) |
| `koorpu scrape` | Concurrent, robots-gated, SSRF-pinned job discovery |
| `koorpu rank` | Transparent 9-gate + 4-dimension scoring against `framework/scoring.json` |
| `koorpu guard <file>` | Scan any posting for prompt injection, hidden CSS, bidi controls, or homoglyphs |
| `koorpu provenance <file>` | Audit quantified claims in story banks/notes (`source-backed` vs `derived-unverified`) |
| `koorpu pii <scrub\|restore>` | Reversible local scrubber for emails, phones, and custom tokens |
| `koorpu deadlines [--days N]` | List upcoming application closing dates |
| `koorpu analytics` | Local, zero-telemetry application funnel metrics (response & interview rates, channels, CV versions) |
| `koorpu eligibility --ref <url>` | Auditable SHA-256 eligibility evidence records per gate for a stored posting |
| `koorpu export-seen [--output <file>]` | Deterministically export postings to schemaVersion-1 `seen_jobs.json` (`rank_verdict`) |
| `koorpu import-seen --input <file>` | Import a `seen_jobs.json` snapshot into SQLite WAL/FTS5 |
| `koorpu ics --title ... --start ...` | Export interviews or deadlines to standards-compliant `.ics` files |
| `koorpu ai-status` | Show harness-only mode (`api_key_required: false`), MCP command, and detected harnesses |
| `koorpu apply` | Generate tailored Markdown/LaTeX application pack (human reviews & submits) |
| `koorpu ui` | Launch the native `ratatui` terminal dashboard |
| `koorpu report` | Generate a CSP-hardened offline HTML pipeline report |
| `koorpu doctor` | Check workspace paths, DB, LaTeX, AI status, and agent runtimes |
| `koorpu mcp` | Run the native JSON-RPC 2.0 MCP server over stdio |

---

## Architecture (Professional Modular Layout)

```text
Koorpu/
├── koorpu-rs/                # Primary low-RAM Rust workspace
│   └── crates/
│       ├── core/              # Scoring, 9 gates, SSRF security, integrity, provenance, eligibility, analytics, PII, deadlines/ICS, SQLite+FTS5, eval_trust suite
│       ├── ai/                # Harness-only status/detection + untrusted-text fencing + JSON parsing
│       ├── providers/         # Concurrent ATS/board fetcher, robots.txt gate, IP-pinned redirects, liveness
│       ├── docgen/            # LaTeX CV/resume/cover generation + ATS text check + contentSha256 provenance
│       ├── tui/               # Optional native ratatui terminal UI
│       └── cli/               # Single `koorpu` binary (CLI + `ops.rs` + wizard + 10-tool MCP server + skill installer)
├── koorpu/                   # Canonical TypeScript/Bun parity reference & eval corpus
├── framework/                 # Canonical scoring.json, contract.json, seen_store.schema.json
├── templates/                 # ATS-safe LaTeX templates
├── tools/                     # Python parity, link, spec, and security CI guards
├── docs/
│   ├── redesign/              # Current-state audit, ADR-0016 analysis, agent ecosystem & roadmap
│   ├── strategy/              # Product vision, naming audit, competitive analysis
│   ├── architecture/          # System design, ADRs, repo structure, tech stack, agents & skills
│   ├── quality/               # Accuracy, evaluation & security architecture
│   ├── roadmap/               # P0–P4 implementation roadmap
│   ├── guides/                # Harness setup guide (OpenCode, Claude Code, Codex, Antigravity, Droid)
│   ├── v2/                    # Parity matrix, security audit, licensing, benchmarks, folder map
│   └── archive/v1-history/    # Preserved v1 phase & audit history
├── .agents/ .mcp.json         # Open Agent Skills hub + MCP config
├── .claude/ .opencode/ .antigravitycli/ .codex/ .factory/
└── input/ output/ workspace/  # Your personal data (local & gitignored)
```

---

## AI Architecture (Harness-Only — Zero API Keys, Zero Billing)

This project **does not** require paid API keys or weak small local Ollama models:

- **Use the coding agent you already have** (**OpenCode** incl. free options, **Claude Code**, **Codex CLI**, **Antigravity CLI**, **Factory Droid**, or any MCP host) connected via `koorpu mcp` + `AGENTS.md` + `.agents/skills/`.
- **Deterministic offline core:** Scraping, SSRF/`robots.txt` checks, scoring arithmetic, 9 gates, `guard`, `provenance`, `pii`, SQLite, deadlines, and `.ics` run completely locally with zero AI.
- **Full setup guide:** [docs/guides/HARNESS-SETUP.md](docs/guides/HARNESS-SETUP.md).

```bash
koorpu ai-status   # Reports mode="harness", api_key_required=false, and detected harnesses
```

---

## Documentation

### Strategy, Architecture & Quality (v2 Redesign)
- **Product Vision:** [docs/strategy/PRODUCT-VISION.md](docs/strategy/PRODUCT-VISION.md)
- **Brand Naming Audit (`Koorpu`, prior `Candimark` audit):** [docs/redesign/NAMING-AND-RESEARCH.md](docs/redesign/NAMING-AND-RESEARCH.md) · [docs/strategy/BRAND-NAMING-AUDIT.md](docs/strategy/BRAND-NAMING-AUDIT.md)
- **Competitive Analysis (vs `career-ops` & peers):** [docs/strategy/COMPETITIVE-ANALYSIS.md](docs/strategy/COMPETITIVE-ANALYSIS.md)
- **System Architecture:** [docs/architecture/SYSTEM-ARCHITECTURE.md](docs/architecture/SYSTEM-ARCHITECTURE.md)
- **Proposed Repository Structure:** [docs/architecture/REPOSITORY-STRUCTURE.md](docs/architecture/REPOSITORY-STRUCTURE.md)
- **Tech Stack & Benchmarks Plan:** [docs/architecture/TECH-STACK-EVALUATION.md](docs/architecture/TECH-STACK-EVALUATION.md)
- **Agent & Skill Architecture:** [docs/architecture/AGENT-AND-SKILL-ARCHITECTURE.md](docs/architecture/AGENT-AND-SKILL-ARCHITECTURE.md)
- **Accuracy & Evaluation:** [docs/quality/ACCURACY-AND-EVALUATION.md](docs/quality/ACCURACY-AND-EVALUATION.md)
- **Security & Privacy:** [docs/quality/SECURITY-AND-PRIVACY.md](docs/quality/SECURITY-AND-PRIVACY.md)
- **Implementation Roadmap:** [docs/roadmap/IMPLEMENTATION-ROADMAP.md](docs/roadmap/IMPLEMENTATION-ROADMAP.md)
- **Harness Setup Guide (`OpenCode`, `Claude Code`, `Codex`, `Antigravity`, `Droid`):** [docs/guides/HARNESS-SETUP.md](docs/guides/HARNESS-SETUP.md)

### Current `v2` Reference
- **ADRs:** [docs/v2/ARCHITECTURE.md](docs/v2/ARCHITECTURE.md)
- **Feature Parity vs `career-ops`:** [docs/v2/PARITY_MATRIX.md](docs/v2/PARITY_MATRIX.md)
- **Measured Benchmarks:** [docs/v2/BENCHMARKS.md](docs/v2/BENCHMARKS.md)
- **Security Audit:** [docs/v2/SECURITY_AUDIT.md](docs/v2/SECURITY_AUDIT.md)
- **Folder Structure & Agents:** [docs/v2/FOLDER_STRUCTURE.md](docs/v2/FOLDER_STRUCTURE.md)
- **Licensing & Attribution:** [docs/v2/LICENSING.md](docs/v2/LICENSING.md) · [NOTICE](NOTICE)
- **Full Setup Guide:** [SETUP.md](SETUP.md) · [CONTRIBUTING.md](CONTRIBUTING.md)

---

## License

MIT — see [LICENSE](LICENSE) and [NOTICE](NOTICE).  
Koorpu (formerly ApplyOS v2) preserves full attribution to upstream MIT projects (`ai-job-search`, `mikkelkrogsholm/skills`, and `career-ops`).
