# Architecture proposal, folder tree & migration plan — 2026-12-26

Verdict up front: **keep the hybrid architecture; do not rewrite, do not
rename folders wholesale.** The repo already implements the target shape
(ADR-0001…0013, commits `524a22f`…`311dfee`). The work that remains is
convergence + conformance, gated, in the order below. This file is the
proposal to approve before any major implementation (mission §"Present …
before major implementation").

## 1. Target architecture (unchanged in kind, tightened in conformance)

```
harnesses (OpenCode · Claude Code · Codex · Antigravity · Droid · none)
   │  AGENTS.md routing │ .agents/skills (SKILL.md) │ applyos-rs mcp (stdio)
deterministic core — one binary, harness-only AI, zero API keys
   ├─ core      gates/scoring (framework/scoring.json) · integrity/guard ·
   │            provenance · pii · deadlines/ics · SQLite+FTS5 · eval_trust
   ├─ providers ATS/boards fetch · robots gate · SSRF IP-pinned redirects · liveness
   ├─ docgen    LaTeX CV/resume/cover · final-PDF ATS facts · claim manifest
   ├─ ai        harness detection · untrusted-text fencing (no key, no billing)
   ├─ tui       ratatui dashboard
   └─ cli       applyos-rs commands · ops · wizard · skills installer · MCP server
contracts: framework/{scoring,contract,seen_store.schema}.json ── read by
           Rust (front door, ADR-0011) + TS parity ref + Python tools + specs
specs:     .claude/commands + .claude/skills (canonical prose) ── thin pointers
           in .opencode/.codex/.factory/.antigravitycli (ADR-0002)
data:      input/ workspace/ output/ (+ .applyos/ project mode) — local only
```

Tech choice (objective, per layer — no rewrite justified):
**Rust** = distribution/CLI/MCP/TUI/default engine (single binary, rustls,
bundled SQLite; measured 6.1 MB / ~0.01 s `--version` per `docs/v2/BENCHMARKS.md`).
**TypeScript/Bun** = canonical parity reference + zero-dep portal CLIs until
H3 packet gates pass (ADR-0011); retiring it before parity is proven would
delete the safety net. **Python** = PDF-text verification + CI guards +
state tool where `pypdf`/Poppler already live; no reason to port `verify_pdf`.
**LaTeX** stays for documents (final-PDF ATS check is the differentiator).

## 2. Folder tree (proposed end-state = current tree, with 4 moves only)

```
applyos-rs/crates/{core,ai,providers,docgen,tui,cli}/   ← unchanged; split
        main.rs/scoring.rs monoliths WITHIN crates as hunks are touched (F6)
applyos/            ← parity reference until H3 gates pass, then archive (ADR-0011)
framework/          ← unchanged (single scoring/contract source)
.agents/skills/     ← canonical portable skills (fix F4/F9); cli-shared stays code-only
.claude/ .opencode/ .codex/ .factory/ .antigravitycli/  ← thin pointers, unchanged names
tools/ tests/ templates/ examples/ input/ output/ workspace/  ← unchanged
docs/redesign/      ← this pack (new); docs/architecture/current-state.md marked
                      HISTORICAL → archive in a later approved cleanup (F8), not now
```

Forbidden names stay forbidden (`.claude/`, `.agents/skills/`, … are
harness discovery paths — renaming them breaks every agent, PROJECT_MAP).

## 3. Agent compatibility matrix (verified against vendor docs 2026-12-26)

| Surface | OpenCode | Claude Code | Codex | Antigravity | Factory/other |
|---|---|---|---|---|---|
| Instructions | `AGENTS.md` + `opencode.json` | `CLAUDE.md`+`AGENTS.md` | `AGENTS.md` | `AGENTS.md`+`GEMINI.md` pointer | `AGENTS.md` |
| Skills discovery | `.opencode/skills`, compat `.claude/skills`+`.agents/skills` | `.claude/skills` (+`.claude/commands` legacy) | `.agents/skills` (cwd→root), `~/.agents/skills` | `.agents/skills` (default), `~/.gemini/config/skills` wins | `.agents/skills` |
| Skill ID rule | path-derived ID | folder or `name:` field | `name:` (spec: = directory) | folder name (spec-aligned) | directory |
| Invocation | `@skill-id` / skill tool | `/skill-name`, auto by description | `$skill` explicit (≥0.176 name-only list) | `/skill-name`, auto | per host |
| MCP | `.agents/mcp.json` stdio | `.agents/mcp.json` | same entry, plugin packaging avail. | same (MCP servers doc) | same |
| Subagents | `.opencode/agent/*.md` | `.claude/agents/` | `.codex/agents/*.toml` | personas/custom subagents | `.factory/droids/*.md` |
| Known gap today | F4 ID≠Claude `/scrape` | F4 name override | description-trigger unreliable ≥0.176 | F9 24 KB preload (job-scraper) | — |
| Install/update workflow | `applyos-rs --global install-skills` + repo-committed skills | same + `/plugin` for distribution | same + `$skill-installer`/plugins | same + marketplace/plugins | git pull |

## 4. ADRs

Existing (keep): 0001 specs-are-implementation · 0002 thin pointers ·
0003 local-first · 0004 deterministic-core/optional-AI · 0005 LaTeX ·
0006 portal contract · 0007 converge engine+specs · 0008 single provider ·
0009 one scoring model · 0010 persisted explanations · 0011 hybrid Rust
front door · 0012 canonical score semantics · 0013 seniority/degree evidence.

Proposed (write on approval, numbers next free):
- **ADR-0014 MCP 2025-11-25 conformance** — negotiate `protocolVersion`
  (echo client's supported version, fall back to 2025-11-25), add tool
  `annotations` (readOnly/destructive/idempotent hints per tool; all 9 tools
  are read/pure computations over local state ⇒ `readOnlyHint:true`), keep
  server capabilities minimal (`tools` + `logging`), safety `instructions`
  retained. Additive, no tool renames.
- **ADR-0015 Skill portability conformance** — `name` = directory for every
  portable skill (fixes `job-scraper`, F4) with an explicit per-harness
  invocation-alias decision (`/scrape` preserved via Claude `name:` override
  *or* documented as `/job-scraper` everywhere — decide before touching);
  add `skills-ref validate` + Antigravity size budgets (≤500 lines body,
  references/ overflow) to `lint_skills.py`/CI.
- Naming adoption is **not** an ADR until trademark clearance returns
  (NAMING-AND-RESEARCH §3); a placeholder decision record lives there.

## 5. Product roadmap (prioritised; accuracy > feature count)

**P0 — restore a truthful green baseline (blockers, in order)**
1. Land the in-flight patch correctly: fix F1 (negation-aware scam phrases,
   e.g. window like `bond_gate`), resolve F2 (`spec_parity` invariants +
   fixtures for word-boundary scoring), rerun Python+Rust suites.
2. Reconcile the 5 pre-existing failures (F3): for each pair decide
   test-vs-artifact (README strings, NOTICE upstream line, `GEMINI.md`
   policy) — one-line owner calls, then update the stale side.
3. MCP conformance (ADR-0014): version negotiation + annotations.

**P1 — portability & maintainability**
4. ADR-0015 skill conformance (F4/F9) + `skills-ref validate` in CI;
   split `job-scraper/SKILL.md` (29 KB) detail into `references/`.
5. Split `main.rs`/`scoring.rs` monoliths opportunistically in touched
   hunks only (pattern: existing `ops.rs` extraction).

**P2 — product depth (vision gaps, each behind parity/eval gates)**
6. Eligibility verification record: re-fetch official posting (robots/SSRF
   gated), extract structured eligibility fields with quoted evidence +
   4-state provenance (`verified/inferred/unknown/not-evaluated`) shown in
   rank explanations; stale-posting re-check before `/apply`.
7. Dedupe/liveness property tests (≥500 ATS URL fixtures); employer-registry
   refreshable index instead of a bundled snapshot (career-ops lesson).
8. Scheduled dependency audit (`cargo audit`, `bun audit`, pip) in CI.

**P3 — brand (external gate)**
9. Trademark clearance (IP India/WIPO/USPTO 9/35/42 + Class-5 phonetic),
   buy `candimark.dev`, then one atomic rename commit (repo, crates, binary,
   docs) with redirects. Estimated blast radius: grep `applyos` ≈ everywhere
   — hence last, and separately approved.

Explicit non-goals carried from target-architecture §7: hosted service,
telemetry, auto-apply/submit, GUI/web app, HTML+Playwright documents.

## 6. Migration plan (additive before subtractive; rollback = revert branch commit)

| Stage | Change | Verify (must pass before next stage) | Rollback |
|---|---|---|---|
| M0 | This pack only (`docs/redesign/`) | `tools/check_links.py` | delete dir |
| M1 | P0-1 fix user patch (F1/F2) | `cargo test -p applyos-core integrity scoring`; `python -m unittest tests.test_spec_parity tests.test_skill_mirrors` | revert hunk |
| M2 | P0-2 test/artifact reconciliation (F3) | full `python -m unittest discover -s tests -t .` green (or failures individually waived in writing) | revert file |
| M3 | ADR-0014 MCP | live probe: negotiate `2025-11-25`, annotations present, 9 tools unchanged | revert `mcp.rs` |
| M4 | ADR-0015 skills | `skills-ref validate` all; per-harness invocation smoke (`/scrape` or agreed alias in Claude+OpenCode+Codex+Antigravity) | revert frontmatter |
| M5 | P1 monolith splits | `cargo test` workspace; binary-smoke CI job | revert split |
| M6 | P2 eligibility record | eval gates/dedupe suites green; golden explanation fixtures | feature-flag off |
| M7 | P3 rename (separate approval) | full suites + release binary smoke on 3 OS | keep old binary name alias one release |

Existing hybrid packets H1–H3 (`docs/roadmap/hybrid-build-packets/`) remain
the convergence mechanism for TS→Rust parity — this plan does not fork them.

## Decision needed before M1+

1. Approve P0 order (fix in-flight patch → reconcile baseline tests → MCP)?
2. `job-scraper`: keep Claude `/scrape` via `name:` exception, or align all
   harnesses to `/job-scraper` (ADR-0015)?
3. Confirm Candimark remains the working brand (Vettora rejected, §NAMING)
   pending counsel — no rename in this branch until M7 approval.
