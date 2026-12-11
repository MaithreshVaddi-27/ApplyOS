# 13 — Implementation Log (Phase 0 + Phase 1)

> Evidence record for the approved §11/§12 architecture. Every claim below was
> executed on this machine (Apple M2, macOS) on 2026-12-10. Nothing is
> committed or pushed — the whole Phase 0 + Phase 1 tree is awaiting the
> maintainer's review/commit instruction.

## Gate 0 (Phase 0) — completed locally, uncommitted

| Packet | Delivered | Evidence |
|---|---|---|
| 0.1a ADR-0012 | Spec-wins score semantics: canonical weights, no renormalization, unevaluated ⇒ 0 at full weight + incomplete flag; judgment plumbing `--judgment` (TS apply/rank/batch, Rust rank/apply/batch, MCP `judgmentByUrl`); canonical gate ids; Rust seniority-veto + stale-gate removed; `ScoringModel::default()` → `test_fixtures()` | TS 781✓, Rust 37✓+clippy✓ at the time |
| 0.1d Parity | `tools/spec_parity.py` parses Rust semantics; negative control demonstrated | `spec_parity: OK (0 known differences)` |
| 0.2 Scrape honesty | Engine names 6 CLI-only portals as skipped (TS notes + Rust warnings); Rust robots warn-only (D-A4 default) | `robots-gate.test.ts`, Rust scrape warnings |
| 0.3 SSRF | Host allowlists in internshala/naukri/wayup/wellfound `detail` (+tests); `INVALID_URL` registered | Portal suites green |
| 0.4 LaTeX timeout | Rust `run_with_timeout` 60 s/pass; hung-child test | `run_with_timeout_kills_hung_children` |
| 0.5 Docs/checks | `check_contribution.py` = 40 checks incl. portal CLIs + Rust (cargo-absent reported skipped, never passed); `current-state.md` banner; IMPLEMENTATION_STATUS recounts | 40/40✓ |

## Gate 1 (Phase 1) — implemented 2026-12-10 per maintainer instruction

Instruction received: "Implement the approved Phase 1 architecture, working
incrementally" with priorities correctness > architecture > source reliability >
AI/provider abstraction > CV/ATS > tracking > performance. D-A12 refusal list
applied at its §11 default (see Risks).

### 1.3 Zero-token liveness (done first — cheapest token saver)

- TS: `applyos/packages/core/src/liveness.ts` — pure `classifyLiveness`
  (404/410 ⇒ closed; 401/403/429/5xx/network ⇒ `could-not-tell`, never closed;
  closed-marker scan; redirect-to-listing-page detection), bounded
  `checkLiveness` (10 s, 8 KiB snippet cap, private-host refusal), and
  `findRepostGroups` (company|title|location at distinct URLs — observation
  only, never an auto-drop). Wired into engine `rank --liveness`
  (closed ⇒ rejected before scoring; could-not-tell ⇒ scored with note).
- Rust mirror: `crates/core/src/liveness.rs` classifier + `check_liveness` /
  `build_liveness_client` in providers (SSRF-validated incl. redirects,
  10 s, 8 KiB cap), `rank --liveness`, `EvaluationResult.notes`.
- Tests: 11 TS classifier/probe cases (stubbed fetch, zero network) + rank
  wiring test (closed gated out, could-not-tell noted, default-off makes zero
  probe calls); Rust classifier cases mirror TS + provider private-host refusal
  test (no fetch). One classifier bug was caught by its own test en route
  (redirect sharing path segments) and fixed in the rule, not the test.
- Acceptance: "closed postings flagged before model scoring, could-not-tell
  preserved" — met by construction + tests above.

### 1.1 Answer pack (Q-B: human pastes/submits)

- `applyos/packages/docgen/src/answer-pack.ts`: candidate `{question,
  suggestion?, evidenceQuote?, source?}` → verdict `filled|yours|failed`.
  `filled` requires a verbatim (whitespace/case-normalised) quote match in the
  caller-supplied profile corpus (`profileCorpus()` flattens the profile) **and**
  a source label; anything else fails closed and the suggestion is dropped.
- Pre-model refusals (D-A12 default): EEO self-id, work-authorisation/
  sponsorship, salary expectations, policy acknowledgements, government-ID/DOB
  ⇒ always `yours`, suggestion discarded even when a quote verifies.
- Integrated additively into `ApplicationPack` (`answerPack`,
  `answerPackMarkdown`) only when candidates are supplied; engine
  `apply --answers <file>` (single) and per-entry `answers` in `--batch`,
  validated loudly (`parseAnswerCandidates`, new registered code
  `answers-file`). Spec `/apply` now archives `answer_pack.md` + `.json`
  beside the posting (write-once) and records question memory (§1.2).
- Zero submit/send: the module does no I/O/network. Verified by grep — no
  `fetch(`/`.post(`/`submit(`/`sendMail` call sites in the new modules
  (only the word in comments/variable names); rendering is inert text with
  an explicit "you paste and submit" banner.
- Tests: 15 docgen cases (fabricated quote rejected + dropped from markdown,
  missing source label fails closed, 8 refusal questions refused even with a
  verifiable quote, loud file validation) + apply integration (filled/failed/
  yours in one pack; absent ⇒ pack shape unchanged).
- Acceptance: "fabricated quote rejected by verifier, EEO/work-auth/policy
  refused pre-model, zero submit/send code paths" — met.

### 1.2 Question memory + never-answered list

- `applyos/packages/core/src/question-memory.ts`: append-only JSONL
  (`workspace/question_memory.jsonl`, beside the tracker) with
  `{question_normalised, question?, company?, role?, asked_at?, answered}`;
  one documented normalisation; `summariseQuestionMemory` is a pure count;
  `recordQuestionMemory` merges + dedupes (question+company+role+date,
  answered upgrades unanswered) and rewrites atomically; malformed lines
  fail loudly with line numbers.
- Engine `apply --answers` records entries automatically (answered =
  verdict `filled`); new read-only `applyos questions` command prints the
  summary with never-answered flagged. `/outcome` Step 5 surfaces both.
- Tests: exact-count fixture summary (hand-computed), JSONL round-trip,
  dedupe/idempotence across re-runs, corruption loudness; CLI spawn test
  (empty ⇒ honest zero; apply records 2 entries with correct answered flags;
  summary then reports the gender question never-answered).
- Acceptance: "counts match fixture archives exactly (deterministic)" — met.

### 1.4 Outcome-pattern reporting

- `applyos/packages/core/src/patterns.ts`: pure report over tracker rows —
  funnel over the nine canonical statuses; denominator = submitted
  (not drafted/empty); advanced = interview|offer|hired; advance rates by
  channel, portal host (from `source` URL), sector, fit band, each with `n`
  and `small_n` (`n<8`) flags; per-gate PASS/FAIL/FLAG advance counts joined
  by **exact** source-URL match to `seen_jobs.json` explanations (no seen
  file ⇒ section omitted with a note, never guessed); caveats ship in-band.
- CLI: `applyos patterns` (table/JSON), read-only. `/outcome` Step 5 uses it.
- Tests: fixture counts independently recomputed in-test (plain loops, no
  shared helpers), portal-host/fit-band boundaries, exact-URL join
  (3 joined / 4 with source), empty-tracker zeros (rates null, never NaN);
  CLI spawn tests for tracker-only and seen-joined reports.
- Acceptance: "numbers reproduce from fixture tracker by independent
  recomputation" — met by the in-test recount.

## Verification (all run 2026-12-10, final tree)

| Suite | Result |
|---|---|
| `python -m unittest discover -s tests -t .` | 684 pass, 1 skipped (55 files) |
| TS engine `bun test` (applyos/) | **825 pass**, 0 fail (68 files) |
| TS typecheck (`bun run --filter "*" typecheck`) | 9/9 exit 0 |
| Portal CLIs (13 × typecheck+test, via check_contribution) | green (565 tests at Phase 0 recount; unchanged surface) |
| Rust `cargo test --offline --locked --workspace` | **45 pass**, 0 fail |
| Rust clippy `-D warnings` | clean |
| `python tools/check_contribution.py` | **40/40** |
| `spec_parity.py` / `lint_skills.py` / `security_guards.py` / `check_specs.py` / `check_links.py` | all OK |
| Evals | unchanged this phase (no scoring/eval surface touched beyond ADR-0012 Phase 0) |

Phase 1 test additions: TS +44 (liveness 11 + rank wiring 1 + answer-pack 15
+ apply 2 + question-memory 6 + patterns 6 + CLI phase1 3), Rust +2
(liveness classifier, provider refusal). No new dependencies anywhere.

## Deviations, limits, risks

1. **D-A12 applied at default, flagged not silent; confirmed by maintainer 2026-12-11.** The exact refusal list
   (EEO/work-auth/salary/policy/gov-ID ⇒ always "yours") is the §11
   recommendation default; the maintainer's "implement Phase 1" instruction
   was taken as approving the defaults in §09. Exact wording of the patterns
   lives in one place (`answer-pack.ts` REFUSALS) — amend there + tests if
   the list should differ.
2. **Answer-pack corpus is profile.json**, not the spec's three-source union
   (profile markdown + master CV + CLAUDE.md). Stricter for engine packs;
   the spec `/apply` flow drafts against the union but verifies through the
   engine file, so a quote only in the master CV would fail closed there.
   Acceptable (fail-closed), noted for a possible corpus parameter later.
3. **Rust liveness probe is CLI-`rank`-only** (MCP rank unchanged, still
   accepts judgmentByUrl); TS `rank --liveness` has the injected-probe seam,
   Rust tests cover classifier + refusal path, not a live fetch (CI stays
   offline by policy).
4. **Per-gate patterns join on exact URL only.** Tracker rows without a
   `source` URL (pasted postings) never join — visible in `gateJoin` counts,
   by design.
5. **Uncommitted tree is large** (Phase 0 + Phase 1). Recommend reviewing and
   committing by packet (ADR-0012 → SSRF/timeout → liveness → answer pack →
   memory/patterns) rather than one squashed commit. Remote CI (incl. LaTeX
   legs) has not run on this tree.
6. **Gate 1 exit criteria** (§12 §6) are met locally except the D-A12
   approval formality in (1) and remote-CI confirmation in (5). Phase 2
   (distribution) additionally needs D-A1.
