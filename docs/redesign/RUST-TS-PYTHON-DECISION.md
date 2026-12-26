# Rust vs TypeScript/Bun vs Python — evidence & decision proposal (2026-12-26)

Status: **APPROVED Option B (2026-12-26, user decision) — recorded as ADR-0016.
P0 correctness fixes applied same day; no TS unit deleted yet.** Branch
`redesign/architecture-agent-ecosystem` @ `v2` tip `311dfee`, working tree
unchanged this session (9 modified + 6 untracked dirs are the user's
pre-existing patch, preserved). Sources: measured on this machine
(macOS ARM64, cargo/rustc 1.100.1, bun 1.4.5, python 3.13.18) + CI config +
`docs/v2/BENCHMARKS.md` cross-checked live.

## 1. Verified current architecture & dependency map

| Component | Impl | Size (SRC LOC) | Tests | External runtime deps | Runtime needed to run |
|---|---|---:|---|---|---|
| CLI binary `applyos-rs` | Rust `crates/cli` | 3,771 | part of 82 `#[test]` ws-wide | — (single binary) | none |
| Core: scoring/gates, store, integrity, provenance, pii, deadlines, liveness | Rust `crates/core` | 5,085 | 44 listed in core (`cargo test -p applyos-core -- --list`) | rusqlite bundled-SQLite (C compile at build) | none |
| Providers: boards/ATS fetch, robots, SSRF-pinned redirects | Rust `crates/providers` | 3,127 | providers prior-baseline 24 (BENCHMARKS) | reqwest **rustls-only** | none |
| Docgen (LaTeX pack + ATS facts) | Rust `crates/docgen` | 1,075 | 4 | — (calls `lualatex`/`pdftotext` if present) | TeX optional |
| TUI (ratatui) | Rust `crates/tui` | 437 | 1 | — | none |
| Harness detection / fencing | Rust `crates/ai` | 209 | 4 | — | none |
| **MCP server (9 tools, stdio JSON-RPC)** | **Rust only** (`cli/src/mcp.rs`) — no TS/Python MCP server exists (grep-verified) | incl. cli above | via cli tests | — | none |
| Engine: matching, core (fetch/dedupe/state/tracker), docgen, company-scraper, portals, provider SDK | TS `applyos/packages/*` | 12,138 (core 3,822 · provider 5,490 · company-scraper 882 · matching 754 · docgen 622 · portals 568) | 663 tests / 74 files (640 pass w/o `bun install`; failures were module-resolution) | **0 external** (all `workspace:*`; devDeps: typescript/@types/bun only) | Bun runtime |
| Engine apps: CLI (`scrape rank apply tracker snapshot eval doctor contract…`), TUI | TS `applyos/apps/*` | 5,281 | incl. above | 0 external | Bun |
| Offline evals runner + corpus | TS `applyos/evals` + `tests/fixtures/parity/*.json` (gate/score/dedupe/explain/profile/liveness suites) | — | shared fixtures run in bun+python+cargo (H1-01) | 0 external | Bun |
| Portal-search skill CLIs ×13 (`detail`/`search`, `{meta,results}` envelope) | TS in `.agents/skills/<portal>-search/cli/` + `cli-shared` (260) | 14,003 | per-CLI suites, CI auto-discovery | **0 by contract** (ADR-0006) | Bun |
| State/tooling glue: `rank_state.py`, `verify_pdf.py`, `security_guards.py`, `lint_skills.py`, `spec_parity.py`, `check_links.py`, salary/robots | Python `tools/*.py` (16 files) | 4,651 | 691 tests / 56 files (Python suite also pins spec layer) | stdlib + **optional** `pypdf`/`PyYAML` (lazy imports), Poppler/`pdftotext` binary | Python (+LaTeX for `/apply`) |
| Specs (workflows as Markdown) | `.claude/{commands,skills}`, mirrored `.agents/skills` | 352 `.md` repo-wide | Python spec-parity tests | — | any agent / none |

Dependency-map facts that matter: Rust `cargo tree -p applyos-cli --edges normal`
= **187 unique crates** (tokio/reqwest/clap/ratatui trees; `Cargo.lock` 79 KB
pins them, CI uses `--locked`). TS engine+portal CLIs = **0 external runtime
deps**. Python `tools/` = stdlib-first. `framework/scoring.json` is the single
weights source read by all three (plus Markdown spec prose, guarded by
`spec_parity.py`).

### Measured performance (this session, release binary pre-dates user patch)

| Metric | Rust (measured) | TS/Bun (measured) | Python (measured) |
|---|---|---|---|
| Startup+trivial cmd | `--version` 0.005–0.006 s ×3 | `bun --version` 0.005 s; TS CLI `--help` 0.023 s warm (0.11 s first) | `security_guards.py` 0.15–0.18 s |
| `doctor`-class work | `doctor` 0.11 s, RSS ≤17.9 MB (matches BENCHMARKS 17.5 MB) | — | — |
| Peak RSS (children max, same probe) | ≤17.9 MB through doctor | ~38 MB after TS CLI help (Bun runtime) | interpreter inside above ceilings |
| Distribution artifact | **6.1 MB single stripped binary, zero runtime deps** (= BENCHMARKS ✅) | Bun itself **83 MB** on this machine; workspace install needed | interpreter + optional pip pkgs + Poppler/TeX |

Caveat kept honest: the *full* workflow already requires Bun (portal skill
CLIs), Python, and LaTeX regardless of engine choice. Rust's zero-runtime
win is real for CLI/TUI/MCP alone (offline core), not for the whole product.

## 2. Decision matrix

Scores 1 (poor) – 5 (excellent), evidence in §1 + AUDIT-2026-12-26. Weighted
for *this* product: distribution & parity dominate; raw compute does not
(workloads are I/O/text-bound, seconds not ms).

| Criterion (weight) | Rust | TypeScript/Bun | Python | Notes |
|---|---:|---:|---:|---|
| Performance/startup (1) | 5 | 4 | 2 | §1 measured; scoring/fetch speed irrelevant at this scale |
| Memory & distribution (2) | 5 | 2 | 3 | 6.1 MB/no-runtime vs 83 MB Bun; Python needs interpreter+tools |
| Dev & maintenance cost (3) | 3 | 4 | 4 | Rust: monoliths (`main.rs` 73 KB, `scoring.rs` 81 KB), 115 `unwrap()`, thin tests (82). TS: fastest contributor velocity, 663 tests. Python glue: trivial |
| Duplication & parity burden (3) | 2* | 2* | 3* | *system property, not language: mirror pairs ≈5,939 Rust LOC ↔ ≈3,590 TS LOC (scoring/gates 1957↔899, integrity 418↔115, robots/fetch 298↔679, liveness 170↔195, boards 815↔568, store 756↔512, docgen 1025↔622) + spec prose 3rd copy. One scoring change today touched Rust+TS+fixture and *still* went parity-red (AUDIT F2) |
| Ecosystem maturity/libs (2) | 4 | 5 | 5 | Rust: reqwest-rustls/tokio/ratatui/rusqlite mature, but 187-crate audit surface, no `cargo audit` in CI today. TS: zero-dep hand-rolled fetch/robots/SSRF (bespoke, works, tested). Python: `pypdf`/Poppler unbeatable for PDF text |
| CLI / MCP / TUI (3) | 5 | 3 | 1 | Rust: only MCP impl + shipped TUI + single CLI. TS: CLI+TUI exist, **no MCP server**. Python: none (glue only) |
| Cross-platform (2) | 5 | 4 | 4 | CI: rust-checks 3 OS (`cargo test --locked`+clippy `-D warnings`) + Windows PTY smoke (Rust wizard); python/TS jobs also 3 OS. Parity of *effort* is Rust-only for TUI/MCP |
| Security & reliability (3) | 4 | 3 | 4 | Rust: rustls-only, ~0 `unsafe` (2 mentions, comments), clippy-gated; risks: panics on untrusted text (UTF-8 tests exist), bundled C SQLite. TS: hand-rolled per-hop IP-pin SSRF defence (must stay perfect). Python: subprocess to `pdftotext`/`lualatex`, `pypdf` parses untrusted PDFs |
| Testing (2) | 2 | 5 | 5 | Rust 82 tests vs TS 663 vs Python 691 (spec+tools). Rust thinness is the #1 migration risk |
| Extensibility (2) | 3 | 5 | 2 | TS `@applyos/provider` zero-dep SDK + portal-skill contract is today's best third-party extension point; Rust provider trait is internal |
| **Weighted total** | **94** | **88** | **76** | Rust wins on distribution/MCP/TUI; TS wins on velocity/tests/extension; Python is a specialist, not a product runtime |

**Which components genuinely benefit from Rust:** CLI binary, MCP server,
TUI, concurrent provider fetch + robots/SSRF, SQLite/FTS store, and the
scoring/gates/integrity text engine (already ported — H3 packets DONE
2026-12-08 for dedupe, gates (35 cases), contract, profile, explain, score;
parity fixtures shared bun+python+cargo). **Which don't:** portal-search
*skill CLIs* (their value is the contributor-friendly zero-dep skill format,
not the language — porting 14,003 LOC buys nothing and breaks the skill
distribution model), `verify_pdf`/CI guards (Python/poppler is the right
tool), Markdown specs (language-free by design).

## 3. The three options

| | A. Retain hybrid permanently | B. Expand Rust, retire redundant engine impls (RECOMMENDED) | C. Reduce Rust, consolidate TS/Python |
|---|---|---|---|
| End state | Rust front-door + TS canonical engine + Python glue, forever | Rust = single engine (CLI/MCP/TUI/core/providers/docgen); TS remains **only** as portal-skill CLIs + eval fixtures corpus; Python remains verify/guards | Delete Rust; TS engine + new TS MCP server; Python glue |
| Migration cost | 0 | Per-unit packets (H3 template already proven ×6): fixture corpus → Rust → shadow-diff → delete TS unit. One-time: triage 663 TS engine tests into shared fixtures vs Rust unit tests (many already fixture-driven) | Reimplement MCP (stdio JSON-RPC) + re-validate TUI/CLI parity in TS; retire 13,704 Rust LOC incl. Windows PTY work; rewrite `doctor`/wizard smokes |
| Ongoing cost | **2× tax on every gate/score/fetch change** (code+f​ixture+`spec_parity` text invariants; evidenced live by F1/F2) + 3 CI test suites for one semantics | 1× for engine; TS skill CLIs unchanged | 1× engine, but distribution regresses (83 MB Bun + install) and MCP/TUI lose their only native impl |
| Risk | Slow rot: parity detectors are brittle substrings (`"seniority mismatch" in text` ⇒ false "veto" today) | Rust test thinness (82) — mitigated by gate: no TS unit deleted until its fixture suite is green in cargo on 3 OS | Highest: throws away working MCP/TUI/binary, re-opens distribution/startup regressions |
| Measurable ROI | — | Deletes ≈3,590 TS mirror LOC + 17,419 TS engine-LOC surface (incl. apps) once units pass; single suite to keep green; change tax 2×→1× per scoring change | Saves Rust compile/CI time; loses 6.1 MB artifact |

## 4. Reuse inventory (discovered, not invented — 2026-12-26)

- **Project skills:** `.agents/skills/` 45 dirs (13 portal CLIs, 19 methodology
  incl. 3 untracked new, 12 `source-command-*`, `job-scraper`, `cli-shared`
  code-only) canonical; `.claude/skills/` 19 byte-mirrors (mirror test OK);
  `.opencode/command/` 14 thin pointers; `.codex/agents/*.toml` 3;
  `.factory/droids/` 3. `.opencode/skills`, `.codex/skills`, `.factory/skills`
  do **not** exist — correct, compat discovery uses `.agents/.claude` paths.
- **Global skill libraries on this machine (personal, do NOT vendor into repo):**
  `~/.agents/skills` 1,129 SKILL.md · `~/.gemini/config/skills` 310 ·
  `~/.config/opencode/skills` 138 · `~/.claude/skills` 66 · `~/.codex/skills` 65.
  Project copies must stay in-repo for portability/versioning; importing
  globals would create ID collisions (OpenCode later-source-wins).
- **MCP:** repo server = `applyos-rs mcp` (9 tools, live-verified; hardcoded
  `2024-11-05`, no annotations — AUDIT F5). Registered in **none** of this
  machine's Claude/Codex/OpenCode MCP configs (their lists contain
  agentmemory/context7/rea/etc., not applyos) — HARNESS-SETUP documents the
  manual step. Gap worth closing after approval: root `.mcp.json` (Claude
  Code convention) + `mcp` entry in repo `opencode.json`, both pointing at the
  *same* binary — thin config, no new server. Newly available this session:
  `rust-anything` MCP (analyze→bridge→diff→shadow→gate per-unit porting loop)
  + its skill — directly reusable as the *tooling* for Option-B units, unused
  until migration is approved. `skills-ref`/`cargo-audit` are **not installed**
  locally — cannot claim skill validation or crate audits today.
- **Plugins:** global OpenCode plugins exist (`codeisland`, `ecc-hooks`,
  `graphify`) — personal harness tooling, not project dependencies; no repo
  plugin should be added. Codex/Claude plugin packaging is a distribution
  option later (skills already conform), not a missing capability.

## 5. Recommended folder structure (Option B end-state; moves gated per unit)

```
applyos-rs/crates/{core,ai,providers,docgen,tui,cli}   ← canonical engine (split monoliths in touched hunks)
framework/                                             ← single scoring/contract source (unchanged)
.agents/skills/<portal>-search/cli/                    ← TS portal CLIs STAY (skill contract, zero-dep)
.claude/ .opencode/ .codex/ .factory/ .antigravitycli/ ← thin pointers (names are discovery paths — never rename)
tools/ (Python verify/guards/spec-parity) · tests/fixtures/parity/ (shared corpus, canonical home)
templates/ examples/ input/ output/ workspace/ docs/
applyos/  →  deleted unit-by-unit only as packets pass; eval corpus moves to tests/fixtures/parity + cargo tests
.mcp.json (new, Claude) · opencode.json +mcp entry     ← same applyos-rs mcp, no new server
```

## 6. Agent interoperability gaps → strategy (no new frameworks)

`.agents/skills` stays the single source; adapters stay pointers. Gaps:
(i) `job-scraper` name≠directory (spec violation; Claude `/scrape` vs
OpenCode path-ID) — ADR-0015 decision needed; (ii) Codex ≥0.176 name-only
skill list → explicit `$skill` invocation must be documented in AGENTS.md
routing; (iii) Antigravity 24 KB preload vs `job-scraper` 29 KB → split to
`references/`; (iv) MCP registration manual per harness → `.mcp.json` +
OpenCode `mcp` entry (above); (v) MCP protocol/annotations (ADR-0014);
(vi) add `skills-ref validate` to CI once installs are approved
(`lint_skills.py` needs PyYAML in CI — already the case there).
Install/update stays: repo-committed skills + `applyos-rs --global install-skills`.

## 7. Prioritised roadmap & 8. ADR proposals

Regardless of A/B/C (correctness first): **P0** fix in-flight patch
(F1 negation-aware scam phrases; F2 refine `spec_parity` seniority detector
to the eligibility-gate context it actually means, + fixtures) → reconcile
5 stale baseline tests → MCP negotiation+annotations. **P1** skill
conformance (`skills-ref`, F4/F9) + monolith splits in touched hunks.
**P2** (Option B only) engine convergence packets in risk order:
store/tracker → fetch/robots/liveness → docgen → CLI surface parity → TUI
smoke; eligibility-verification record; dedupe property tests; CI
`cargo audit`. **P3** brand clearance/rename (separate gate).

Proposed ADRs (write files only after approval): **0014** MCP 2025-11-25 +
annotations (all 9 tools read-only hints; keep names/schemas stable);
**0015** skill portability (name=directory, alias decision, size budgets);
**0016** Rust canonical engine — supersedes the "TS canonical until parity"
half of ADR-0011 unit-by-unit as packets pass; portal skill CLIs and Python
verify/guards explicitly out of scope.

## 9. Incremental migration plan (Option B) — rollback & acceptance per unit

| Unit (TS → Rust) | Acceptance gate (all must pass) | Rollback |
|---|---|---|
| store/state+tracker | parity fixtures (tracker rows, profile) green in cargo; `spec_parity` OK; 3-OS CI | keep TS unit, revert Rust hunk |
| fetch/robots/liveness | liveness+robots fixture suites cargo-green; SSRF unit tests incl. downgrade/pin cases; no live-network CI | same |
| docgen pack | manifest/ATS fixtures equal; final-PDF check unchanged (Python) | same |
| CLI commands (`scrape…contract`) | `--format json` envelopes byte-compared vs TS on fixtures; binary-smoke isolated-dir job green | same |
| apps/cli+tui TS retirement | above + Windows PTY smoke (Rust) green; then delete TS unit in its own commit | restore from git history (deletion is last step, separate commit) |

Global rules: one packet = one session (existing H3 template); never fork
`framework/scoring.json`; never delete TS before its fixture suite is
cargo-green on 3 OS; measure after each unit (binary ≤6.5 MB, `doctor`
≤0.15 s, mirror LOC deleted counted). P0 correctness fixes precede all units
under A, B, or C.

**Recommendation: Option B** — finish the convergence H3 already proved
unit-by-unit, keep TS where it is genuinely the right tool (skill CLIs),
keep Python where it is (PDF/guards). A pays the 2× tax forever; C discards
the only MCP/TUI/single-binary implementation to re-buy it in a heavier runtime.
