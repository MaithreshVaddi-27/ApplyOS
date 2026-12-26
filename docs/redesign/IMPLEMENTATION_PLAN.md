# Implementation Plan & Migration Strategy (@ HEAD `91c96d5`)

**Date:** 2026-12-26  
**Branch:** `redesign/architecture-agent-ecosystem` (**HEAD `91c96d5`**)  
**Status:** **STOP — AWAITING EXPLICIT USER APPROVAL.** No code, schema, skill frontmatter, harness config, or module deletion will be executed until approved.

---

## 1. Execution Ground Rules (Non-Negotiable)

1. **Preserve all work:** Never touch `v2`, never reset/overwrite existing commits (`5925a8b`…`91c96d5`).
2. **One bounded packet per commit:** Fix first, prove parity second, delete **last** in its own revertible commit.
3. **Zero schema/weight forks:** `framework/scoring.json` stays the single canonical weights source.
4. **Raised ADR-0016 deletion gate:** Because `koorpu/` has **929 tests** (928 pass, 1 fail @ `lifecycle.test.ts:183`), no TS engine module is deleted until its entire behavior surface + `koorpu/evals/corpus/` are covered by Rust tests / shared parity fixtures or explicitly waived.
5. **Mandatory verification before claiming green:**
   - `python3 -m unittest discover -s tests -t .`
   - `python3 tools/security_guards.py && python3 tools/spec_parity.py && python3 tools/check_links.py`
   - `cd koorpu && bun test`
   - `cargo test --manifest-path koorpu-rs/Cargo.toml --locked --workspace` (run loopback mock tests outside sandbox / in CI)
   - `cargo clippy --manifest-path koorpu-rs/Cargo.toml --locked --workspace --all-targets -- -D warnings`

---

## 2. Staged Rollout & Rollback Plan

| Stage | Status | Scope (Exact Files) | Verification Gate | Rollback Point |
|---|---|---|---|---|
| **M0** | **Done** | Redesign docs updated to HEAD `91c96d5` (`docs/redesign/*.md`). | `python3 tools/check_links.py` | `git checkout -- docs/redesign/` |
| **M1 (Done)** | **Done (`5925a8b`…`91c96d5`)** | MCP `2025-11-25` + 10-tool annotations, `job-scraper` `<24 KB` + `name == dir`, `EligibilityRecord`, `analytics.rs`, `working_languages`, `export_seen_json`, Koorpu rename. | Python 693/0/7, `security_guards`, `spec_parity`, `check_links`. | Already committed |
| **M2 (P0-1/2)** | **Pending Approval** | Fix stale `applyos/` paths (`.github/workflows/ci.yml`, `scripts/bootstrap.{sh,ps1}`, `boards.rs:793`, `enterprise.rs:682`, `main.rs:522-523`, `skills.rs:51`, `tests/test_bootstrap_scripts.py:24,77`); resolve `koorpu/apps/cli/tests/lifecycle.test.ts:183`. | `cargo test -p koorpu-providers --lib registry_yaml`; `cd koorpu && bun test` (929/929); `python3 -m unittest discover`. | `git revert <m2>` |
| **M3 (P0-3/4)** | **Pending Approval** | Security fixes: `robots.rs:76,159-162,203-209` (UTF-8 panic + cache bounds), `integrity.rs:95-134,240-249` (CSS normalization), `mcp.rs` (`profile` path check, untrusted framing on `koorpu_rank`, `.clamp(1,365)`, replace `exit(1)` in `main.rs:510-516`), narrow `koorpu *` allowlist (`opencode.json:34`, `.claude/settings.json:29`), rename MCP key `"applyos"`→`"koorpu"`. | New regression tests in `koorpu-providers`, `koorpu-core`, `koorpu-cli`; `security_guards.py` OK. | `git revert <m3>` |
| **M4 (P0-5)** | **Pending Approval** | Fix `store.rs::export_seen_json` schema parity (`"rank_verdict"` + missing fields); wire `export`/`import`/`analytics`/`eligibility` in CLI; populate `Candidate.working_languages` from profile loader. | Contract round-trip test vs `framework/contract.json` & `seen_store.schema.json`; CLI JSON envelope tests. | `git revert <m4>` |
| **M5 (P1-1/2)** | Planned | `allowed-tools` policy across 7 substantive skills + 12 wrappers; `scoring.json` v2 (+ v1 compat reader) for domain/language/market generalization. | `lint_skills.py`, `test_skill_mirrors.py`, non-SWE & non-English parity fixtures, `spec_parity.py`. | `git revert <m5>` |
| **M6 (P1-3/4)** | Planned | Live `EligibilityRecord` re-fetch & quoted evidence + structured CV AST / fail-closed claim verifier (`docgen/`). | Synthetic hallucination mutation suite 100% caught; `verify_pdf.py` final-PDF check unchanged. | Feature flag off |
| **M7 (P1-5/6/7)** | Planned | Opportunistic monolith splits (`scoring/`, `commands/`) + `.unwrap()` cleanup + Rust `koorpu/evals/corpus/` runner + ADR-0016 Wave-1 TS test triage → delete TS unit **only** in separate commit after 3-OS CI green; MCP `2026-07-28` stateless adapter. | 3-OS CI green; binary ≤6.5 MB; `doctor` ≤0.15s; 0 non-test `.unwrap()` in split modules. | `git revert <delete-commit>` |
| **M8 (P2)** | Planned | Refreshable employer index, local analytics dashboards, fuzz/property suite, optional localhost Web UI, scheduled `cargo audit`/`bun audit`, Koorpu trademark clearance. | Per-feature acceptance criteria in [PRODUCT_ROADMAP.md](PRODUCT_ROADMAP.md). | Per-feature flag / revert |

---

## 3. Explicit Approval Checklist (Reply to Proceed)

Before I modify any code, schema, skill frontmatter, harness config, or CI file, please confirm:

1. **Approve P0 batch (`M2 → M3 → M4`):**
   - `M2`: Fix stale `applyos/` paths + `lifecycle.test.ts:183` (update test to drop deleted engineering skills, OR restore those skills?).
   - `M3`: Fix `robots.rs` UTF-8 panic/cache bounds, `integrity.rs` hidden-CSS bypasses, `mcp.rs` `profile` confinement/`exit(1)`/untrusted framing, narrow `koorpu *` allowlist to read-only subcommands, rename MCP key `"applyos"` → `"koorpu"`.
   - `M4`: Fix `export_seen_json` contract schema drift and wire `analytics`, `eligibility`, `export`/`import`, and `working_languages` into CLI/profile loading.
2. **Confirm ADR-0016 deletion gate:** Option B remains approved with the **929-test TS deletion gate + Rust `koorpu/evals/corpus/` runner**.
3. **Confirm binary alias policy:** Keep `koorpu` as the sole binary in `koorpu-rs/crates/cli/Cargo.toml` (and update remaining `applyos` doc/test refs), OR re-add a temporary `applyos` compatibility alias for 1 release?
