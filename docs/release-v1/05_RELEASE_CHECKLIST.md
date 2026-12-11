# V1 Release Checklist (maintainer-executed)

Nothing in this audit pushed, tagged, or released anything. Execute in order.

## Before tagging

- [ ] **Review the validation diff** (2 files): `applyos-rs/crates/providers/src/lib.rs`
      (trailing-dot pin fix + `cfg(test)` seam + integration/live tests) and
      `README.md` (Windows PTY caveat). Confirm the seam is test-only.
- [ ] **Hygiene:** ensure untracked `artifacts/` (1.9 MB local e2e output,
      incl. `.DS_Store`) is **not** committed — delete it or leave untracked;
      never stage it. `git status` should show only intended files.
- [ ] **Accept or reject L1/L2 explicitly** (`00_…` §3): TS portal fetch
      residual; no-human-validation. Record the decision (commit message or
      PR note) so the tag's provenance is clear.
- [ ] **Push** the validation changes to `main`. **Wait for CI green on the
      new HEAD** (all 3-OS legs incl. Windows smoke; bookworm LaTeX leg is
      schedule-only by design). Do not tag a commit CI has not passed.
- [ ] **Version bump `0.1.0 → 1.0.0`:** `applyos-rs/Cargo.toml` (workspace),
      `applyos/package.json`, `applyos/evals/package.json`,
      `applyos/packages/{core,matching,docgen,portals,provider,company-scraper}/package.json`.
      Commit separately (`chore(release): v1.0.0` or per RELEASING.md), push,
      confirm CI green again on that commit.
- [ ] **CHANGELOG:** move `[Unreleased]` into `## [1.0.0] - YYYY-MM-DD`
      (Keep a Changelog), leave a fresh empty `[Unreleased]`.
- [ ] `python tools/check_framework_version.py` — resolve marker bumps.
- [ ] `python tools/check_contribution.py` — must report all checks green
      (the CI-equivalent offline gate; LaTeX/dependency-review legs stay CI-only).
- [ ] Live corroboration (optional, 2 s): `cargo test -p applyos-providers live_public_redirect_corroboration -- --ignored`

## Tag and publish

- [ ] `git tag -a v1.0.0 -m "Release 1.0.0: <one-line summary>"` on the
      CI-green commit; `git push origin v1.0.0`.
- [ ] Watch `.github/workflows/release.yml`: smoke (3 OS) → release →
      builds → checksums. Download the three assets + `SHA256SUMS`,
      verify `sha256sum -c`, spot-run each binary (`--version`, `doctor`).
- [ ] Confirm GitHub release notes + assets (linux-x86_64 tar.gz,
      macos-arm64 tar.gz, windows-x86_64 zip) are attached; CI green on tag.

## Rollback

- Binary-only distribution ⇒ rollback = delete the `v1.0.0` tag + GitHub
  release (assets withdrawn); `v0.1.0` assets remain valid. Code rollback:
  `git revert` the release commits on `main` (history preserved; no force-push).
  Users on the old binary are unaffected (no server-side state).

## Post-release (owed, tracked in 06_REMAINING_LIMITATIONS.md)

- [ ] Small moderated human pass (Indian fresher/student) — probe list in `03_…` §4.
- [ ] Decision on ADR-0013 proposal (1) corpus + implementation (`02_…` §4).
- [ ] TS portal manual-redirect follow-up (L1) and dead-client cleanup (`01_…` §4).
- [ ] `SETUP.md` Windows PTY note (README already corrected).
