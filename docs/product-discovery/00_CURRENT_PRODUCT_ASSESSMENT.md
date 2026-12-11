# 00 — Current Product Assessment

> Evidence: repo inspected 2026-12-11 (`README.md`, `PROJECT_MAP.md`, `CLAUDE.md`,
> `docs/IMPLEMENTATION_STATUS.md`, `docs/PROJECT_BLUEPRINT.md`, `framework/scoring.json`,
> source trees). Python suite re-run this session: `OK (skipped=1)`.
> TS/Rust/portal counts below are the ledger's 2026-12-11 numbers — **not re-run this session**.

## What it is

Local-first job-search pipeline: `input/` → `/setup` (profile) → `/scrape` (13 portal CLIs,
market×stage matrix) → `workspace/seen_jobs.json` → `/rank` (9 gates, 4 dimensions, 5 bands)
→ `/apply` (drafter→reviewer→LaTeX→ATS text-layer check) → tracker / outcome / interview /
html-report. Three implementations share one scoring table (`framework/scoring.json`,
`scoringVersion 1.0.0`), parity-enforced (`tools/spec_parity.py`, 0 known differences):

| Layer | Size | Role |
|---|---|---|
| Specs `.claude/commands/` + skills | ~2.9k lines, 12 commands | Canonical workflow prose; what agents execute |
| TS engine `applyos/` | ~24k lines (887 tests, ledger) | Provider SDK (16 boards), matching, docgen+manifest, evals, TUI |
| Rust `applyos-rs/` | ~9.5k lines (45 tests, ledger) | CLI/TUI/MCP binary, SQLite/FTS5, 3-OS v0.1.0 release |
| Python `tools/` | ~4.8k lines (691 tests) | `rank_state.py`, `verify_pdf.py`, guards/lint/parity |

## Genuinely works (verified in source/tests)

- **Explainable ranking:** 9 gates (eligibility/language hard-stop; stipend/batch/bond/
  notice/CTC/timezone/location), stage weights student 30/15/15/40 → remote-global 30/25/15/30,
  bands 75/60/45/30. Per-dimension contributions + quoted evidence (`explain.ts`); missing
  evidence reported as `not evaluated`, never invented.
- **No-fabrication docgen:** claim traces + `contentSha256` Document Manifest cross-checked
  against extracted PDF text (`verify_pdf.py --check-ats/--manifest`); exact page budgets
  (resume 1p, CV 2p) asserted in CI on two TeX Live legs.
- **Providers:** 13 zero-dependency portal CLIs (565 tests, ledger) over one SDK impl per
  board (`registry.yaml`, 16 entries); SSRF host guards, robots policy, atomic writes.
- **Agent interop:** thin-pointer adapters (`.claude/.opencode/.factory/.codex` +
  `.agents/skills/source-command-*`), one invocation contract
  `applyos <cmd> --format json`, Rust MCP stdio server (6 tools). Enforced by tests, not docs.
- **Evals:** offline corpus, 4 runners, CI tolerance gate (`applyos/evals/`).

## Incomplete / partial (not marketing gaps — stated in-repo)

| Item | Evidence |
|---|---|
| Salary benchmarking | `PARTIAL`: `salary_data.json` absent; step skipped (`IMPLEMENTATION_STATUS.md` §6) |
| Gmail / Notion sync | Capability-based; no binding → clean exit + manual `tracker set` |
| Behavioral/career scores | Require agent-supplied `--judgment` JSON; without it they contribute 0 and are labelled incomplete (`score.ts:137-167`). Deterministic core alone cannot fully rank. |
| Naukri | Bot-gated server-side; `site:naukri.com` WebSearch fallback |
| Cover letter | Deleted 2026-10-09 (`06-*.md`), re-added default-off (`apply --cover`); not in default spec flow |
| Seeded companies | 8 in `registry.yaml` (career-ops: 180+) |
| Distribution | Clone + Rust + Bun + Python + LaTeX; `bootstrap.sh` mitigates, doesn't remove |

## Structural assessment

The core risk is **triple maintenance**: every scoring/gate/provider rule lives in spec prose,
TS, and Rust (Python tooling is a fourth reader of `scoring.json`). Parity gates keep them
honest but make every change 2–3 edits + fixture work. Hybrid packets H1–H3 are DONE
(ADR-0011), so consolidation is now a decision, not a research question — see
`10_DECISION_LOG.md` (Rust core, freeze TS).

Verified strengths worth protecting: parity harness, CI-enforced privacy (gitignore +
allowlist guards), eval corpus labelled before code, LaTeX determinism. These are the
differentiators competitors cannot retrofit cheaply.
