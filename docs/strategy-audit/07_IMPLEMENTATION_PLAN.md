# 07 — Implementation Plan (Phased, Decision-Gated)

> **Status: SUPERSEDED by `12_PRODUCT_SPECIFICATION.md` §6** (same phases and
> gates, re-baselined with measured acceptance + D-A decision dependencies).
> Phase 0 TS slice (ADR-0012 core semantics + judgment plumbing) landed in the
> working tree under the maintainer's "continue" instruction; Rust mirror,
> parity-gate extension, SSRF, LaTeX timeout, scrape honesty and docs packets
> remain. No further implementation until §11/§12 approval.
> Each phase has acceptance criteria
> and a stop gate. Follow the repo's own hybrid-packet discipline
> (`docs/roadmap/hybrid-build-packets/README.md`): one packet at a time, read only
> its files, touch only its files, run its Verify commands, stop at the gate.
> Backward compatibility: additive CLI surface (Phase 10 freeze), CSV positional
> columns preserved, `framework/scoring.json` remains single source.

## Phase 0 — Correctness (P0; start immediately on approval, no product decision needed)

| Packet | Touch (only) | Verify | Acceptance |
|---|---|---|---|
| 0.1a Decision record: renormalize (engine) vs require-4 (spec)? | ADR draft in `docs/architecture/adr/` | Maintainer sign-off in ADR | One semantics chosen; losers' code path removed, not aliased |
| 0.1b Wire judgment: pass `JudgmentInput` from `rank.ts`/`apply.ts` callers (or remove judgment params if renormalize chosen) | `applyos/apps/cli/src/{rank,apply}.ts`, `packages/matching/src/{score,explain}.ts` | `bun test` incl. new prod-path test: same posting via CLI path == spec-path score | Behavioural/career no longer silently dropped (or formally not part of engine score, documented in CLI output) |
| 0.1c Rust alignment: remove/spec seniority-FAIL, stale gate parity, default stage, location rule; canonical gate ids emitted | `crates/core/src/scoring.rs`, `crates/cli/src/main.rs` | `cargo test` parity fixtures extended with semantics cases | Rust==TS==spec on shared cases incl. denominators |
| 0.1d Parity gate parses Rust semantics (extend `spec_parity.py` or Rust twin emitting machine-readable summary) | `tools/spec_parity.py` (+ test) | Introduce deliberate Rust weight change → gate red (negative control) | Gate can fail on Rust drift; manifest regenerated honestly |
| 0.2a Engine scrape honesty: list skipped CLI-only portals in `SearchMeta.notes` (TS) / doctor+rank warnings (Rust); Rust robots gate mirroring TS semantics | `apps/cli/src/scrape.ts`, `crates/providers/src/lib.rs` | Offline fixture tests: notes contain skipped names; robots-disallowed fixture skipped | No silent portal loss in any mode |
| 0.3 SSRF allowlist ×4 portal CLIs (§03 S1) | `.agents/skills/{internshala,naukri,wayup,wellfound}-search/cli/src/commands/detail.ts` + tests | New tests: private/lookalike hosts rejected; existing suites green | `127.0.0.1`, `169.254.169.254`, `*.attacker.com` rejected |
| 0.4 Rust LaTeX timeout (60 s/pass, killpg, surface stderr) | `crates/docgen/src/lib.rs` | Test with fake hanging engine script (offline) | `apply` returns error ≤ timeout, no orphan process |
| 0.5 Docs truth + `check_contribution` honesty (run portal/rust checks or rename claim) | `docs/architecture/current-state.md`, SKILL `:90-92`, `PROVENANCE.md`, `tools/check_contribution.py` | `check_links`, counts re-verified by running suites | No doc states a superseded architecture/count |

**Gate 0:** all above green in CI (`check_contribution` + full CI jobs incl.
`cli-checks`, `rust-checks`, `eval`). Only then Phase 1.

## Phase 1 — Last mile & learning **[DECISION Q-B/Q-C required]**

| Packet | Sketch | Acceptance |
|---|---|---|
| 1.1 Answer pack v1 (no browser): extend `/apply` archive with `answer_pack.md` — per form-question suggestions + quoted-source verification (grep-in-source, OfferOS pattern) + pre-model refusal categories | Spec `.claude/commands/apply.md` step + deterministic verifier in `tools/` or `packages/docgen`; tests with fixture pack incl. unverifiable claim → flagged | Fixture: fabricated quote rejected; EEO/work-auth fields refused pre-model; pack never auto-submits anything (nothing to submit to) |
| 1.2 Question memory: normalise questions from archives into tracker-adjacent JSONL; `/outcome` reports never-answered frequency | `tools/rank_state.py`-style tool + spec updates | Seeded fixtures produce expected frequency list; no model calls in counting path |
| 1.3 Liveness v1: zero-token status check in `/scrape`→`/rank` handoff (open/closed/could-not-tell), repost signal from req-spread data | TS/Rust shared rules via parity fixtures | Corpus: closed/redirect-to-similar expl. marked expired/could-not-tell, never scored by model |
| 1.4 Pattern reporting in `/html-report`: per-gate/per-portal advance rates with n + caveats | `packages/core` snapshot reader + report spec | Numbers recomputed independently in test from fixture tracker |

**Gate 1:** answer-pack precision spot-check by maintainer on 3 real (private) applications;
no regression in eval suites.

## Phase 2 — Distribution **[DECISION Q-A]**

- 2.1 GitHub Release workflow: build `applyos-rs` (mac arm64, linux x64, win x64),
  SHA-256 checksums, SBOM-ish asset list; tag from `main` only after full CI.
- 2.2 Isolated smoke **in CI**: clean temp dir, binary-only (no Bun/Python/TeX),
  `init→setup--from-profile→apply--batch→rank→tracker` (extend `hybrid-smoke.sh`
  fixtures); Windows twin (`smoke.ps1` — README already names this "next up").
- 2.3 Bootstrap collapse: root `bun install` covers portal CLIs (workspaces or
  single install script verified by smoke); doctor WARNs resolved.
**Gate 2:** fresh-machine script reproduced by a second human/CI from clean checkout.

## Phase 3 — Breadth **[DECISION Q-C/Q-D/Q-G]**

- 3.1 Cover-letter mode (opt-in): spec step + governed template + ATS check;
  reuse `cover_letter_file` column; default by stage/market profile line.
- 3.2 Seeded-company growth via `/add-portal` + quarterly health check (manual, documented).
- 3.3 Local-model pre-screen doc + optional external-plugin example (no bundled model/server).
- 3.4 Ashby/Salesforce/Eightfold test closure (D9) — fold into whichever phase touches provider.

## Sequencing & dependencies

```text
0.1a → 0.1b/0.1c → 0.1d ─┐
0.2, 0.3, 0.4, 0.5 (parallel-safe, disjoint files) ─┴→ GATE 0
GATE 0 → 1.3 (liveness) → 1.1 (answer pack) → 1.2 (memory) → 1.4 (patterns) → GATE 1
GATE 1 → 2.1 → 2.2 → 2.3 → GATE 2
GATE 2 → 3.x (order by Q-C/Q-D answers)
```

Rollback: every packet is additive or flag-gated (`engine:` stage line precedent);
scoring-semantics change (0.1) ships with eval-baseline regeneration + CHANGELOG
entry and a one-release dual-report (old vs new score in explanation) if maintainer
wants migration evidence. No data migrations beyond additive JSONL (1.2).

## Verification baseline for every packet (repo's own, mandatory)

```bash
python -m unittest discover -s tests -t .        # 679 pass today — must stay green
cd applyos && bun test && bun run --filter '*' typecheck
cd applyos-rs && cargo test --offline --locked --workspace && cargo clippy --offline --locked --workspace --all-targets -- -D warnings
python tools/check_contribution.py               # + cli-checks/rust-checks after 0.5
python tools/spec_parity.py                      # 0 known differences — and now Rust-aware
```
