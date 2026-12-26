# P0-2 findings & proposed corrections — 2026-12-26

Status: **APPLIED 2026-12-26 (owner "continue") — README fixes #1/#3/#4 +
narrowed guards #2/#5; full Python suite 693 tests, 0 failures, 7 skipped.
NOTICE unchanged.** Branch
`redesign/architecture-agent-ecosystem` @ `v2` `311dfee` + user patch.
Baseline reproduced this session: the 5 named tests fail (output excerpts
below); full suite 691 tests / 5 failures / 7 skipped; `check_links` OK;
`security_guards` OK. Chronology anchor: README redesign commits
`135d901`/`b0c8487`/`311dfee` postdate the README tests (`3dff6c0`,
`0785f18`); `524a22f` (v2 harness adapters) postdates the NOTICE/GEMINI tests.

## Failure 1 — engine install step (`test_bootstrap_scripts.py:118-123`)

- **Assertion:** `"--frozen-lockfile" in README` and in `SETUP.md`.
  **Output:** `AssertionError: '--frozen-lockfile' not found in '<README…>'` (SETUP passes).
- **Intended behaviour:** README documents a reproducible, lockfile-frozen
  engine install (test name: *documents the engine install step*).
- **Evidence:** Old README (pre-redesign `8adc1d4:80`) had the literal
  `bun install --frozen-lockfile`. Current README delegates to
  `./scripts/bootstrap.sh --install-deps --skip-tests`, and verified in
  `scripts/bootstrap.sh:170` that this path **does** run
  `cd applyos && bun install --frozen-lockfile` (the `--skip-tests` flag only
  skips the verification block at line 221; installs run when Bun exists).
  `SETUP.md:173,182` still documents the manual frozen install.
- **Verdict: artifact documentation gap (minor); test intent correct.**
  Substance is satisfied via the script; the literal guarantee is invisible
  to a README reader, which is what the test guards.
- **Recommended correction (artifact-side, test unchanged):** one comment
  line in README Quick Start step 1, e.g.
  `# bootstrap runs: bun install --frozen-lockfile (applyos/) + portal CLI installs`.
  The alternative (teach the test to accept delegation to `bootstrap.sh`) is
  defensible but weakens the "README itself documents it" contract — not
  recommended.

## Failure 2 — upstream copyright in NOTICE (`test_license.py:36-48`)

- **Assertion:** every `Copyright (c)…` line in `NOTICE`, `README`,
  `docs/*.md` (top-level glob) must contain `ApplyOS contributors`.
  **Output:** `'ApplyOS contributors' not found in 'Copyright (c) 2026
  Santiago Fernández de Valderrama' : NOTICE asserts a copyright outside
  the contributors' grant`.
- **Intended behaviour (test docstring):** no upstream party may *reassert
  ownership of ApplyOS*; factual lineage credit (name + URL) explicitly stays.
  The companion test `test_license_has_exactly_the_contributors_grant`
  passes — `LICENSE` carries exactly `Copyright (c) 2026 ApplyOS contributors`.
- **Evidence:** `NOTICE:18-27` — the Santiago line was added in `524a22f`
  inside a scoped paragraph: v2 *adapts ideas from career-ops (MIT)*, lists
  that upstream copyright, states "All v2 Rust implementations are newly
  engineered", and closes "Copyright in this project is held by the ApplyOS
  contributors". `LICENSE:12-13` (MIT terms) requires the copyright notice
  be included in copies/substantial portions — for adapted upstream material
  the upstream attribution in NOTICE is the conservative, legitimate form.
  Removing/rewording it to satisfy the test would **delete a legal notice**,
  which this mission forbids and which risks attribution breach.
- **Verdict: TEST incorrect (over-broad); artifact correct — preserve NOTICE verbatim.**
- **Recommended correction (test-side, needs owner sign-off on legal scope):**
  narrow `test_no_file_asserts_upstream_copyright` so that in `NOTICE` a
  third-party `Copyright (c)` line is allowed **iff** NOTICE also contains
  the contributors-held statement; keep the strict rule for `LICENSE`
  (already exact-match) and README/docs; add a positive assertion that the
  Santiago attribution and the MadsLorentzen lineage URL remain present.
  This strengthens the guard (locks in both attributions + ownership
  statement) instead of merely turning it green. Alternative kept for the
  owner: reformat the line as non-`Copyright (c)`-prefixed credit — **not
  recommended** (alters a legal notice for a regex).

## Failure 3 — quick-start privacy warning (`test_onboarding_privacy.py:44-47`)

- **Assertion:** section `### 1. Clone` in README must contain `git clone`,
  `private repositor…`, `personal data`, and `tracked`.
  **Output:** `'git clone' not found in ''` — the heading no longer exists,
  so `section()` returns `""` (sanity assert fires first).
- **Intended behaviour (issue #345, test docstring):** the private-repo
  warning sits **at the clone decision point**, before `/setup` writes
  personal data into tracked files. `SETUP.md:137-149` still satisfies this
  exactly (`## 2. Clone` + warning) and its twin test passes.
- **Evidence:** Old README (`8adc1d4:53-57`) had `### 1. Clone` with the
  exact warning. Redesign removed the heading; theclone now sits inside
  `### 1. Install…`, and the replacement warning (`README:80`, after the
  setup code block) says "private** repo" / "stays local and gitignored" —
  it lacks `tracked`, misplaces the warning after `/setup` is invoked in
  step 3, and its `**` formatting would not match the test regex either way.
- **Verdict: ARTIFACT incorrect (regression); test correct.**
- **Recommended correction (artifact-side, test unchanged):** restore a
  Clone subsection at the top of Quick Start with the old warning, adapted
  to current options (private repository **or** `--global`/`--project`;
  `/setup` writes personal data into tracked files). Keep the step-3
  privacy note as a secondary reminder if desired.

## Failure 4 — one-command check documented (`test_readme_assets.py:36-41`)

- **Assertion:** `check_contribution.py` ∈ README; `tools/check_contribution.py`,
  `scripts/check.sh`, `scripts/check.ps1` exist.
  **Output:** `'check_contribution.py' not found in '<README…>'`.
  The three files **do exist** (only the README mention is missing).
- **Intended behaviour (Phase 12):** the one-command offline check is
  discoverable from the README landing page (contribution funnel).
- **Evidence:** Old README documented it twice (`8adc1d4:209,237`).
  Current README documents `bootstrap.sh`/`doctor` but not the check;
  it survives only in `CONTRIBUTING.md:69`. `scripts/check.sh` is a thin
  wrapper exec'ing `tools/check_contribution.py`.
- **Verdict: ARTIFACT incomplete (documentation regression); test correct.**
- **Recommended correction (artifact-side, test unchanged):** one line in
  README (Step 2 verify or a short "Verify" note):
  `./scripts/check.sh  # tools/check_contribution.py — full offline gate`.

## Failure 5 — GEMINI.md removed-adapter assertion (`test_runtime_adapters.py:123-129`)

- **Assertion:** `GEMINI.md` (in `REMOVED_PATHS` with `.clinerules`, `.cursor`,
  `.gemini`) must not exist: *"was removed (Cline/Cursor/Gemini CLI
  unsupported) — do not re-add"*. **Output:** `True is not false`.
- **Intended behaviour at removal time:** `7174872` deleted the Gemini CLI
  adapter set (`.gemini/commands/*.toml` — verified in that commit's stat)
  and the old 11-line `GEMINI.md` that pointed at those TOML adapters.
- **Evidence:** Current `GEMINI.md` (re-added `524a22f`, 8 lines) is a
  different artifact: an **Antigravity** thin pointer delegating to
  `AGENTS.md`, referencing no `.gemini/` adapters. `AGENTS.md`'s runtime
  map and README's harness table list Antigravity CLI/IDE as supported;
  `.antigravitycli/README.md` exists. The test module's own docstring
  (line 5) also lists "Google Antigravity" among supported peers —
  contradicting `REMOVED_PATHS`. `.gemini/`, `.clinerules/`, `.cursor/`
  remain absent (their subtests pass).
- **Verdict: TEST incorrect (stale policy conflating the removed Gemini CLI
  TOML adapters with the reinstated Antigravity pointer file); artifact correct.**
- **Recommended correction (test-side):** remove `GEMINI.md` from
  `REMOVED_PATHS` (keep the other three), fix the docstring distinction
  (Gemini CLI *adapters* unsupported; Antigravity pointer supported), and
  **add a positive guard**: `GEMINI.md` exists, is short (≤12 lines),
  links `AGENTS.md`, and must not reference `.gemini/commands`. Stronger
  than the current blanket ban, not a weakening.

## Summary of corrections awaiting approval

| # | Failing test | Verdict | Fix side | Test change? |
|---|---|---|---|---|
| 1 | frozen-lockfile in README | artifact doc gap | README (+1 comment line) | none |
| 2 | upstream copyright in NOTICE | **test over-broad, NOTICE must stay** | `test_license.py` narrow + positive attribution asserts | yes — owner legal-scope sign-off |
| 3 | clone-section privacy warning | **artifact regression** | README restore Clone section + warning | none |
| 4 | check_contribution in README | artifact incomplete | README (+1 line) | none |
| 5 | GEMINI.md must not exist | **test stale, artifact intentional** | `test_runtime_adapters.py` narrow + pointer-shape guard | yes |

No correction above deletes a legal notice, and the two test-side changes
(2, 5) replace blanket assertions with *stronger, more precise* guards.
Applying 1/3/4 (README) + 2/5 (tests) is the recommended package; #2 is the
only one needing an explicit legal-scope decision from the owner.

## Migration matrix (ADR-0016 convergence; evidence basis for Phase 2)

Parity proven = H3 packets DONE 2026-12-08 (shared fixtures green
bun+python+cargo) **and** still green today where re-run (`spec_parity` OK,
Rust core 44 tests OK). Deletion eligibility additionally requires: equivalent
functional + edge-case + integration tests in Rust (TS engine has 663 tests /
74 files vs Rust 82 `#[test]` ws-wide today), CLI-envelope byte-parity on
fixtures, and 3-OS CI green. **No unit is deletion-eligible yet.**

| Module (TS current) | Rust replacement | Parity status | Dependencies | Remaining risks | Deletion eligible? |
|---|---|---|---|---|---|
| `matching` gates+score+explain (754 LOC) | `core/scoring.rs` (1,957) | Proven (H3 gate 35 cases, score, explain; fixtures `gate/score/explain_cases.json`) | `framework/scoring.json` | TS test corpus 663-case behaviours not all fixture-covered; seniority detector brittleness just fixed | **No** — port remaining TS matching tests to fixtures/cargo first |
| `core` fetch/robots/dedupe/liveness/state/tracker | `providers/{robots,lib}.rs`, `core/{store,liveness}.rs` | Partial: dedupe-collapse DONE; liveness fixtures exist; store = SQLite vs TS JSON seen-store (split-brain risk noted in competitor audit) | rusqlite bundled; TS zero-dep fetch | SSRF IP-pin equivalence fuzzing; dual state formats during transition | **No** |
| `docgen` pack (622) | `docgen/lib.rs` (1,075) | Partial: contract/profile packets DONE cover schema+profile loading, not full pack byte-parity | LaTeX toolchain (both) | Final-PDF verification stays Python; manifest semantics must match TS fixtures | **No** |
| `company-scraper` ATS (882) + `portals` (568) + `provider` SDK (5,490) | `providers/{ats,enterprise,boards}.rs` (3,127) | Partial: board overlap (remoteok/remotive/weworkremotely/arbeitnow/freehire/unstop + ATS greenhouse/lever/ashby/workday/smartrecruiters/amazon) | network; robots gate both sides | Provider SDK is TS-versioned public extension point — Rust trait not yet published as SDK | **No** — SDK parity is a programme gate |
| `apps/cli` (4,559) | `cli/{main,mcp,ops,wizard,skills}.rs` (3,771) | Partial: contract packet DONE; `scrape/rank/apply/tracker/snapshot/eval` envelope parity not byte-verified as a suite | clap/tokio | TS CLI is the documented stable API (`docs/design/public-api.md`) | **No** |
| `apps/tui` (722) | `tui/lib.rs` (437) | Not fixture-proven (interactive) | ratatui vs TS TUI | Windows PTY smoke exists for Rust wizard; TS TUI parity is manual | **No** (lowest priority; retire last) |
| Portal skill CLIs ×13 (14,003) | — **out of scope, stays TS** (ADR-0016) | n/a | Bun, zero-dep contract | none (distribution format) | **Never** under ADR-0016 |
| Python `verify_pdf`/guards/`rank_state` (4,651) | — **stays Python** (ADR-0016) | manifest/spec parity via `spec_parity.py` | pypdf/Poppler | `rank_state` retires only when spec flow moves to Rust store (separate decision) | **Never** under ADR-0016 (verify/guards) |

## Agent ecosystem (Phase 3, verified 2026-12-26)

Canonical `.agents/skills/` (45 dirs) + byte-mirrors `.claude/skills/` (19) +
thin `.opencode/.codex/.factory/.antigravitycli/GEMINI.md` pointers — no
duplication to add. Global libraries inventoried last turn
(`~/.agents/skills` 1,129, `~/.gemini/config/skills` 310, OpenCode 138,
Claude 66, Codex 65 SKILL.md) are personal installs — reuse means *not*
vendoring them into the repo. Repo MCP (`applyos-rs mcp`, 9 tools) is not
registered in this machine's Claude/Codex/OpenCode configs; closing that is
thin config (`.mcp.json` + OpenCode `mcp` entry), proposed under ADR-0014,
not a new server. `rust-anything` MCP is available for ADR-0016 packets
when units start; `skills-ref`/`cargo-audit` not installed locally.
