# 11 — Target Architecture (Finalised, Approval Pending)

> **Status:** APPROVED 2026-12-10 (maintainer: "Approve — proceed Phase 0").
> D-A1…D-A13 defaults in §10 apply unless amended. Phase 0 completed locally 2026-12-10 (uncommitted; §09). This is the architecture ApplyOS should converge to.
> It incorporates the maintainer decisions of 2026-12-10 (Q-A/B/C/E, §09) and
> ADR-0012. **Not yet approved for implementation** beyond the Phase 0 TS slice
> already in the working tree (see §09 status note). Unresolved decisions are
> listed in §12 of this file / §10 of the audit pack — approval requested there.
>
> **External validation (fetched 2026-12-10):** MCP specification transports
> (modelcontextprotocol.io, 2025-06-18): stdio is a first-class transport
> ("Clients SHOULD support stdio whenever possible", newline-delimited JSON-RPC,
> nothing but MCP messages on stdout); Streamable HTTP **MUST** validate Origin,
> **SHOULD** bind localhost only, **SHOULD** authenticate — i.e. an HTTP MCP/web
> surface creates obligations this product must not take on. SQLite FTS5 official
> docs (sqlite.org/fts5.html): external-content FTS5 tables maintained by triggers
> are the documented pattern for a derived index over canonical content; the
> `detail` option trades index size vs phrase/NEAR capability. Agent Skills
> specification (agentskills.io/specification): progressive disclosure —
> metadata at startup, instructions on activation (<500 lines recommended for
> SKILL.md), references/assets on demand; `allowed-tools` is experimental.

## 1. Unique competitive positioning

**ApplyOS is the job-search OS that shows its arithmetic — deterministic,
explainable, India×stage-aware, and mechanically private — running as one
local binary plus agent workflows, with no server, no key storage, and no
auto-submit, ever.**

Positioning against the benchmarks (§02 evidence):

| Axis | career-ops | OfferOS | ai-job-search (upstream) | **ApplyOS target** |
|---|---|---|---|---|
| Core promise | "Paste a job; know if it's worth your night" | "Agent that works *after* you apply" | Claude Code workflow, fork-and-own | **"Know why it fits, prove every claim, keep every record — locally"** |
| Scoring | Model-judged 1–5, weight provenance labelled | Fit badge + deterministic CV rules | Agent judgement (spec) | **Arithmetic published + parity-pinned across engines; judgment explicit & versioned** |
| Documents | HTML→PDF + LaTeX | Workbench PDFs | LaTeX CV+cover | **LaTeX exact-page + ATS text-layer proof; cover optional (Q-C)** |
| Last mile | Form fill, stops pre-Submit | Chrome fill, never submits | Guidance | **Answer pack (evidence-checked), human pastes/submits (Q-B)** |
| Distribution | `npx init` | npm dev + unpacked ext | Clone a release tag | **Single Rust binary release (Q-A); clone still works** |
| Trust | Stated local-first | Localhost guard, stated plaintext-key risk | Private-fork warning | **CI-enforced guards; no keys stored; no listening port** |

ApplyOS does **not** compete on portal count, UI beauty, community size, or
automation aggression. It competes on *verifiable correctness and privacy* —
the axes where a wrong answer costs the candidate a job or their data.

## 2. Product principles (binding on all phases)

1. **Evidence over keywords.** Every score dimension, claim, and suggested
   answer carries a quote traceable to its source (posting/profile/tracker).
   No quote ⇒ "not evaluated" / "yours to answer". Never fabricated.
2. **Deterministic core, judged edges.** Gates, weights, dedupe, liveness
   signals, pattern counts: pure functions over files, offline-testable.
   Model judgement enters only as versioned `JudgmentInput` (explicit,
   recorded), never hidden inside arithmetic.
3. **Files canonical, indexes derived** (adopted doctrine, matches career-ops
   #918 and SQLite FTS5 external-content pattern): human-readable files
   (`seen_jobs.json`, tracker CSV, archives, answer packs) are the permanent
   record; SQLite/FTS5 is a rebuildable index. Deleting the DB loses nothing.
4. **Human submits.** No auto-submit, no email sending, no form POSTs.
   Answer packs advise; the human pastes and presses Submit.
5. **Local-first, mechanically.** No telemetry, no server, no port, no stored
   provider keys. Privacy rules live in CI guards, not README prose.
6. **One truth per table.** `framework/scoring.json`, `framework/contract.json`,
   `provider/registry.yaml` — engines/specs read them; nothing forks weights.
7. **Polite network citizen.** Honest UA, robots gate, pacing, total deadlines,
   SSRF validation on every fetch incl. redirects. Live requests never in CI.
8. **Runtime-neutral by pointer, not by copy.** Specs once in `.claude/`;
   every adapter a thin pointer enforced by tests.
9. **Measured, not asserted.** Quality claims ship with corpus/baseline or are
   labelled UNKNOWN (evaluation.md discipline). No invented metrics — ours or rivals'.
10. **Smallest complete change.** No new surface (browser, server, registry,
    fifth engine carrier) without a threat-model + maintenance argument.

## 3. System boundaries

```text
┌──────────────────────────── candidate machine (only trust zone) ────────────────────────────┐
│                                                                                              │
│  Agent runtime (Claude/OpenCode/Codex/…) ──reads──▶ Specs (.claude/commands+skills)          │
│        │  ▲ MCP stdio (6+ tools, read-mostly)          │ judgment (versioned JSON)           │
│        ▼  │                                             ▼                                     │
│  applyos-rs binary ──▶ SQLite/FTS5 (derived index)   applyos (TS, canonical ref) ──▶ PDF     │
│        │  ▲                                             │  ▲                                  │
│  Portal CLIs / native providers ──robots+SSRF+deadline──┘  │                                  │
│        │                                                    │                                  │
│        ▼                                                    ▼                                  │
│  Canonical files: profile (01–09), seen_jobs.json, tracker CSV, archives, answer packs,     │
│                   question-memory JSONL, output/research cache                                │
│                                                                                              │
│  Python tools (guards/validators) ── CI + local: parity, security, specs, links, PDF checks  │
└──────────────────────────────────────────────────────────────────────────────────────────────┘
        │ board queries (generic)                │ model-provider context (user's choice)
        ▼                                         ▼
   Job boards / ATS                          Model provider (outside ApplyOS control — §03)
```

**In scope:** specs, TS+Rust engines, portal CLIs/SDK, Python guards, LaTeX
pipeline, local state, evals, CI.
**Out of scope (forever unless re-decided):** hosted service, accounts, telemetry,
browser extension, application submission, email transport, provider-key storage,
third-party plugin marketplace/registry, multi-user anything.

## 4. Module ownership (one owner per contract)

| Module / contract | Owner (canonical) | Consumers | Rule |
|---|---|---|---|
| Scoring tables + semantics | `framework/scoring.json` + ADR-0012; TS `packages/matching` reference impl | Spec `/rank`, Python `rank_state.py`, Rust core | Weights/semantics change = JSON edit + all parity suites; **spec wins** (Q-E) |
| Gates (9) | TS `matching/src/gates.ts` | TS/Rust engines, spec prose | Canonical ids only (`notice-period`, `timezone-overlap`, `compensation`); `ctcGate` code alias retained |
| Explanation/ClaimTrace | TS `matching/src/explain.ts` + `docgen` | All score/document outputs | No renorm (ADR-0012); Σcontribution×100 = score, always |
| Provider registry + parsers | TS SDK `packages/provider` (impl) | Portal CLIs, company-scraper, Rust (mirrored parsers) | One impl/board (ADR-0008); new board = impl+fixtures+registry row, surfaces stay thin |
| Engine fetch policy (robots/SSRF/deadline/retry) | TS `packages/core/src/fetch.ts`+`robots.ts` (reference); Rust `providers/src/lib.rs` mirror | Every network caller | Single policy per language, parity-tested; standalone CLIs converge onto it (Phase 0/1) |
| Document generation | TS `packages/docgen` (pack) + LaTeX templates | `/apply`, Rust docgen mirror | Claims traced; exact page budgets; ATS-checked; cover mode optional+governed (Q-C) |
| State files (seen/tracker/archives) | Spec layer via `tools/rank_state.py` (rank writes) + TS core state/schema | Everything | Files canonical; Rust SQLite derived (§3 principle 3); schema in `framework/seen_store.schema.json` |
| Judgment input | Agent (via spec) → `JudgmentInput` (TS type, ADR-0012 §3) | scorePosting (TS/Rust) | Versioned, validated loudly, never re-derived by core |
| Runtime adapters | `.claude/` canonical; adapters owned by parity tests | 7 runtimes | Pointer-only; new command = spec + all pointers + routing row in one change |
| Guards/CI | `tools/security_guards.py`, `spec_parity.py`, `check_specs.py` + `.github/workflows/ci.yml` | Every PR | Guards are security-sensitive code; changes need explicit review |
| Evals | `applyos/evals/` corpus+baseline (maintainer-labelled) | CI gate | Corpus never generated by code under test; baseline moves are reviewed events |
| MCP surface | Rust `crates/cli/src/mcp.rs` (sole MCP server) | MCP hosts | stdio only (official spec); stdout = MCP messages only; tools read-mostly unless gated (§10 D-A5) |

## 5. Target agent/workflow architecture

```text
/setup ──▶ profile (01–09, templates, search-queries)          [agent judgement, human-confirmed]
/scrape ─▶ liveness pre-check (zero-token, new Phase 1.3)
        ─▶ portal CLIs + engine providers ─▶ seen_jobs.json (source field = cli|engine|websearch)
            └─ skipped sources named in notes — never silent (Phase 0.2)
/rank ───▶ deterministic gates (engine) ─▶ agent judgement (4 dims, quoted evidence)
        ─▶ canonical weighted score (ADR-0012) via rank_state.py ─▶ shortlist
/apply ──▶ integrity gate (new, §03 S3) ─▶ fit (judgment file optional)
        ─▶ drafter→reviewer→drafter ─▶ lualatex exact pages ─▶ ATS check ─▶ pack+archive+tracker
        ─▶ answer pack (new Phase 1.1: evidence-verified suggestions, refusals pre-model)
/interview▶ prep from archive only (never contradicts submitted docs)
/outcome ─▶ tracker + question-memory update (new Phase 1.2) ─▶ follow-up drafts (never sends)
/upskill ─▶ gap analysis from ranked pool + outcome patterns (Phase 1.4)
/html-report, /notion-sync (filenames), /gmail-sync (propose-only): unchanged boundaries
```

Agent roles stay: **deterministic engine proposes, agent judges (explicitly),
human decides/submits.** Subagents (`posting-fetcher`, `posting-scorer`,
`cv-reviewer`) remain read-only; the scorer's judgement is the `JudgmentInput`
recorded in the explanation (`judgmentVersion`), closing today's gap where
engine scores silently lacked behavioural/career.

## 6. Provider abstraction (target)

- **One implementation per board** in the TS SDK (ADR-0008), registered once in
  `registry.yaml` with `markets`, `enabled`, seeded companies where applicable.
- **Two surface shapes, one parser:** portal CLI (`search/detail`, `{meta,results}`,
  stderr-JSON errors, exit 1) and engine (`JobPosting` rows). Rust native parsers
  mirror TS per board behind the same registry fixtures (ADR-0011 front-door cost —
  accepted, bounded by parity fixtures; see unresolved D-A3 for CLI-only boards).
- **CLI-only boards** (linkedin/naukri/internshala/cutshort/wellfound/wayup):
  target = engine reaches them through the external-plugin runner
  (`--format json` subprocess, already supported in Rust scrape) **or** they are
  declared spec-only and every engine run names them as skipped. Silent loss is
  the one unacceptable option (Phase 0.2).
- **Fetch policy (all surfaces):** public-URL validation (literal-IP SSRF rules +
  redirect re-validation, Rust reference), robots gate (TS reference; Rust to
  implement or warn — D-A4), per-attempt timeout **and total deadline**, bounded
  retries with backoff+`Retry-After`, body-size caps, honest UA. Standalone CLI
  `detail` commands get host allowlists (Phase 0.3) — no any-host fetch remains.

## 7. Data contracts (target, all versioned)

| Contract | Shape (source of truth) | Target change |
|---|---|---|
| Provider envelope | `{meta:{count,page}, results[]}` (`framework/contract.json`) | Unchanged |
| Provider result | `id,title,company,location?,date?,url` (null ≠ omitted) | Unchanged; `detail` inputs host-validated |
| Engine row | `JobPosting` (`packages/core/src/types.ts`) | Unchanged |
| Seen entry | `framework/seen_store.schema.json` (`posted_date`, status `new\|ranked\|skipped\|expired`) | Gate ids canonical everywhere; status vocab single-homed in schema (fix `scored/unattributed/not evaluated` drift, §06 D11-adjacent) |
| Score explanation | TS `ScoreExplanation` / Rust mirror / Python rows | **ADR-0012**: canonical weights, no renorm, incomplete-score note when any dim unevaluated |
| Judgment input | TS `JudgmentInput`, files: single `{version,dimensions}` / batch `{version,byUrl}`, validated by `parseJudgmentInput` (**implemented in TS slice**) | Mirror validators in Rust + Python (Phase 0.1c) |
| Document manifest | `ClaimTrace[]` + gaps (docgen) | Unchanged; cover mode reuses `cover_letter_file` column |
| Answer pack (NEW) | `output/applications/<co>_<role>/answer_pack.md` + machine sidecar JSON: per question `{question, suggestion?, evidence_quote?, source, verdict: filled\|yours\|failed}` | Phase 1.1; verdict enum mirrors OfferOS discipline without its browser |
| Question memory (NEW) | Append-only JSONL (local): `{question_normalised, company, role, asked_at, answered}` | Phase 1.2; counting is deterministic, no model |
| Tracker | CSV, positional columns frozen | Legacy `cover_letter_file` reused by Q-C mode |

## 8. Security, privacy, performance, reliability requirements (target)

**Security (must):** posting-body URLs never fetched (code-enforced host
allowlists, not prose); deterministic posting integrity gate before agent
reading (hidden text/invisible chars/instruction-shaped lines surfaced);
SSRF validation incl. redirects on every fetch; allowlist parity
(`.claude/settings.json`↔`opencode.json`) guard-green; no lifecycle scripts;
SHA-pinned CI actions; stdio-only MCP (official spec: stdout carries MCP
messages only; HTTP transport would require Origin validation + localhost
bind + auth — **rejected** for this product).
**Privacy (must):** personal state gitignored at every depth (guard-pinned);
no keys stored; queries generic; model-provider exposure minimised via
`rank_state.py candidates` projection; syncs notify-only/filenames-only.
**Performance (target, M2/8 GiB):** Rust binary is the routine path (single
9.3 MB binary, no Bun/Python resident); LaTeX compiles time-boxed (60 s/pass,
all engines); scrape total deadlines per source; token budgets per
`/rank`/`/apply` run reported in output. Offline budgets stand (eval ≤500 ms
class, measured Phase 10); scrape wall-clock stays board-bound by design.
**Reliability (must):** per-source isolation (one dead board ≠ failed run);
atomic file writes; dry-run-first destructive ops (`compact`, `reset` typed
confirmation); missing `framework/*` input fails loudly (ADR-0011 H1-02);
every score reproducible from its stored explanation.

## 9. Retain / Refactor / Replace / Remove

| Verdict | Items |
|---|---|
| **Retain** | Spec-as-implementation + thin pointers; files-canonical state; 9-gate FAIL/FLAG discipline; LaTeX exact-page pipeline; provider contract + one-impl registry; Python guards; eval baseline discipline; two-TeX-leg CI |
| **Refactor** | Score semantics → ADR-0012 (TS slice done in tree; Rust mirror + parity-gate Rust parsing pending); fetch policy convergence (4 copies → reference+mirror with parity tests); CLI surface union (TS-only snapshot/profile/eval ↔ Rust-only detail/upskill/interview/search/ui/mcp); gate-id canonicalisation (TS done in tree; Rust pending) |
| **Replace** | Renormalized partial scoring (replaced by incomplete-flagged canonical scoring); silent engine scrape pool (replaced by named-skip notes / plugin-runner surfaces); any-host `detail` fetch (replaced by host allowlists) |
| **Remove** | Dead pockets (§06 L2: unseeded search connectors, `gateDefinitions`, prod-duplicated stale logic, snapshot shim) — delete with tests proving no callers; `ScoringModel::default()` production footgun (demote to `#[cfg(test)]` or loudly-named test constructor); stale docs describing pre-ADR-0007 world |
| **Add (gated)** | Answer pack + question memory + liveness (Phase 1); binary release pipeline + isolated CI smoke incl. Windows (Phase 2); optional cover mode (Phase 3, Q-C) |

## 10. Unresolved architectural decisions (approval requested)

| ID | Decision needed | Options / auditor recommendation | Blocks |
|---|---|---|---|
| D-A1 | Q-A exact shape: binary-only vs binary+npm wrapper, and timing | Rec: binary releases first (fast+accurate, no npm lifecycle); npm `init` wrapper only after binary adoption evidence | Phase 2 design |
| D-A2 | Rust cutover criteria (ADR-0011): when/if Rust becomes canonical vs TS reference indefinitely | Rec: define numeric gates (parity coverage %, provider fixture pass, smoke in CI ×3 OS) — decide thresholds now, revisit on evidence | Long-term duplication cost |
| D-A3 | CLI-only portals (6) in engine: subprocess plugin surfaces vs native Rust parsers vs spec-only-declared | Rec: plugin-runner surfaces (reuse existing external-format path) — cheapest, keeps one parser per board in TS | Phase 0.2/1 scope |
| D-A4 | Rust robots gate: implement (cache+parse+gate in providers) vs warn-only in notes/doctor | Rec: implement minimal gate mirroring TS semantics; warn-only is Phase-0 acceptable interim | Phase 0.2 acceptance |
| D-A5 | MCP surface growth: add judgement-aware rank / tracker-set tools? Read-only vs approval-gated writes | Rec: stay read-mostly; any write tool needs capability+approval design (gmail/notion precedent) | MCP roadmap |
| D-A6 | State duality: files-canonical (spec/TS) vs SQLite store (Rust standalone) sync contract | Rec: adopt principle 3 formally — files canonical, SQLite derived+rebuildable, init import/export explicit; document in ADR | Data-integrity story |
| D-A7 | Skill mirrors: byte-copy+CI-red (today) vs generated/symlinked mirrors | Rec: keep copy+test (Windows-safe, portable); revisit only if mirror count grows materially | Maintenance |
| D-A8 | Judgement validators in Rust/Python (format defined in TS slice) | Rec: mirror `parseJudgmentInput` rules exactly; Rust CLI `--judgment` flags mirror TS | Phase 0.1c |
| D-A9 | Cover-mode template governance (stock template? page budget? default by stage/market line) | Rec: governed 1-page LaTeX template via `/add-template` path; profile-line default OFF for student/India-mass | Phase 3.1 |
| D-A10 | Local-model tier (Q-G unanswered): document-only vs shipped command | Rec: document-only via external-plugin runner; no bundled model/server on 8 GiB | Phase 3.3 |
| D-A11 | Runtime tiers/pruning (Q-D unanswered) | Rec: Tier-1 CI-tested (Claude/OpenCode/Rust-standalone), Tier-2 routing-table (others) until usage evidence | Adapter maintenance |
| D-A12 | Answer-pack refusal list exactness + salary/work-auth/EEO handling (Q-B sub-question) | Rec: OfferOS-style pre-model refusal: EEO self-ID, work-auth/sponsorship/salary facts, policy acks ⇒ always "yours" | Phase 1.1 spec |
| D-A13 | Eval corpus growth ownership + target sizes (Q-J) | Rec: maintainer-labelled; gates n≥60, documents n≥20 before tolerance redesign | Eval credibility |

**Approval requested:** approve this target architecture (with §10 decisions),
approve with amendments (state them), or hold for revision. Implementation
resumes only on approval — Phase 0 TS slice already in tree is assessed in §09.
