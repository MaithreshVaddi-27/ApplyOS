# Phase H — Final Release Audit

## Verdict

**Code: READY. Release: NOT READY** — pending user-executed steps only:
push to remote → remote CI green → tagged release via the existing
binary-release workflow (3-OS, SHA-256 checksummed). No code change in this
phase except status-ledger drift corrections (header Phase C–G entry, test
counts). This matches the pre-existing §16 verdict, now with the “committed”
condition satisfied locally (`7b25b2d`…`4c34534`, 7 commits this program).

## Fresh evidence (2026-12-11, this machine)

| Check | Result |
|---|---|
| `tools/check_contribution.py` (the CI-equivalent offline gate) | **40/40 passed** — portals typecheck+tests (13 CLIs), Rust tests+clippy, guards |
| TS `bun test` | **899 pass / 0 fail**, 73 files |
| TS typecheck | 9/9 exit 0 |
| Python unittest | 691 OK (1 skipped) |
| Rust workspace | 62 pass / 0 fail, clippy clean |
| spec_parity / security_guards / check_links | OK (0 known differences) |

(LaTeX smoke + dependency-review legs of CI are excluded from the local gate
by design — see `check_contribution.py` docstring.)

## Program summary (discovery → Phase H)

- **Positioning locked**: eligibility-verified job search for Indian tech
  freshers/students; Rust core survives, TS frozen as reference; specs canonical.
- **Phase A**: rubric-first eval corpus (≈3× items), 7 demonstrated gate/dedupe
  fixes mirrored TS+Rust; gates FRR 0.05→0, dedupe recall 0.833→1.0.
- **Phase B**: guided TTY wizard on existing `setup`; schema-validated writes;
  E2E 9/9.
- **Phase C**: `verified`≠`pass` labels; `rank --verify N` + concurrent liveness
  (3.71s→1.29s local bench; flipped a batch fine-print false-pass).
- **Phase D**: conservative local PDF resume import (field-exact on synthetic
  ground truth, skills P/R 1.0, placeholders rejected); ATS email requirement.
- **Phase E**: relevance labels measured first (P@3 0.667→1.0 via senior-title
  discount, both engines, Rust mirror over the same corpus).
- **Phase F**: outcome insights on existing `report`/`doctor`; salary
  advertised/not-advertised honesty.
- **Phase G**: SSRF DNS-resolution gate (rebinding-host class closed; redirect
  hops + TOCTOU documented residuals); offline rank p50 8.7ms.

## Owed / known limitations (carried, not hidden)

1. Tagged release (push + remote CI completed 2026-12-11 after this audit;
   release tag itself remains a maintainer step).
2. Interactive TTY prompting on Windows cannot run under CI (no PTY harness);
   Windows is otherwise covered — workspace tests (`rust-checks` matrix) and
   non-TTY `setup` (`binary-smoke`) both run on `windows-latest`.
3. ~~Redirect-hop DNS gating + connection pinning~~ **Closed post-audit**:
   manual per-hop gated+pinned redirects in all fetch paths incl. robots
   (`docs/phase-g/00_…` update). Live-redirect integration test still owed.
4. Description-level seniority / degree semantics: recorded as ADR-0013
   (proposed; `scoring.json` untouched throughout; implementation needs
   rubric-first eval items + maintainer decision).
5. `salary_data.json` path remains `PARTIAL` (flag-only honesty; estimates
   intentionally unintegrated).
6. Resume-import accuracy measured on one synthetic fixture + unit texts;
   real layouts degrade to “not extracted”, never fabrication.
7. Public-board live timings unmeasured (non-reproducible by design).

## Drift check

README engine-command lists are command-level (flags via `--help`) — verified
no drift. `docs/IMPLEMENTATION_STATUS.md` header + §9 counts corrected for
Phases C–G in this phase; its tables otherwise unchanged.
