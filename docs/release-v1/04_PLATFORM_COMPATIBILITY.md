# Platform Compatibility

Primary evidence: CI run `48754106390` on `2e64261` (all jobs below from
that run's job list). Local re-runs on macOS corroborate the macOS legs;
Ubuntu/Windows legs are CI-evidenced only.

## 1. CI matrix (run 48754106390, conclusion: success)

| Area | macOS | Ubuntu | Windows |
|---|---|---|---|
| Rust workspace tests + clippy | ✅ | ✅ | ✅ |
| Engine checks (TS) | ✅ | ✅ | ✅ |
| Python tool tests (3.12) | ✅ | ✅ | ✅ |
| Isolated binary smoke (`hybrid-smoke`) | ✅ | ✅ | ✅ (PowerShell twin) |
| Portal CLIs (13 × typecheck+tests) | ✅ (in CLI-checks jobs) | | |
| Lint / spec-conformance / security-guards / placeholder-integrity / docs-links | ✅ | — | — |
| Evaluation corpus (offline) | ✅ | — | — |
| Worked-example provider | ✅ | — | — |
| LaTeX smoke (texlive-latest: main + resume + cover, text-layer + ATS asserts) | ✅ | | |
| LaTeX smoke (debian-bookworm, TeX Live 2022) | ⏭ skipped **by design** on push (weekly + manual dispatch only) | | |
| Dependency review | ⏭ skipped (PR-scoped job) | | |

The bookworm LaTeX leg is schedule/dispatch-only (`ci.yml` `if:` guard) —
"all three stock templates compile" is evidenced on texlive-latest every
push, and on bookworm weekly. README's claim matches this.

## 2. Local corroboration (this audit, macOS arm64)

Rust workspace tests + clippy clean; TS matching/core 306 + evals 7 pass;
Python unittest OK; guards OK; guided-wizard PTY walkthrough completed on
macOS (`03_…` §1); `--compile` PDF produced via XeLaTeX.

## 3. Windows interactive PTY limitation — disclosure status

- **Fact:** wizard prompt *logic* is unit-tested on `windows-latest` and
  non-TTY setup runs in binary-smoke there; a live PTY session cannot run
  under CI (no PTY harness). Interactive prompting on Windows is the one
  unexercised path.
- **Before this audit:** disclosed only in internal phase docs
  (`docs/phase-g/`, `docs/phase-h/`); README promoted `applyos-rs setup`
  "in a terminal" without the caveat, and `SETUP.md` did not mention it.
- **Fix applied in this audit:** README now carries the accurate caveat
  (prefer flag-based setup on Windows). `SETUP.md` Windows sections still
  lack the note — listed as a follow-up in `06_…` (non-blocking).

## 4. Installation / binary smoke

Release workflow (`.github/workflows/release.yml`, tag `v*`): isolated
smoke on all 3 OSes → release creation → per-OS release builds
(`cargo build --release --locked`) → tar.gz/zip + per-asset `.sha256` →
combined `SHA256SUMS` download-verify-upload. Only action used is the
SHA-pinned checkout; `contents: write` scoped to this workflow. The v0.1.0
execution (2026-12-11) published and checksum-verified all three assets.
Standalone binary needs no Bun/Python/repo checkout at runtime (embedded
scoring.json + registry; smoke proves it with a stripped `PATH`).

## 5. Versioning state

Workspace and all `@applyos/*` packages are `0.1.0`; tag `v0.1.0` exists.
V1 = bump to `1.0.0` in the 10 manifests + CHANGELOG `[1.0.0]` section +
framework-version guard (maintainer steps, `05_…`). No version change was
made by this audit.

## Addendum

SETUP.md §4 now carries the Windows wizard caveat (README already did).
Wizard logic is additionally covered end-to-end by a scripted-input Rust
test (`wizard_end_to_end_and_cancel`) that runs on `windows-latest` in CI;
the live-terminal interaction itself remains the one unexercised path.

## Addendum 2 — leftover closure evidence (2026-12-11 follow-up)

- **Live scrape timing sample** (Phase H owed item): `scrape --boards arbeitnow
  --query python` on this machine returned 76 rows in 6.3 s; subsequent
  `rank` table output shows the plainwords format live. Single-sample,
  network-dependent, non-reproducible by design — recorded as a data point,
  not a benchmark.
- **Walkthrough findings 3–4 fixed:** `init`/`setup` honour `--format json`
  (envelopes; resume-import report moves into the JSON), and empty-store
  `rank` in table format prints the next-step hint instead of nothing.
- **Windows PTY:** dispatch-only `windows-pty-smoke.yml` drives the real
  binary over ConPTY (pywinpty). Run `48763181431` **passed**: all 13
  wizard prompts answered over a live Windows console, exit 0,
  `profile.json` name/email/stage/location/skills asserted. (First
  dispatch reached prompt 9/13 before a driver-side cp1252/₹ stdout bug,
  fixed in the driver.)
- **Flipping resolver (L9):** seam-based rebinding test
  (`gated_fetch_survives_dns_rebinding_between_check_and_connect`) proves
  connect uses the gated answer when later resolutions flip private.
- **Human validation (L2):** protocol + scoring kit ready in
  `07_HUMAN_VALIDATION_KIT.md`; human sessions remain the one item no
  agent can complete.
