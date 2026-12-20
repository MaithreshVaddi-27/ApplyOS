# 06 — Technical Debt Register

> Severity = user-impact if triggered. Effort S (<1 day roles) / M (days) / L (weeks).
> All items Verified by code reading unless marked Hypothesis. No TODO/FIXME markers
> exist in code (grep-verified — debt here is structural, not annotated).

## High

| ID | Debt | Evidence | Impact | Effort |
|---|---|---|---|---|
| D1 | **Score-semantics divergence** across Markdown/Python vs TS/Rust (renormalization drops behavioural+career; no prod judgment caller) | §01 §2.1 (`rank.ts:73`, `explain.ts:64-69`, `rank_state.py:513-521`) | Same posting, different score/verdict per surface; "explainable" claim undermined | M |
| D2 | **Rust scoring inventions** not in spec: seniority FAIL in eligibility, extra stale gate, fresher default, bidirectional location | `scoring.rs:441-463,1173-1177,317-340`; `main.rs:662` vs `rank.ts:42` | Rust verdicts differ from spec the user reads | M (with D1) |
| D3 | **Parity gate blind spot**: `spec_parity.py` parses TS only, checks weights/bands/gate-names + delegation string; manifest claims "closed" | `spec_parity.py:45-46,158-160,287-338` | Green CI gives false confidence on the #1 correctness claim | S–M |
| D4 | **Engine scrape silent portal loss** (6 CLIs unreachable from engine; `engine:on` drops them); Rust zero robots gating | `scrape.ts:100-137`; grep robots crates = 0 | Users in engine mode miss LinkedIn/Naukri/etc. without notice; robots-disallowed fetches possible in Rust | M |
| D5 | **SSRF in 4 portal detail CLIs** (any-host fetch, redirect-follow) | §03 S1 | LAN/metadata fetch if steered | S |

## Medium

| ID | Debt | Evidence | Effort |
|---|---|---|---|
| D6 | Eval corpus tiny (29 items; documents n=3) + baseline freezes defects; ±0.02 tolerance = exact-match at this n; improvements >tol fail CI | `evals/baselines/current.json`; subagent inventory | M (corpus growth is maintainer labour, label honestly) |
| D7 | No coverage tooling (CI/Bun/Python/Cargo) → "80%" unenforceable; dead code invisible (CHANGELOG itself notes no coverage job) | §08/§07 inventory | M |
| D8 | Rust thin tests: 45 tests/~8.4k LOC; providers/cli/tui no `tests/` dirs; `hybrid-smoke.sh` not in CI, no Windows twin | Cargo inventory (verified counts) | M |
| D9 | TS provider test holes: `ashby.ts`, `salesforce.ts` untested; `eightfold.ts` registry-only; `contract/errors/text` indirect only | Subagent inventory | S |
| D10 | `check_contribution.py` omits portal `cli-checks` + `rust-checks` despite "same as CI" claim; itself untested | `tools/check_contribution.py` (verified green 12/12 locally — incompleteness is the debt) | S |
| D11 | Gate-id drift (`notice`≠`notice-period`) masked by aliases; free-string schema | `gates.ts:258,272`; `seen_store.schema.json:47-50` | S (with D1) |
| D12 | `ScoringModel::default()` hardcoded fallback (pub API footgun); embedded JSON copy staleness | `scoring.rs:73-92,102-129` | S |
| D13 | Hand-mirrored skills: 13 skills byte-copied `.claude`↔`.agents` (~7.8k lines), drift prevented by CI-red only | `test_skill_mirrors.py:38-60` | L (structural — symlink/copy tooling decision) |
| D14 | Fetch policy duplicated 4× (core TS, provider TS, Rust, Python `fetch_page.py`) with admitted mirroring | `core/src/fetch.ts:215ff`, `provider/src/fetch.ts:100ff` `:8-13` | M |
| D15 | Standalone CLIs: no total deadline; browser UAs in 6 CLIs vs honest-UA claim | §04 P2, §03 S6 | S–M |
| D16 | Portal lockfiles untracked; CI portal install unfrozen; no audit jobs; `pyyaml`/`texlive:latest` unpinned | §03 S7 | S |
| D17 | TS scrape pools fixed at compile time (7 pools) — new SDK boards need `scrape.ts` edits despite registry-driven design elsewhere | `scrape.ts:100-137` | S |

## Low / dead code (Verified, subagent)

- `searchAshby/searchDarwinbox/searchKeka` in company-scraper connectors: zero callers
  (detail counterparts used; search returns "board connector not seeded").
- `gateDefinitions()` (`matching/src/weights.ts:27-29`): definition only, no callers.
- `staleGate` used by tests/evals only; prod duplicates as `freshnessNote` (`score.ts:70-75`);
  dead `_maxAgeDays` param threaded from rank/apply.
- `apps/cli/src/snapshot.ts`: 1-line re-export shim.
- Rust `TECH_SKILL_LEXICON` scan now feeds strengths/gaps only — vestigial scoring path.
- `spec_parity.py:141-155` dead pre-Phase-5 band parser fallback; gate regex truncates at first `\n}`.
- `cli-shared/` (flags/entities/text/errors): no tests dir, excluded from CI discovery depth;
  all 13 portals import it.
- Flake risk: per-package `bun test` scripts lack `--timeout 30000` (CI root script covers it);
  portal tests spawn `bun run cli.ts` per assertion.
- Skips: 1 Python skip is `pypdf`-gated setup-guide test (CI stdlib job always skips content
  assertions there; latex-smoke covers text layer via CLI instead).

## Documentation debt

| Doc | Drift |
|---|---|
| `docs/architecture/current-state.md` | Pre-ADR-0007 world: "engine not invoked", 3-factor scoring, 9 CI jobs/492 tests — all superseded |
| `.claude/skills/job-scraper/SKILL.md:90-92` | "engine scoring still differs… until Phase 5" — Phase 5 closed table; semantics (D1) remain, text misleads both ways |
| `applyos/PROVENANCE.md:28,36` | Says "7 gates" (now 9) |
| `docs/IMPLEMENTATION_STATUS.md` | Test counts 666/660 (verified today: 679 Python / 779 TS / 35 Rust); §-level detail otherwise excellent |
| `docs/engineering/performance.md` §4 | P-M12 listed "not yet fixed" — threat-model says fixed Phase 11 in SDK; reconciling needed (standalone CLIs still unbounded = D15) |

## Duplication map (for §07 planning)

| Concern | Carriers | Parity mechanism today | Gap |
|---|---|---|---|
| Weights/bands/gates | JSON + MD + Python + TS + Rust | spec_parity (MD/Py/TS) + fixtures (TS/Rust) | Rust semantics unparsed (D3) |
| Provider parsers (16) | TS SDK + Rust native | Registry fixtures | No live drift detection (by design — no live CI) |
| Fetch/retry/robots | TS core, TS provider, Rust, Python, 13 CLIs | Per-surface tests | SSRF/deadline policies differ (S1/S2/D15) |
| State | JSON seen-store (TS/Py) + SQLite (Rust) | Schema shared TS/Py; Rust unvalidated vs schema | D4-adjacent |
| Skills | `.claude` canonical + `.agents` byte mirrors + pointers | Mirror tests (CI-red) | D13 |
| CLI surfaces | TS `applyos`, Rust `applyos-rs`, `company-scrape` bin | Contract JSON | D17-ish drift (§01 A1c) |
