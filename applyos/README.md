# ApplyOS Engine

The deterministic core of ApplyOS: a zero-runtime-dependency Bun workspace that
powers both the `applyos` command-line tool and the agent workflows. It is
local-first and contains no personal data.

## Layout

### Applications

| Path | Description |
|---|---|
| `apps/cli` | The `applyos` binary. Stable, additive-only command surface: `init`, `setup`, `install-skills`, `uninstall-skills`, `scrape`, `rank` (including `--judgment` and `--liveness`), `apply` (including `--batch`, `--compile`, `--answers`, `--cover`, and `--judgment`), `latex`, `tracker`, `snapshot`, `questions`, `patterns`, `report`, `profile validate`, `eval`, `doctor`, and `contract`. Works both globally (`--global`) and per-project (`--project`), without requiring any AI agent. |
| `apps/tui` | `applyos-tui`, a read-only terminal view. `pipeline` groups applications by status from the tracker snapshot; `shortlist` and `detail` read `/rank`'s output (`workspace/seen_jobs.json`) and show score, band and gaps, with `detail` addressed by posting URL. A caller can inject its own `scoreSource`. A workspace with nothing ranked says so and points at `applyos rank`. No framework, no write path. |

### Packages

| Path | Description |
|---|---|
| `packages/core` | Shared contracts and utilities: `JobPosting` types, polite fetch with deadlines/backoff/jitter and `Retry-After`, robots gate with TTL and sitemap discovery, deduplication, fair-slice interleave, byte-preserving tracker writer, snapshot, schema validation for the seen store, and `json`/`table`/`plain` formatters. |
| `packages/provider` | The single provider SDK implementation per board, plus `registry.yaml` as the one source of truth for boards and seeded company career sites. Sixteen entries: six aggregators and ten ATS providers (including `ashby`, `salesforce`, `eightfold`, `darwinbox`, and `keka`). |
| `packages/company-scraper` | Employer career-site adapters (Greenhouse, Lever, SmartRecruiters, Workday, Amazon) and eight seeded companies, including live-verified Workday and Greenhouse tenants. |
| `packages/portals` | Six thin aggregator adapters (RemoteOK, Remotive, We Work Remotely, Unstop, freehire, Arbeitnow) over the provider SDK. |
| `packages/matching` | The explainable ranker: nine gates, four weighted dimensions, and five verdict bands. Gates without evidence report `not evaluated` rather than inventing a finding. |
| `packages/docgen` | The application factory and Document Manifest: keyword gaps are listed, never stuffed; posting-integrity findings, the evidence-verified answer pack, and the default-off cover mode also live here. |

### Evaluation

`evals/` holds a redacted, provenance-tagged corpus and four offline deterministic
runners (gates, deduplication, documents, ranking) with a committed baseline and
a CI tolerance gate. See `docs/engineering/evaluation.md` at the repository root.

## Design principles

- **One implementation per board.** Portal CLIs and engine commands are thin surfaces over the provider SDK.
- **One scoring model.** The ranker, the Python tooling, and the workflow specs all read the canonical tables in `framework/scoring.json`; `tools/spec_parity.py` fails if they drift. Every score the writer persists also carries a per-dimension explanation (`modelVersion`, weights, raw, contribution, `evidence` or `null`, status, the gates with verdicts and notes) — the TUI shows it, and the store must satisfy `framework/seen_store.schema.json` before it is replaced.
- **No invented data.** `postedDate: null` stays null, and gates that cannot be evaluated say so explicitly.
- **Polite by default.** Public endpoints only, bounded pagination, pacing between hosts, and a robots gate (cached per origin with a one-hour TTL, evicted on expiry, and refetched to decide; sitemaps are discovery only).

## Installation (Global & Per-Project)

```bash
cd applyos && bun install --frozen-lockfile
cd apps/cli && bun link                 # makes `applyos` available globally

# Install ApplyOS data dir, bundled career/engineering skills, and read-only subagents globally:
applyos init --global
applyos setup --global --name "Your Name" --email "you@example.com" --skills "Python,SQL"

# Or isolate inside a specific project folder (.applyos/ + project runtime dirs):
applyos init --project
applyos apply "<url>" --description "..." --compile
```

ApplyOS automatically detects whichever existing LaTeX installation you already have (`lualatex`, `xelatex`, or `pdflatex` across MacTeX, TeX Live, TinyTeX, MiKTeX, or `APPLYOS_LATEX_CMD`) and keeps `.tex` + Markdown outputs if none is installed.

## Development

```bash
bun install --frozen-lockfile
bun test
bun run apps/cli/src/cli.ts doctor
bun run apps/cli/src/cli.ts eval --format json
```

CI runs the engine checks on Ubuntu, Windows, and macOS (`applyos-checks`).
Module origins are recorded in `PROVENANCE.md`.
