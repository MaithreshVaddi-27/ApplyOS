# 00 — Executive Summary

> **Audit date:** 2026-12-10 · **Commit:** `a66a4cc` (`main`, clean tree at start)
> **Scope:** repository intelligence, competitive benchmarks, resource inventory,
> security/privacy, performance on Apple M2 / 8 GiB, product strategy.
> **Constraint honoured:** no application source code was modified, nothing was
> committed or pushed in this phase. Only this `docs/strategy-audit/` pack was created.
> **Personal data:** `input/`, `output/`, `workspace/`, the populated profile files and
> `CLAUDE.md` personal fields were **not** read or quoted. Findings cite paths and
> symbols only.

## How to read this pack

Every material claim is tagged:

| Tag | Meaning |
|---|---|
| **Verified** | Read in source, run locally, or fetched from the benchmark repo on 2026-12-10 |
| **Observation** | Direct reading of code/docs; interpretation is the auditor's |
| **Hypothesis** | Plausible but not proven on the real path — needs a reproduction before acting |
| **Recommendation** | Auditor proposal; not yet approved |

Severity: **Critical / High / Medium / Low**. Each finding also carries impact,
effort (S/M/L), priority (P0–P3) and confidence where it matters.

## Verified baseline — what actually runs today

| Check (run 2026-12-10, this machine) | Result |
|---|---|
| `python3 -m unittest discover -s tests -t .` | **679 pass, 1 skipped**, ~10 s |
| `bun test` in `applyos/` | **779 pass, 0 fail**, 63 files, ~14.5 s |
| `cargo test --offline --locked --workspace` in `applyos-rs/` | **35 pass, 0 fail** |
| `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` | **clean** |
| `python3 tools/check_contribution.py` | **12/12 green** |
| `python3 tools/lint_skills.py` | OK (51 skills, 12 commands) |
| `python3 tools/security_guards.py` | OK |
| `bun run applyos/apps/cli/src/cli.ts eval` | gates/dedupe/documents/ranking suites run offline; metrics match committed baseline |
| `applyos doctor` (TS) | LaTeX/poppler OK; **FAIL: profile still placeholders** (this checkout is the template, not personalised); **WARN: 13 provider CLIs "not installed"** (no per-skill `node_modules`); WARN git remote is public origin |
| Machine | Apple M2, **8 GiB**, macOS 27.2.1, Rust 1.100.1, Bun 1.4.5 (pin says 1.4.3), Python 3.12.16, LuaHBTeX 1.24.0 (TeX Live 2026) |

819 tracked-source files (excluding `.git`, `target/`, `node_modules`):
281 `.ts`, 256 `.md`, 116 `.json`, 72 `.py`, 16 `.rs`.
`applyos/` (TS engine) dominates line count; `applyos-rs/target/` is **1.4 GB** on disk.

## Overall assessment

**ApplyOS is not a hobby script — it is a disciplined, unusually well-guarded
local-first system that is already ahead of both benchmarks on verification
rigour, and behind them on reach, distribution, and last-mile application
automation.** The honest gaps are not "it doesn't work"; they are about
*adoption surface* and *where the human still does clerical work*.

Strengths (Verified, see §01/§02 for evidence):

1. **One scoring *table*, divergent score *semantics* (CORRECTED by deep audit).**
   `framework/scoring.json` weights/bands/gate-names agree across spec markdown,
   Python `tools/rank_state.py`, and TS matching — `tools/spec_parity.py` passes.
   But parity checks only the table: TS/Rust **renormalize over technical+experience
   only** when no judgment input is passed (verified: no production caller passes
   judgment — `apps/cli/src/rank.ts:73`, `apply.ts:236`), dropping behavioural+career
   (45–55% of weight), while Markdown/Python require all 4 dimensions. Rust additionally
   invents a seniority FAIL inside eligibility and defaults stage to `fresher` vs TS
   `experienced`. `spec_parity.py` never parses Rust. See §01 A1/A2 (High). H1–H3 packets
   closed *fixture* parity, not production semantics.
2. **Deterministic, explainable matching.** 9 gates (eligibility/language hard-stop;
   stipend/batch/location fail; bond/notice/CTC/timezone flag-only), 4 weighted
   dimensions, 5 bands (75/60/45/30), "not evaluated" instead of fabricated findings.
3. **Document integrity.** LaTeX (`moderncv`, exact 1-page resume / 2-page CV budgets
   in CI on two TeX Live legs), ATS text-layer check (`tools/verify_pdf.py --check-ats`),
   grounded `ClaimTrace`/Document Manifest — claims trace to profile, gaps stay visible.
4. **Privacy enforced mechanically, not by promise.** `tools/security_guards.py`
   (allowlist parity `.claude/settings.json` ↔ `opencode.json`, gitignore rules incl.
   depth-independent twins, no lifecycle scripts, no blanket wildcards), CI-pinned.
5. **Thin-pointer runtime neutrality.** Canonical specs once in `.claude/`;
   `.opencode/`, `.factory/`, `.codex/`, `.agents/skills/source-command-*` are pointers,
   enforced by `tests/test_runtime_adapters.py` / `test_skill_mirrors.py`.
6. **Provider contract.** One implementation per board in the TS SDK
   (`applyos/packages/provider/registry.yaml`, 16 boards) + 13 portal CLIs in
   `.agents/skills/*-search/` (zero runtime deps) + 16 native Rust providers.
   Offline fixture tests; CI deliberately makes **no** live portal requests.

Weaknesses that matter (detail in §06):

| # | Finding | Severity | Priority |
|---|---|---|---|
| F1 | **Weights parity ≠ score parity (Verified, deep audit).** TS/Rust renormalize away behavioural+career (no prod caller passes judgment); Rust-only seniority FAIL in eligibility, extra `stale` gate, `fresher` default vs TS `experienced`; gate-id drift (`notice` vs canonical `notice-period`) masked by aliases; `spec_parity.py` parses TS only, never Rust. Same posting can score differently per surface today. | **High** | **P0** |
| F1b | **Engine scrape silently narrower than spec `/scrape` (Verified).** TS scrape = company boards + 6 aggregators (`apps/cli/src/scrape.ts:100-137`); LinkedIn/Naukri/Internshala/Cutshort/Wellfound/WayUp exist only as standalone CLIs, no SDK/Rust provider. `engine:on` therefore drops spec portals without warning. Rust scrape has **no robots gate** (0 hits in `crates/`). | **High** | **P0** |
| F2 | **Distribution is clone-and-bootstrap.** No published package (Q6 resolved "publish nothing yet", 2026-11-26), no `npx … init`. career-ops wins first-run by a wide margin. Fresh-checkout friction is verified: Bun version WARN, 13 CLIs need per-folder `bun install`, profile FAIL until `/setup`. | High (product) | P1 — needs your decision (Q-A) |
| F3 | **No last-mile autofill.** Application-form help is guidance prose (`.claude/skills/application-form-filler/`, 251 lines); no browser/extension exists. career-ops (`prepare-application.mjs`, stops before Submit) and OfferOS (Chrome side panel, per-field evidence) own this step today. | High (competitive) | P1 — needs your decision (Q-B) |
| F4 | **No cover letter — deliberately.** `06-cover-letter-templates.md` deleted in `9eefe04`; tracker keeps legacy empty `cover_letter_file` column (`.claude/commands/apply.md:357-369`). Both benchmarks generate cover letters. This is a *positioning* choice to re-confirm, not a bug. | Medium | P1 — Q-C |
| F5 | **Eval corpus is tiny.** 29 labelled items total (gates 12, dedupe 8, ranking 6, documents 3). Baseline encodes known defects as expected (`ungroundedRate=0.333`, `falseAcceptRate=0.2`); ±0.02 tolerance on n=3 is exact-match. It is a regression gate, not yet a quality measurement. | Medium | P1 |
| F6 | **Rust surface is thinly tested.** 35 cargo tests for ~8.4k LOC; `providers`/`cli`/`tui` have no `tests/` dirs; the isolated binary smoke (`scripts/hybrid-smoke.sh`) is not in CI and has no Windows twin. TS (779) and Python (679) carry the weight. | Medium | P1 |
| F7 | **No coverage tooling anywhere.** No coverage job/config in CI, Bun, Python, or Cargo (repo CHANGELOG itself notes "CI still has no coverage job"). Dead code is invisible; the "80%" ambition in harness instructions is unenforceable here. | Medium | P2 |
| F8 | **Documentation drift between layers.** `docs/architecture/current-state.md` (verified 2026-10-13/11-13) still describes the pre-convergence world ("engine not invoked by specs", 3-factor scoring) that ADR-0007/0009 and Phase 5 resolved. Counts in docs (666 Python tests, 492, 660 TS) lag today's verified 679/779. A reader trusting the wrong doc will misjudge the system. | Medium | P2 |
| F9 | **Local one-command ≠ CI.** `tools/check_contribution.py` claims "same checks CI runs" but omits the 13 portal `cli-checks` and `rust-checks`. Green locally ≠ green CI. | Medium | P1 (cheap fix) |
| F10 | **Posting-liveness is partial.** Ghost/expired handling exists for LinkedIn banner + deadline/status (job-scraper SKILL), but there is no zero-token liveness/repost detector comparable to career-ops `check-liveness.mjs`/`detect-reposts.mjs`, and no per-ATS advance-rate learning. | Medium | P2 |
| F11 | **SSRF validation is literal-IP + redirect-aware in Rust, absent in TS fetch core.** Rust `validate_public_url` + redirect policy (`providers/src/lib.rs:75-88`) is strong; TS `packages/core/src/fetch.ts` has no equivalent private-IP check (grep-verified). DNS-rebinding (hostname resolving to private IP) is not addressed in either — **Hypothesis**, needs a reproduction. | Medium | P2 |
| F12 | **8 GiB reality.** Everything works, but `cargo` target (1.4 GB), TeX Live, Bun, Python, and an AI runtime coexist tightly. No memory budget is defined; parallel scrapes + LaTeX + TUI are fine sequentially, risky if overlapped naively. See §04. | Low–Medium | P2 |

## What ApplyOS must do to be genuinely better than the benchmarks

Not "add more portals". Three moves, in order (detail §05/§07):

1. **Close the last mile without breaking trust** — a human-approved form-fill
   *plan* (evidence per field, refuse-to-guess categories, never submits), in the
   runtime the user already has. This is OfferOS's best idea, minus the browser
   extension and plaintext-key store. It reuses ApplyOS's existing ClaimTrace/gate
   discipline instead of importing a new trust model. *(If you say no to any
   browser surface, this becomes a print-and-paste answer pack — still useful.)*
2. **Make first-run one command and prove it in an isolated smoke in CI** —
   including the Rust binary (no Bun/Python needed) and Windows. career-ops wins
   on `npx … init`; ApplyOS can win on "single 9 MB binary, works offline, no
   install loop over 13 folders" — but only if bootstrap is actually one command
   everywhere, verified by a CI job that starts from a clean directory.
3. **Turn outcomes into learning, locally** — per-gate/per-ATS advance rates,
   repost/ghost signals, and "questions forms keep asking" answer memory,
   computed deterministically from the tracker (no telemetry, no model). This is
   the moat neither benchmark fully has: career-ops analyses patterns but ships
   no durable answer-memory; OfferOS has answer memory but a narrow browser
   surface and pre-alpha maturity.

Everything else — more portals, cover letters, web UI, publishing — is
*optional and decision-gated* (§10). Adding them by default would dilute the
three things ApplyOS verifiably does better: India×stage intelligence,
deterministic explainable scoring, and mechanically-enforced privacy.

## Decisions needed before implementation

See `10_OPEN_QUESTIONS.md` (Q-A…Q-H). The four that change the roadmap shape:

- **Q-A Distribution:** stay clone-only, publish Rust binary releases, or publish the SDK?
- **Q-B Autofill boundary:** guidance only / answer-pack / browser-assisted fill (never submit)?
- **Q-C Cover letters:** stay removed, or reintroduce as an optional mode?
- **Q-D Primary runtime:** keep 7-runtime neutrality, or deprecate any adapter to cut drift cost?

**STOP point honoured:** this pack is the deliverable. No source was changed
*by the audit itself* (a subsequent "continue" instruction started Phase 0;
its TS slice is in the working tree, uncommitted — see §09).
**Finalised target:** `11_TARGET_ARCHITECTURE.md` (positioning, principles,
boundaries, ownership, contracts, retain/refactor/replace/remove) and
`12_PRODUCT_SPECIFICATION.md` (vision, personas, prioritised portfolio,
dependency-aware phases with measurable acceptance) supersede the draft
roadmap/plan in §05/§07 where they differ. Approval of §11/§12 (incl.
decisions D-A1…D-A13) is requested before further implementation.
