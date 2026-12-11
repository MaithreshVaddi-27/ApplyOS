# 05 — Product Roadmap (Prioritised, Decision-Gated)

> **Rule:** nothing here is approved for implementation until §10 questions are
> answered. Items marked **[DECISION]** change shape depending on your answers.
> **Finalised:** decisions Q-A/B/C/E answered 2026-12-10 (§09); the binding
> target is now `11_TARGET_ARCHITECTURE.md` + `12_PRODUCT_SPECIFICATION.md`.
> This file is retained as the audit-phase draft those documents supersede.
> ROI = candidate time saved × frequency; Feasibility = fits existing architecture
> without new trust surfaces. No feature quantity for its own sake.

## Positioning (frozen Phase 12, re-confirmed here)

ApplyOS = *"the India×stage-aware, deterministic, local-first job-search OS that
shows its arithmetic"* — vs career-ops (global reach, model-judged A–H, HTML PDFs)
and OfferOS (browser autofill product, pre-alpha, key-storing web app).
Every roadmap item below must strengthen at least one of: **explainable matching,
evidence-grounded documents, outcome learning, first-run simplicity** — or be cut.

## Phase 0 — Correctness before features (P0, no decision needed)

| # | Item | Why first | Effort |
|---|---|---|---|
| 0.1 | **Unify score semantics**: pass judgment input from TS CLI callers (`rank.ts:73`, `apply.ts:236`) *or* amend spec/Python to renormalized model — pick one, pin with production-path tests (not fixtures only); extend parity gate to parse Rust (`spec_parity.py` twin); remove/rename Rust seniority-FAIL + stale-gate divergences or spec them formally; align default stage; canonical gate ids emitted everywhere | Same posting scores differently per surface today (§01 A1). Credibility of "deterministic" claim depends on it | M |
| 0.2 | **Engine scrape honesty**: either wire standalone-CLI portals into engine scrape (subprocess surfaces) or make `engine:on` print skipped portals by name; add Rust robots gate or document+warn | Silent portal loss (§01 A1b) | M |
| 0.3 | **S1 SSRF allowlist** in 4 portal `detail` commands + tests (§03) | Only code-verified exploitable path found | S |
| 0.4 | **Rust LaTeX timeout** parity with TS (§04 P1) | Hang risk on 8 GiB | S |
| 0.5 | **Docs truth pass**: fix `current-state.md` pre-convergence claims, stale SKILL text (`:90-92`), test counts; make `check_contribution.py` either run portal+rust checks or stop claiming CI equivalence | Readers (and agents) trust wrong docs | S |

## Phase 1 — Last mile + learning (the moat) **[DECISION Q-B, Q-C]**

| # | Item | Borrowed from | ApplyOS twist | ROI | Feas. |
|---|---|---|---|---|---|
| 1.1 | **Evidence-checked answer pack**: for a target application, emit per-question suggested answers, each with quoted source (profile/tracker/archive) verified by string search — unverifiable → "yours to answer". Refusal categories decided pre-model: EEO self-ID, work-auth/salary facts, policy acks. Human pastes; nothing is auto-filled or submitted | OfferOS quote-verification + guards | Reuses ClaimTrace/gate discipline; no browser, no extension, no key store. Output = Markdown pack in the application archive | **High** | High |
| 1.2 | **Form-question memory**: every `/apply`/`/outcome` records questions asked (label + whether answered) normalised by content; `/outcome`/`html-report` surfaces "asked N×, never answered" list | OfferOS answer gaps (zero-AI counting) | Deterministic counting over archives; feeds 1.1 | High | Med |
| 1.3 | **Zero-token liveness + repost check before `/rank`**: status/redirect/req-spread signals; verdicts open/closed/could-not-tell; never evaluate dead postings with the model | career-ops `check-liveness`/`detect-reposts` | Builds on existing dedupe/collapseReqSpread + expired status | High | High |
| 1.4 | **Outcome learning v2**: per-gate/per-portal/per-ATS advance rates from tracker (deterministic aggregation, no telemetry); surfaced in `/html-report` + `/upskill` priorities | career-ops `analyze-patterns` | Local counting only; small-n caveats printed with numbers | Med–High | Med |

## Phase 2 — Distribution & first-run **[DECISION Q-A]**

| Option | What | When to choose |
|---|---|---|
| **A (recommended)** | GitHub Releases of `applyos-rs` binary (macOS arm64 first — M2 native), checksums, one-command bootstrap verified by isolated CI smoke (clean dir, no Bun/Python) + Windows twin of `hybrid-smoke.sh` in CI | You want reach without npm/versioning obligations; binary is already the lightest path on 8 GiB |
| B | Publish TS SDK only (`@applyos/provider`, zero runtime deps) | External contributors appear with real demand (Q6 revisit trigger) |
| C | `npx`-style init (career-ops parity) | Only with a maintainer commitment to npm lifecycle — **not recommended** now |
| D | Stay clone-only | If this stays a personal edition — then Phase 2 = just bootstrap polish (0.5) + doctor fixes |

Whichever option: fix F9 (local check = CI check) and the 13×`bun install` loop
(single `bun install` at workspace root or Rust-binary-first flow).

## Phase 3 — Breadth (only after Phases 0–2) **[DECISION Q-C, Q-D]**

- **Cover-letter mode (optional, default-off)**: governed 1-page LaTeX, same ATS/
  grounding pipeline, legacy `cover_letter_file` column reused. Default OFF for
  India mass-recruiter/student flows; ON suggestion for experienced/global (§02).
- **Seeded-company breadth**: grow 7 seeded companies via `/add-portal` contract
  + health-check cadence; quality over count (each board fixture-tested).
- **Local-model tier (documented, not bundled)**: Ollama/OpenAI-compatible
  pre-screen command shape via existing external-plugin runner; M2/8 GiB guidance
  (≤4 GB quantised weights, gates first, model only on survivors). **[Q-G]**
- **Dashboard filters**: add sort/filter parity to Rust TUI only if usage shows
  HTML report insufficient. No web UI (OfferOS already occupies that niche at a
  trust cost ApplyOS shouldn't pay). **[Q-D]**

## Explicit non-goals (recommendation — confirm or strike in §10)

- No auto-submit, ever. No email sending. No telemetry/phone-home.
  No hosted/server mode. No browser extension in this programme.
  No provider-key storage. No fifth implementation of scoring.
  No portal without offline contract tests. No live requests in CI.

## Success metrics (local, no telemetry — per evaluation.md §8 honesty)

| Metric | Target shape | Measured how |
|---|---|---|
| Score-semantics parity (prod path) | 1 canonical result per posting across spec/Python/TS/Rust on shared prod-path tests | New parity test incl. Rust |
| False-reject rate (gate eval) | Stay 0.0000 on growing corpus (n≥100 labelled) | `applyos eval gates` |
| First-run time (clean machine → doctor green except profile) | < 5 min, one command | Isolated CI smoke timing |
| Answer-pack acceptance | % suggestions accepted verbatim (user-marked in archive) | `/outcome` annotation — manual, local |
| Liveness precision | % "closed" verdicts confirmed closed on recheck | Eval corpus extension |

Application success/interview rates are **not** software metrics (market-dependent) —
ApplyOS deliberately does not dashboard them (§03 evaluation doc).
