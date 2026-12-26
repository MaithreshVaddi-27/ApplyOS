# ApplyOS Project Map

One page that says what every folder is for, what you put where, and where
results come out. The README's [Project structure](README.md#project-structure)
section carries the short version; this file is the authoritative one.

## The 30-second version

1. **You provide**: your resume, diplomas, LinkedIn export, references, and any
   saved job postings → drop them in [`input/`](input/README.md).
2. **Run** `/setup` (builds your profile), then `/scrape` → `/rank` → `/apply`.
3. **You get back**: tailored CVs and compiled PDFs in `output/cv/`, per-application
   archives in `output/applications/`, research in `output/research/`, and reports
   in `output/reports/`. The pipeline's state lives in `workspace/`.

```
input/  ──▶  /setup  ──▶  /scrape ─▶ /rank ─▶ /apply ──▶  output/
(profile)   (profile      (jobs)   (scores)  (CV/PDF,    (tailored CV,
 files)      files)                          archive)     archives, reports)
                                     all pipeline state: workspace/
```

```mermaid
flowchart LR
    input["input/\nprofile files"] --> setup["/setup\nprofile"]
    setup --> scrape["/scrape\n13 portal CLIs + careers"]
    scrape --> seen["workspace/seen_jobs.json"]
    seen --> rank["/rank\n9 gates + weights"]
    rank --> seen
    rank --> apply["/apply\ndrafter-reviewer, lualatex"]
    apply --> cv["output/cv/\n.tex + .pdf"]
    apply --> archive["output/applications/\nper-app archive"]
    archive --> interview["/interview\nprep pack"]
    archive --> outcome["/outcome\ntracker + follow-ups"]
    outcome --> tracker["workspace/job_search_tracker.csv"]
    tracker --> report["/html-report\ndashboard"]
    subgraph engine["koorpu-rs/ native Rust core"]
        escrape["scrape"] --> erank["rank / guard / provenance"] --> eapply["apply / deadlines / ics"]
        erank --> emcp["mcp (10 tools) / tui / ai-status"]
    end
    engine -.-> scrape
    emcp -.-> tui["ratatui TUI + harness MCP"]
```

## Folders

### `input/` — what YOU provide (personal, gitignored)

| Subfolder | Put here | Read by |
|---|---|---|
| `cv/` | Your current resume (`.pdf` preferred; convert `.docx`) | `/setup` Path A, `/expand` |
| `linkedin/` | LinkedIn profile export (PDF/HTML) | `/setup` Path A |
| `diplomas/` | Degree certificates, transcripts | `/setup` Path A |
| `references/` | Recommendation letters, referee contacts | `/setup` Path A |
| `postings/` | Job posting text you saved yourself | `/apply`, `/rank` |

See [`input/README.md`](input/README.md) for formats and the step-by-step.

### `output/` — what the framework generates (personal, gitignored)

| Subfolder | Written by | Contains |
|---|---|---|
| `cv/` | `/apply` | Tailored `main_<company>_<role>.tex`/`.pdf` and `resume_*` |
| `applications/` | `/apply`, `/outcome`, `/interview` | One `<company>_<role>/` archive per application: posting, drafts, outcomes, prep packs |
| `research/` | `/apply` Step 3, `/interview` Step 2, manual searches | `company_research` cache JSON + shareable search-result notes |
| `reports/` | `/html-report`, `/upskill` | HTML dashboards, skill-gap reports |

### `workspace/` — pipeline state (personal, gitignored)

| File | Owner | Holds |
|---|---|---|
| `seen_jobs.json` | `/scrape`, `/rank` | Every posting seen, scores, verdicts, deadlines |
| `job_search_tracker.csv` | `/outcome`, `/apply`, `/gmail-sync` | The application tracker (one row per application) |
| `question_memory.jsonl` | `applyos apply --answers` | Application-form questions asked and whether a quote-verified answer was filled (the never-answered list) |
| `gmail_sync/` | `/gmail-sync` | Sync state (processed message IDs) |

### Agent & runtime folders (fixed names — never rename)

| Folder | Runtime | Role |
|---|---|---|
| `.claude/` | Claude Code | `commands/` (the 12 slash commands), `skills/` (methodology skills), `agents/` (read-only subagents), `settings.json` |
| `.agents/mcp.json` | FreeBuff & MCP hosts | Native `koorpu mcp` JSON-RPC 2.0 `stdio` server entry |
| `.agents/skills/` | Droid, FreeBuff, Codex, Antigravity, OpenCode, Claude Code | Portable `agentskills.io` hub: 13 portal-search CLIs, byte-identical skill mirrors, and 12 `source-command-*` thin command wrappers |
| `.opencode/` | OpenCode | Command adapters (`command/`) + read-only subagents (`agent/`), thin pointers to `.claude/` specs |
| `.factory/` | Factory Droid (`droid`) | Read-only custom droids (`droids/*.md`); commands and skills load natively via `.agents/skills/` and `AGENTS.md` |
| `.codex/` | Codex CLI | Agent mirrors (`agents/*.toml`) |
| `.antigravitycli/` | Antigravity CLI | Thin pointer to `AGENTS.md`, `.agents/skills/`, and `koorpu mcp` (plus root `GEMINI.md`) |
| `.github/` | CI | Lint + security guards + Python/TS/Rust suites on 3 OSes + docs/link check + LaTeX smoke (incl. bookworm leg) + isolated binary smoke; tag-gated `release.yml`; single long-lived branch (`main`) only — no Dependabot branch automation |

The workflow logic lives in the markdown specs (`.claude/commands/` and
`.claude/skills/`) — they are the implementation. `.agents/skills/<portal>-search/cli/`
holds the runnable Bun CLIs that touch the job boards.

### Framework internals (tracked, shared)

| Path | Role |
|---|---|
| `koorpu-rs/` | Primary native Rust workspace (`crates/{core,ai,providers,docgen,tui,cli}`) powering `koorpu` CLI (`guard`, `provenance`, `pii`, `deadlines`, `ics`, `ai-status`), TUI (`ratatui`), and harness-only `mcp` stdio server (10 tools) |
| `koorpu/` | Legacy TypeScript/Bun workspace (`apps/{cli,tui}`, `packages/*`, `evals/`) — retained as canonical parity reference until `evals/parity/` migration completes |
| `framework/` | Canonical scoring tables (`scoring.json`) and the seen-store schema, read by specs, Python tooling, and both engines |
| `.applyos/` (gitignored) | Project-isolated workspace created by `koorpu --project` (`profile/`, `workspace/applyos.db`, `input/`, `output/`) |
| `templates/cv-stock/` | The stock LaTeX CV, resume, and governed cover-letter template the framework compiles and tailors from |
| `examples/` | Worked examples (the `example-search` provider template) |
| `assets/` | Brand assets (the ApplyOS mascot used in the README) |
| `templates/` | Custom CV/resume templates registered via `/add-template` |
| `tools/` | Python tooling: `rank_state.py` (state engine), `security_guards.py`, `verify_pdf.py`, `lint_skills.py`, `robots_check.py`, `check_links.py` |
| `tests/` | The Python test suite pinning the contracts above |
| `scripts/` | `bootstrap.sh` / `bootstrap.ps1` (one-command setup), `check.sh` / `check.ps1` (one-command verification), `hybrid-smoke.sh` / `hybrid-smoke.ps1` (isolated binary smoke, mirrored) |
| `docs/` | `redesign/` (current audit, ADR-0016, `Koorpu` naming & roadmap), `strategy/` (vision, prior naming audit, competitive audit), `architecture/` (system, repo structure, tech stack, agents/skills, ADRs), `quality/` (accuracy & security), `roadmap/`, `guides/` (`HARNESS-SETUP.md`), `v2/`, and `archive/v1-history/` |
| `tools/salary_lookup.py` + `salary_data.json` (you create, at the repo root) | Salary benchmarking; `salary_data.example.json` at the root is the starter. Invocation is `python tools/salary_lookup.py …` (`/setup`, `/apply`, permission allowlists pin this path) |

## Who writes where (quick reference)

| Command | Reads | Writes |
|---|---|---|
| `/setup` | `input/**` | `.claude/skills/job-application-assistant/01-*`…`09-*`, `CLAUDE.md`, `search-queries.md` |
| `/scrape` | portal CLIs, `search-queries.md` | `workspace/seen_jobs.json`, `output/applications/` (skipped-application docs) |
| `/rank` | `workspace/seen_jobs.json` + tracker | `workspace/seen_jobs.json` (scores/verdicts) |
| `/apply` | posting, profile files, `output/research/` | `output/cv/`, `output/applications/<company>_<role>/`, `workspace/job_search_tracker.csv` |
| `/outcome` | tracker, `output/applications/` | tracker, archive `outcome.md`, `output/reports/` |
| `/interview` | archive, `output/research/` | `output/applications/<company>_<role>/interview_prep_<stage>.md` |
| `/html-report` | tracker, `output/applications/` | `output/reports/application-dashboard.html` |
| `/upskill` | tracker, `workspace/seen_jobs.json` | `output/reports/upskill/report-*.md` |

## Personal data: what never leaves the machine

`input/**` (except README/gitkeeps), `output/**` (except gitkeeps and the
tracked `output/research/*.md` search notes), `workspace/**`, `salary_data.json`.
These rules are pinned in `tools/security_guards.py` and enforced by CI — see
[SECURITY.md](SECURITY.md).
