# 08 — Resource Inventory (Existing Skills, MCP, Plugins)

> **Rule honoured:** inventory first, use second. Nothing was installed, replaced,
> or duplicated for this audit. Permissions were read before citing a resource.
> Runtime-provided global skills (the harness ECC library) are *not* project
> resources and are listed separately at the end — project work must prefer
> project-local specs (thin-pointer invariant, ADR-0001/0002).

## 1. Project skills — `.agents/skills/` (39 entries, Verified)

Portable `agentskills.io` layout. Two kinds:

**Portal-search CLIs (13)** — each: `SKILL.md` + `cli/` (`search`/`detail`,
`--format json|table|plain`, zero runtime deps, offline tests):
`linkedin-search` (reference impl., personal-use ToS warning), `naukri-search`,
`internshala-search`, `unstop-search`, `careers-search` (8 ATS boards),
`cutshort-search`, `wellfound-search`, `wayup-search` (ships `enabled:false`),
`remoteok-search`, `remotive-search`, `weworkremotely-search`, `freehire-search`,
`arbeitnow-search`. Shared plumbing: `cli-shared/src/{flags,entities,text,errors}.ts`
(no tests dir — debt D6-adjacent; all 13 import it by relative path).

**Workflow mirrors + methodology (26)** — byte-identical mirrors of `.claude/skills/`
(13: application-form-filler, echo-traps, interview-prep-generator,
job-application-assistant, job-description-analyzer, job-scraper, latex-toolchain,
offer-comparison-analyzer, posting-guard, resume-tailor, salary-negotiation-prep,
tech-resume-optimizer, upskill) enforced by `tests/test_skill_mirrors.py`, plus
12 genuine thin pointers `source-command-{setup,apply,rank,scrape,…}` → `.claude/commands/`,
plus `job-scraper`/`upskill` command-skills. `.DS_Store` currently differs between
mirrors (cosmetic, CI-ignored).

## 2. Canonical specs — `.claude/` (Verified)

- `commands/` (12): setup, apply, rank, interview, outcome, expand, gmail-sync,
  html-report, notion-sync, add-portal, add-template, reset. Plus skill-backed
  `/scrape` (`.claude/skills/job-scraper/SKILL.md`) and `/upskill` → 14 workflows.
- `skills/` (14 dirs): above mirrors' sources + `job-application-assistant/01–05,07–09.md`
  (06 deliberately deleted, `9eefe04`) + `search-queries.md` (market×stage matrix).
- `agents/` (3, read-only): `posting-fetcher`, `posting-scorer`, `cv-reviewer`.
- `settings.json`: 24 narrow Bash/Skill allowlist entries (parity-enforced, §03 S5).

## 3. Runtime adapters (Verified)

| Runtime | Surface | Files |
|---|---|---|
| OpenCode | `.opencode/command/*.md` (14 thin pointers) + `.opencode/agent/*.md` (3, mirrors of `.claude/agents`) + `opencode.json` (23 allowlist entries) | 18 files |
| Factory Droid | `.factory/droids/*.md` (3 read-only droids); commands via `.agents/skills/source-command-*` + AGENTS.md routing | 3 files |
| Codex CLI | `.codex/agents/*.toml` (3 read-only mirrors) + AGENTS.md routing | 3 files |
| Claude Code | `.claude/` native (above) | — |
| FreeBuff / Antigravity / ZCode | `AGENTS.md` + `.agents/skills/` auto-discovery (no dedicated dir) | — |
| MCP hosts | `.agents/mcp.json` → `applyos-rs mcp` stdio | 1 entry |

## 4. MCP servers

| Server | Transport/tools | Status |
|---|---|---|
| `applyos` (`.agents/mcp.json` → `applyos-rs mcp`) | stdio JSON-RPC 2.0; 6 tools: `applyos_doctor`, `applyos_rank`, `applyos_detail`, `applyos_tracker_list`, `applyos_upskill`, `applyos_interview_prep` (`crates/cli/src/mcp.rs:12-83`) | In-repo, offline-tested (`mcp.rs:286+`). TS `applyos mcp` does **not** exist (Rust-only) — drift noted §01 A1c |
| Gmail (`gmail.search`, `gmail.thread`) | Runtime-provided binding (Phase 8 capability model); fallback = manual `applyos tracker set` | **Not in repo — unaudited**; approval-gated writes |
| Notion (`notion.database`, `notion.page`) | Runtime-provided; one-way, filenames-only | **Not in repo — unaudited** |

No other MCP servers are declared in this repo. The development harness exposes many
MCP servers (browser, graph, memory, etc.) — those are *auditor* tools, not ApplyOS
resources, and must not be wired into the product without a threat-model update (§03).

## 5. Engine-internal reusable resources (Verified)

- `framework/scoring.json` + `contract.json` + `seen_store.schema.json` (shared truth).
- `applyos/packages/provider/registry.yaml` — 16 boards, 8 seeded companies.
- `applyos/evals/` — corpus (29 items) + 4 runners + baseline (see §06 D6 for limits).
- `tests/fixtures/parity/` — 9 shared Py/TS/Rust fixtures (gate 35, profile 20,
  dedupe 10, score 5, explain 4, weights, remoteok payload, tracker rows, smoke postings).
- `examples/example-search/` — worked portal example + contract test (contribution funnel).
- `templates/cv-stock/` — moderncv CV (2 pp) + resume (1 pp), CI-compiled on 2 TeX legs.
- `tools/` (15 scripts) — guards/validators listed in §01 §2.4; each covered by ≥1 test file.
- Docs: ADRs 0001–0011, `IMPLEMENTATION_STATUS.md`, hybrid packets H1–H3 (all DONE),
  `docs/research/competitive-analysis.md` (predecessor to §02 here).
- `applyos/skills/` (4 engineering skills: karpathy-guidelines, security-review,
  systematic-debugging, tdd) — contributor-facing, installed by `install-skills`.

## 6. Permission posture for reuse

New work must stay inside existing allowlists (`.claude/settings.json` ↔ `opencode.json`,
guard-enforced): portal CLIs, `rank_state.py`, `verify_pdf.py`, `tools/salary_lookup.py`,
`robots_check.py`, `pdftotext/pdfinfo`. Notably **not** allowlisted today (fail-safe
prompting): `applyos`/`applyos-rs` binaries, `lualatex`, `cargo`, `bun test` at root.
Any Phase 0–3 packet needing a new pre-approval must update both files + guards together.

## 7. Harness/global skills (context only — not project resources)

This session's runtime also exposes a large global skill library (ECC agents/skills:
planner, architect, tdd-guide, security-reviewer, code-reviewer, python/rust/typescript
reviewers, etc.) and project-adjacent skills with the same names as project skills
(e.g. a global `job-application-assistant`, `latex-toolchain`, `resume-tailor`).
**Project rule:** `.claude/` specs win; global skills may assist *development* of
ApplyOS (review, testing) but must never become a second copy of a workflow in-tree.
No global skill was installed or copied for this audit.
