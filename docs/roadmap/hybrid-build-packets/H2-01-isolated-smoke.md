# Packet H2-01 — Isolated binary smoke harness

**Wave:** H2 · **Prerequisite:** H1-02 done. **Timebox:** one session.

> **Status: DONE 2026-12-08.** `scripts/hybrid-smoke.sh` PASS twice
> (idempotent): init → doctor (`"today"` present) → setup (profile written) →
> `apply --batch tests/fixtures/parity/smoke_postings.json` (packs returned) →
> rank exit 0 (empty store — no postings-import command exists; recorded in
> the script) → `report.html` written, all inside a temp dir with
> `PATH=/usr/bin:/bin` (no Bun/Python) and nothing created in the repo.
> `APPLYOS_HOME` is honored only for `--global` scope
> (`platform.rs:120`); the script pins `--project` + `APPLYOS_SCOPE=project`.

## Goal (one sentence)

One script proves the Rust binary completes `init → doctor → rank(fixture) → report`
from an empty directory with no repo checkout, no Bun, and no Python on PATH.

## Read first (max 3)

1. `docs/roadmap/hybrid-build-packets/H1-02-embed-and-fail-loud.md` (Done-when list)
2. `applyos-rs/crates/cli/src/main.rs` — command list in `--help` output only (run the binary with `--help`)
3. `scripts/bootstrap.sh` (header/conventions only)

## Touch only

- Create: `scripts/hybrid-smoke.sh`
- Create: `tests/fixtures/parity/smoke_postings.json` (2 fake postings; reuse H1-01 payload shape; clearly fake company names)

## Do not touch

Rust/TS/Python production code. If the binary fails a step, the script must
report which step failed — fixing the binary is a different packet (report BLOCKED).

## Steps

1. Script creates a temp dir (`mktemp -d`), `cd`s there, and sets `APPLYOS_HOME=$TMP/home` (also try `--global`/`--project` flags if the binary ignores the env var — record which worked; do not guess silently).
2. Scrub PATH for the run: keep only `/usr/bin:/bin` plus the binary's directory, so `bun`/`python3` absence is real. (Keep `lualatex`/`pdftotext` absence acceptable: smoke must pass without them, only warning.)
3. Steps, each `set -e` with a named echo before it: `init`, `doctor` (assert exit 0, output contains `"today"`), import/rank the fixture (`scrape --help`-discovered flag or `tracker import` — use whatever `--help` documents; if no import path exists, rank on empty store and assert exit 0, and say so in the report), `report` (assert an HTML file appears under the temp home).
4. Print `SMOKE PASS` only if every step exited 0; otherwise `SMOKE FAIL: <step>` and exit 1.
5. Clean up the temp dir on success; keep it and print its path on failure.
6. Windows note: add a header comment that the `.ps1` twin is a follow-up packet; do not write it here.

## Verify (run all, paste output)

```sh
bash scripts/hybrid-smoke.sh        # expect: SMOKE PASS, exit 0
python3 tools/check_links.py
git status --short                  # expect: only the two new packet files; no .applyos/ in repo
```

## Done when

- [ ] Script is executable (`chmod +x`), idempotent (second run also PASS).
- [ ] No files created inside the repo checkout during the run.
- [ ] Report follows `./README.md` template, naming the exact import/rank path used.
