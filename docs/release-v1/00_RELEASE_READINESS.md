# V1 Release Readiness — Independent Validation

**Validated:** 2026-12-11 · **Validator role:** independent release/security/QA audit
**Candidate commit:** `2e64261d529ba095f1780845096fc2d11e2023eb` (`origin/main` at audit start)
**CI evidence:** run `48754106390` — success, head SHA verified identical to `origin/main`

## Verdict

**CONDITIONALLY READY** — tag `v1.0.0` after the maintainer steps in
`05_RELEASE_CHECKLIST.md` and explicit acceptance of the two non-critical
limitations in §3. Two validation fixes made during this audit (trailing-dot
SSRF pinning defect + tests, README Windows disclosure) must be pushed and
CI-green before tagging; the tag must point at a commit containing them.

## 1. Current state (verified, not assumed)

| Item | Evidence |
|---|---|
| `origin/main` == local `main` | `2e64261 fix(security): per-hop DNS-gated IP-pinned redirects + ADR-0013` |
| Latest CI on that exact SHA | Run `48754106390`, conclusion **success** (33 jobs; see `04_PLATFORM_COMPATIBILITY.md`) |
| Open issues | none (`gh issue list --state open` → `[]`) |
| Existing tags | `v0.1.0` at `3939028` (executed release, 2026-12-11) |
| Versions in tree | `0.1.0` (`applyos-rs/Cargo.toml`, `applyos/package.json`, evals, all `@applyos/*` packages) — V1 needs the bump in `05_…` |
| Working tree at audit start | clean except untracked `artifacts/` (1.9 MB local e2e output — must not be committed) |
| Prior audits | `docs/phase-a`…`docs/phase-h/`; Phase H verdict "Code READY / Release NOT READY (push+CI+tag pending)" — push+CI have since happened (`4c34534` → `2e64261`) |

## 2. Gate results

| Gate | Result | Evidence |
|---|---|---|
| Rust workspace tests + clippy (`-D warnings`) | **PASS** (re-run locally post-fix: all suites green) | `01_SECURITY_INTEGRATION_RESULTS.md` §5 |
| TS engine tests | **PASS** (306 pass matching+core; evals 7/7 from `applyos/` root) | §5 below |
| Python suites + guards | **PASS** (`unittest` OK 1 skipped; `security_guards`, `check_links`, `spec_parity` OK) | §5 |
| Redirect-hop SSRF (Rust fetch paths) | **PASS with 1 defect found & fixed** | `01_…` (trailing-dot pinning bypass, fixed + regression test) |
| TS portal-CLI fetch hardening | **RESIDUAL** (accepted limitation L1) | `01_…` §4 |
| ADR-0013 decision | **EVALUATED** — implement (1) post-V1, defer degree; V1 not blocked | `02_ADR_0013_EVALUATION.md` |
| Real-user validation | **AGENT WALKTHROUGH PASS; human pass OWED** (limitation L2) | `03_REAL_USER_VALIDATION.md` |
| 3-OS CI + binary smoke | **PASS via CI run 48754106390** (macOS leg independently re-run locally) | `04_PLATFORM_COMPATIBILITY.md` |
| Docs/claims audit | **PASS after 1-line fix** (Windows PTY disclosure added to README) | `04_…` §3 |
| Secrets/hygiene | **PASS for tracked tree**; `artifacts/` untracked must stay out | `05_…` step 1 |

## 3. Conditions (explicit acceptance required)

1. **L1 — TS portal subprocess fetchers are not DNS-gated/IP-pinned**
   (`.agents/skills/*/cli/src/helpers.ts`, `redirect: "follow"` to fixed
   first-party portal origins). The shipped Rust binary's own fetch paths —
   the ones reachable from user-supplied/company URLs — are gated, pinned,
   and integration-verified. Accept, or fund the cli-shared manual-redirect
   follow-up defined in `01_…` §4 before tagging.
2. **L2 — No human participants.** §03 is an agent-driven walkthrough with
   real CLI outputs; it fabricates no feedback. A small moderated pass with
   Indian fresher/student users remains owed (post-tag is acceptable for a
   clone-the-repo first release; do not promote beyond that audience first).

## 4. Exact remaining maintainer actions

See `05_RELEASE_CHECKLIST.md`. Summary: review+push the two validation
changes → CI green on new HEAD → version bump `0.1.0 → 1.0.0` (10 manifests)
→ CHANGELOG `[1.0.0]` section → `check_framework_version.py` →
`check_contribution.py` → annotated tag `v1.0.0` → release workflow assets +
`SHA256SUMS` verification → keep `artifacts/` out of git.

## 5. Local re-run evidence (this machine, macOS, post-fix)

- `cargo test --workspace`: all suites pass (providers 22 pass + 1 ignored live test).
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `bun test` (applyos root): evals 7/7; matching+core 306 pass / 0 fail.
- `python -m unittest discover -s tests -t .`: OK (1 skipped).
- `tools/security_guards.py`, `tools/check_links.py`: OK.
- Live public-origin corroboration (`--ignored` test): PASS (see `01_…` §3).

CI run `48754106390` remains the primary multi-OS evidence for the
pre-validation-fix commit; the fix commit needs its own green run (checklist).

## Addendum — follow-up fixes (same day, pre-tag)

All code-fixable limitations L1/L3–L13 were then fixed and re-verified;
see `06_REMAINING_LIMITATIONS.md` resolution column. Remaining open items
are only L2 (human validation — cannot be fabricated by an agent) and the
maintainer release mechanics in `05_…` (version bump, tag). Verdict stands:
**CONDITIONALLY READY**, conditions now: push + CI green on the fix commit,
accept L2 explicitly, then tag.

## Execution record (2026-12-11, after this audit)

- Code fixes pushed to `main` (`2054bde`…`8adc1d4`); CI run `48760169051`
  on `8adc1d4` **success** (only by-design skips: bookworm LaTeX weekly leg,
  PR-scoped dependency review).
- Versioned `1.0.0` (10 manifests), CHANGELOG `[1.0.0]`, annotated tag
  `v1.0.0` pushed; Release workflow run `48760732290` **success**.
- Assets published and independently checksum-verified (`SHA256SUMS` +
  per-asset sidecars OK); macOS binary smoke-run from the downloaded
  artifact (`applyos-rs 1.0.0`, init/setup/doctor OK); Linux ELF x86-64 and
  Windows zip (`applyos.exe`) verified present.
- Still owed (cannot be done by an agent): moderated human validation
  with fresher/student participants (L2), live Windows terminal session
  (L3), true flipping-resolver attack test (L9).

## Addendum 2 — leftover closure (2026-12-11 follow-up)

- Walkthrough findings 3–4 fixed: `init`/`setup` honour `--format json`;
  empty-store `rank` (table) prints a next-step hint.
- L9 flipping-resolver: seam test proves connect uses the gated answer
  when later resolutions flip to private space.
- L3 Windows PTY: dispatch-only ConPTY smoke (`windows-pty-smoke.yml`)
  **passed** (run `48763181431`): all 13 wizard prompts answered over a
  real Windows console, exit 0, `profile.json` fields asserted.
- Live timing sample: `scrape --boards arbeitnow --query python` → 76 rows
  in 6.3 s on the auditor machine (single sample, non-reproducible).
- L2 humans: ready-to-run moderated protocol in
  `07_HUMAN_VALIDATION_KIT.md`. This is the sole remaining item, and it
  cannot be completed by an agent without fabricating participants.
