# Implementation Status Ledger

> **Purpose:** one authoritative table of what ApplyOS actually does today, with evidence.
> Every row was verified against the working tree at `bd2e463` (clean tree) on **2026-12-03**, then
> re-checked after the tracker record-parsing fix and the count corrections in §9.
> **Phase 0 update (2026-12-10, ADR-0012):** scoring semantics unified to the spec model
> (no renormalization; behavioural/career via versioned judgment input with CLI `--judgment`
> plumbing in TS + Rust + MCP; canonical gate ids; Rust seniority-veto/stale-gate removed;
> SSRF host guards on 4 portal `detail` commands; Rust LaTeX timeout; engine scrape names
> skipped CLI-only portals; `spec_parity.py` now parses Rust). Counts below re-verified
> 2026-12-10 on the working tree carrying those changes (uncommitted at time of writing).
>
> **Phase 1 update (2026-12-10, §13_IMPLEMENTATION_LOG):** zero-token liveness
> (`rank --liveness`, TS+Rust; closed gated out, could-not-tell noted); answer pack
> (verbatim-quote verifier + D-A12 pre-model refusals, `apply --answers`, additive pack
> fields, no submit/send paths); question memory (`workspace/question_memory.jsonl`,
> `applyos questions`); outcome patterns (`applyos patterns`, exact-URL gate join).
> Counts below include Phase 1 tests.
>
> **Phase B (2026-12-11, `docs/phase-b/`):** Rust guided setup wizard on the existing
> `setup` command (interactive TTY prompts, flags/import paths unchanged); all setup
> paths now schema-validate before writing. `apply --compile` failures/no-engine now
> surface as `compileNote` with the Markdown pack still delivered (previously silent/aborting).
> Offline E2E 9/9; Rust 51 tests; TS/Python/portals unchanged-green (one documented
> linkedin network-timeout flake at default test timeout).
>
> **Security re-audit (2026-12-11, §14_SECURITY_REAUDIT/§15/§16):** deterministic
> posting-integrity gate (`scanPostingIntegrity`, pack findings + spec surfacing);
> gitignore gaps fixed (question-memory/sidecar/depth variants + regression test);
> adversarial probes documented (corrupt DB/state, MCP malformed frames, LaTeX
> injection escaping, manifest tamper rejection, bun audit clean). Release verdict:
> NOT READY until committed + remote CI + first executed release (§16).
>
> **Differentiator round (2026-12-11, §14_DIFFERENTIATOR_EVALUATION):** F-3.4 parser
> closure for Ashby/Eightfold/Salesforce (+48 tests; Salesforce `detail` not-found bug
> fixed); F-2.1 binary-release workflow (tag-gated, 3 OS, SHA-256 checksums, `gh`-only
> uploads) + F-2.2 `binary-smoke` CI job (isolated-cwd smoke, Bun/Python off PATH);
> document provenance (`contentSha256` in every manifest); Q-C cover mode default-off
> (`apply --cover` from traced bullets only + governed 1-page template on both TeX legs).
> Counts below include this round.
>
> **Phases C–G (2026-12-11, `docs/phase-c/` … `docs/phase-g/`):** verification
> labels (`verified` evidence axis separate from `pass`) + `rank --verify N`
> top-N fetch-verify (Phase C); `setup --from-resume` conservative local PDF
> import (Phase D); ranking relevance metrics + senior-title experience
> discount + dimension `source` labels (Phase E); salary advertised/not-advertised
> labels + report outcome insights + doctor `salaryData` (Phase F); SSRF DNS-resolution
> gate at both fetch choke points (Phase G). Counts re-verified for the final
> release audit (Phase H): Python 691 pass / 1 skipped; TS 899 pass; Rust 62 pass;
> `tools/check_contribution.py` 40/40. All Phase A–G work committed locally
> (`7b25b2d`…`4c34534`); remote CI + tagged release remain user-executed steps,
> so the §16 verdict stands as **NOT READY for release** until push/CI/release run.
> **2026-12-11 V1 follow-up (supersedes the pending steps above):** push + CI +
> tag executed — `v1.0.0` published with checksum-verified 3-OS assets;
> counts re-verified: Python 691 pass / 1 skipped; TS 916 pass / 74 files;
> Rust 72 pass (+1 ignored live test); `check_contribution.py` 40/40.
> See `docs/release-v1/` for the independent validation pack.
> **Rule:** nothing is claimed here that was not read in source, exercised by a test, or
> observed in a local run.

## Legend

| Marker | Meaning |
|---|---|
| `IMPLEMENTED` | Exists, covered by tests, behaves as described |
| `PARTIAL` | Exists with a stated limitation |
| `PROPOSED` | Designed in this blueprint; not built |
| `EXPERIMENTAL` | Built but unstable; no CI guarantee |
| `DEPRECATED` | Present, scheduled for removal |
| `UNKNOWN` | Not verified — see [OPEN_QUESTIONS.md](./OPEN_QUESTIONS.md) |

**Verification commands used for this ledger** (all run locally on 2026-12-03):

```
python -m unittest discover -s tests -t .          → 691 pass, 1 skipped (56 files)   [2026-12-11]
cd applyos && bun test                             → 887 pass, 0 fail (72 files)
cd applyos && bun run --filter "*" typecheck       → 9/9 exit 0
bun run test (in each .agents/skills/*/cli)       → 13/13 suites, 565 tests, 0 fail
cd applyos-rs && cargo test --offline --locked --workspace → 45 pass, 0 fail; clippy -D warnings clean
python tools/check_contribution.py                 → 40/40 checks passed (incl. portal CLIs + Rust)
python tools/lint_skills.py                       → OK (51 skills, 12 commands)
python tools/security_guards.py                   → OK
python tools/check_links.py                       → OK
python tools/check_framework_version.py           → OK
python tools/spec_parity.py                       → OK (0 known differences; Rust semantics included)
```

---

## 1. Workflow commands

Twelve canonical specs in `.claude/commands/`, plus two skill-backed commands
(`/scrape` lives in `.claude/skills/job-scraper/SKILL.md`, `/upskill` in
`.claude/skills/upskill/SKILL.md`). All are `IMPLEMENTED` as specifications.
`tools/check_specs.py` checks the twelve canonical specs in CI against eight conformance
rules — status vocabulary, step order, declared contracts and files written — and
`tools/lint_skills.py` checks every skill's frontmatter, including the two skill-backed
commands, so the specs are checked, not merely trusted.

| Command | Canonical spec | State | Reads | Writes | Notes |
|---|---|---|---|---|---|
| `/setup` | `.claude/commands/setup.md` | `IMPLEMENTED` | `input/**`, `output/applications/*/`, 6 profile files | `CLAUDE.md`, profile files `01,02,04,05,07`, both stock `.tex`, `search-queries.md`, `salary_data.json` | Three paths (A/B/C) converge on Step 3. Read-before-write and idempotent. Skips profile file `06` |
| `/scrape` | `.claude/skills/job-scraper/SKILL.md` | `IMPLEMENTED` | `workspace/seen_jobs.json`, tracker, `search-queries.md`, every `.agents/skills/*/SKILL.md` | `workspace/seen_jobs.json` | 12-step flow. Portal set is derived from `market:` × `stage:`. Health check may only toggle `enabled:` |
| `/rank` | `.claude/commands/rank.md` | `IMPLEMENTED` | tracker (read-only), `04-job-evaluation.md`, `01-candidate-profile.md` | `workspace/seen_jobs.json` **via `tools/rank_state.py` only** | 5 steps. 4-dimension model-weighted scoring with stage weights. Verdict bands 75+/60-74/45-59/30-44/&lt;30 |
| `/apply` | `.claude/commands/apply.md` | `IMPLEMENTED` | 04/01/03/05/02 profile files, `templates/cv-stock/*`, `output/research/*.json`, tracker | `output/cv/main_*`/`resume_*` (+`.pdf`), `output/research/<company>.json`, tracker row, `output/applications/<company>_<role>/job_posting.md` | Drafter→Reviewer→Drafter→mandatory compile. Page budget: resume exactly 1 page, CV exactly 2 (1 for student/fresher) |
| `/interview` | `.claude/commands/interview.md` | `IMPLEMENTED` | archive files, `output/cv/*`, tracker, `output/research/*.json` | `output/applications/<company>_<role>/interview_prep_<stage>.md` | 6-section prep pack. Prep must not contradict submitted documents |
| `/outcome` | `.claude/commands/outcome.md` | `IMPLEMENTED` | tracker, archive, `output/cv/*` | tracker `status`/`notes`/`date`, archive `cv_draft.tex`, `job_posting.md`, `outcome.md`, `followup_YYYY-MM-DD.md` | Canonical status vocabulary (9 spellings). Follow-ups draft only, max two |
| `/expand` | `.claude/commands/expand.md` | `IMPLEMENTED` | `01`, `02`, `input/**` | `01-candidate-profile.md`, `02-behavioral-profile.md` | Additive only; source-traceable; user confirms before write |
| `/gmail-sync` | `.claude/commands/gmail-sync.md` | `IMPLEMENTED` | tracker, `workspace/gmail_sync/state.json`, a Gmail-capable tool binding | tracker `status`/`notes`, `outcome.md` checkboxes | Phase 8: capability-based (`gmail.search`, `gmail.thread`); a runtime maps its own binding. No binding → one clear message and a clean exit; manual fallback via `applyos tracker set`. Nothing written before approval |
| `/html-report` | `.claude/commands/html-report.md` | `IMPLEMENTED` | tracker, `output/applications/*/outcome.md` | `output/reports/application-dashboard.html` | Pure read→write. Self-contained: inline SVG, no network requests |
| `/notion-sync` | `.claude/commands/notion-sync.md` | `IMPLEMENTED` | `seen_jobs.json`, tracker via `applyos tracker list`, a Notion-capable tool binding | `workspace/notion_sync.json` + the Notion database/pages | Phase 8: capability-based (`notion.database`, `notion.page`) with a documented mapping for other runtimes; no binding → one clear message and a clean exit. One-way; CVs sync as filenames only |
| `/add-portal` | `.claude/commands/add-portal.md` | `IMPLEMENTED` | `linkedin-search` as reference, target portal | `.agents/skills/<name>/**` | Scaffolds a provider CLI to the portal-skill contract. Mandatory live test run before registration |
| `/add-template` | `.claude/commands/add-template.md` | `IMPLEMENTED` | `templates/**/TEMPLATE.md`, user files | `templates/cv/<name>/**` or `templates/resume/<name>/**`, managed block in `05-cv-templates.md` | Mandatory test compile before activation. Exactly one managed block per document type |
| `/reset` | `.claude/commands/reset.md` | `IMPLEMENTED` | profile files, `input/**` | profile files (restored), `input/*` deleted | Destructive. Requires typing `RESET` in caps |
| `/upskill` | `.claude/skills/upskill/SKILL.md` | `IMPLEMENTED` | tracker, `workspace/seen_jobs.json`, `01-candidate-profile.md`, `output/reports/upskill/*` | `output/reports/upskill/report-YYYY-MM-DD.md` (targeted: `…-<company>-<role>.md`) | Aggregate mode reads ranked postings (`rank_score >= 45`); targeted mode takes a URL. Always saves the report |

---

## 2. Methodology skills

| Skill | Path | State | Purpose |
|---|---|---|---|
| Job Scraper | `.claude/skills/job-scraper/` | `IMPLEMENTED` | Portal discovery, dedupe, fit assessment, referral links, health check |
| Job Application Assistant | `.claude/skills/job-application-assistant/` | `IMPLEMENTED` | 8 numbered files (`01,02,03,04,05,07,08,09`). The `06` gap is intentional: `06-cover-letter-templates.md` was deleted in `9eefe04` when cover letters were removed; Q3 resolved 2026-11-28 |
| Job Description Analyzer | `.claude/skills/job-description-analyzer/` | `IMPLEMENTED` | JD decomposition, used by `/rank` |
| Resume Tailor | `.claude/skills/resume-tailor/` | `IMPLEMENTED` | Tailoring rules, read by `/apply` |
| Tech Resume Optimizer | `.claude/skills/tech-resume-optimizer/` | `IMPLEMENTED` | Technical-role formatting guidance |
| Interview Prep Generator | `.claude/skills/interview-prep-generator/` | `IMPLEMENTED` | STAR answer construction, read by `/interview` |
| Application Form Filler | `.claude/skills/application-form-filler/` | `IMPLEMENTED` | Form-field guidance, read by `/apply` |
| Offer Comparison Analyzer | `.claude/skills/offer-comparison-analyzer/` | `IMPLEMENTED` | Offer evaluation, read by `/outcome` |
| Salary Negotiation Prep | `.claude/skills/salary-negotiation-prep/` | `IMPLEMENTED` | Negotiation guidance, read by `/outcome` |
| Upskill | `.claude/skills/upskill/` | `IMPLEMENTED` | Skill-gap analysis and learning plan |

---

## 3. Runtime adapters

| Runtime | Adapter | State | Evidence |
|---|---|---|---|
| OpenCode | `.opencode/command/*.md` (14 files) + `.opencode/agent/*.md` (3 files) + `opencode.json` | `IMPLEMENTED` | Thin pointers to `.claude/` specs + read-only subagents |
| Claude Code | `.claude/` native (`commands/`, `skills/`, `agents/`, `settings.json`) | `IMPLEMENTED` | Full command, skill, and read-only subagent support |
| Factory Droid (`droid`) | `AGENTS.md` + `.agents/skills/` + `.factory/droids/*.md` (3 files) | `IMPLEMENTED` | Auto-discovers `.agents/skills/` + custom read-only droids |
| FreeBuff | `AGENTS.md` + `.agents/skills/` (12 `source-command-*` + all skills) | `IMPLEMENTED` | Native `AGENTS.md` + `agentskills.io` discovery |
| Codex CLI | `AGENTS.md` routing table + `.agents/skills/` + `.codex/agents/*.toml` | `IMPLEMENTED` | Routing table, portable skills, and read-only TOML subagents |
| Antigravity | `AGENTS.md` + `.agents/skills/` auto-discovery | `IMPLEMENTED` | Portable skill auto-discovery across all 14 workflows |
| ZCode & other agents | `AGENTS.md` + `.agents/skills/` | `IMPLEMENTED` | Runtime-agnostic routing table + portable skill wrappers |

**Resolved in Phase 8:** the three `gemini-research-expert` mirrors were deleted. Their `gemini -p`
binary was removed on 2026-10-07, and `.claude/agents/` auto-loads the mirror, so a runtime kept
advertising an agent that failed on every invocation. Git history is the record; a test keeps them
gone.

**One invocation contract (Phase 8).** Every runtime uses `applyos <command> [flags] --format json`,
documented in `docs/design/public-api.md` §2.1 and referenced from `AGENTS.md`. The workflow
specs are checked by `tools/check_specs.py` (8 rules) in CI, not merely trusted.
`docs/developer/agent-facing.md` documents the agent surface.

---

## 4. Provider CLIs

Thirteen CLIs under `.agents/skills/*-search/cli/`. Every one is zero-runtime-dependency, Bun +
TypeScript, and satisfies the portal-skill contract.

| Provider | Tests | Board coverage | Notes |
|---|---|---|---|
| `naukri-search` | 46 | India, experienced professionals | Bot-gated; `search-queries.md` prescribes a `site:naukri.com` WebSearch fallback |
| `internshala-search` | 35 | India, internships + fresher | Location-driven |
| `unstop-search` | 30 | India, campus hiring | **Migrated onto the provider SDK** — `applyos/packages/provider/src/unstop.ts`; its engine adapter was using Unstop's thin listing, which does not filter |
| `wayup-search` | 24 | US, early career | **Ships disabled** (`enabled: false`) for the India edition |
| `wellfound-search` | 26 | Global startup/jobs | |
| `linkedin-search` | 87 | Global | Personal-use-only ToS warning; the reference implementation for `/add-portal` |
| `remoteok-search` | 36 | Remote global | **Migrated onto the provider SDK** — the board's implementation is `applyos/packages/provider/src/remoteok.ts`; this CLI is a surface over it |
| `remotive-search` | 21 | Remote global | **Migrated onto the provider SDK** — `applyos/packages/provider/src/remotive.ts` |
| `weworkremotely-search` | 28 | Remote global | **Migrated onto the provider SDK** — `applyos/packages/provider/src/weworkremotely.ts`; its engine adapter read a `<location>` tag the feed does not carry, so its rows had no place |
| `freehire-search` | 76 | Aggregator | **Migrated onto the provider SDK** — `applyos/packages/provider/src/freehire.ts` |
| `cutshort-search` | 30 | India, startup | |
| `careers-search` | 72 | 8 ATS connectors | The company-portal scraper; see [COMPANY_PORTAL_SCRAPER.md](./COMPANY_PORTAL_SCRAPER.md) |
| `arbeitnow-search` | 14 | EU remote | **New in Phase 4.6** — a provider CLI over `applyos/packages/provider/src/arbeitnow.ts`; the board was engine-only before |

**Shared plumbing:** `.agents/skills/cli-shared/src/{errors,flags,entities,text}.ts` — imported by
relative path, never published. `flags.ts` encodes four distinct tokenizer modes because
negative-number semantics genuinely differ per CLI.

**The provider SDK** (`applyos/packages/provider/`) is the next layer up: one implementation per
board, exposed through two thin surfaces — the CLI and the engine. All fourteen boards are migrated
onto it: six aggregators and eight ATS boards (`greenhouse`, `lever`, `smartrecruiters`, `workday`,
`amazon`, `ashby`, `salesforce`, `eightfold`). The unified registry lists them once each with one
implementation; the count is enforced in `applyos/packages/provider/tests/registry.test.ts` and
`tests/test_scrape_contract.py`. See
[architecture/adr/0008-single-provider-implementation.md](./architecture/adr/0008-single-provider-implementation.md)
and [design/provider-sdk.md](./design/provider-sdk.md).

---

## 5. Engine (`applyos/`)

| Package | State | Notes |
|---|---|---|
| `apps/cli` | `IMPLEMENTED` | `applyos scrape \| rank \| apply [--batch] \| tracker list/set/migrate \| snapshot \| profile validate \| eval \| doctor \| contract`, plus `--version`. Phase 10 froze the surface: additive only within a major version |
| `packages/core` | `IMPLEMENTED` | `types.ts` (`JobPosting`, `SearchMeta`, `SourceNote`, `CandidateStage`), `fetch.ts` (per-attempt timeout plus a total deadline, up to 5 retries with exponential backoff and jitter, `Retry-After` honoured, permanent 4xx never retried, body-read race, 300 ms pacing, UA `applyos/0.1 (personal use)`), `robots.ts` (per-origin policy cache, one-hour TTL, expired-and-unreadable denies, sitemap discovery only), `schema.ts` (the seen-store validator, reading `framework/seen_store.schema.json`), `atomic.ts` (temp-file-and-rename write), `dedupe.ts` (URL normalisation + requisition-spread collapse), `format.ts`, `stages.ts`, `guards.ts`, `cli-args.ts` |
| `packages/company-scraper` | `IMPLEMENTED` | 5 connectors (amazon, greenhouse, lever, smartrecruiters, workday), all thin surfaces over the SDK, + `registry.yaml` with **8 seeded companies**. Verified live: groww, cred, Freshworks, jiostar, slice (2026-12-11) |
| `packages/provider` | `IMPLEMENTED` | The provider SDK. One implementation per board behind a typed interface; zero runtime dependencies; `ProviderError` with the shared vocabulary; a reusable `contractSuite`; `registry.yaml` as the unified 14-board registry with `providerStatus()` (`ok` / `disabled` / `skipped (not installed)`). All six aggregators — `remoteok`, `remotive`, `freehire`, `unstop`, `weworkremotely`, `arbeitnow` — plus eight ATS boards — `greenhouse`, `lever`, `smartrecruiters`, `workday`, `amazon`, `ashby`, `salesforce`, `eightfold` — are implemented |
| `packages/portals` | `IMPLEMENTED` | 6 adapters, all thin surfaces over the SDK: `remoteok.ts`, `remotive.ts`, `freehire.ts`, `unstop.ts`, `weworkremotely.ts` and `arbeitnow.ts` |
| `packages/matching` | `IMPLEMENTED` | The nine canonical gates (`gates.ts`) + one four-dimension scoring model (`score.ts`: technical/experience deterministic, behavioral/career from a versioned `JudgmentInput`) + `explain.ts` (`ScoreExplanation`, contributions sum to the score) + `weights.ts` (thin adapter over core's reader). Five canonical bands, `modelVersion` on every score. |
| `packages/docgen` | `IMPLEMENTED` | Builds the pack: resume Markdown, pitch, follow-up, gaps, claim traces; Phase 6 adds the shared profile schema/reader (`profile.ts`) and the Document Manifest (`manifest.ts`) emitted with every pack |
| `evals` | `IMPLEMENTED` | Phase 9: redacted, provenance-tagged corpus; four offline deterministic runners; measured baselines; a CI tolerance gate; `applyos eval [suite]` |
| `apps/tui` | `IMPLEMENTED` | Phase 10: read-only terminal view. `pipeline` groups applications by status from the shared snapshot; `shortlist` and `detail` read `/rank`'s store (`workspace/seen_jobs.json`), showing score, band, gaps and the explanation `/rank` persisted — per-dimension rows with their quote or an explicit `unattributed`, the gate verdicts, and the reasons an entry was vetoed. `safeText` strips ANSI/control sequences before anything reaches the terminal. A caller can inject its own `scoreSource`. No framework, no write path |
| `examples/example-search` | `IMPLEMENTED` | Phase 12: worked, zero-dependency provider (Arbeitnow) re-exporting the SDK, with a fixture-only contract harness and its own CI job. Not a live portal — the contribution template |
| `tools/check_contribution.py` | `IMPLEMENTED` | Phase 12: one cross-platform, offline command that runs everything CI runs (40/40 checks green at the last full run on 2026-12-11, including dependency hygiene, every portal CLI suite, and the Rust tests/clippy); thin `scripts/check.sh` and `scripts/check.ps1` wrappers |

**Known engine gaps:**

| Gap | Evidence | Phase |
|---|---|---|
| ~~Engine is not reachable from any workflow spec~~ | **Closed in Phase 7**: seven specs call the engine — `apply`, `outcome`, `gmail-sync`, `notion-sync`, `html-report`, `add-portal` and `setup` all reference `applyos` | — |
| No board is implemented twice (provider CLI **and** engine adapter) with different contracts | None — all six aggregators are surfaces over the SDK | 4 |
| ~~Engine scoring (3 factors) diverges from spec scoring (4 dimensions)~~ | **Closed in Phase 5**: `weights.ts` reads core's canonical table; the parity manifest is empty | — |
| ~~Engine score bands (70/45) differ from spec bands~~ | **Closed in Phase 5**: five canonical bands; `spec_parity` reports agreement | — |
| ~~Engine has no tracker or archive writer~~ | **Closed in Phase 7**: `core/tracker.ts` and `core/archive.ts` define both, and `applyos tracker list/set/migrate` writes through the same byte-preserving writer | — |
| ~~Engine `apply` produces Markdown, not a PDF~~ | Partly closed in Phase 6: the pack now carries a Document Manifest cross-checked against the compiled PDF; the LaTeX compile itself stays in `/apply`. See [design/document-formats.md](design/document-formats.md) | — |
| ~~Engine has no evaluation harness~~ | **Closed in Phase 9**: `applyos/evals/` with a redacted corpus, four offline runners, measured baselines, a CI gate and `applyos eval` | — |
| `bun test` fails on a fresh clone until `bun install` runs | `Cannot find module '@applyos/core'` | 1 |
| ~~Local Bun 1.4.2 vs pinned `applyos/.bun-version` 1.4.5~~ | **Closed 2026-12-11**: pin is 1.4.5 and the verifying machine installs 1.4.5 | — |
| ~~Engine `profile.json` format is ad-hoc; `gates.ts:34` says "file wiring lands in Phase 5"~~ | **Closed in Phase 6**: `apply.ts` uses `docgen`'s shared reader; the error prefixes and codes are unchanged | — |

---

## 6. Python tooling

| Tool | State | Purpose |
|---|---|---|
| `tools/rank_state.py` | `IMPLEMENTED` | `candidates` / `sweep` / `apply` / `validate`; keeps `seen_jobs.json` out of the model context. Encodes `WEIGHTS` + `STAGE_WEIGHTS` (`rank_state.py:54-60`) mirroring `04-job-evaluation.md`. `apply` persists an `explanation` per ranked entry (`modelVersion`, per-dimension weight/raw/contribution/`evidence`/status, validated gates, optional `notes` and `judgmentVersion`) and validates the whole store against the schema before replacing a byte; `validate` runs the same check read-only |
| `tools/security_guards.py` | `IMPLEMENTED` | Allowlist parity, blanket-grant refusal, `defaultMode` check, gitignore rules, nested-`.gitignore` negation review, manifest scan over `.agents/**` **and** `applyos/` |
| `tools/verify_pdf.py` | `IMPLEMENTED` | Page count, text-layer extraction (pypdf → Poppler), `--contains`, `--check-ats` |
| `tools/lint_skills.py` | `IMPLEMENTED` | 35 skills, 12 commands, `settings.json` |
| `tools/check_specs.py` | `IMPLEMENTED` | Eight conformance rules over the 12 command specs — status vocabulary, step order, declared contracts, files written. It does not read the skill-backed commands; `tools/lint_skills.py` checks those |
| `tools/check_links.py` | `IMPLEMENTED` | Links, spec paths, `cd` targets, referenced tools, Mermaid sanity. Wired into CI as the `docs` job |
| `tools/spec_parity.py` | `IMPLEMENTED` | Compares the spec, the tooling, and the engine. Wired into CI as a step in the `lint` job |
| `tools/robots_check.py` | `IMPLEMENTED` | robots.txt evaluation; fail-closed on orphan blocks; pinned to the engine's evaluator by `tests/fixtures/robots_cases.json` and `tests/test_robots_parity.py` |
| `tools/check_framework_version.py` | `IMPLEMENTED` | `framework_version` marker drift |
| `tools/convert_salary_excel.py` | `IMPLEMENTED` | Salary spreadsheet → JSON |
| `tools/salary_lookup.py` | `PARTIAL` | Lives in `tools/` (moved from the root 2026-12-11); data file resolves at the repo root. Requires `salary_data.json`, which **does not exist** in this checkout (only `salary_data.example.json`) |

### Phase 1 additions

| Artefact | State | Purpose |
|---|---|---|
| `applyos/apps/cli/src/doctor.ts` | `IMPLEMENTED` | The `applyos doctor` command — 14 checks over the toolchain, the workspace, the profile, and the git remote. Offline by default; `--check-remote` is the only flag that reaches the network |
| `scripts/bootstrap.sh` | `IMPLEMENTED` | One-command setup and verification. Idempotent; never touches `input/`, `output/`, or `workspace/` |
| `scripts/bootstrap.ps1` | `IMPLEMENTED` | The same flow for PowerShell |
| `tools/check_links.py` | `IMPLEMENTED` | The CI gate that catches documentation drift — including the `cd cv` class (audit D-B1) |
| `tests/test_check_links.py` | `IMPLEMENTED` | 23 tests: every check is proven to fire on a deliberate violation |
| `tests/test_bootstrap_scripts.py` | `IMPLEMENTED` | 11 tests over the bootstrap scripts |

### Phase 2 additions

| Artefact | State | Purpose |
|---|---|---|
| `applyos/packages/core/src/contract.ts` | `IMPLEMENTED` | The shared contract as data — the field names and shapes each boundary uses. The three shapes differ on purpose: the provider result says `date`, the engine row `postedDate`, the seen store `posted_date` |
| `applyos contract` | `IMPLEMENTED` | Publishes that contract so the spec layer reads the shapes instead of guessing them |
| `tools/spec_parity.py` | `IMPLEMENTED` | Compares the spec, the tooling, and the engine. The tooling must match the spec **exactly**; the engine's differences must all be listed in `docs/parity-known-differences.json` |
| `docs/parity-known-differences.json` | `IMPLEMENTED` | The manifest. A new difference fails; a listed difference that no longer occurs also fails — the list may only get shorter |
| `tests/test_spec_parity.py` | `IMPLEMENTED` | 14 tests, including one that changes the spec in a scratch copy and proves the harness fires |
| `tests/test_contract_shapes.py` | `IMPLEMENTED` | 8 tests: the fixture round-trips through the real writer, and every key it writes is documented |
| `tests/fixtures/seen_jobs.json` | `IMPLEMENTED` | A seen store **generated by the real writer**, so the format is provably current |
| The Stage Profile's `engine:` line | `IMPLEMENTED` | `off` (default) · `shadow` · `on` — how much of the search the engine runs |

**What the parity harness established.** The **Python tooling already matched the spec exactly**
— `rank_state.py`'s `STAGE_WEIGHTS` and `BANDS` match `rank.md`'s stage table value for value. The
**engine was the outlier**: it scored 3 factors where the spec scores 4 dimensions, had 3 bands
where the spec has 5, and was missing the eligibility, notice-period, and timezone-overlap gates.
That answered Q2 by evidence rather than preference. **Phase 5 closed every difference**: the
engine now reads the same table, uses the five bands and nine canonical gates, and
`docs/parity-known-differences.json` is empty.

### Phase 6 additions

| Artefact | State | Purpose |
|---|---|---|
| `applyos/packages/docgen/src/profile.ts` | `IMPLEMENTED` | One profile schema (`schemaVersion: 1`) and reader; field-level errors; a missing `source.profile` fails, a bullet without a source warns. The markdown stays the source of truth. |
| `applyos/packages/docgen/src/manifest.ts` | `IMPLEMENTED` | The Document Manifest: every trace as a claim with its source, `ungrounded`, gaps, page budget and ATS facts. Built from the finished pack. |
| `tools/verify_pdf.py --manifest` | `IMPLEMENTED` | Opt-in cross-check against the compiled PDF's text layer; also rejects a `[YOUR_PHONE]` placeholder. The LaTeX pipeline itself is unchanged. |
| `/setup` Step 2a | `IMPLEMENTED` | Derives the JSON twin idempotently; the markdown is never touched. |
| `/apply` Step 5d | `IMPLEMENTED` | Writes the manifest beside the final PDF and verifies it mechanically. |
| `tests/test_apply_manifest.py` | `IMPLEMENTED` | Guards the spec's manifest step and cross-check. |

### Phase 3 additions

| Artefact | State | Purpose |
|---|---|---|
| `framework/scoring.json` | `IMPLEMENTED` | **The canonical scoring tables** — dimensions, stage weights, bands, and the gate definitions. One file, read by the spec layer (as the reference), the Python tooling, and the engine |
| `applyos/packages/core/src/scoring.ts` | `IMPLEMENTED` | The engine's reader for the canonical tables, plus `bandFor()` and `gateRunsFor()` |
| `applyos/packages/core/src/errors.ts` | `IMPLEMENTED` | The error vocabulary. Every code either layer can emit, with its meaning, its layer, and its retryability |
| `applyos/packages/core/src/state.ts` | `IMPLEMENTED` | The seen-store contract: the format, `schemaVersion`, the legacy-location migration, and a validated atomic write |
| `framework/seen_store.schema.json` | `IMPLEMENTED` | **The one seen-store schema.** Read by `applyos/packages/core/src/schema.ts` and `tools/seen_schema.py`; both replay `tests/fixtures/seen_store_cases.json`, so the runtimes cannot drift. Unknown legacy fields stay allowed and ignored, so an older hand-edited store stays readable |
| `applyos/packages/core/src/schema.ts` | `IMPLEMENTED` | The TypeScript half of that schema, applied by `writeSeenStore` before a write |
| `applyos/packages/core/src/atomic.ts` | `IMPLEMENTED` | One temp-file-and-rename write, so an interrupted write leaves the previous store intact rather than a truncated one |
| `tools/seen_schema.py` | `IMPLEMENTED` | The Python half. Stdlib only, because the `python-tests` CI job installs no Bun |
| `tools/check_dependencies.py` | `IMPLEMENTED` | Fails on a declared workspace dependency no source imports (and the reverse); wired into `check_contribution.py` as the dependency-hygiene gate |
| `tools/rank_state.py validate` | `IMPLEMENTED` | Read-only schema check of the store, so an agent can inspect it before trusting a write |
| `tools/rank_state.py compact` | `IMPLEMENTED` | The answer to Q9. Drops entries that can never come back; dry-run by default |
| `tests/test_error_vocabulary.py` | `IMPLEMENTED` | Scans every source file for emitted codes and asserts each is registered |
| `tests/test_state_contract.py` | `IMPLEMENTED` | 12 tests over the compaction rule and the state contract |
| `applyos/packages/core/tests/framework.test.ts` | `IMPLEMENTED` | 20 tests over the three new core modules |

**Why the canonical file lives at the repository root.** The `python-tests` CI job installs
**no Bun** — so the Python tooling must read it with the standard library alone. Putting it at
the root makes it framework content rather than engine content, and both layers read it by
path. The spec markdown stays the **reference**: `tools/spec_parity.py` compares the markdown
against the data and fails if they disagree, so the data cannot drift from the spec unnoticed.

**What changed in behaviour.** None. The Python tooling's 33 tests pass unchanged — it now reads
the same numbers from a file instead of hard-coding them.

---

## 7. Infrastructure

| Item | State | Notes |
|---|---|---|
| CI | `IMPLEMENTED` | `.github/workflows/ci.yml`: 35 jobs on the 2026-12-11 `main` run (lint, spec-conformance, security-guards, **docs**, python-tests ×3 OS, eval, dependency-review, latex-smoke, latex-smoke-bookworm on weekly/dispatch, discover-clis, cli-checks, example-provider, applyos-checks ×3 OS, placeholder-integrity, isolated `binary-smoke` ×3 OS). Actions pinned to commit SHAs; `permissions: contents: read` |
| Python test matrix | `IMPLEMENTED` | ubuntu + windows + macos, Python 3.12 only |
| Engine CI matrix | `IMPLEMENTED` | Same 3 OSes, `bun run test` + `bun run --filter "*" typecheck` |
| Portal CLI CI | `IMPLEMENTED` | Matrix **discovered** from `.agents/skills/*/cli/package.json`, so `/add-portal` additions are picked up automatically |
| LaTeX smoke | `IMPLEMENTED` | Two legs: `texlive-latest` (every push) and `debian-bookworm` / TeX Live 2022 (weekly + dispatch only) |
| Placeholder integrity | `IMPLEMENTED` | Template repo only — asserts `[YOUR_NAME]`, `[your.email@example.com]` etc. survive |
| Dependency review | `IMPLEMENTED` | Probes the dependency graph and **skips gracefully** when unavailable |
| Live portal testing in CI | `IMPLEMENTED` (as a prohibition) | Seven suites previously spawned the real CLI; now gated behind `APPLYOS_LIVE_TESTS` |
| Release process | `IMPLEMENTED` | `docs/RELEASING.md` documents the manual vetting, full gate, framework_version bump, CHANGELOG, annotated tag and GitHub Release (no npm), plus rollback. The tag-gated `.github/workflows/release.yml` (3-OS Rust builds + SHA-256 checksums) **executed for v0.1.0 on 2026-12-11** (run 48733410790; assets + SHA256SUMS verified) — see `docs/strategy-audit/16_RELEASE_READINESS.md` |
| Versioning | `IMPLEMENTED` | Phase 12: semantic X.Y.Z for releases; per-file `framework_version` markers tell a candidate which customised files a release touched; the guard runs pre-release. `applyos/package.json` stays unpublished by decision (Q6) |
| Link checking | `IMPLEMENTED` | `tools/check_links.py`, run by the CI `docs` job |
| One-command setup | `IMPLEMENTED` | `scripts/bootstrap.sh` / `scripts/bootstrap.ps1` |

---

## 8. Local environment (this machine, 2026-12-11)

These are **environment** facts, not repository defects. The two gaps that blocked CI legs
locally on 2026-11-13 are closed.

| Tool | Present? | Notes |
|---|---|---|
| `lualatex` | **Yes** (TeX Live 2026 at `/Library/TeX/texbin/lualatex`) | Local LaTeX smoke and `/apply` Step 5 can run |
| `pdftotext` / `pdfinfo` (Poppler) | **Yes** | PDF text extraction works without pypdf |
| `pypdf` | **No** | `verify_pdf.py` uses its Poppler fallback |
| Bun 1.4.5 | **Yes** (1.4.5 installed; pin matches) | Pinned-version parity with CI |
| Python 3.12.16 | Yes | — |
| Git 2.56 | Yes | — |

---

## 9. Summary counts

Counted from the tables above on 2026-12-03 and re-verified at the header on 2026-12-11 (Python 691 pass / 1 skipped; TS 899 pass; Rust 62 pass; `check_contribution.py` 40/40 — Phase H final audit). A `PARTIAL` row is the one stated inline
in those tables (`tools/salary_lookup.py`); every other row reads `IMPLEMENTED` there.

| Category | `IMPLEMENTED` | `PARTIAL` | `PROPOSED` | `DEPRECATED` | `MISSING` |
|---|---|---|---|---|---|
| Commands (14 incl. `/scrape`, `/upskill`) | 14 | 0 | 0 | 0 | 0 |
| Methodology skills | 10 | 0 | 0 | 0 | 0 |
| Runtime adapters | 6 | 0 | 0 | 0 | 0 |
| Provider CLIs | 13 | 0 | 0 | 0 | 0 |
| Engine packages and apps | 9 | 0 | 0 | 0 | 0 |
| Engine command groups | 9 | 0 | 0 | 0 | 0 |
| Python tools (§6) | 11 | 1 | 0 | 0 | 0 |
| Shared contracts | 5 | 0 | 0 | 0 | 0 |
| Infrastructure | 12 | 0 | 0 | 0 | 0 |
