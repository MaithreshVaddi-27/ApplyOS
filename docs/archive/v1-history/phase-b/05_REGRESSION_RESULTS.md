# Phase B — Regression Results & E2E Verification

## Suites (all run post-change this session)

| Suite | Result |
|---|---|
| Python `unittest discover` | **691 OK (1 skipped)** |
| Guards: security, spec_parity (0 diffs), lint_skills, check_links | OK |
| TypeScript `bun test` | **894 pass / 0 fail** (unchanged — no TS code touched) |
| TypeScript typecheck | 9/9 exit 0 |
| Rust workspace `cargo test --offline --locked --workspace` | **51 pass / 0 fail** (46 Phase A + 5 wizard tests) |
| Rust clippy (`-p applyos-cli/-core/-docgen`) | clean after fixing wizard lints (identity-map, field-reassign) |
| Portals `bun test` ×13 | 12/13 clean at default timeout; `linkedin-search` 86/87 — 1 network-latency timeout (`valid integer passes validation` makes a real LinkedIn request; passes 43/43 at `--timeout 30000`). Zero files changed in that skill; pre-existing flake class, not a Phase B defect |
| `cargo fmt --check` | Repo-wide pre-existing drift (331 hunks workspace-wide, incl. untouched files) — new `wizard.rs` rustfmt-formatted; mass-format deliberately not done |

## Offline E2E (temp `--project`, debug binary, no network/agent) — 9/9

Scripted PTY + subprocess harness (synthetic "Asha Rao" fresher profile):

1. `setup` wizard (PTY, 17 answers incl. experience entry) → saved valid `profile.json` (gradYear 2026, CTC floor 12, education+experience carried) ✔
2. `setup` non-TTY, no flags → exit ≠ 0, guided-setup guidance ✔
3. `setup --name "" …` → `profile invalid: name must be a non-empty string`, no file written ✔
4. Seeded `seen_jobs.json` (eligible + citizenship) → `init` imported seen=2 ✔
5. `rank --format json` → eligible `pass=true`; citizenship `pass=false`, eligibility FAIL quoted ✔
6. `apply` pasted eligible JD → pack written (`.md/.tex/pitch/manifest` present), `pass=true` ✔
7. `apply` citizenship JD → `vetoed:true`, **no pack** ✔
8. `apply --compile` (lualatex present) → PDF produced, no `compileNote` ✔
9. Compile-failure note path → unit-verified (`build_apply_json_entry` with note ⇒ `compileNote` present, `pdfPath` null); forcing no-engine locally is impossible without removing TeX Live (detector searches known paths) — Ok(None) branch is pre-existing docgen code, now surfaced instead of silent ✔*

Unverified/live: real portal scraping from the binary (network) was not run — no live
success faked. Rank used seeded store rows, the documented import path.

## Changed files

New: `crates/cli/src/wizard.rs`, `docs/phase-b/*`. Modified: `crates/cli/src/main.rs`
(setup wiring + validate-before-write + compile fallback + 1 test). Nothing else;
no commits made.
