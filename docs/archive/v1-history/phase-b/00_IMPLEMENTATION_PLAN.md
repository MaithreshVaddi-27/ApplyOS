# Phase B — Implementation Plan (approved P0 scope)

> Decisions: `docs/product-discovery/10_DECISION_LOG.md`. Phase A state:
> `docs/engineering-assessment/` (eval corpus 33/12/9/5, gates FRR 0 / FAR 0.231
> by-design remainder, TS freeze boundaries). No new commands/portals/deps/schema changes.

## Inspection conclusions

- Rust `setup` is flags-only: clap requires `--name/--email` (unless `--from-profile`),
  writes `profile.json` with **no validation**. Profile schema already carries
  education/experience/phone/skills/floors — the wizard needs no schema change.
- Rank already runs the 9 gates on stored descriptions; `--liveness` opt-in excludes
  closed postings, could-not-tell is noted. FAIL rows print `pass=false` (honest).
- Apply always writes Markdown pack first, but a LaTeX-compile error aborts via `?`
  (no manifest/tracker/JSON note); no-engine is silent (`compiled: null`).
- TS↔Rust parity: schema validation already shared (`parity_profile` H3); wizard input
  validation is a Rust UX layer (no TS wizard exists — nothing to mirror).

## Increments

| # | Change | Files | Acceptance |
|---|---|---|---|
| INC1 | Guided wizard on existing `setup` (TTY prompts; flags path preserved; validate-before-write both paths) | `crates/cli/src/wizard.rs` (new), `main.rs` (wire + clap relax) | Unit tests: builder validation, dedupe, stage-conditionals, cancel; PTY e2e saves a valid profile; non-TTY no-flags errors with guidance |
| INC2 | Apply compile fallback: error/no-engine → `compileNote` in JSON + human line; manifest+tracker still written; exit 0 | `main.rs`, `docgen` unchanged | E2E with LaTeX-free PATH: pack (`.md/.tex/pitch/manifest`) exists, JSON carries note, tracker has row |
| INC3 | Offline pipeline E2E: seeded seen_jobs → init import → rank JSON (eligible + vetoed), pasted-JD apply (pack + veto + `--force` override path documented) | temp project only (no repo data) | Transcript in `05_…`; vetoed posting never packs without `--force` |
| INC4 | Docs `01`–`07` + full regression | `docs/phase-b/`, code as above | Python/TS/Rust/portals/parity/guards green; check_links OK |

## Contracts preserved

`profile.json` schema v1 (unchanged), `scoring.json` (unchanged), CLI command set
(unchanged — `setup` gains an interactive mode only), MCP (untouched), judgment
optional+labelled, human-submits. Degree collected as profile information only —
**not** a gate (ADR-0012).

## Risks

- Wizard prompts on Windows terminals: std stdin line reading only; no ANSI/new deps.
- Validation-before-write may reject previously-accepted sloppy flag profiles
  (empty name/email) — intended; error names the field.
- Rank gates still read stored (scrape-time) descriptions; fetch-verification for
  rank remains the `--liveness` + `apply --fetch` paths. No new fetch machinery in Phase B.
