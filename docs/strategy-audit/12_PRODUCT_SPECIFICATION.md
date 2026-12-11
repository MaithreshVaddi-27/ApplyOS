# 12 — Product Specification (Finalised, Approval Pending)

> Companion to `11_TARGET_ARCHITECTURE.md`. Defines *what* ApplyOS is for its
> user, in what priority order, with measurable acceptance — so implementation
> phases (§07, re-baselined in §6 below) can be approved or cut intelligently.
> Decisions Q-A/B/C/E (2026-12-10) are baked in; Q-D/F/G/H defaults noted where
> they affect scope. **No implementation is authorised by this document alone.**

## 1. Product vision

> **For candidates the market silences with volume — especially India-based
> students, freshers, and remote-global seekers — ApplyOS is the local-first
> job-search OS that shows its arithmetic: it finds roles, proves fit with
> quoted evidence, drafts documents that trace every claim, prepares honest
> answers, and learns from outcomes — while the human always decides and
> submits. No server watches, no key is stored, no score hides its derivation.**

One-liner vs benchmarks: career-ops sells *judgement at scale*; OfferOS sells
*automation of the form*; ApplyOS sells *verifiable fit and documents* — the
candidate can audit every number and every sentence before sending.

## 2. Target users & jobs-to-be-done

| Persona | Primary JTBD | ApplyOS answer |
|---|---|---|
| Student / fresher (India) | "Which of these 200 postings won't waste my week — stipend, batch, bond, city?" | Stage gates (stipend/batch/bond/CTC flags), internship boards, 1-page resume |
| Experienced, India→global remote | "Which remote roles actually overlap my timezone/notice/comp?" | Timezone/notice/CTC gates, global boards+ATS, salary floors |
| Career-switcher | "What roles fit work I've actually done, not my last title?" | Latent-path surfaces in `/setup`+`/expand`, 4-dim judgement with quotes |
| Privacy-conscious operator (M2/8 GiB) | "Run this without my CV leaving my machine / a subscription" | Local binary+files, no keys stored, works with any agent runtime or none |

Non-users (by design): anyone wanting auto-apply/auto-submit, mass-volume
spraying, or a hosted dashboard. We will disappoint them on purpose.

## 3. Core differentiators (ranked, evidence-tagged)

1. **Explainable deterministic matching** — 9 gates + 4 canonical dimensions +
   published arithmetic, parity-pinned TS/Python/Rust/spec (ADR-0012). *Verified.*
2. **India×stage intelligence** — batch/stipend/CTC-mix/bond/notice semantics +
   regional boards (Naukri/Internshala/Unstop/Cutshort/Darwinbox/Keka). *Verified.*
3. **Evidence-grounded documents** — ClaimTrace, exact LaTeX page budgets (2 CI
   TeX legs), ATS text-layer proof; gaps visible, never stuffed. *Verified.*
4. **Mechanical privacy** — CI guards on allowlists/gitignore/manifests; no
   server/port/key store. *Verified (guards executed green in audit).*
5. **Answer-pack last mile (target)** — evidence-verified form answers with
   pre-model refusals; human pastes. Borrowed discipline, our trust model. *Proposed.*
6. **Runtime neutrality that is tested** — 7 runtimes over one spec corpus via
   thin pointers + mirror tests. *Verified.* (career-ops equivalent exists; ours is CI-enforced.)

## 4. Product principles for features

Signal over volume · Evidence over keywords · Human submits · Local-first ·
Measured over claimed · Polite to boards · Smallest complete change.
(A feature violating any principle needs an ADR superseding this spec.)

## 5. Feature portfolio — prioritised by value × feasibility ÷ cost

Scoring: Value (candidate time/risk saved), Feasibility (fits current architecture),
ROI = Value×Feasibility ÷ EngCost. Cost: S/M/L. All items gate on §11 §10 decisions.

| # | Feature | Value | Feas. | Cost | ROI | Phase |
|---|---|---|---|---|---|---|
| F-0.1 | Canonical score semantics everywhere (ADR-0012 completion: Rust mirror, parity gate parses Rust, gate ids, judgment plumbing Rust/Python) | H (correctness/trust) | H | M | **P0** | 0 |
| F-0.2 | Scrape honesty: named skipped portals in engine; Rust robots implement-or-warn | H (silent loss) | H | S–M | **P0** | 0 |
| F-0.3 | SSRF host allowlists (4 CLI details) + posting integrity gate | H (security) | H | S–M | **P0** | 0 |
| F-0.4 | Rust LaTeX timeout + deadline-wrapped standalone CLI fetches | M (hangs) | H | S | P0 | 0 |
| F-0.5 | Docs-truth + `check_contribution` = CI (portal+rust checks) | M (trust) | H | S | P0 | 0 |
| F-1.1 | **Answer pack** (evidence-verified, refusal categories, human-paste) | H | H | M | **P1** | 1 |
| F-1.2 | Question memory + never-answered list | H (compounds) | M | M | P1 | 1 |
| F-1.3 | Zero-token liveness/repost pre-check (`open\|closed\|could-not-tell`) | H (token/time) | H | M | P1 | 1 |
| F-1.4 | Outcome-pattern reporting (per-gate/portal advance rates, n+caveats) | M | M | M | P1 | 1 |
| F-2.1 | Binary releases + checksums (Q-A) | H (adoption) | H | M | P1 | 2 |
| F-2.2 | Isolated smoke in CI ×3 OS incl. Windows twin; one-command bootstrap | H (first-run) | M | M | P1 | 2 |
| F-3.1 | Optional cover-letter mode, default-off (Q-C) | M (market-dependent) | H | M | P2 | 3 |
| F-3.2 | Seeded-company breadth via `/add-portal` cadence | M | M | M (ongoing) | P2 | 3 |
| F-3.3 | Local-model pre-screen: documented recipe via plugin runner (Q-G default) | M | M | S (doc) | P2 | 3 |
| F-3.4 | Ashby/Salesforce/Eightfold test closure; `cli-shared` direct tests; coverage tooling (advisory first) | M (confidence) | H | M | P2 | 3 |
| F-3.5 | Dashboard/TUI filter parity (only on usage evidence) | L–M | M | M | P3 | 3+ |
| — | Browser extension / web UI / hosted sync / auto-submit | — | — | — | **Rejected** (§11 non-goals) | — |

## 6. Dependency-aware phases & measurable acceptance

```text
PHASE 0 (correctness) ──▶ GATE 0 ──▶ PHASE 1 (last mile+learning) ──▶ GATE 1
        │                                        │
        └──────────────▶ PHASE 2 (distribution) ─┴─▶ GATE 2 ──▶ PHASE 3 (breadth)
```

| Phase | Depends on | Measurable acceptance (all must hold) |
|---|---|---|
| **0** | ADR-0012 (exists); Q-E (answered: spec wins) | Same posting → same score/verdict via spec/Python/TS/Rust **production paths** on shared cases incl. judgment/no-judgment; `spec_parity` red on deliberate Rust drift (negative control demonstrated); engine scrape notes name every skipped portal; 4 detail CLIs reject private/lookalike hosts in tests; Rust LaTeX hang test times out ≤60 s/pass; `check_contribution` green **and** covers portal+rust suites; full CI green (Python/TS/Rust/portal/eval/latex × legs) |
| **1** | Gate 0; D-A12 refusal list approved | Answer-pack fixture: fabricated quote rejected by verifier, EEO/work-auth/policy fields refused pre-model, zero submit/send code paths (grep+test); liveness corpus: closed postings flagged before model scoring, `could-not-tell` preserved; question-memory counts match fixture archives exactly (deterministic); pattern report numbers reproduce from fixture tracker by independent recomputation |
| **2** | Gate 0 (smoke needs 0.4/0.5); D-A1 approved | Clean-machine/CI isolated run: binary-only (no Bun/Python/TeX) `init→apply--batch→rank→tracker` green on macOS-arm64/Linux/Windows; release assets carry SHA-256; first-run doctor: no required FAILs except profile-with-guidance; bootstrap = 1 command, timed <5 min |
| **3** | Gates 1–2; D-A9 (cover), D-A10 (local model) | Cover mode: governed template compiles exact 1 page ×2 TeX legs, ATS-checked, default-off asserted in fixtures; local-model recipe reproduced by a second operator from docs alone; coverage advisory report published in CI (non-blocking unless approved) |

**Rollback:** Phase 0 semantics ship with regenerated fixtures + CHANGELOG +
one-release dual-report option (old vs new score in explanation notes) if the
maintainer wants migration evidence. All other phases additive/flag-gated.

## 7. Non-functional requirements (acceptance-level)

| Dimension | Requirement |
|---|---|
| Security | §11 §8 musts; SFTP-none. New network surface = new threat model + ADR |
| Privacy | §11 §8 musts; personal-state gitignore guard-green on every PR |
| Performance | Offline commands within Phase-10 budgets; every fetch bounded (attempt + total deadline); LaTeX ≤60 s/pass/engine; run token spend reported, not hidden |
| Reliability | Per-source isolation; atomic writes; loud failure on missing framework input; scores reproducible from stored explanations |
| Compatibility | CLI surface additive-only within major (Phase-10 freeze); CSV columns positional-frozen; contract version bumped consciously (`framework/contract.json`) |
| Accessibility | HTML report self-contained/offline stands; any new UI (none planned) needs a11y check before merge |
| Portability | macOS arm64 primary (M2/8 GiB reference); Linux+Windows CI legs stay green; no Bun/Python required for the binary path |

## 8. Success metrics (local by design — no telemetry, §03 evaluation honesty)

| Metric | Target | Instrument |
|---|---|---|
| Cross-surface score agreement (prod paths) | 100% on shared case set | Parity suites (TS/Rust/Python) |
| Gate false-reject rate | 0.0000 maintained as corpus grows to n≥60 | `applyos eval gates` |
| First-run time (clean → doctor-ready) | <5 min, 1 command | Isolated CI smoke timing |
| Answer-pack verifier precision (fixture) | 100% fabricated quotes rejected | Phase-1 fixture suite |
| Liveness correctness (fixture corpus) | closed/could-not-tell never scored as open | Liveness corpus |
| User-reported time saved | Qualitative, per-release maintainer notes (no tracking pixel) | `/outcome` archives, manual review |

Explicitly **not** targets: application/interview/offer rates (market outcomes,
not software properties — evaluation.md §8).

## 9. Retain / refactor / replace / remove (product view)

Mirrors §11 §9. Product translation: *keep* the spec workflow and documents
pipeline users trust; *refactor* scoring honesty and scrape transparency;
*replace* silent partial scores and any-host fetches; *remove* dead connectors
and duplicated stale logic; *add* answer pack/question memory/liveness only
behind Phase gates. Nothing users rely on (tracker format, profile files,
command names) breaks without a migration note.

## 10. Risks & open decisions

Risks: Rust/TS duplication tax grows with each board (bounded by D-A2 gates);
eval corpus labelling labour bottleneck (D-A13); board ToS/API drift detected
only manually (accepted, CI stays offline); model-provider context exposure
(inherent, minimised not eliminated — §03 S3).
Open decisions D-A1…D-A13 (§11 §10) gate Phases 1–3 shape; Q-D/F/G/H (§10 audit)
feed D-A10/D-A11/D-A12. **Approval of this spec = approval of §11 target
architecture + §6 phase order, with D-A1…D-A13 answered or explicitly deferred
with defaults.** Implementation resumes only after that approval.
