# Engineering

| Document | Contents |
|---|---|
| [standards.md](./standards.md) | Code, documentation, and contribution standards |
| [testing.md](./testing.md) | The test strategy across all four test layers |
| [evaluation.md](./evaluation.md) | Reproducible offline measurements — the missing piece today |
| [performance.md](./performance.md) | Budgets, measurement method, and known hot paths |

## The engineering baseline

Measured locally on 2026-12-03 at commit `4e27d76`, clean tree:

| Gate | Command | Result |
|---|---|---|
| Python suite | `python -m unittest discover -s tests -t .` | 666 tests, 1 skipped (52 files) |
| Engine tests | `cd applyos && bun run test` | 660 pass, 0 fail (52 files) |
| Engine typecheck | `cd applyos && bun run --filter "*" typecheck` | 9/9 exit 0 |
| Provider CLIs | `bun run test` in each of 13 | 13/13 suites, 525 tests, 0 fail |
| Skill lint | `python tools/lint_skills.py` | OK (35 skills, 12 commands) |
| Security guards | `python tools/security_guards.py` | OK |
| Framework version | `python tools/check_framework_version.py` | OK |

**CI runs all of these**, across three operating systems for the Python suite and the engine.

## The four test layers

```mermaid
flowchart TB
  L1["Layer 1 — Contract tests<br/>Provider envelope, error shape, null discipline<br/>Offline, per provider"]
  L2["Layer 2 — Unit tests<br/>Gates, dedupe, scoring, formatters<br/>Offline, fast"]
  L3["Layer 3 — Integration tests<br/>Spec↔code conformance, state engine, PDF verification<br/>Offline"]
  L4["Layer 4 — Evaluation<br/>Gate precision, dedupe recall, document fidelity<br/>IMPLEMENTED — Phase 9"]
  L1 --> L2 --> L3 --> L4
```

Layers 1–4 exist and pass. **Layer 4** shipped in Phase 9 — a redacted corpus, four offline
runners, measured baselines and a CI tolerance gate ([evaluation.md](./evaluation.md)). What is
still missing is coverage measurement, not the evaluation harness
([testing.md](./testing.md#8-test-coverage-honestly)).

## Three rules that override convenience

1. **Offline by default.** A test that touches the network must be gated behind
   `APPLYOS_LIVE_TESTS` and must never run in CI. Seven suites violated this before `78813db`.
2. **Fixtures, not live data.** Real postings are recorded as fixtures. A test that depends on a
   board's current HTML shape will fail on a Tuesday and pass on a Friday.
3. **A test must be able to distinguish the fix from the bug.** If a test passes both before and
   after the change, it proves nothing. `CONTRIBUTING.md` states this as a review requirement.

## Standards at a glance

| Area | The rule |
|---|---|
| TypeScript | `strict`, no `any` in exported signatures, explicit `null` over `undefined` for absent data |
| Python | Stdlib only for `tools/`; `unittest` for `tests/`; type hints on public functions |
| Errors | Typed codes; messages may change, codes may not |
| Comments | Explain *why*, not *what* — the codebase already does this well |
| Docs | Relative links; Mermaid for diagrams; status markers on every capability claim |
| Git | Conventional commits; one concern per PR |
| Secrets | Never in the repo; `<SERVICE>_API_TOKEN` environment variables only |
