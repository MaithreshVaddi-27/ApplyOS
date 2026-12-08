# Hybrid Update Proposal — 2026-12-08 (P4 amendment, for approval)

**Status:** Accepted 2026-12-08 (maintainer approval). Recorded as [ADR-0011](adr/0011-hybrid-rust-front-door.md). Build work proceeds packet-by-packet from [hybrid-build-packets](../roadmap/hybrid-build-packets/README.md); each packet is independently approvable and stops at its gate.
**Inputs:** [BRANCH_VERIFICATION_2026-12-08.md](../archive/audit/BRANCH_VERIFICATION_2026-12-08.md), `rust-anything analyze applyos`, local binary measurements, skills loaded 2026-12-08 (`rust-anything`, `architecture-designer`, `migration`).

## 1. Recommendation in one paragraph

Adopt a **hybrid**: TS/Python remains the canonical, fully-tested core; Rust becomes the **distribution binary and store/TUI shell**, earning each additional unit only through a recorded parity gate (fixture behaviour recorded from TS, diffed against Rust, shadow-run, then cut over). This is `rust-anything`'s whole-app "front door + lift" shape, with per-unit `record → diff → bench → shadow → gate` discipline, and `migration`'s expand → migrate → verify → contract sequencing. Full Rust migration is explicitly **not** proposed; neither is discarding the existing 7,313 LOC of Rust.

## 2. Research notes (honest limits)

- Web search was quota-blocked (HTTP 402) and the Bun executables doc URL 404'd on 2026-12-08; substituted local measurement, which is stronger evidence for this repo anyway.
- **Bun compile measured:** `bun build applyos/apps/cli/src/cli.ts --compile` → **84 MB** binary that **fails standalone**: `framework/scoring.json not found` (the TS engine walks the filesystem for framework files; they are not embedded). Fixable in TS (embed assets), but today the Bun binary is not a standalone distribution.
- **Rust binary measured:** 9.2 MB release; `doctor` works from an isolated cwd. **But** `find_scoring_model` (`applyos-rs/crates/cli/src/main.rs:409-419`) silently falls back to `ScoringModel::default()` when `framework/scoring.json` is missing, where TS throws loudly. Outside a repo, Rust `rank` can therefore score with a divergent default model — exactly the drift the parity gate must catch first.
- Existing Rust was hand-written: no `cases.jsonl` recordings, no per-unit gate evidence in tree. The hybrid process below retrofits that discipline unit-by-unit rather than trusting the current parity claims.
- `rust-anything` 5.2.0 is installed and healthy (`rust-anything doctor`: cargo/node/python OK, MCP server answering; the Claude Code skill copy is flagged outdated, CLI is usable). No dependency installation needed.

## 3. Target architecture (hybrid)

```mermaid
flowchart TB
    subgraph contract["Canonical contract — single source of truth"]
        SC["framework/scoring.json + seen_store.schema.json"]
        FX["Recorded fixtures: dedupe, scoring, tracker CSV, provider payloads"]
        SP[".claude/ specs (judgment layer, agent-optional)"]
    end
    subgraph ts["TS/Bun engine — canonical implementation"]
        TS["applyos/ packages + apps/cli (707 tests)"]
        PY["Python tools: guards, verify_pdf, rank_state (stdlib)"]
    end
    subgraph rs["Rust applyos-rs — distribution shell + gated units"]
        SHELL["init/doctor/update/uninstall, platform paths, SQLite+FTS5 store, TUI, MCP stdio"]
        PORTED["Ported units (only after record/diff/gate): scoring, dedupe, tracker, stable provider parsers"]
    end
    contract --> TS & PY & PORTED
    TS -.->|shadow compare| PORTED
    PORTED --> SHELL
    TS & PY -->|source install| USER["User: git clone + bun/python/lualatex"]
    SHELL --> BIN["User: single 9.2 MB binary, no Bun/Python"]
```

Rules:
- **One contract, three implementations max, fixtures decide.** `framework/scoring.json` and recorded fixtures are the arbiter; a Rust unit that disagrees with fixtures is wrong, never "close enough" (rust-anything: never loosen a verdict to turn it green).
- **End-state per unit** (rust-anything `bridge --end-state`): `replace` for units inside the standalone binary; `keep` for spec-coupled TS/Python (cli orchestration, prompts, LaTeX glue, `verify_pdf.py`, `security_guards.py`, portal-skill CLIs).
- **Missing-file behaviour is part of the contract:** Rust must fail loudly like TS when `framework/scoring.json`/`registry.yaml` cannot be found or embedded — the silent `ScoringModel::default()` fallback is removed in Wave H1.
- **SQLite stays derived.** Canonical state remains the human-readable files (ADR-003 stands); the Rust store is an index/cache rebuilt from them.

## 4. Unit order (from `rust-anything analyze applyos`)

77 units analysed: 70 ready, 7 caution, 0 blocked; highest risks are `regex-syntax` and `string-offsets` (Workday/URL code). `start_here` units drive the order:

| Wave | Units | Why this order |
|---|---|---|
| H1 — parity harness (no porting) | Fixtures for `core/src/dedupe.ts`, `core/src/contract.ts`, `matching/src/score.ts`, `core/src/tracker.ts`, provider payloads; run under `bun test`, Python, and `cargo test`; embed `scoring.json`+`registry.yaml` in Rust via `include_str!` and delete the silent-default fallback | Nothing ports safely until disagreement is measurable |
| H2 — distribution shell | Rust `init/doctor/update/uninstall` + isolated-cwd binary smoke (`init → scrape(fixture) → rank → apply → report` with no repo present) | The one proven Rust advantage: 9.2 MB vs 84 MB-and-broken Bun compile |
| H3 — port, one unit at a time | `contract.ts` → `dedupe.ts` → `docgen/src/profile.ts` → `matching/src/score.ts` → stable public-API portals (`remoteok`, `remotive`, `arbeitnow`, `weworkremotely`) → Greenhouse/Lever → Workday **last** | `start_here` order; fragile regex/URL units last, per analyze risks |
| H4 — contract (only if H1–H3 green in 3-OS CI for 2 releases) | Retire duplicated TS provider parsers; TS remains for specs/agent surfaces | `migration` skill: contract only after verify; rollback path (TS) exists until here |

Per unit (rust-anything loop): `record` TS behaviour (incl. `--from-tests`) → port → `diff` N/N → `bench` not slower → `shadow` (dual-run, TS wins) → `gate` → **wait for approval before next unit**. Port keeps behaviour, bugs included; fixes land separately after gate, listed in `known-diffs.jsonl`.

## 5. Cutover gates (whole-programme, measurable)

1. Parity fixtures: 100% match TS/Python/Rust, including missing-file and malformed-input cases.
2. CI: `rust-checks` + existing 14 jobs green on ubuntu/macos/windows (requires landing on `main` first — see branch verification §4).
3. Isolated binary smoke on 3 OSes with no repo, no Bun, no Python.
4. No user-data loss: canonical files untouched by Rust store; `git status` clean after a full lifecycle run in a temp workspace.
5. Rollback at every wave: TS/Python path remains shipped and tested until H4.

## 6. Roadmap / ADR amendments this proposal creates (on approval)

- `docs/decisions/PLATFORM_DECISIONS.md`: amend ADR-001 (hybrid front-door instead of TS-only), ADR-003 (Rust SQLite store = derived index, canonical files unchanged), ADR-006 (Rust binary primary *after* H2 gate; `bun install`/git secondary). New ADR-009 records end-state choices.
- `docs/roadmap/CROSS_PLATFORM_ROADMAP.md`: insert H1–H4 waves ahead of its Phase 3 packaging; Workday-last ordering recorded.
- `docs/archive/status/UPGRADE_DEGRADATION_LOG.md`: UDL-107 entry (hybrid adoption, trade-off: third implementation surface until H4 contraction).
- `docs/archive/status/PLATFORM_COMPATIBILITY.md`: Rust binary rows stay **Not Tested** until H2 isolated smoke passes on each OS.

## 7. Skill reuse decision

| Skill | Verdict |
|---|---|
| `rust-anything` (loaded; CLI 5.2.0 verified) | **Use as the porting engine** — analyze order, record/diff/gate loop, shadow mode |
| `architecture-designer` (loaded) | **Use** — ADR-first process; this proposal is its "review with stakeholders" step |
| `migration` (loaded) | **Use** — expand→migrate→verify→contract, rollback preserved |
| `tdd`, `security-and-hardening`, `verification-before-completion` (inventoried, not loaded today) | Load at implementation time; do not use `ui-a11y` (StyleSeed-only) or `firecrawl` (key-gated, previously declined) |

## 8. Explicitly not proposed

Full Rust rewrite; deleting TS/Python; Playwright/Chromium; a second scoring model; loosening any gate verdict (tolerances, accepted diffs) to reach green.
