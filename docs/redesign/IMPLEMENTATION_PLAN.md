# Implementation Plan & Migration Strategy

**Date:** 2026-12-26  
**Branch:** `redesign/architecture-agent-ecosystem`  
**Status:** **STOP — AWAITING EXPLICIT USER APPROVAL.** No code, schema, skill frontmatter, or module deletion will be executed until approved.

---

## 1. Execution Ground Rules (Non-Negotiable)

1. **Preserve all work:** Never touch `v2`, never discard uncommitted changes on `redesign/architecture-agent-ecosystem`.
2. **One bounded packet per commit:** Additive changes first, parity proof second, deletion **last** in its own revertible commit.
3. **Zero schema/weight forks:** `framework/scoring.json` stays the single canonical weights source.
4. **Raised ADR-0016 deletion gate:** Because `applyos/` has **929 passing tests** (not 663), no TS engine module is deleted until its entire behavior surface is triaged into shared fixtures (`tests/fixtures/parity/`), Rust tests (`cargo test --locked`), or explicitly waived.
5. **Mandatory verification before claiming green:**
   - `python3 -m unittest discover -s tests -t .`
   - `python3 tools/security_guards.py && python3 tools/spec_parity.py`
   - `cd applyos && bun test`
   - `cargo test --manifest-path applyos-rs/Cargo.toml --locked --workspace` (run network-mock tests outside loopback-restricted sandboxes / in CI)
   - `cargo clippy --manifest-path applyos-rs/Cargo.toml --locked --workspace --all-targets -- -D warnings`

---

## 2. Staged Rollout & Rollback Plan

| Stage | Scope (Exact Files) | Verification Gate | Rollback Point |
|---|---|---|---|
| **M0 (Done)** | Redesign pack (`docs/redesign/*.md` — 6 canonical docs). | `python3 tools/check_links.py` | Delete new docs |
| **M1 (P0-3)** | Commit/snapshot existing verified uncommitted P0 fixes (17 modified + 6 untracked skill dirs + ADR-0016) cleanly on `redesign/architecture-agent-ecosystem`. | 693 Python OK, 929 TS OK, Rust non-network crates OK, `security_guards.py` OK, `spec_parity.py` OK. | `git revert <m1>` |
| **M2 (P0-1/2)** | `applyos-rs/crates/cli/src/mcp.rs` (`2025-11-25` negotiation + `annotations` + `title` on 9 tools); new root `.mcp.json`; add `mcp` block to `opencode.json`. | Live stdio MCP probe; `cargo test -p applyos-cli`; `python3 -m unittest tests.test_opencode_config`; `security_guards.py`. | `git revert <m2>` |
| **M3 (P0-4)** | Unified authoritative store (`applyos-rs/crates/core/src/store.rs`, `ops.rs`): add deterministic `export`/`import` JSON snapshot + SQLite-only `deadlines` + 10× concurrent-write test. | Round-trip byte-identical export/import; `seen_store_cases.json` + `tracker_status_cases.json` cargo-green. | Keep JSON read path active behind flag |
| **M4 (P1-1)** | ADR-0015 skill conformance: resolve `job-scraper` `name` vs folder decision; move deep reference prose to `.agents/skills/job-scraper/references/` (target <24 KB); document `cli-shared` ignore; CI `skills-ref` / `lint_skills.py`. | `tests/test_skill_mirrors.py`, `lint_skills.py` (with PyYAML), per-harness invocation smoke in `claude`/`codex`/`opencode`/`agy`. | `git revert <m4>` |
| **M5 (P1-2)** | `framework/scoring.json` v2 (+ v1 compat reader), `applyos-rs/crates/core/src/scoring.rs`, `tools/spec_parity.py`, `tests/fixtures/parity/`. | Existing India/SWE suites unchanged + new non-SWE & non-English fixtures pass. | Keep v1 reader default |
| **M6 (P1-3/4)** | `EligibilityRecord` re-fetch & quoted evidence + structured CV AST / fail-closed claim verifier (`docgen/`). | Synthetic hallucination mutation suite 100% caught; `verify_pdf.py` final-PDF check unchanged. | Feature flag off |
| **M7 (P1-5/6)** | Opportunistic monolith splits (`scoring/`, `commands/`) + `.unwrap()` cleanup + ADR-0016 Wave-1 TS test triage → delete TS unit **only** in separate commit after 3-OS CI parity. | 3-OS CI green; binary ≤6.5 MB; `doctor` ≤0.15s; 0 non-test `.unwrap()` in split modules. | `git revert <delete-commit>` |
| **M8 (P2)** | Refreshable employer index, local analytics, fuzz/property suite, optional localhost Web UI, scheduled `cargo audit`/`bun audit`, brand rename (separate counsel gate). | Per-feature acceptance criteria in [PRODUCT_ROADMAP.md](PRODUCT_ROADMAP.md). | Per-feature flag / revert |

---

## 3. Reconciling Disagreements & Unresolved Risks (Phase F: Review)

| # | Disagreement / Risk | Evidence | Resolution / Decision Needed |
|---|---|---|---|
| **R1** | **TS test count under-reported in ADR-0016** | `RUST-TS-PYTHON-DECISION.md` cites 663 TS tests; live `bun test` ran **929 passing tests** across 74 files. | Keep Option B (ADR-0016), but formally bind the deletion gate to the full 929-test surface. |
| **R2** | **`job-scraper` naming break** | `name: scrape` ≠ dir `job-scraper`. Fixing `name: job-scraper` breaks `/scrape` muscle memory in Claude Code; renaming dir to `scrape` breaks OpenCode path IDs and spec refs. | **User decision needed:** (a) keep dir `job-scraper` + `name: job-scraper` (strict spec) with thin `/scrape` command alias in `.claude/commands/scrape.md`, or (b) rename dir to `scrape` across repo. *(Recommended: option a.)* |
| **R3** | **Sandbox loopback failures in `applyos-providers`** | 7/24 unit tests fail inside network-restricted sandbox (`http://pub-a.ssrf-test.invalid:...`). | Confirm those 7 pass outside sandbox / in GitHub Actions CI before M7; consider marking mock-server tests cleanly. |
| **R4** | **MCP `2025-11-25` vs `2026-07-28`** | Some current stdio hosts still speak `2025-11-25` (`initialize` handshake); `2026-07-28` is stateless-first. | Ship `2025-11-25` negotiation + annotations in M2 (zero breaking change); add `2026-07-28` stateless adapter in P1-7. |
| **R5** | **Cross-harness independent review incomplete** | Built-in `research` subagents failed due to transient DNS outage (`daily-cloudcode-pa.googleapis.com`). | Run handoff prompts A & B in [AGENT_ECOSYSTEM.md](AGENT_ECOSYSTEM.md) §5 via `claude`/`codex`/`opencode` if desired before M2+. |
| **R6** | **`allowed-tools` portability** | 24/44 skills include experimental `allowed-tools` in YAML frontmatter. | Keep only if verified ignored cleanly by Codex/OpenCode/Antigravity; otherwise migrate permissions exclusively to harness adapter configs. |
| **R7** | **`applyos-rs` not on `$PATH`** | `.agents/mcp.json` runs bare `applyos-rs mcp`. | Document/automate install into `~/.cargo/bin` or `~/.local/bin` in bootstrap + add clear error hint in docs. |

---

## 4. Explicit Approval Checklist (Reply to Proceed)

Before I modify any code, schema, skill frontmatter, or harness config, please confirm:

1. **Approve P0 execution order (`M1 → M2 → M3`):** commit green baseline → MCP `2025-11-25` + annotations + `.mcp.json`/`opencode.json` → unified SQLite-authoritative store with JSON export/import?
2. **`job-scraper` decision (`R2`):** Option **(a)** keep directory `job-scraper` + set `name: job-scraper` (strict `agentskills.io`) + preserve `/scrape` via existing `.claude/commands/scrape.md` *(recommended)*, or Option **(b)** rename directory to `scrape`?
3. **ADR-0016 gate amendment (`R1`):** Confirm Option B remains approved with the **upgraded 929-test deletion gate**?
4. **Optional cross-harness review (`R5`):** Proceed directly after approval, or run the handoff prompts in `claude`/`codex`/`opencode` first?
