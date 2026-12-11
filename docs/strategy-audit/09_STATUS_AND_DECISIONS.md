# 09 — Status & Decisions Log

## Audit status (this pack)

| Item | State |
|---|---|
| Repo intelligence (4 layers traced; counts, execution paths, duplication) | **Done** — §01, §06 |
| Competitive research (3 benchmarks fetched 2026-12-10; architecture + security docs read) | **Done** — §02 (web-search API unavailable, HTTP 402; no live portal tests run) |
| Resource discovery (skills/MCP/adapters/permissions inventoried, none installed) | **Done** — §08 |
| Technical audit (architecture/security/performance/tests) | **Done** — §01/§03/§04/§06; three independent subagent passes (architecture-duplication, security+perf, tests/evals/CI) cross-checked against auditor's own runs |
| Verified test baseline | **Done** — Python 679✓, TS 779✓, Rust 35✓+clippy✓, contribution 12/12✓, eval suites✓ (all 2026-12-10, this machine) |
| Product roadmap + implementation plan | **Drafted, decision-gated** — §05/§07 |
| Open questions for maintainer | **Partially answered 2026-12-10** — Q-A/B/C/E decided (below); Q-D/F/G/H + Q-I–Q-L still open in §10 |
| Target architecture (§11/§12) | **APPROVED 2026-12-10** — proceed Phase 0; D-A1…D-A13 defaults apply |
| Source changes / commits / pushes | **Phase 0 + Phase 1 + differentiator round complete locally, uncommitted** (approved §11/§12; Phase 1 per maintainer instruction 2026-12-10; evidence §13/§14): Phase 0 = ADR-0012 semantics TS+Rust+MCP, Rust-parsing parity gate, SSRF guards ×4, Rust LaTeX timeout, scrape honesty, `check_contribution` 40 checks, docs-truth. Phase 1 = zero-token liveness (TS+Rust, `rank --liveness`), answer pack (verbatim-quote verifier, D-A12 pre-model refusals, `apply --answers`, zero submit/send), question memory (`workspace/question_memory.jsonl`, `applyos questions`, never-answered list), outcome patterns (`applyos patterns`, exact-URL gate join). Differentiators (2026-12-11, §14) = F-3.4 Ashby/Eightfold/Salesforce parser closure (+48 tests, Salesforce not-found bug fixed), F-2.1 tag-gated binary-release workflow (3 OS + SHA256SUMS, gh-only) + F-2.2 CI `binary-smoke` job (local smoke PASS), manifest `contentSha256` provenance, Q-C cover mode default-off (`--cover` traced-only + governed 1-page template on both TeX legs). Verified: Python **690**✓, TS **878**✓ (9/9 typecheck), portals green, Rust **39**✓+clippy✓, check_contribution 40/40✓, spec_parity 0 diffs, hybrid-smoke PASS. **Re-audit 2026-12-11 (§14_SECURITY/§15_PERF/§16_READINESS):** posting-integrity gate + gitignore depth/question-memory fixes landed with regression tests (Python **691**✓, TS **884**✓, eval breaches `[]`, adversarial probes documented); release verdict **NOT READY** until committed + remote CI green + first executed release. **Final product audit 2026-12-11 (§17_FINAL_PRODUCT_AUDIT):** E2E verified (binary smoke PASS, live RemoteOK search OK, templates 2/1/1 pp; benchmarks re-fetched — career-ops 87.9k★, ai-job-search 75.4k★ now with own integrity gate, OfferOS 46★); stale doc claims corrected (README/RELEASING/SETUP/CHANGELOG + new `docs/FEATURE_MATRIX.md`); verdict: strong verifiable niche, **not superior overall** — unreleased status is the decisive gap. Leftover round 2026-12-11: Rust robots gate implemented (D-A4 closed, parity-pinned), Rust integrity mirror, Workday/Eightfold slug hardening, Slice seeded (8 companies, live-verified), Bun pin 1.4.5, Dependabot, Windows smoke twin written+wired (unexecuted), clean-room README rehearsal PASS. **D-A12 refusal list at §11 default — flagged §13/§14 for confirmation; release workflow never executed (first tag is its test).** No commits/pushes/tags — awaiting review/commit instruction (packet-ordered commits, §13) |

Subagent cross-check note: the architecture pass **overturned** the initial
"exact score parity" framing (weights-only parity vs divergent denominator
semantics). Auditor spot-verified each overturning claim by direct code reading
(`rank.ts:73`, `explain.ts:64-69`, `scoring.rs:441-463`, `scrape.ts:100-137`)
before adopting it. Docs §00/§01 reflect the corrected position.

## Findings digest (full detail in §01/§03/§04/§06)

| ID | Finding | Sev | Pri |
|---|---|---|---|
| F1 | Score semantics diverge (renormalization, Rust inventions, gate-id drift); parity gate blind to Rust | High | P0 |
| F1b | Engine scrape silently drops 6 CLI-only portals; Rust has no robots gate | High | P0 |
| S1 | SSRF: any-host fetch in 4 portal `detail` commands | Medium | P0 |
| S3 | Prompt-injection defence instruction-only; no integrity gate | High inherent | P0/P1 |
| P1 | Rust LaTeX compile has no timeout | Medium | P0 |
| F5/D6 | Eval corpus 29 items; baseline freezes defects | Medium | P1 |
| F6/D8 | Rust thin tests (35); smoke script not in CI | Medium | P1 |
| F9/D10 | `check_contribution` ≠ CI (omits portal+rust checks) | Medium | P1 |
| F2 | Distribution clone-only; bootstrap friction (13 installs, Bun pin) | High product | P1 [Q-A] |
| F3 | No form-fill last mile (guidance only) | High competitive | P1 [Q-B] |
| F4 | Cover letters removed deliberately | Medium | P1 [Q-C] |
| F7/D7 | No coverage tooling anywhere | Medium | P2 |
| F8 | Doc drift (`current-state.md`, counts, SKILL text) | Medium | P2 (0.5) |
| F10 | No liveness/repost detector; no outcome learning beyond follow-ups | Medium | P2 (Phase 1) |
| S2 | TS fetch lacks SSRF check; DNS-rebinding unaddressed (Hypothesis) | Medium | P1/P2 |
| S6/S7/D15/D16 | Browser UAs ×6 CLIs; untracked portal lockfiles; no audit jobs; CLI retry deadlines | Low | P2 |
| L2 | Dead code pockets (unseeded search connectors, `gateDefinitions`, staleGate prod-duplication, shim snapshot) | Low | P3 |

## Decisions taken in this audit (2026-12-10, maintainer answers)

| Q | Decision | Consequence |
|---|---|---|
| Q-A Distribution | **"Best for more users like career-ops, fast and accurate"** — interpreted as: maximise adoption with a career-ops-easy first run, constrained to fast+accurate. Auditor reads this as **Option A first** (Rust binary releases, checksums, isolated CI smoke — fastest accurate path, no Bun/Python install loop), with npm-init (Option C) only as a later wrapper once binary demand is proven. **Flagged as interpretation — correct it if you meant npm-first.** | Phase 2 = §05/§07 Phase 2 as drafted (2.1–2.3), success = clean-machine one-command to doctor-green |
| Q-B Last mile | **Answer pack only** (Recommended option) | Phase 1.1 ships as specified; no browser/extension/key-store work; sub-question (salary/work-auth in packs) defaults to OfferOS-style refusal unless you say otherwise |
| Q-E Scoring | **Spec wins: require 4 dimensions** (Recommended) | Phase 0.1 direction locked: wire judgment through TS/Rust CLI callers, remove Rust seniority-FAIL/stale inventions or spec them, extend parity to Rust semantics. Python/Markdown unchanged |
| Q-C Cover letters | **Optional mode, default-off** (Recommended) | Phase 3.1 as drafted: governed 1-page LaTeX, OFF for India student/mass flows, suggested for experienced/global; reuse legacy `cover_letter_file` column |

Still open (defaults in §10 apply meanwhile): Q-D runtime pruning/tiers, Q-F privacy
relaxations, Q-G local-model posture, Q-H phase order confirmation + single priority
item, Q-I CLI surface union, Q-J eval labelling, Q-K UA policy, Q-L lockfiles/audits.

## Decisions already taken (in-repo history — not reopened here without cause)

| Decision | Record | Date |
|---|---|---|
| Specs are the implementation; adapters thin pointers | ADR-0001/0002 | — |
| Local-first; no telemetry/server | ADR-0003 | — |
| Optional-AI deterministic core | ADR-0004 | — |
| LaTeX document pipeline | ADR-0005 | — |
| Portal-skill contract (zero-dep, envelope, exit codes) | ADR-0006 | — |
| Engine promoted to deterministic half of spec layer | ADR-0007 (Q1 resolved) | 2026-11-13 |
| One implementation per board (SDK) | ADR-0008 (Q5 resolved) | 2026-11-24 |
| Spec scoring model canonical (4-dim/5-band/9-gate) | ADR-0009 (Q2 resolved) | 2026-11-26 |
| Persisted explanations, one schema | ADR-0010 | — |
| Rust front door; TS/Python canonical until parity gate | ADR-0011; packets H1–H3 DONE | 2026-12-08 |
| Publish nothing yet (clone distribution) | Q6 resolved option B | 2026-11-26 |
| Cover letters removed; `06-*.md` gap intentional | Q3 resolved (`9eefe04`) | 2026-11-28 |
| `seen_jobs.json` compact (dry-run default) | Q9 resolved | 2026-11-13 |
| Gmail/Notion via capability bindings + manual fallback | Q11 resolved (Phase 8) | 2026-11-26 |
| Measured perf budgets for 4 offline commands; scrape unbudgeted | Q8 resolved (Phase 10) | 2026-11-26 |

## Blockers

1. **Q-A–Q-H answers (§10)** block Phase 2–3 shape. Phase 0/1 proceeded on the
   recorded Q-A/B/C/E decisions + D-A defaults (§11 §10). **D-A4 is closed**
   (Rust robots gate implemented 2026-12-11, parity-pinned in
   `tools/spec_parity.py`); **D-A12's refusal list (applied at default in
   Phase 1.1) remains the default most worth explicit maintainer
   confirmation.** Phase 2 additionally needs D-A1 (binary-release shape).
2. Branch protection / required checks are repo-settings (Q12, still open) — in-repo
   guards catch accidents, not determined workflow editors (CI header states this).
3. Eval corpus growth (D6) needs maintainer-labelling labour; cannot be automated
   without corrupting the "labelled before, never by, the code" principle.

## Progress tracking

This file is the tracker for the audit itself. Implementation progress, once
approved, should be tracked in the repo's existing ledgers
(`docs/IMPLEMENTATION_STATUS.md`, hybrid packet reports, CHANGELOG) — not by
extending this audit pack. Update this file only for audit-phase corrections.

## Addendum 2026-12-11 (manual-test + documentation sweep)

Sample-resume end-to-end manual testing found and fixed two defects with
regression tests: stranded question-memory entries (now merged on read and
consolidated on write) and the Rust manifest shape (now the TS
`DocumentManifest`, `verify_pdf --manifest` compatible). A documentation
sweep then aligned the current-facing docs (README badge/stack status,
`docs/README.md` index incl. `FEATURE_MATRIX.md` and this pack, Bun 1.4.5
pin references, eight seeded companies) and added
[`strategy-audit/README.md`](README.md) so dated snapshots are not mistaken
for the live backlog. Remaining gates are evidence-transfer only: remote
CI on the committed tree (bookworm TeX leg verified by dispatch,
run 48728559232) and the first
executed release tag.
