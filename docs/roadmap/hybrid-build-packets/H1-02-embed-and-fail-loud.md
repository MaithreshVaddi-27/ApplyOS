# Packet H1-02 — Embed scoring/registry in Rust; remove silent default

**Wave:** H1 · **Prerequisite:** H1-01 done. **Timebox:** one session.

> **Status: DONE 2026-12-08.** `ScoringModel::load_from_cwd` (core) prefers
> on-disk `framework/scoring.json`, falls back to the compile-time embedded
> copy, and the CLI exits non-zero naming the file if both fail — the silent
> `ScoringModel::default()` fallback is gone from production (remaining
> callers are unit tests only, grep-verified). Registry likewise embeds
> (`EMBEDDED_REGISTRY` + `parse_registry_companies` text split in providers).
> Evidence: cargo workspace 28 pass (incl. new `embedded_scoring_loads_from_empty_cwd`),
> clippy clean, release binary 9.2 MB; `rank --help` and `rank --format json`
> exit 0 from an isolated `/private/tmp` cwd with no repo present.

## Goal (one sentence)

The Rust binary carries its own scoring tables and registry, and fails loudly
with a named file when required framework input is truly unavailable.

## Read first (max 3)

1. `applyos-rs/crates/cli/src/main.rs` — `find_scoring_model` (≈line 409) and `find_registry_yaml` (≈line 421)
2. `applyos-rs/crates/core/src/scoring.rs` — `ScoringModel::from_file` and `ScoringModel::default` (note every caller of `default`)
3. `framework/scoring.json` (head only)

## Touch only

- `applyos-rs/crates/cli/src/main.rs`
- `applyos-rs/crates/core/src/scoring.rs` (only `default()` removal/fallback wiring)
- `applyos-rs/crates/core/tests/parity_fixtures.rs` (from H1-01, only to add the missing-file case)

## Do not touch

TS/Python code, `framework/scoring.json` contents, provider logic, CLI surface/flags.

## Steps

1. Embed at compile time from `applyos-rs/crates/cli/src/main.rs`:
   - `const EMBEDDED_SCORING: &str = include_str!("../../../../framework/scoring.json");`
   - `const EMBEDDED_REGISTRY: &str = include_str!("../../../../applyos/packages/provider/registry.yaml");`
   (Verify the relative depth by building — that is the point of step 4.)
2. Rewrite `find_scoring_model`: prefer on-disk `framework/scoring.json` (cwd, then parent) so repo checkouts still win; else parse `EMBEDDED_SCORING`. If both fail, print `error: framework/scoring.json not found ...` to stderr and exit non-zero. **Never** return `ScoringModel::default()` from the CLI path.
3. Same pattern for registry: on-disk first, embedded fallback, loud failure otherwise.
4. Keep `ScoringModel::default()` only if unit tests need it; grep its callers first (`grep -rn "ScoringModel::default" applyos-rs/crates`). If a caller is production code, route it through step 2 instead and say so in the report.
5. Add one test: with scoring file unreadable/absent in a temp cwd, the model still loads from the embedded copy and its weights equal `framework/scoring.json` (reuse H1-01 fixture assertions).

## Verify (run all, paste output)

```sh
cargo test --manifest-path applyos-rs/Cargo.toml --workspace
cargo clippy --manifest-path applyos-rs/Cargo.toml --workspace --all-targets
cd /private/tmp && /path/to/repo/applyos-rs/target/release/applyos-rs rank --help   # must not panic
```

(For the last check, build release first: `cargo build --release --manifest-path applyos-rs/Cargo.toml`.)

## Done when

- [ ] No production caller of `ScoringModel::default()` remains (grep output in report).
- [ ] `cargo test` + clippy exit 0; binary runs `rank --help` outside the repo.
- [ ] Report follows `./README.md` template; list any caller you could not reroute.
