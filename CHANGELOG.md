# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Releases are vetted checkpoints of `main`. The `framework_version` markers on
methodology files tell you which of your customized files a release touched.

## [Unreleased]

## [1.0.0] - 2026-12-11

First tagged release for non-developer fresher/student use of the standalone binary.
Independent validation pack: `docs/release-v1/`.

### Added

- **ADR-0013 description-level seniority floor (both engines).** A required
  "N+ years" floor (≥3) in a posting discounts the experience dimension once
  (×0.25, never compounded with the senior-title discount, never a gate veto)
  for student/fresher frames, with the floor sentence as evidence. Negations,
  "preferred", low ranges, and incidental mentions never count. Rubric-first
  parity cases in `tests/fixtures/parity/score_cases.json`; `scoring.json`
  weights/gates unchanged.
- **TS portal fetch SSRF gate.** `gatedFetch` (manual per-hop validated
  redirects, https→http downgrades blocked, cross-host credential stripping)
  in cli-shared, wired into all direct-fetch portal helpers, and mirrored in
  the provider SDK and core fetchers.
- **Release validation pack** (`docs/release-v1/00`–`06`): readiness verdict,
  security integration results, ADR-0013 evaluation, real-user walkthrough,
  platform compatibility, checklist, limitations.

### Changed

- **Rank table output in plain words:** `pass=true verified=false` becomes
  `eligible/ineligible · checked online/not checked online`, with an
  incomplete-score note naming unscored dimensions.
- **Rust fetch hardening:** https→http redirect downgrades blocked; robots
  policy re-checked at every redirect hop for provider fetches; shared
  clients use `Policy::none()` (transport is always the gated sender).

### Fixed

- **Trailing-dot FQDNs escaped IP pinning** in the Rust fetcher (pin key
  trimmed the dot, reqwest missed and silently re-resolved via system DNS).
- **Windows guided-setup disclosure:** README and SETUP.md now state plainly
  that the interactive wizard is prefer-flag-based on Windows (prompt logic
  unit-tested on all OSes; live PTY session not machine-verifiable in CI).

- **Documentation rewrite (2026-12-11).** `README.md` rewritten professionally (verified-claims
  table, quick start, command and coverage references, architecture, verification); setup-guide PDF
  regenerated from a rewritten, humanized generator (`docs/generate_setup_guide.py`) with current facts
  (framework version read from `AGENTS.md`, both engines, 13 portal CLIs, current test counts, no
  forced blank pages). The repository now keeps a single long-lived branch (`main`): Dependabot
  branches/PRs closed and `.github/dependabot.yml` removed.
- **Profile parity:** TypeScript `validateProfile` now treats JSON `null` as absent for optional
  fields, matching the Rust validator and legacy Rust-written `profile.json` files.
- **Naukri CLI:** HTTP 404 on search now reports `SEARCH_BLOCKED` with remediation guidance,
  matching the documented bot-gating behaviour instead of a generic failure.
- **Rust `detail`:** Arbeitnow postings resolve through the board API (clean title, company,
  location, description) instead of the HTML chrome fallback.
- **Rust `scrape`:** a specific `--market` now warns that it filters registry company seeds only;
  aggregate boards are collected unfiltered and filtered at rank.
- **TS `apply`:** pasted-URL postings derive a readable title (and an `-at-<company>` company when
  the slug states one) instead of presenting a truncated URL as the role.

## [0.1.0] - 2026-12-11

### Added

- **Repository restructure + first release (2026-12-11).** `tools/salary_lookup.py` moved
  from the repository root (every referencing spec, test, and permission allowlist updated;
  `salary_data.json` still resolves at the repo root); the four dated root audits archived
  under `docs/archive/`; stale numbers in the historical packs refreshed (Bun 1.4.5 pin,
  eight seeded companies, current test counts); D-A12 refusal list confirmed by the maintainer.
- **First tagged release executed (2026-12-11).** `v0.1.0` published via `.github/workflows/release.yml`:
  3-OS Rust binaries + per-asset SHA-256 + `SHA256SUMS`, independently checksum-verified. The first
  execution caught two Windows-leg bugs (PowerShell `$env:` vars, CRLF sidecar), both fixed and
  the release re-executed complete.

- **Phase 1 last mile + learning (2026-12-10/11; `docs/strategy-audit/13_IMPLEMENTATION_LOG.md`).**
  Zero-token liveness (`rank --liveness`, TS+Rust; closed gated out, could-not-tell noted);
  evidence-verified answer pack (`apply --answers`; fabricated quotes fail closed, EEO/
  work-auth/salary/policy questions refused pre-model as "yours"); question memory
  (`workspace/question_memory.jsonl`, `applyos questions`); outcome patterns
  (`applyos patterns`, exact-URL gate join). ADR-0012 canonical score semantics completed
  across TS/Rust/MCP with the parity gate now parsing Rust.
- **Differentiators (2026-12-11; `14_DIFFERENTIATOR_EVALUATION.md`).** Ashby/Eightfold/
  Salesforce parser contract tests; tag-gated binary-release workflow (3 OS + SHA256SUMS)
  and CI `binary-smoke` job; `contentSha256` provenance in every Document Manifest;
  default-off cover mode (`apply --cover`, governed 1-page template on both TeX legs).
- **Manual-test fixes + documentation sweep (2026-12-11).** Sample-resume
  end-to-end testing found and fixed: question memory stranded in the
  alternate workspace location (now merged on read, consolidated on write;
  pasted postings no longer record `Unknown` company/URL-as-role); the Rust
  manifest file is now the TS-shaped `DocumentManifest`
  (`contentSha256`, `verify_pdf --manifest` compatible); Rust apply JSON
  mirrors top-level `pdfPath`. Current-facing docs aligned (Bun 1.4.5 pin,
  eight seeded companies, Windows smoke twin executed in CI, docs index
  for the dated audit packs).
- **Deterministic posting-integrity gate (security re-audit 2026-12-11).**
  `scanPostingIntegrity` surfaces hidden/instruction-shaped posting content on the pack
  instead of relying on prose alone.

- **`framework/scoring.json` — one canonical scoring table.** The dimensions, the stage
  weights, the verdict bands, and the gate definitions used to live in three places, and two
  of them had already drifted. They are data now, read by the spec layer's documentation, the
  Python tooling, and the engine. The spec markdown stays the **reference**: `spec_parity.py`
  compares the markdown against the data and fails if they disagree, so the data cannot drift
  from the spec unnoticed.
- **`applyos/packages/core/src/errors.ts` — the error vocabulary.** Every code either layer
  can emit, with its meaning, its layer, and its retryability. The engine's kebab-case and the
  provider CLIs' SCREAMING_CASE are both preserved exactly — the codes are already on the wire,
  and renaming one breaks a consumer. `cliFail` now refuses an unregistered code.
- **`applyos/packages/core/src/state.ts` — the seen-store contract.** The format is declared
  rather than implied by whatever the writer happened to emit, and it carries a
  `schemaVersion` that defaults to version 1 (the format that has always existed), so the
  marker is additive and never invalidates an existing workspace.
- **`rank_state.py compact` — the answer to the store that grew forever.** Drops entries that
  can never come back: skipped or expired, no live deadline, posted before the cutoff. An
  entry with no `posted_date` is never dropped, because without a date there is no way to know
  whether the posting is still live. Dry-run is the default; nothing is removed without
  `--write`.
- **An engineering blueprint for the whole project.** `docs/PROJECT_BLUEPRINT.md` is the master
  document: current and target architecture, eight ADRs, a twelve-phase roadmap, and a status
  ledger (`docs/IMPLEMENTATION_STATUS.md`) that separates what is implemented from what is
  proposed. It is backed by `docs/DECISION_LOG.md`, `docs/CHANGE_IMPACT_MATRIX.md`,
  `docs/OPEN_QUESTIONS.md`, and per-area folders under `docs/` (architecture, design,
  engineering, roadmap, phases, security, developer, research).
- **`applyos doctor` — a toolchain and workspace diagnostic.** Reports bun, python, lualatex,
  moderncv, a PDF text extractor, the engine install, the provider CLIs, the personal-data
  directories, the profile, and the git remote's visibility. Exit 0 when every required check
  passes, 1 otherwise. It makes no network request; `--check-remote` is the single flag that does.
- **`applyos contract` — the shared contract, published.** Prints the field names and shapes
  each boundary uses: the provider result, the engine row, the seen-store entry, the tracker
  columns and statuses. The three shapes differ on purpose — the provider result says `date`,
  the engine row says `postedDate`, the seen store says `posted_date` — and an agent that
  guesses produces wrong data silently. It now reads them instead.
- **`scripts/bootstrap.sh` and `scripts/bootstrap.ps1` — a one-command setup.** They check the
  toolchain, install the engine and every portal CLI, and verify the repository with the same
  commands CI runs. They never touch anything under `input/`, `output/`, or `workspace/`.
- **`tools/check_links.py` — a CI gate for documentation drift.** Checks that every relative
  Markdown link resolves, that every path a command spec names exists, that every `cd` target in
  a spec exists, that every tool a spec invokes exists, and that every Mermaid block is
  syntactically sane. It is the check that was missing when audit finding D-B1 (`cd cv` after the
  CV templates moved to `templates/cv-stock/`) reached master.
- **`tools/spec_parity.py` — a CI gate for the three implementations of the workflow.** It
  compares the spec layer, the Python tooling, and the engine. The tooling must match the spec
  **exactly**; the engine's differences must all be listed in
  `docs/parity-known-differences.json`. A new difference fails, and so does a listed difference
  that no longer occurs — the manifest may only ever get shorter.
- **An `engine:` setting in the Stage Profile** (`off` · `shadow` · `on`). It controls how much
  of the search the ApplyOS engine runs instead of the agent doing it by hand. Defaults to
  `off`, which is today's behaviour.
- **`applyos/packages/provider/` — the provider SDK.** One implementation per job board,
  behind one typed interface, with **zero runtime dependencies**. A provider is *constructed
  with its dependencies*, so a test binds a fixture and never reaches the real board; the
  exported singleton is the production one. It carries `ProviderError` with the shared error
  vocabulary and a CLI-code mapping, a shared fetch policy (20 s timeout, one retry, honest
  User-Agent), and `contractSuite` — a reusable suite that asserts the contract every provider
  must pass, so a board's own suite is only its own cases. It is the extension point
  [Phase 12](./docs/archive/v1-history/phases/phase-12-packaging-distribution.md) needs.
- **ADR-0008 is accepted**: each board has exactly one implementation, behind the SDK, exposed
  through two thin surfaces — the provider CLI and the engine.
- **The threat model is written down and the known gaps are closed (Phase 11).** Three new security
  documents state the trust boundaries, the assets, the attacker capabilities, the full data-flow
  inventory and the review checklists. Five residual risks are stated plainly — instruction-level
  rules are not a sandbox, the model provider sees the context, and so on — alongside the four
  operational requirements that cannot be solved in the repository.
- **The contribution path is short and documented (Phase 12).** `examples/example-search/` is a
  complete, zero-dependency worked provider (Arbeitnow) with a fixture-only contract harness and its
  own CI job; `CONTRIBUTING.md` carries a seven-step funnel and `docs/developer/adding-a-portal.md`
  §9 walks through copying the example. `python tools/check_contribution.py` (with `scripts/check.sh`
  and `scripts/check.ps1` wrappers) runs everything CI runs in one offline command, cross-platform.
- **Distribution is decided (Phase 12).** Q6 resolved to publish nothing — cloning is the
  distribution; the SDK is the first thing to publish *if* external demand appears, never the CLI.
  `README.md` and `docs/research/competitive-analysis.md` freeze the honest differentiators and
  non-goals with file/measure evidence. `docs/RELEASING.md` documents the manual vetting, versioning,
  tag and rollback procedure; `docs/research/ecosystem-map.md` lists each dependency's fallback.
  The README-assets test now asserts the worked example and these docs exist.
- **`framework/seen_store.schema.json` — one schema for the seen-store, read by both runtimes.**
  `workspace/seen_jobs.json` now has a declared shape (`entry`, `explanation`, per-dimension and
  gate types, closed verdicts and statuses). The engine validates it from
  `packages/core/src/schema.ts` and the Python tooling from `tools/seen_schema.py`;
  `tests/fixtures/seen_store_cases.json` pins both to the same verdicts and the same violation
  paths. Unknown fields stay allowed and ignored, so the store stays additive, hand-editable and
  merge-prone.
- **Per-dimension explanations are persisted, not dropped.** Every scored entry now carries its
  `explanation`: dimension scores with quoted evidence (or an explicit `unattributed` marker when
  no quote was supplied), the gates that ran with their verdicts and notes, the model version,
  and the reject reasons. The /rank contract has always promised a score explanation for every
  dimension; the engine built one in memory and the writer dropped it. The TUI's `detail` view
  now shows the stored evidence instead of inventing one, and strips control characters and ANSI
  escapes before a row reaches the terminal.
- **Bounded retries, a total deadline, backoff, jitter and `Retry-After` in the shared fetch.**
  Each outbound request has a per-attempt timeout *and* a total deadline (capped at `MAX_RETRIES`
  attempts), so a dead host cannot hold a run; exponential backoff with jitter spreads concurrent
  callers; `Retry-After` is honoured (both seconds and HTTP-date); and a permanent 4xx is never
  retried.
- **Robots policy lifecycle and sitemap discovery.** A parsed `robots.txt` is cached per origin
  for `DEFAULT_ROBOTS_TTL_MS` (one hour) and refetched after expiry; an expired policy that cannot
  be read is a refusal, never the stale copy. `discoverSitemaps` returns the declared sitemap URLs
  and resolves relative ones against the origin, but a sitemap is discovery only — the postings it
  lists are still subject to `robotsAllows` one by one.
- **Dependency hygiene is a CI gate.** `tools/check_dependencies.py` fails when a workspace
  package declares an `@applyos/*` workspace dependency it never imports, or imports one it never
  declares, in both directions. The dead `@applyos/matching` link the TUI package still declared
  is gone from the manifest and the lockfile.
- **`tools/rank_state.py validate` — a read-only contract check.** Reads the store against the
  canonical schema and reports each violation, so an agent can check the store before trusting a
  write.
- **Native Rust engine (`applyos-rs/`) merged to `main`.** A standalone
  `applyos-rs` CLI/TUI/MCP binary (SQLite + FTS5, 16 native providers) that embeds
  `framework/scoring.json` and the provider registry and fails loudly when both
  on-disk and embedded inputs are unavailable — no silent default fallback. It is
  proven standalone by `scripts/hybrid-smoke.sh`, which now always incremental-builds
  first so a stale binary can never pass silently.
- **Hybrid parity programme H1–H3 complete.** Shared fixtures now assert identical
  behaviour in TypeScript, Python, and Rust for dedupe/collapse, all nine gates,
  the contract document, profile validation, score explanations, and — finally —
  score math itself: Rust scores are derived from their own explanations and match
  the canonical TS `scorePosting` exactly on shared cases (33/67/33/0 on the
  manual-probe set that previously diverged 61/93/93/61).
- **`.env.example`** documents every environment variable the code reads
  (`APPLYOS_HOME/SCOPE/REPO/TEX_BIN/LATEX_ENGINE/LATEX_CMD/COUNTRY`, `APPLYOS_RS_BIN`),
  with a `!.env.example` negation allowlisted in `tools/security_guards.py`.
- **Contributor identity consolidated.** `.mailmap` folds historical author and
  co-author identities (alternate byline, prior collaborator account, tool
  co-authors) into the single maintainer identity; repository access is likewise
  single-owner. History itself is unchanged.

### Changed

- **The last in-repo open question (Q3) is closed, and phase ledgers match the shipped code.**
  `git log` shows `06-cover-letter-templates.md` was deliberately deleted in `9eefe04` when cover
  letters were removed, so the numbering gap is intentional; the finding is recorded in
  OPEN_QUESTIONS, IMPLEMENTATION_STATUS, CHANGE_IMPACT_MATRIX and document-formats.md. The
  acceptance checkboxes in Phases 1–3, 10 and 11 are closed where the work is verified, and every
  remaining unchecked item is the same external one: the three-operating-system CI matrix. The
  target architecture now marks all phases shipped rather than future.
- **Documentation restructured around the shipped applications.** The root README is rewritten
  to lead with the real executable surface — the `applyos` CLI and the read-only TUI, the six
  engine packages, the thirteen portal CLIs, and the canonical scoring tables — and to describe
  each one against verified code rather than inherited prose. `applyos/README.md` now mirrors that
  inventory, and `docs/README.md` separates current references from generated artifacts and
  closed historical audits. `tools/README_SALARY_TOOL.md` is renamed to `tools/salary_tool.md`
  for consistency with the other snake_case tooling, with every reference updated.
- **Documentation now reflects the shipped state (post-blueprint sweep).** The README and the
  central docs no longer describe completed work as `PROPOSED`: the engine section lists the final
  command surface (`snapshot`, `profile validate`, `eval`, TUI, `evals/`), the counts are corrected
  (13 portal CLIs, 14 SDK boards, nine gates), and the roadmap points to the completed blueprint
  and status ledger instead of treating old audits as a live backlog. Stale `PROPOSED` markers were
  closed where the work shipped (evaluation, TUI, profiles/documents, tracker, MCP bindings,
  contribution funnel); historical records (ADRs, dated provenance rows, old releases) keep their
  original counts, with a note explaining why.
- **ADR-0007 is accepted**: the engine is promoted to be the deterministic half of the spec
  layer. The specs keep every step, invariant, and judgment call; the deterministic operations
  move behind core calls. The convergence starts additively — `applyos contract` publishes the
  shared contract, `spec_parity.py` makes the divergence machine-visible, and `engine:` gates
  the switch.
- **`tools/rank_state.py` stays.** It is the spec's own state engine, and the parity harness
  proved it matches the spec exactly, value for value. Step 4 now persists the explanation the
  ranker produced in memory, so the TUI and every re-read can show actual evidence; the write
  boundary validates the store against `framework/seen_store.schema.json` before it replaces a
  byte. The engine — not the tooling — is the outlier on scoring, and that is Phase 5's work.
- **The engine's type pins now match its runtime pin.** `@types/bun` and `bun-types` move from
  1.4.2 to 1.4.3 across all six engine packages, matching `applyos/.bun-version`.
- **`remoteok` is implemented once.** The board's parsing, fetching, filtering, URL building,
  and detail lookup now live in `applyos/packages/provider/src/remoteok.ts`. The provider CLI
  and the engine adapter are both surfaces over it. A parity test runs the SDK against a
  fixture **captured from the pre-migration CLI's own implementation**, so the migration is
  proved behaviour-preserving rather than asserted.
- **`remotive` is implemented once**, the same way. Two parity fixtures: the mapped rows, and
  the whole search envelope across fourteen queries.
- **`freehire` is implemented once**, the same way, with the same two parity fixtures across
  sixteen queries — and the exact query string the CLI sent is compared too.
- **`unstop` is implemented once**, the same way, with the same two parity fixtures across fifteen
  queries, the query string, and the lookup-by-id path. The engine's adapter had been reading
  Unstop's **thin** listing, which covers every opportunity type at once (the first page held
  jobs, workshops and competitions side by side), carries no `jobDetail`, no `details` and no
  `locations`, ignores `per_page`, and does not filter on `search` — `?search=python` reported
  the same 323 691 total as no query and only reordered the results. The SDK uses the rich
  listing, where `searchTerm=python` answers 671 matches against 10 000 unfiltered.
- **The engine's unstop rows are now usable.** They had no location, and a **relative** URL —
  `public_url` is a path on this board, and the adapter used it raw. A live scrape before the
  migration showed `Canva Designer | Other organization not listed here | unspecified |
  2024-11-01 | internships/canva-designer-internship-quantum-dot-1195069`. After it, every row
  has a place, an absolute url and a title that matches the query.
- **Two surface conventions are translated at the surface, per board.** `--limit 0` means the
  default page size on RemoteOK, **nothing** on Unstop, and "no cap" in the engine and the SDK;
  and a row the board did not title is `"Untitled"` to the CLI and dropped by the engine. The SDK
  carries the board's own value — empty title, `undefined` default — and each surface keeps its
  rule.
- **The unstop CLI's `description` is now `null` when the board states no body**, instead of an
  empty string. Every other field is byte-identical, and the CLI's own 30 tests pass unmodified.
- **`weworkremotely` is implemented once**, the same way, with the same parity fixtures across
  sixteen queries, the feed the CLI fetched, and the lookup by id and by url. It closes Phase 4.4:
  every aggregator now has exactly one implementation.
- **The engine's weworkremotely rows had no place.** Its parser read a `<location>` tag, and the
  board's items carry `<region>`, `<country>` and `<state>` instead — so every engine row came out
  `unspecified`. The engine now builds the place the way the CLI always has.
- **One of the engine's three weworkremotely feeds did not exist.** It fetched
  `categories/remote-data-science-jobs.rss`, which answers 301 — the board has no data-science
  category — and the per-feed error handling meant the source lost it silently. It is replaced by
  the board's full listing, `remote-jobs.rss`, which is also the feed the CLI reads by default. The
  three feeds barely overlap (15 of the full listing's 97 postings appear in either category feed),
  so the engine's union is 151 postings where the full listing alone is 97.
- **`arbeitnow` is implemented once and has a provider CLI.** Phase 4.6 decided to give the EU board
  a CLI rather than drop it from the fan-in; it was engine-only and was the one source `/scrape`
  could not reach. The SDK owns the board (one JSON document of 300 postings, no search endpoint, a
  unix-seconds `created_at`, and separate place/remote facts), the engine is a surface over it, and
  `.agents/skills/arbeitnow-search/` is the other. Both permission allowlists, `security_guards.py`,
  both copies of `search-queries.md` and the README are updated; `lint_skills` now reports 35 skills.
- **The Arbeitnow engine adapter read the board's remote flag as a place.** It turned `remote: true`
  with no location into the invented string "Remote". The SDK keeps the two facts separately and the
  engine surface applies its own display rule, so no live row changes.
- **All five engine connectors are now surfaces over the provider SDK.** `greenhouse`, `lever`,
  `smartrecruiters`, `workday` and `amazon` each have one board implementation in
  `applyos/packages/provider/src/`; `company-scraper` keeps its row shape, id prefixes and exported
  names. The engine's connector set is complete.
- **The CLI's four hosted-ATS connectors are surfaces over the SDK too.** `greenhouse`, `lever`,
  `smartrecruiters` and `ashby` now share the engine's board implementations; Ashby gained its own
  SDK connector because the engine never had it. The CLI keeps its own row and detail conventions —
  1200-character descriptions, the newline-preserving text rule, a "Remote" place for a remote-only
  Ashby job, per-board URL fallbacks and its detail strings — so no reader-visible output changes.
- **The CLI's four enterprise connectors are surfaces over the SDK too.** `amazon`, `workday`,
  `salesforce` and `eightfold` share the engine's board implementations; Salesforce and Eightfold
  gained their own SDK connectors because the engine never had them. The CLI still reads Amazon's
  `id_icims`, uses the `tenant/site[/n]` Workday slug and keeps its own 1200-character descriptions
  and detail strings. Every board now has exactly one implementation behind its CLI and engine
  surfaces.
- **`applyos/packages/provider/registry.yaml` is the single registry.** It lists all fourteen boards
  with one SDK implementation each, their surfaces, markets and `enabled` flag, plus the seven
  seeded company boards moved from `company-scraper/registry.yaml`. The old path is now a redirect.
  `providerStatus()` returns `skipped (not installed)` for a missing implementation rather than
  failing a run; `enabled: false` remains the health check's only permitted write. Tests enforce
  fourteen unique ids and one existing implementation each.
- **`/add-portal` now scaffolds against the SDK.** Its canonical examples are a provider module and
  a thin CLI helper rather than `linkedin-search`'s parser. Generation adds one provider, exports
  it, runs the shared `contractSuite`, and registers the board once in the unified registry. The
  portal-skill contract (ADR-0006) is unchanged: one zero-runtime-dependency folder with the same
  commands, flags and JSON shape.
- **The engine's freehire source never worked.** Its adapter asked for
  `https://freehire.me/api/jobs`, which answers 404, so every engine scrape paid a
  guaranteed-failing request and reported `freehire — error: HTTP 404`. The board's agent
  search endpoint is `/api/v1/agent/jobs/search`, and it answers 200 with real postings.
  Freehire rows now appear in the engine's pool. The adapter also read the row's id from `id`
  and its date from `date`, neither of which the board sends — it sends `public_slug` and
  `posted_at` — so even with a working endpoint it would have produced `freehire:undefined`
  rows.
- **The engine's remotive adapter never filtered by the query.** It sent `search=` and relied
  on the board to narrow the feed — but Remotive's public endpoint ignores its query
  parameters, so the engine's results were the whole board whatever the query was. Verified
  live on 2026-11-14: `?search=python`, `?search=python&limit=3` and no parameters at all each
  answered with the same 16 postings. The engine now filters the way the CLI does. The engine's
  default stage is `engine: off`, so this path is not yet user-facing.
- **The remoteok CLI's `location` is now `null` when the board states no place**, instead of an
  empty string. This is what ADR-0006 has always required of the portal-skill contract; the CLI
  was violating it. Every other field is byte-identical.
- **A remoteok row with no usable URL is dropped**, rather than given a URL built from its id.
  The board states either a URL or a slug; a URL guessed from an id is a broken link.
- **The remotive CLI's `location` is now `null` when the board states no place**, and so is its
  `company`. This is what ADR-0006 has always required of the portal-skill contract; the CLI
  was violating it, and "Unknown" is not a company. No live Remotive posting lacks either, so
  the observable output is unchanged today.
- **The provider SDK's fetch policy can now say no.** `providerFetch` gained
  `retryOnNetworkFailure` and `backoffCapMs`, because freehire is a personal project
  maintained best-effort: a 429 there is transient and worth seven retries, while a refused
  connection is refused now, and waiting to find out that it will be refused again is slower,
  not safer.
- **The remoteok CLI no longer impersonates a browser.** It sent a Chrome User-Agent; it now
  sends `applyos/0.1 (personal use)`, like every other part of the project. The 2026-10-09 audit
  recorded the Chrome-UA convention as a regression. RemoteOK's public API answers the honest UA
  with HTTP 200.
- **The engine's remoteok query now matches the CLI's.** The retired adapter sent the query to
  the board as `?tag=<query>`, which is a server-side *tag* filter rather than a text search —
  it returned nothing for a multi-word query (verified live: 0 postings for
  `?tag=software%20engineer`, against 24 for the keyword match). The engine's default stage is
  `engine: off`, so this path is not yet user-facing.

- **One scoring model, from one table (ADR-0009).** The engine now reads `framework/scoring.json`
  through core's existing reader and scores the same four dimensions and five bands as `/rank` and
  the Python tool. Technical and experience are deterministic; behavioral and career arrive as a
  versioned `JudgmentInput`, never re-derived. A dimension with no quoted evidence is
  `"not evaluated"`, not zero, and its weight leaves the denominator.
- **`applyos rank` verdicts are now the five canonical band names** — `Strong Fit`, `Good Fit`,
  `Moderate Fit`, `Weak Fit`, `Poor Fit` — instead of `strong fit` / `good fit` / `weak fit`, and
  every score carries `modelVersion` and a `ScoreExplanation` whose contributions sum to it in
  `--format json`. Strengths quote the posting.
- **The engine runs the nine canonical gates.** Eligibility is a hard stop; notice-period and
  timezone-overlap join the set; `compensation` replaces the old `ctc` name. Staleness is now an
  advisory note rather than a gate, so an old posting is shown with a warning instead of vetoed.
  The parity manifest is empty: all six known differences are closed.

- **A candidate profile now has one machine-readable form (Phase 6).** `/setup` derives a JSON twin
  from the markdown (`schemaVersion: 1`), with every experience bullet carrying a `source` back to
  its profile section. `applyos apply --profile` uses the shared reader in
  `applyos/packages/docgen/src/profile.ts`; validation names the exact bad field and preserves the
  `profile-not-found` / `profile-invalid` error codes. The markdown remains the source of truth.
- **Every generated document carries a Document Manifest (Phase 6).** `/apply` writes
  `<DOC_STEM>.manifest.json` beside the PDF after compilation: all traced claims with their
  sources, an `ungrounded` list that must be empty, the gaps, the page budget and ATS facts.
  `verify_pdf.py --manifest` cross-checks it against the PDF's extracted text — a claim that is
  absent, an ungrounded claim that is present, a page-budget mismatch or a `[YOUR_PHONE]`
  placeholder all fail. The flag is opt-in; the LaTeX pipeline is unchanged (ADR-0005 stands).

- **The tracker is now a versioned contract (Phase 7).** The 14 columns and nine status spellings are
  defined once in core and published by `applyos contract`; the legacy space spellings are accepted
  on read and never written. A pure, explicit `migrateTracker(from, to, csv)` refuses an unknown
  status rather than dropping data, and the version lives in an additive sidecar.
- **Tracker writes can no longer reformat untouched rows (Phase 7).** The shared writer edits only
  the named columns of the named row, copying every other CSV field byte-for-byte — including quoted
  commas and odd padding. `/apply`, `/outcome` and `/gmail-sync` route through `applyos tracker set`;
  `/html-report` and `/notion-sync` use `applyos tracker list`. `applyos tracker migrate` is dry-run
  by default. The archive `<company>_<role>` rule is also defined once, in core.

- **Every runtime now uses one invocation contract (Phase 8).** `applyos <command> [flags] --format
  json`, documented in `docs/design/public-api.md` and referenced from `AGENTS.md`: one flag
  vocabulary, JSON as the contract, stderr errors, and no runtime-specific branching. The agent
  surface is documented in `docs/developer/agent-facing.md`.
- **Executable specs are checked, not trusted (Phase 8).** `tools/check_specs.py` enforces eight
  rules — paths, allowlisted commands, command existence, write roots, status vocabulary, step
  ordering, declared Files-written paths and a `## Contracts` section — in a new CI job. All 12
  command specs declare their contracts.
- **`/gmail-sync` and `/notion-sync` are portable (Phase 8).** They depend on capabilities
  (`gmail.search`, `gmail.thread`, `notion.database`, `notion.page`), not vendor MCP names. A runtime
  maps its own binding; with none, one clear message and a clean exit, with `applyos tracker set`
  as the manual fallback. The `gemini-research-expert` mirrors were deleted: their binary was gone
  and an auto-loaded broken agent is worse than none (Q11 resolved).

- **The first measured numbers in ApplyOS's history (Phase 9).** `applyos/evals/` ships a redacted,
  provenance-tagged corpus, a rubric committed before the labels, and four offline deterministic
  runners (gates, dedupe, documents, ranking). `applyos eval` compares a fresh run with a committed
  baseline and exits 1 on a tolerance breach; a CI job runs it on every PR. Corpus hash
  `f1818a027457b9dc`, model `1.0.0`: the gates false-reject rate is 0.0000, ranking is perfectly
  stable under input reordering (ρ 1, σ 0), and the dedupe false-merge rate is 0.6667 — a real
  finding on shared IDs across companies and date-shaped path segments, now guarded by the corpus.
  Full numbers and caveats in `docs/engineering/evaluation.md`.

- **The CLI surface is stable and has two new read-only commands (Phase 10).** `applyos snapshot`
  emits a versioned JSON document through the shared tracker reader — the consumer contract Q10
  resolved on — and `applyos profile validate <file.json>` validates the Phase 6 profile shape.
  `--version` prints the core version. From here the surface is additive-only within a major version.
- **A read-only TUI is available (Phase 10).** `apps/tui` renders a pipeline, a shortlist with bands
  and gaps, and a posting detail with the score's explanation and quoted evidence. No framework,
  no new runtime dependencies, and no write path — a test asserts the source cannot write. An empty
  tracker shows a setup hint instead of a crash. Transcript in `docs/developer/tui-walkthrough.md`.
- **Performance budgets are measured, not guessed (Phase 10).** Five runs each: `eval` 55 ms,
  `contract` 50 ms, `snapshot` 46 ms, `doctor` 1032 ms median; ceilings with margin in
  `docs/engineering/performance.md` §6. `rank`, `apply` and scrape remain deliberately unbudgeted
  because the public CLI always touches providers (Q8 resolved). The dashboard now reads through
  `applyos tracker list` instead of parsing the CSV again.

### Fixed

- **Leftover round (2026-12-11).** Rust robots gate implemented with TS-mirrored
  semantics and a parity pin (closes D-A4 warn-only interim); Rust posting-integrity
  mirror on the pack; Workday/Eightfold slug host-label validation; Slice seeded after
  live verification (8 seeded companies); Bun pin 1.4.3 → verified 1.4.5; Dependabot
  (GitHub Actions + Cargo); Windows PowerShell smoke twin wired into CI/release legs
  (first execution is remote CI's).
- **Re-audit fixes (2026-12-11).** Salesforce `detail` now throws `not-found` for unknown
  refs instead of fabricating a row (found by the provider contract suite). Gitignore
  coverage for `workspace/question_memory.jsonl`, the tracker sidecar, and deeper
  `workspace/**/` state paths, with a `git check-ignore` regression test. README/
  RELEASING/SETUP corrected against verified behaviour (command counts, CLI flags,
  `check_contribution` scope, binary-release status, backup guidance).
- **The living docs report the workflow routes, provider CLIs and CI jobs that exist.** The
  routing table in `AGENTS.md` has 14 routes (12 canonical command specs plus the skill-backed
  `/scrape` and `/upskill`), but `docs/IMPLEMENTATION_STATUS.md` counted 13, listed 13 OpenCode
  adapters, and claimed `check_specs.py` checked every spec including the skill-backed ones when
  it only reads `.claude/commands/*.md`. `docs/design/public-api.md` and
  `docs/architecture/target-architecture.md` also said 13 workflow commands. Re-counted on the
  clean tree: 14 OpenCode adapters, 14 CI jobs in `.github/workflows/ci.yml` (the ledger said
  11 and omitted `spec-conformance`, `eval` and `example-provider`), 13 provider CLIs (not 12),
  and 10 methodology skills (not 9). `careers-search` now reports its measured 72 tests rather
  than 56, and the ledger's 546/627 test pair is the measured 660/666.
- **The engineering baseline reports the estate that exists.** `docs/engineering/README.md`
  still said Layer 4 did not exist and quoted 168 engine tests, 492 Python tests and a 6/6
  typecheck; `docs/engineering/testing.md` quoted 648 engine tests and 12 provider CLIs;
  `docs/IMPLEMENTATION_STATUS.md` quoted 8/8 typechecks, 12 CLI suites and 34 skills. Every
  figure was re-measured on the clean tree at `d064338`: 660 engine tests over 52 files, 666
  Python tests (1 skipped) over 52 files, 9/9 typechecks, 13 provider CLI suites with 525
  tests, and lint at 35 skills. The two claims that had turned false rather than stale are
  corrected as well: Phase 9 shipped the evaluation layer, and CI still has no coverage job —
  so [testing.md](docs/engineering/testing.md) now says that instead of promising one.
- **Dedupe no longer treats a shared title as an identity, and the corpus has no false merges
  left.** `collapseReqSpread` keyed an id-less posting by `company|title`, so two openings with
  the same title at one company collapsed into one row — the recorded case was a pair of
  date-shaped URLs (`/jobs/2026-11-07/analyst` and `/jobs/2026-11-08/analyst`). The fallback is now
  the posting's normalised URL, never its title: rows that share a URL were already merged by
  `mergePools`, and two roles can share a title. The corpus pair that gave two companies the same
  URL now puts each company on its own host, so it probes the company guard instead of URL
  equality. Measured: dedupe precision 0.6667 → 1.0000, false-merge rate 0.5 → 0.0000 on eight
  labelled pairs (corpus hash `9a07043ffa64d1db`); both probes fail against the earlier key. The
  two corpus rationales that carried mojibake em dashes are plain UTF-8 again.
- **A hex-looking word inside a URL slug no longer merges two postings.** `reqIdOf` took the
  first `[0-9a-f-]{8,}` run in a path segment, so `/careers/facade-engineering` and
  `/careers/facade-experience` both yielded the requisition id `facade-e`: two different roles
  at one company collapsed into one row, and the survivor kept the wrong title and URL. An id is
  now a **whole ID-shaped token** — hex only, at least eight characters, at least one digit —
  whether it is the segment (`9f8e7d6c5b4a`), a hyphenated segment (`dead-beef-1234`) or a token
  inside a slug (`senior-engineer-9f8e7d6c5b4a`); a bare eight-digit run is still an id
  (`SR12345678`), and the calendar-date guard still runs first. The labelling rule in
  `evals/corpus/RUBRIC.md` and `docs/engineering/evaluation.md` is restated for the new shape, a
  fourth corpus pair (`d-008`, kind `hex-word-in-slug`, labelled distinct) pins the edge, and the
  dedupe baseline was re-measured: false-merge rate 0.6667 → 0.5, precision and recall unchanged.
  Covered by `applyos/packages/core/tests/dedupe.test.ts`.
- **An engine command no longer accepts a bad `--format` silently.** The flag was resolved as
  `json ? json : plain ? plain : table`, so any other value — a typo, or the `--format yaml` a
  runtime guessed — printed a human table on stdout with exit 0 while the caller waited for
  JSON. The engine now fails loudly with the new `bad-format` code and an empty stdout, which is
  what the twelve provider CLIs have always done with an unknown format (`INVALID_FORMAT`). An
  absent flag still means `table`, and the value is still case-insensitive. Covered by
  `applyos/apps/cli/tests/cli.regression-2.test.ts`.
- **A requisition spread no longer invents a blank city.** `collapseReqSpread` built its spread
  note around the first row's `location`, so when that row had none — common, because a board
  often omits the city — and a later sibling row supplied one, the collapsed row came back as
  " (+1 cities: Pune)": a note with a leading space and no city in front of it. Blank locations
  were counted as cities, so `[null, "Pune", "Pune"]` still advertised a spread, and `Bengaluru`
  plus `bengaluru` counted as two. The spread is now built from the distinct, non-blank,
  case-folded locations in posting order: one real city reads as itself, and a note appears only
  when two different cities exist. Covered by `applyos/packages/core/tests/dedupe.test.ts`.
- **A tracker row with a multi-line `notes` field no longer becomes two rows.** The reader split the
  file on every newline, so a quoted line break — legal CSV (RFC 4180 §2.6), and what a spreadsheet
  writes when one note spans lines — cut the row in two: `notes` was truncated at the break, and
  `cv_file`, `source` and `deadline` moved onto a phantom row with no company or role, which every
  consumer (`applyos snapshot`, the TUI, `/outcome`'s follow-up rule) then listed as an
  application. The reader now splits records on quote parity (`splitCsvRecords`), so one record may
  span physical lines while `line`/`endLine` still address its bytes; the writer rewrites the whole
  record and adopts the file's own line ending for a new value. Covered by
  `applyos/packages/core/tests/tracker.test.ts` (read, byte-preserving update, CRLF tracker).
- **The robots gate now implements RFC 9309 instead of a prefix test.** It read only `Disallow`
  rules from the last `User-agent` line, matched them with `startsWith`, and ignored the query
  string. So `Allow:` was ignored (a site publishing `Disallow: /` plus `Allow: /jobs/` lost the
  shortlist it had permitted), `*` and `$` patterns never matched (`Disallow: /search*` did not
  cover `/search?q=x`), and a `*` listed before `Googlebot` was dropped entirely. The gate now
  merges groups per RFC 9309, honours `Allow`, supports wildcards and a trailing `$`, matches the
  path **and** query, and percent-decodes both sides. Its policy is the one
  `tools/robots_check.py` already applied, and `tests/fixtures/robots_cases.json` now pins both
  implementations to the same answers (`tests/test_robots_parity.py`,
  `applyos/packages/core/tests/robots-parity.test.ts`). Only a trailing `$` anchors in either
  parser now: the Python one compiled every `$` to an anchor, so `Disallow: /a$b` could not match
  anything.
- **An unreachable robots.txt is no longer permission.** A timeout, a 5xx, a 403 or a 200 serving
  an HTML error page all cached "no rules", which read as "fetch everything" for the rest of the
  run. RFC 9309 §2.3.1.4 says an unreadable policy means complete disallow, and that is what the
  gate returns now — uncached, so a later run retries the policy file. A 404 still means no
  published policy and stays cached. Sources skipped this way are reported as `robots
  unconfirmed`, distinct from a site's own `robots disallow`.
- **Every outbound JSON request identifies itself.** `fetchJson` now sends the canonical
  `applyos/0.1 (personal use)` User-Agent, as `fetchText` and the provider SDK already did. The
  Arbeitnow portal's API requests previously went out under the runtime's default client.
- **Tracker writes are atomic, durable and preserve the file's line endings.** The tracker is the
  candidate's application history, and it was written in place: a crash mid-write could truncate
  it. Both it and the seen store now go through one shared writer
  (`applyos/packages/core/src/atomic.ts`): temp file beside the target, `fsync`, then rename, so a
  reader sees the old file or the new one and never a partial one. A CRLF tracker keeps CRLF
  instead of being rewritten line by line.
- **The unsafe writer fallback is gone.** When the rename was refused — the Windows case, usually a
  virus scanner or indexer holding the file — both writers fell back to truncating the target in
  place, which reopened the exact window the atomic write closes. The shared writer retries the
  rename briefly, then fails loudly with the original file untouched and no temp file left behind.
- **A typo in a numeric gate floor fails loudly.** `--grad-year`, `--stipend-floor` and
  `--ctc-floor` were coerced with `Number(...)`, so `--stipend-floor thirty` became `NaN` and
  silently disabled the gate it was meant to configure. They now fail with the registered
  `bad-number` code.
- **`/rank` validates persisted verdicts before the veto reads them.** An agent-authored
  `language_gate: "fail"` slipped past the equality check on `"FAIL"`; verdicts are now
  normalised to upper case, an unknown value is an error row, and nothing is written for that
  entry, so a recorded blocker cannot be silently disarmed or stored misspelled.
- **The contract's seen-entry status vocabulary matches what is written.** It advertised
  `seen` and `scored`; `/scrape` writes `new` and `/rank` stores `ranked`/`expired`, while
  `scored` is only the scoring agent's input status.
- **`applyos-tui shortlist`/`detail` actually show the ranking.** The views only rendered what a
  caller-injected scorer produced, and the bundled binary never injected one, so the shipped
  command could not show a shortlist at all. They now read `/rank`'s own output
  (`workspace/seen_jobs.json`): entries with status `ranked` and a numeric `rank_score`, ordered by
  score, addressed by URL for `detail`. A workspace with nothing ranked says so and points at
  `applyos rank` instead of rendering `0 of 0` as if nothing matched, and an unreadable store is
  reported rather than shown as an empty shortlist. `pipeline` still reads only the tracker.
- **The TUI's empty state was in the wrong view.** A missing tracker returned "No tracker found"
  for *every* view, hiding a ranked shortlist behind a CSV the shortlist does not read. That
  hint is now scoped to `pipeline`.
- **`applyos-tui` no longer runs its CLI on import.** The entry point parsed `argv` at module
  scope, so importing the exported `runTui()` printed a view and could `exit(1)` in the importer's
  process; it is now behind `import.meta.main`.
- **A 4xx is no longer retried.** `fetchJson`/`fetchText` retried every failed status once, so a
  404 or 403 doubled the traffic a site saw for an answer that cannot change. Only 408, 425, 429
  and 5xx are retried now, and both fetchers frame a failure the same way, naming the URL once.
- **The seen store is validated by key in TypeScript too.** `tools/rank_state.py` refused a store
  whose `seen` values were not objects, with the offending key; the TypeScript reader accepted
  them and failed later, three frames into whichever consumer touched the value first. Both
  readers now report the same problem the same way.
- **The persisted verdict vocabulary has one definition.** `PASS`/`FAIL`/`FLAG` for
  `location_verdict` and `PASS`/`FAIL` for `language_gate` live in `rank_state.py` and now also as
  `LOCATION_VERDICTS`/`LANGUAGE_VERDICTS` in `state.ts`; `tests/test_verdict_vocabulary.py`
  compares the two, and the contract's copy, so adding a word in one place fails CI.
- **The single-apply path keeps its registered error codes.** A missing or invalid profile was
  flattened to `apply-failed`; `profile-not-found` and `profile-invalid` are emitted now,
  matching `--batch`.
- **Engine help text now states the real gate count.** `applyos --help` and the `apply` options
  comment said seven gates; the ranker runs the canonical nine in `framework/scoring.json`.
- **Scrapes can no longer hang on a fan-out (P-M12).** The SDK's `providerFetch` enforces a total
  deadline across retries and backoff, and races a non-cooperative fetch against the wall clock.
  The We Work Remotely detail sweep passes that deadline to every feed.
- **The POSIX-only retry pattern is gone (T-M4).** `tools/fetch_page.py` and `tools/extract_text.py`
  replace the `cd "$SCRATCHPAD" && curl` and multi-line `python3 -c` forms with one stdlib-only,
  cross-platform implementation. A new guard fails any direct `curl`/`wget` in a spec.
- **New security guards have negative tests.** Spec network commands, POSIX-only chaining and the
  zero-dependency contract of every provider CLI and the SDK are enforced in CI.
- **Workday scrapes no longer fail with HTTP 400.** The board rejects a page above 20 postings
  (verified live on 2026-11-24), but the retired engine connector always asked for 50, so every
  Workday scrape failed. The shared Workday connector caps the board-side page at 20 and pages by
  offset; the caller's limit is unchanged and the engine's row contract is untouched.
- **The error-vocabulary gate could not see a migrated board's codes.** The scanner read the
  provider CLIs' `writeError(...)` calls, so the moment a board moved behind the SDK and began
  forwarding `err.cliCode`, its codes fell out of the scan and could have been emitted
  unregistered. The scanner now reads the SDK's code map as well, and the provider names the
  code rather than each surface re-deriving it.
- **Two remoteok CLI tests were a coin flip.** Both reach RemoteOK for real, so both inherited
  bun's 5-second default test timeout and failed whenever the board was slow — a flake that
  predates the SDK migration. They now carry a budget for the network, because a slow board is
  not a validation failure.
- **The install instructions omitted the engine.** The README and SETUP.md told a contributor to
  run `bun install` in each portal CLI but never in `applyos/`, which is its own Bun workspace —
  so `bun test` inside the engine failed on a fresh clone with
  `Cannot find module '@applyos/core'`. Both now cover the engine and point at the bootstrap
  script.
- **Documentation drift in `PROJECT_MAP.md`.** It claimed a 456-test suite (the actual count
  differs), described three methodology skills where there are more, and listed a `.zcode/`
  directory that does not exist in the repository. The counts are gone in favour of the command
  that produces them, per the rule that a document never states a number CI computes.
- **`docs/archive/AUDIT_2026-10-09.md` now says it is superseded.** It remains as the historical record of
  that audit, with a pointer to the current status ledger.

- **Security guards: three ways the personal-data guarantee could be defeated.**
  A nested `.gitignore` outranks the root rules for its own directory, so
  `output/.gitignore` containing `!main_*.*` re-included compiled CVs while the
  required root rule stayed present and the guard still reported OK; every nested
  ignore file is now held to the reviewed-negation list. `opencode.json`'s
  allowlist was replaceable with a few blanket wildcards (`bun *`, `python *`)
  because coverage compared only the program token, so a single `bun *` rule
  stood in for all twelve per-portal entries; blanket grants are now refused for
  any action, and coverage requires the whole tool path. And
  `permissions.defaultMode` was unchecked, so `bypassPermissions` could ship
  beside an untouched allowlist and make every entry in it moot.
  `.claude/settings.local.json` is now read alongside `settings.json` (Claude Code
  merges both), and the manifest scan covers `applyos/` - a second `bun install`
  surface with its own tracked lockfile - not just `.agents/**`.
- **Engine: three of the seven gates could never fire.** `runApply` never
  populated `gradYear` / `stipendFloor` / `ctcFloor`, so the batch, stipend and
  ctc gates returned PASS unconditionally; and `rank` gates a search result that
  carries no description at all, where those text gates reported "no stipend
  stated" on every posting - a fabricated finding that crowded real gaps out of
  every shortlist. `apply` now wires the floors through (flag or profile), and
  text gates report "not evaluated" when there is no text to read.
- **Engine: three gates produced wrong verdicts on ordinary postings.** An
  incidental year plus the word "only" read as an exclusive batch restriction and
  hard-failed a valid posting; `3 p.m.` parsed as a stipend of 3 and failed the
  stipend gate; `3 p.a.` fabricated a "CTC ~0.0 LPA" note about a posting that
  never stated one. Batch years now require a batch word beside them, exclusivity
  is read from that sentence only, money units can no longer match a clock time,
  and a CTC comes from the unit that actually matched instead of a whole-document
  probe. Also reads the unit-before-amount phrasing ("a monthly stipend of INR
  20000").
- **`rank_state apply` crashed on agent-authored input and could erase a gate.** A
  non-object entry in `seen_jobs.json`, or a non-object `scores` in
  `results.json`, raised an `AttributeError` instead of being reported through the
  existing `errors` list. Separately, a result that omitted `language_gate`
  defaulted a stored `FAIL` back to `PASS` and deleted its note, silently
  clearing a real language blocker; absence is now never a correction, matching
  the rule `deadline` and `strengths`/`gaps` already follow.
- **`robots_check` failed open on a headerless robots.txt.** Directives appearing
  before any `User-agent:` line were discarded, leaving an empty rule set - which
  reads as ALLOWED, so a body of just `Disallow: /` granted access to every path
  it meant to close. Orphaned blocks now count, attributed to `*`.
- **Portals: four contract violations that returned wrong data silently.**
  `careers-search` substituted an em-dash for an unstated `location` across all
  eight connectors, so `location !== null` passed for a fabricated place; `unstop`
  and `wayup` omitted the mandatory `date` key from `detail` entirely; `wayup` used
  `""` where the contract requires `null`; and `--page` on `wellfound`/`wayup` was
  validated and echoed as `meta.page` while the same page-1 rows came back.
  Locations are now null and never invented, `date` is present-but-null, and a
  page is a window over the fetched rows with an honest `truncated`.
- **Portals: filters that silently did nothing.** `unstop --salary garbage`
  parsed to `NaN`, which the filter read as "no bound", so every row was kept and
  the run exited 0; it now rejects with `INVALID_SALARY`, as `naukri` already
  did. `unstop` and `wayup` `--location` fell back to the unfiltered board when the
  filter matched nothing, which misreports the answer as "these are the roles in
  your city"; both now yield nothing.
- **`careers-search`: POST connectors went out with no User-Agent.** `...init` was
  spread after `headers`, so any caller passing `init.headers` - which the ashby,
  salesforce and workday connectors all do - replaced the whole object and dropped
  the identification headers. Also, `--max-pages 0` ("all pages") ran zero
  iterations in the salesforce connector, so that one board returned no rows while
  the other seven behaved normally.
- **CI ran live-network portal tests, contradicting its own policy.** The workflow
  header and `CONTRIBUTING.md` both state CI makes no live portal requests, but
  seven `search.test.ts` files spawn the real CLI through `Bun.spawn`, so `fetch`
  stubbing never applied and a portal outage turned `main` red with no repo
  change. Those blocks now skip unless `APPLYOS_LIVE_TESTS` is set.
- **Two live agent mirrors advertised a removed binary.** The `gemini -p`
  deprecation had been applied only to `.codex/`, so the `.claude/agents/` and
  `.opencode/agent/` copies - the two runtimes that actually auto-load them - kept
  offering a subagent that fails on every invocation. All three are now marked in
  the frontmatter, with a test that keeps them marked together.
- **Two tracked files stored CRLF against `.gitattributes`** (`eol=lf`):
  `careers-search/connectors/enterprise.ts` and `tools/check_framework_version.py`.

- **Item-level hardening (UPGRADES A23).** RemoteOK drops non-string urls
  instead of blind-casting; profile load deep-validates element shapes
  (skills, bullets, education) against the docgen crash vectors, failing
  loud with the contract spelled out. Fetch/table/stripper unification
  formally declined: per-portal retry, layout, and whitespace semantics are
  test-pinned, and a shared module would be shallower and riskier than the
  copies.
- **CI red Windows engine leg (run 62).** Multi-spawn CLI validation suites
  sit at ~4–5s locally, past bun's 5s default test timeout on slow Windows
  runners — same flake class as the portal CLIs: red Windows, green
  elsewhere. `applyos-checks` now runs `bun run test` (the package script
  carries `--timeout 30000`). Also hardened my own `parseIsoDate` test,
  which meant midnight local and shifted dates ahead of UTC — explicit-GMT
  input now, TZ-proof. Engine suite verified green under Pacific/Auckland.
- **CI workflow parse failure (runs 60–61).** The LaTeX cost split used
  `matrix.leg.name` in a job-level `if`, where the `matrix` context is not
  allowed — GitHub rejected the workflow with zero jobs started. Reworked as
  two jobs (`latex-smoke` always, `latex-smoke-bookworm` on schedule +
  dispatch); verified with actionlint. Display names preserved so any
  required-check settings keep matching.
- **Windows engine leg: target-OS path joins.** `platform.ts` resolved
  simulated darwin/linux paths with the host's `join`/`resolve`, failing four
  path tests on Windows runners (pre-existing red on `main`). Resolution now
  picks the path flavour from the actual path shapes, so simulated and
  real-host paths both resolve correctly on every OS.
- **Keyword gaps no longer report boilerplate.** Compensation/legal words
  (`salary`, `stipend`, `bond`, `monthly`, `applies`, `indemnity`, …) were
  listed as missing-keyword gaps in both implementations. Both noise lists now
  cover them; regression assertions added on both sides.
- **`verify_pdf.py --check-ats` phone rule downgraded to a warning.** A
  phone-less profile (phone is optional in validation) produced CVs that
  passed the binary's own ATS check but failed canonical verification on the
  phone number alone. Missing email remains a hard failure.
- **Time-flake tests hardened.** Internshala `parsePostedAgo` bounds captured
  `now` before the parser's own `Date.now()` and flaked on slow runners;
  lower bounds now carry the same 5s slack as the upper bounds. The provider
  deadline test's 150ms wall-clock bound was loosened to 1s (the deadline
  message is the real assertion).

## [1.8.0] - 2026-10-12

### Added

- **Engine `apply --batch` (multi-posting packs).** `applyos apply --batch batch.json`
  (`[{ref, description?}]`) builds one tailored pack per entry sequentially (ATS politeness),
  isolates per-item failures as rows, renders `json|table`, and exits 0 iff at least one pack
  built. 8 offline tests; batch-5 SLO measured at ~1 s offline.
- **Workday detail + first verified Workday seed.** `detailWorkday` (CXS `jobPostingInfo`
  mapping, loud not-found), `detectBoard` workday slug, `apply.ts` wiring, `searchWorkday`
  in the company fan-out, and seed `jiostar/JioStar/102` (226 postings, India roles) —
  all live-verified. Fair-slice `interleave` moved to `@applyos/core` so late boards
  surface in the slice.
- **Generated setup-guide PDF.** `docs/ApplyOS-setup-guide.pdf` (dark premium theme, TOC,
  per-OS instructions) built by tracked `docs/generate_setup_guide.py` (local-only reportlab),
  with pinning tests; tight gitignore negation keeps stray PDFs out.
- **CI on three OSs.** `applyos-checks` and the Python suite (pinned 3.12) now run on
  Ubuntu, Windows, and macOS; new `check_opencode` parity gate, `pdfinfo`/`robots_check`
  allowlists, tracker-csv depth twin, and `profile.json` ignore rule with behavior tests.
- **README hero.** Centered CI/MIT/Bun/Python badges, quick-nav links, canonical repo
  URL, and a refreshed engine section (batch, seeds, 3-OS CI).

- **A separate resume template, alongside the CV.** Removing cover letters had left
  the framework with a single document; the maintainer asked for a resume *and* a CV as
  distinct templates. `cv/resume_example.tex` ships as a hard 1-page resume
  (10pt, skills as one dense line, Projects above Education, no
  Publications / Honors / References sections) next to the existing 2-page
  `cv/main_example.tex`. `/apply` picks between them per run: `--resume`/`--cv` flag,
  then the profile's `Document type:` line, then `cv`. They differ in section set and
  page budget, not in formatting — `05-cv-templates.md` carries the comparison table
  and when to send which. `/setup` records the default; `/add-template` registers the
  two types independently (separate `ACTIVE-TEMPLATE (CV)` / `(Resume)` blocks, so a
  custom CV cannot hijack the resume). CI compiles both on both TeX legs and pins the
  resume's 1-page count exactly, while the CV stays unpinned at 2 because the
  student/fresher stages drop it to 1. New `tests/test_document_types.py` guards the
  contract, mutation-checked against the resume growing a CV-only section, the 1-page
  budget disappearing, and the activation blocks losing their type key.

- **Phase 4 complete (culture & analytics)** — U7 India recruiter culture (7-day
  `/outcome followup` cadence, WhatsApp short-form drafts, referral-first
  `/scrape` Step 4.5 with student alumni/batch-group note); U8 `/upskill` India
  mapping (DSA/fundamentals weight, NPTEL, GeeksforGeeks, CodeChef/Codeforces,
  free-option-per-gap rule); U9 `/gmail-sync` Indian portal patterns
  (shortlisted/next-round advances to interview, viewed-without-decision is
  noise); U10 `/html-report` portal-yield table (per-portal interview rates);
  U15 `salary_data.example.json` LPA seed template (validates clean, zero
  placeholders); D3 remainder — CLAUDE.md slimmed from ~215 to ~70 lines
  (executing guidance lives in the specs; phantom flags explicitly disclaimed).

- **Broken-portal repairs (live-verified)** — `cutshort-search` failed every query
  (`PARSE_EMPTY`): Cutshort serves an empty HTTP-200 shell for slugs outside its
  exact registry, and the CLI derived slugs (`backend-jobs`) that don't exist.
  Queries now resolve through a live-verified alias map (11 slugs, 50 postings
  each), `meta.category` reports the slug actually fetched, and the error names
  the tried URL. `naukri-search` failed silently (empty board, exit 0): its
  query URL 404s, the slug SRP serves a JS shell, and the JSON API is
  recaptcha-gated by IP — it now fails loudly (`SEARCH_FAILED`/`SEARCH_BLOCKED`,
  exit 1) with fallback guidance (`site:naukri.com` WebSearch, `detail` on known
  URLs), so `/scrape` can route around it instead of reporting an empty board.

- **Stage-accurate ranking and cleaner stage maps** — `tools/rank_state.py apply`
  used the experienced-default weights for every stage, so student/fresher
  shortlists were scored on the wrong row. It now takes `--stage` (wired into
  `/rank` Step 4), with the student 30/15/15/40 and fresher 35/20/15/30 rows
  pinned by new tests. The Stage → portal sets map and the fallback query
  examples no longer name dead boards (Cuvette, Instahyre, Hirist), so
  student/fresher/experienced runs stop reporting permanent `skipped (stage)`
  noise and the WebSearch fallback stops querying boards that don't exist.

- **OpenCode is the primary reference runtime** — `opencode.json` ships the
  pre-approved command allowlist for OpenCode (one explicit `bun run .agents/skills/<portal>/cli/src/cli.ts`
  entry per shipped portal CLI — twelve entries mirroring `.claude/settings.json` — plus the `/rank`, `/apply`,
  and salary-lookup Python tools), pinned by a new
  `tests/test_opencode_config.py`. AGENTS.md, README, and SETUP now present
  OpenCode first; Claude Code remains fully supported via `.claude/`.
- **Lean skill folders** — ~350 MB of installed `node_modules` across the twelve
  portal CLIs removed from the working tree (gitignored regenerable artifacts;
  `bun install` recreates them). Each skill folder is now source-only:
  `SKILL.md` + `url-reference.md` + `cli/` source, tests, and manifests.

- **ApplyOS own-repo refactor** — the upstream-sync machinery is gone
  (`tools/check_upstream_updates.py`, `tools/upstream_triage.py`,
  `.github/workflows/upstream-watch.yml`, `.github/upstream-wontport.txt`, and their
  tests deleted; SETUP section 8, README, CONTRIBUTING, CHANGELOG intro, and CI
  comments rewritten as standalone). CI's template-only gates
  (placeholder-integrity, stock PDF structure, framework-version guard) now target
  this repository instead of the original project. The MIT derivation credit in
  NOTICE, LICENSE, and the README acknowledgements is unchanged — it is the
  legal shield, not coupling.
- **source-command mirrors are thin pointers** — `.agents/skills/source-command-expand`
  and `source-command-html-report` embedded full workflow copies that had already
  drifted (a `.Codex/` path that exists nowhere, a "Generated by Codex" footer
  diverging from canonical). Both are now thin pointers to their `.claude/commands/`
  specs, and `tests/test_runtime_adapters.py` pins the invariant so Codex CLI and
  Antigravity keep working off the same single source of truth as every other runtime.
- **README mascot ships with the repo** — the header referenced an `assets/mascot/`
  gif that was never committed (red `test_readme_assets`). It now points at a
  checked-in ApplyOS mark (`assets/mascot/applyos-mascot.svg`).

- **Careers-search accuracy & yield hardening** — full-registry live accuracy sweep (18
  boards): every returned row across all 17 live boards carries a non-empty date and
  location, and per-board fetch totals match the boards' own reported totals. Yield gaps
  fixed so "all possible applications" is real: `--limit 0` emits every matched posting
  (the default 20 was a silent display cap over e.g. 879 fetched Databricks postings);
  `meta.truncated` plus per-board notes now name any cut short by `--max-pages` (page-size
  aware per connector) or by the display cap; `--max-pages 0` fetches until a board is
  exhausted (bounded, with 300 ms politeness pacing now also between pages inside every
  paginating connector — mega-boards legitimately take minutes); regional Greenhouse
  boards (`job-boards.eu.greenhouse.io`, e.g. Groww) and amazon `/en/jobs/` URLs now
  detect, fixing a real `/apply`-handoff `AMBIGUOUS_TARGET` failure verified live;
  `--board eightfold` accepted by flag validation. 32 bun tests green.

- **Careers-search seed expansion + C11/C12 verdicts (C10/C11/C12/C13, REFACTOR_PLAN Phase 2)** —
  nine company boards added to `careers-search` and live-verified (2026-10-01): Paytm, Meesho,
  Zeta and Nium on Lever (25/24/11/20 postings), plus Okta, Coinbase, Twilio, MongoDB and
  Coursera on Greenhouse — the global set chosen because each carries active India locations
  (Okta alone has 108 India roles). Registry guard tests (`cli/tests/registry.test.ts`) pin
  row uniqueness, connector coverage, the region/category vocabulary, and the declined
  companies (Goldman Sachs, JPMorgan, Google, Microsoft, Ashby) as unseeded. The Eightfold
  connector ships as code (search + detail + URL detection) but stays unseeded: the flagship
  India-GCC tenant `goldmansachs.eightfold.ai` has no public DNS A records. JPMorgan's Oracle
  ORC is declined (CX 503, careers API 301s into AEM HTML). `/apply` Step 0 now routes any
  supported company-careers URL through `careers-search discover` + `detail` (full JD from
  the employer's own JSON API) before falling back to WebFetch — C13 done.

- **`cutshort-search` portal skill (U4/P2, REFACTOR_PLAN Phase 2)** — searches
  [Cutshort](https://cutshort.io), the AI-matched Indian startup job board (strong
  fresher-to-3yr band, Bengaluru/Pune/remote-heavy). Reads the public server-rendered
  listing pages' embedded `__NEXT_DATA__` payload — no API keys, no browser emulation,
  no bot-detection evasion; honest UA, one category page (~50 postings) per run,
  backoff on 429/5xx. `search` (category slug or query-derived slug, client-side
  query/location/remote/jobage filters) + `detail` (full description) under the standard
  portal-skill contract; 22 offline tests against real captured page fixtures; parsing
  anchors documented in the skill's `url-reference.md` for the health check. Allowlist
  entries paired in `settings.json` and `security_guards.py`. Stage relevance:
  fresher/experienced (the new stage engine routes it there automatically).
  Live-verified 2026-10-01 (search + detail against real postings).

- **Phase-2 portal research recorded** — Cuvette (P1), Instahyre (P3) and Hirist (P4)
  are declined with evidence in `docs/REFACTOR_PLAN.md` (Cuvette's domain now serves an
  unrelated product and its listing route 404s to plain HTTP clients; Instahyre answers
  403 to non-browser clients and is login-curated by design; Hirist was re-probed on
  2026-10-01 after its Next.js rebuild — the SSR payload ships an empty `jobfeed` with
  `isLoading: true`, the client feed API is not discoverable, `job-static.hirist.com`
  answers 403, and the store carries a captcha/bot-detection scaffold). The stage portal
  map already handles absent portals — `/scrape` Step 0.5 reports them `skipped (stage)`.

- **Phase-3 document guidance for India (U6 + U12)** — `05-cv-templates.md` gains the
  students-and-freshers section (Projects as the score-carrying section with mandatory
  evidence links, hackathon/hiring-challenge placements as Experience-adjacent entries,
  CGPA-included-when-it-helps rule, fresher profile-statement shape), a dedicated
  stage-conditional section ordering (Projects above Education, which differentiates
  least), the 1-page target for `student`/`fresher` CVs (2 pages otherwise — `/apply`
  Step 5b's page checklist follows the stage), and the Indian-format conventions block
  (`+91 XXXXX XXXXX` phone, `City, State` address without street/PIN, DD/MM/YYYY for
  human-read dates while `\cventry` dates keep the ATS-safe ASCII-hyphen form, CTC
  figures never on the CV). `06-cover-letter-templates.md` gains the fresher evidence
  guidance (metric-bearing project bullets, named challenges only, no over-apologizing)
  and the `+91` formatting guidance; `cv/main_example.tex` carries the same contact
  conventions. `framework_version` bumped to 1.4.5 (05) and 1.0.3 (06).

- **Stage-aware search engine (U3, REFACTOR_PLAN Phase 1)** — the framework now adapts to
  the candidate's stage. `search-queries.md`'s Stage Profile (`stage: ask` by default) gains
  a real reader: `/scrape` Step 0.5 reads the stage, asks the user once when unset, saves
  the answer back, honors a `--stage` CLI override, and runs only that stage's portal set —
  reporting everything else as `skipped (stage)` (including stage portals that are planned
  but not installed). `/rank` gains `--stage` and a per-stage weight table (student
  30/15/15/40 with projects-and-coursework-as-experience instruction; fresher 35/20/15/30;
  experienced unchanged; remote-global adds the Timezone-Overlap gate). `04-job-evaluation.md`
  gains the stage-conditional gates: Stipend Gate (student), Batch Gate (student/fresher),
  Bond Gate (all India stages — flag, never auto-fail), Notice-Period Gate scoped to
  `experienced`, CTC Gate (fresher/experienced), and Timezone-Overlap Gate (remote-global);
  `framework_version` bumped 1.2.8 → 1.3.0. `/setup` Section 9 asks the Stage question first,
  writes the Stage Profile, and its `search-queries.md` generation step no longer references
  placeholder tokens that the working defaults replaced. Spec guards in
  `tests/test_stage_engine.py` (21 tests) pin the whole contract.

- **Cline and ZCode support** — `.clinerules/applyos.md` carries Cline's always-on
  project rules, and `.clinerules/workflows/*.md` (14 files) are thin workflow adapters like
  the OpenCode and Gemini ones; ZCode auto-loads `AGENTS.md` and natively discovers the
  `.agents/skills/` skill set, so both runtimes are documented in the AGENTS.md and README
  runtime maps. `tests/test_runtime_adapters.py` now enforces adapter parity across all three
  adapter runtimes (OpenCode, Gemini CLI, Cline).

- **NOTICE file** — records the project's derivation from the original ai-job-search
  framework (Mads Lorentzen, MIT) and the CLI-skills lineage, so attribution survives
  independently of the LICENSE text.

- **Runtime-agnostic adapter layer** — the framework now runs under any AI coding agent, not
  just Claude Code. `AGENTS.md` is expanded into the universal entry point: a runtime loading
  map (Claude Code, OpenCode, Codex CLI, Gemini CLI, Google Antigravity, Cursor, FreeBuff &
  others), a slash-command routing table mapping every workflow to its canonical spec, and
  per-runtime permission guidance (`.claude/settings.json` is Claude Code-specific; other
  runtimes must gate the same portal CLIs themselves). Thin adapters ship for the runtimes with
  native command systems: `.opencode/command/*.md` (14 commands + a `gemini-research-expert`
  subagent mirror), `.gemini/commands/*.toml` (14 commands), `GEMINI.md` (context → AGENTS.md),
  and `.cursor/rules/applyos.mdc`. Adapters are pointers, not copies — the exact failure
  mode that rotted the earlier embedded Codex wrappers. `tests/test_runtime_adapters.py` pins
  the parity invariant (every spec has adapters, every adapter references an existing spec,
  routing table coverage, argument passthrough).

- **GEMINI.md** — Gemini CLI project context, pointing at AGENTS.md so its sessions get the
  same routing and safety rules.

- **Standalone-repo governance pass** — the remaining upstream-fork framing is gone:
  `CONTRIBUTING.md` rewritten for this edition (the narrow-scope, empirical-review, and
  credit norms kept; upstream issue links and maintainer-specific policies dropped);
  `SETUP.md` section 2 is clone-based with the private-repository warning and section 8
  reframed as *optional* upstream tracking via the sync tools; the issue and PR templates
  warn about personal data instead of upstream's PR base; the upstream author's
  `FUNDING.yml` is removed (it routed donations away from this repo's lineage);
  `upstream-watch.yml`'s weekly cron is manual-dispatch until an `upstream` remote exists;
  `SECURITY.md` uses a repo-relative advisory link; and `docs/PROJECT_STATUS.md` no longer
  leaks the original author's local filesystem path.

- **Two structural drift guards from the refactor plan** — `tests/test_allowlist_pairing.py`
  (item U5) enforces in both directions that every shipped portal CLI is pre-approved in
  `settings.json`, mirrored in `security_guards.py`'s allowlist, declared in its own
  SKILL.md, and that no allowlist entry points at a CLI that does not exist;
  `tests/test_skill_mirrors.py` pins the `.claude/skills` ↔ `.agents/skills` mirrors as
  byte-identical trees, so the hand-synced copies can no longer drift silently.

- **`careers-search` portal skill** - a new job-search CLI that queries **companies' own career
  portals directly** instead of aggregators: amazon.jobs' public search API (verified live), plus
  generic connectors for the Greenhouse, Lever, SmartRecruiters, and Workday CXS public board APIs
  and Salesforce's Phenom endpoint (unverified, errors loudly). Ships a probe-verified company seed
  registry (Amazon India/global, Groww, CRED, Freshworks, Stripe, Figma, Airbnb, Databricks), a
  careers-URL detector (`discover`), `search`/`detail`/`companies` commands under the standard
  portal-skill contract, and 22 offline tests. A company is added with one line in
  `companies.ts`; detail works on any posting URL of a supported board even for unseeded
  companies. Design, verified endpoints, and the evaluated-and-declined list (Google, Microsoft,
  Ashby) are documented in `docs/COMPANY_PORTAL_SCRAPER.md`.

- **India + remote refactor plan and status docs** (`docs/REFACTOR_PLAN.md`, superseding the
  roadmap sections of `docs/PROJECT_STATUS.md`) - full audit of the fork: 15 upgrade items and 7
  degrade items covering the stage-aware search engine (student/fresher/experienced/remote-global),
  new India portal skills (Cuvette, Cutshort, Instahyre, Hirist), document variants, and honest
  bookkeeping of what is verified versus aspirational.

### Changed

- **Professional restructure: the tree now separates what you provide from what the
  framework generates.** `documents/` becomes `input/` (the place you put your resume,
  LinkedIn export, diplomas, references, and postings — its README is a START-HERE
  guide). A new `output/` groups everything generated: `output/cv/` (tailored CV/resume
  .tex + PDFs), `output/applications/` (per-application archives, moved out of
  `documents/applications/`), `output/research/` (company cache + search-result notes,
  renamed from `company_research/`), and `output/reports/` (html-report dashboards and
  upskill reports — the empty root `upskill/` shell is gone). Pipeline state consolidates
  in `workspace/` (`seen_jobs.json` from `job_scraper/`, `job_search_tracker.csv` from the
  repo root, `gmail_sync/`). The stock LaTeX pair moves from `cv/` to `templates/cv-stock/`
  (CI compiles from there), leaving `templates/` as the single home for stock + custom
  templates. New `PROJECT_MAP.md` is the labeled map of every folder — agent/runtime
  folders (`.claude/`, `.agents/`, and the other fixed-name adapters), input, output,
  workspace, internals — with a who-writes-where table per command; README's tree section
  carries the short version. Contract updates travel with the moves: `.gitignore` rules,
  `tools/security_guards.py` REQUIRED_IGNORE_RULES + negation allowlist, `rank_state.py`
  state/tracker paths, CI's LaTeX-smoke and placeholder checks, and every command/skill
  spec plus their tests. `input/` and `output/` remain personal (gitignored, CI-guarded);
  shareable search-result notes moved to `docs/examples/`. 456 tests, 12 bun suites, 12
  typechecks, linters, framework-version and mirror checks all green.

- **Global-ready: every market-specific behavior now hangs off a `market:` axis, with the
  India edition as the shipped default and English-only everywhere.** The Stage Profile
  gains `market: ask` (india | us | uk | eu | other); `/scrape` Step 0.5 asks for it once
  and saves it like the stage, and the portal-set table is now Market × Stage — `global`
  rows route to linkedin, wellfound, careers-search and freehire (wayup for US after
  flipping its `enabled:` line), while the `india` rows keep today's sets byte-for-byte in
  effect. `04-job-evaluation.md` scopes the Stipend and Bond gates and the renamed
  Compensation Gate (was CTC Gate — CTC is an India convention) to `market: india` with
  local-currency rules for other markets; `/rank`'s scoring rubric reads location
  constraints from the Stage Profile instead of a hardcoded India list and splits its
  nuances block into market-neutral, India-only, and other-market guidance. The
  Indian-format conventions in `05-cv-templates.md` gain explicit other-market rules
  (own `+<CC>` phone grouping — the ATS checker accepts any prefix, correcting the docs'
  `+91`-only claim — address form, and human-readable date order); `/setup` asks the
  market question first, gates its India-context interview questions on it, and points
  each market at its salary-data template; `/reset` restores `market: ask`; upskill's
  India resource mapping keys off the field; gmail-sync gains global-ATS shortlist rows;
  the referral rationale and WhatsApp channel notes are market-scoped; README documents
  the global-user path; the last English-only loophole closes (`/add-portal` no longer
  sanctions non-English trigger phrases in generated SKILL.md frontmatter). QA method:
  two parallel audits (English-only residue; India-as-default) + fixes, verified live
  against the 456-test suite, 12 bun suites, 12 typechecks, linters, mirrors.

- **Framework-wide spec-consistency sweep (code-review pass, two parallel audits + fix).**
  Every leftover of the removed multilanguage support is gone from live specs: rank.md's
  Step 4 persistence schema and Step 5 presentation rules no longer reference a
  `language_gate: FLAG` that can't occur, /setup no longer extracts or asks for languages
  (cv/ extraction, follow-up questions, profile generation), /reset's blank templates now
  carry the Working Language block and 02's real section set so a reset can't un-pin the
  English-only policy, and the search-queries restore block matches the shipped file (five
  real tiers, no phantom placeholders, no translated queries). Broken cross-references
  fixed: apply.md's verification checklist is inlined instead of pointing at a CLAUDE.md
  section that doesn't exist, the deleted 06-cover-letter file's last references are gone
  (/add-template, README tree, setup's "seven skill files" -> six), "Step 3b" anchors now
  point at the real Step 3, behavioral-profile section names match the shipped 02, the
  Hirist roadmap line matches its declined-with-evidence verdict, and README now counts
  twelve portal skills with the cutshort row it was missing. Unstop SKILL.md gains an
  Output contract section; linkedin's documents the posted date and isActive fields.
  Portal versions bumped: internshala 1.3.0, unstop 1.3.0, remoteok 1.2.0, linkedin 1.2.0,
  freehire/wellfound/naukri 1.1.1, careers 1.0.2.

- **Dead code removed** (review-flagged, verified unreferenced): linkedin's unused
  `idFromUrl`, freehire's unused `renderPlain`, careers-search's post-loop dead board
  reassignment plus the never-set `NormalizedJob.applyUrl` and `Connector` `signal`
  fields, and cutshort's unused imports/re-export lines.

- **Audit-doc health refresh + roadmap drift fixes.** `bun install` in every portal
  CLI's `cli/` (devDeps were declared but never installed) resolves the long-standing
  "`tsc --noEmit` fails on missing bun-types" env issue: all 12 CLIs now typecheck
  clean under `strict` (no code changes needed - recorded in `docs/ENGLISH_ONLY_AUDIT.md`'s
  2026-10-05 health check). `docs/REFACTOR_PLAN.md` gains a closed-record banner and
  its audit finding #1 ("8 India-critical CLIs missing from the allowlist - blocker")
  is annotated as resolved by D1, so the gap list can no longer be mistaken for open
  work.

- **Multilanguage support removed; the framework is pinned to English only.** The
  candidate Languages table and its FAIL/FLAG/PASS proficiency comparison are gone:
  `04-job-evaluation.md`'s Language Gate is now binary (a posting whose job-condition
  working language is not English fails; postings merely written in another language
  pass), `search-queries.md` writes every query category in English with no translation
  rule, `01-candidate-profile.md` records English as the fixed working language,
  `/scrape`'s language override and `/rank`'s language veto keep their field names and
  persistence but lose the FLAG branch (`language_gate: "PASS" | "FAIL"`), and `/setup`
  no longer extracts or asks for working languages. Documents were already English-only
  (`03-writing-style.md`); test_rank_command pins the binary verdict set. Mirrored to
  `.agents/skills/`.

- **Student stage now sweeps six portals, and search accuracy notes are written down.**
  The `student` row of the stage map in `job-scraper/search-queries.md` adds
  `cutshort-search` (its `-q "internship"` category mapping makes it a real internship
  board; pair with `--jobage 30` — its internship rows skew sales/marketing and stale).
  A verified-live notes block records what each board is actually good for: LinkedIn
  yields the big-brand Hyderabad internships (EA, Qualcomm) that no India board carries,
  Internshala's `-l <city>` filter is location-driven and must be run pan-India, Unstop
  cards now carry `employmentType`/`workplaceType` (part_time/wfh) so remote and
  part-time internships filter without a detail fetch, and Naukri stays CLI-blocked
  (bot-gated by design — use the WebSearch fallback). Skill versions bumped
  (internshala 1.2.0, unstop 1.2.0, careers 1.0.1). Mirrored to `.agents/skills/job-scraper/`.

- **Project renamed to ApplyOS** - the name matches the work: an agent-run operating layer
  over the whole search lifecycle (portal CLIs, stage engine, drafter-reviewer drafting,
  state engine, CI guards, runtime adapters), not a single-purpose tool. Every
  self-reference now reads ApplyOS: the LICENSE grant (Copyright (c) 2026 ApplyOS
  contributors, enforced by its guard test), NOTICE's self-description, the README title
  and tagline ("The operating system for your job search"), AGENTS.md/CLAUDE.md/SETUP/
  CONTRIBUTING/docs headers, the /setup and /add-template command texts, the html-report
  footer token, the Cursor/Cline rule files (renamed `applyos.mdc` / `applyos.md`), and
  the portal CLIs' honest User-Agent. Upstream lineage references
  (`MadsLorentzen/ai-job-search`) are kept factually intact.

- **Relicensed as a contributor-owned MIT project** — `LICENSE` now carries a single fresh
  grant, Copyright (c) 2026 ApplyOS contributors, with no individual copyright lines.
  Because this edition derives from the upstream framework, the upstream attribution this
  removes from the license text is preserved in the new [NOTICE](NOTICE) file and the README
  acknowledgements. The README license section and CONTRIBUTING attribution were updated to
  match.

- **AGENTS.md framework_version bumped 1.0.0 → 1.1.0** for the expanded universal-hub content.

- **`search-queries.md` is no longer all placeholders** - the scraper's search config ships with a
  working India + remote default: a Stage Profile block (with stage-to-portal-set mapping, ready
  for the stage-aware engine), five real query categories (software engineering, internships and
  fresher roles, data/AI, global remote, company career pages), and the India location taxonomy
  (Tier-1 metros, Tier-2 hubs, pan-India remote, global remote). `/setup --section search`
  still personalizes it.

- **README and SETUP install steps discover portal skills automatically** - the hardcoded
  `for tool in internshala-search ...` lists (which had already drifted: `naukri-search` was
  missing) are replaced by a loop over `.agents/skills/*-search/cli`, so adding a portal no longer
  requires touching the docs.

- **`CLAUDE.md` phantom-features section removed** - documented-but-nonexistent commands
  (`/skill-create`, `/skill-update`, `/skill-test`, `/debug search|latex|ats`, saved search
  profiles, `--insights`, `--market-trends`) made the agent hallucinate capabilities; real
  feature ideas now live in `docs/REFACTOR_PLAN.md` as tracked items.

- **`docs/PROJECT_STATUS.md` re-audited** - its unverified claims ("387 tests passed" against a
  local path, tasks 2.1-2.5 as pending work) are replaced with an honest status snapshot and a
  pointer to `docs/REFACTOR_PLAN.md`.

### Security

- **Permission allowlist paired with the shipped portal set** - the eight India/remote portal CLIs
  (`naukri-search`, `internshala-search`, `unstop-search`, `wellfound-search`, `wayup-search`,
  `remoteok-search`, `remotive-search`, `weworkremotely-search`) were missing from
  `.claude/settings.json`'s pre-approved list (a leftover from the upstream Danish portals this
  fork does not ship), so `/scrape` hit permission prompts or skipped them silently. They are now
  allowlisted, the four dead Danish entries are removed, `tools/security_guards.py`'s allowlist is
  updated in the same diff, and `careers-search` is added to both files at introduction - keeping
  the one-entry-per-shipped-CLI review invariant.

- **Naukri session/cookie pass-through declined** (`docs/PROJECT_STATUS.md` Task 2.1, marked
  won't-do) - a `--cookie-file` flag would move credential handling into a pre-approved CLI,
  against the repo's supply-chain posture. The portal health check plus LinkedIn/freehire cover
  the gap if Naukri's anti-bot hardens.

### Removed

- **Cover letters, removed from the framework entirely (breaking change).** `/apply`
  produced two artifacts and now produces one: a tailored CV (plus optional portal
  free-text fields via `08-application-forms.md`). Deleted `06-cover-letter-templates.md`,
  the whole `cover_letters/` tree (`cover.cls` plus bundled Lato/Raleway), the xelatex CI
  leg, the cover-letter type in `/add-template`, and the cover-letter steps in `/setup`,
  `/reset`, `/outcome`, `/interview`, and the `job-application-assistant` skill. The
  cover-letter-only sections of `03-writing-style.md` went with them.
  Two things are **deliberately kept**, because removing them would destroy user data:
  the tracker's `cover_letter_file` column (the CSV is positional, so dropping it would
  shift every later value in every existing tracker) and the Notion "Cover letter"
  property (it lives in the user's own database). Both now stay empty, and
  `/outcome` still reads an archived `cover_letter.tex` when one is present from a
  pre-removal application.

- **Bilingual document rendering, declined and closed.** Documents are English-only
  whatever language the posting is in; `/apply` reports non-English posting keywords
  as synonym-only rather than translating the CV. TeX Live ships no Indic fonts, so a
  working bilingual template would have required committing font binaries, and a
  mixed-script text layer degrades the ATS extraction `tools/verify_pdf.py --check-ats`
  exists to protect. Fonts are now fixed to a professional sans-serif (moderncv
  `sans` → Latin Modern Sans), stated in `05-cv-templates.md`; the old
  profile-level `CV language:` override is gone from `/setup` and `/apply`.

### Fixed

- **Coverage leftovers (UPGRADES A19).** detectBoard edge pins, exact-600
  pitch assertion, mid-batch fetch-failure row isolation. Engine suite → 158.

- **Date deduplication and frozen lockfile (UPGRADES A18).** The three
  identical ISO date parsers merged into core `parseIsoDate` (seconds-epoch,
  strict-shape, and relative-date specialists kept with reasons);
  `applyos-checks` uses `bun install --frozen-lockfile`. Engine suite → 156.

- **Toolchain majors (UPGRADES A17).** TypeScript → 5.9.3 exact (engine) /
  ^5.9.3 (portal CLIs) — 5.9.3 verified latest 5.x, 7.0.2 stays out as a
  major; bun runtime 1.4.2 → 1.4.3 (pins, badge, README, setup-guide + PDF).
  Engine lock diff reviewed. All 12 portal + 6 engine typechecks clean,
  engine suite green.

- **Coverage, salary-test split, cheaper CI (UPGRADES A17).** Portal truncation
  contracts, batchGate window edges, keywordGaps pins, table-escaping golden;
  `test_salary_lookup.py` split into lookup + match files (64 tests preserved);
  `latex-smoke` bookworm leg weekly/nightly only (push/PR keeps
  texlive-latest). Engine suite → 154.

- **Registry validation and type-pin unification (UPGRADES A16).** `parseRegistry`
  throws on unknown board/category/region instead of creating silent dead
  entries; `@types/bun` → 1.4.2 and `bun-types` → ^1.4.2 across all 18
  manifests (engine lock diff reviewed — pins only). Engine suite → 148, all
  12 portal + 6 engine typechecks clean. TypeScript and bun runtime bumps left
  for their maintainer decisions (D2/D3).

- **Test-glob and CLI consistency sweep (UPGRADES B13/B15/B16/B14).** All 12
  portal tsconfigs include `tests/**/*` (3 latent errors found and fixed);
  `writeError` signatures unified; WWR category sweep concurrent and
  order-preserving; core `stages`/`guards`/`format` test files plus cutshort
  offline `runSearch` tests; CI `cli-checks` uses `bun run test` so the
  per-CLI 30s timeout applies; `Quick examples` in 4 command specs.
  Engine suite 137 → 146, all 12 portal typechecks clean.

- **`JobPosting.location` is nullable end to end (UPGRADES B2).** Mappers yield
  `null` instead of `"Unknown"`/`"Remote"`/`"India"`; formatters display
  `"unspecified"`; `locationGate` FAILs unstated locations with the reason
  spelled out; remote-global no longer admits them. Strict `tsc` clean,
  engine suite 133 → 137.

- **Engine flag validation and fetch hardening (UPGRADES P0/P1 batch).** `--type`
  rejects outside `jobs|internships|all` (`bad-type`) and `--stage` is now
  validated in `apply`/`apply --batch` (`bad-stage`); amazon `detail` throws
  not-found instead of returning another posting; CLI arg plumbing and
  stage/internship filters extracted to `@applyos/core` (`cli-args`, `stages`);
  envelope arrays via core `pickArray` at all 9 fetch sites; robots fail-open
  reason corrected to `"unknown"`; opt-in `maxRows`/`deadlineMs` fan-out
  budgets; deterministic workday dates. Engine suite 116 → 133, typechecks ×6.

- **CI's `actions/cache` pin pointed at a nonexistent commit.** Every job using the
  cache step (`applyos-checks` on all three OSs plus all twelve `cli-checks`) died
  instantly at "Set up job" with `unable to find version 8b402aa...`, so `main`
  was red on all Bun legs while Python/lint/guards stayed green. Re-pinned to the
  verified `actions/cache` v4.3.0 commit.

- **Six portal CLIs accepted `--experience`/`--salary`/`--jobage` flags that silently
  did nothing.** The flags were parsed, HELP-documented, and SKILL.md-advertised, then
  dropped when building the SearchOpts - every run exited 0 with the flags ignored.
  Fixed per portal by data availability: internshala now honors `--jobage` (its only
  real freshness control) and dropped the two never-implemented flags; freehire,
  wellfound and linkedin wired `--experience`/`--salary` into their existing (previously
  unreachable) server filters; remoteok wired `--salary` and dropped `--experience`
  along with its `return true` stub; unstop wired `--salary`/`--jobage` and dropped
  `--experience` with its stub; freehire's detail command no longer accepts a
  `--description-format` flag it never read.

- **Three freshness/compensation filters were no-ops on relative dates.** naukri,
  internshala and unstop cards date as relative text ("30+ Days Ago", "3 days ago");
  `new Date()` parses none of that, so the jobage filters silently passed everything
  while the catch blocks claimed otherwise (`new Date` never throws - the guards were
  dead). All three now parse the relative labels explicitly (`parsePostedAgo`) and keep
  cards whose age is genuinely unknown; unit-tested.

- **Unstop's salary-range filter was inverted.** `(!isNaN(min) || x >= min)` short-
  circuits to true whenever a bound was set, so `--salary "4-8"` filtered nothing; the
  bounds now apply only when present.

- **LinkedIn detail responses carried no posted date.** `parseJobDetail` hardcoded
  `date: null`; the live guest page renders the main job header's posted date as the
  first `<time datetime="...">` in document order (the similar-jobs rail reuses the
  same markup after the description - verified against live pages, 2026-10-05). The
  parser now takes that first element; fixture-tested for both the main-header hit
  and a page with no time element. `/rank`'s stored-deadline freshness sweep and
  `/apply`'s posting-freshness checks get real dates without re-searching.

- **Internshala detail parsing was silently dropping or corrupting three fields.** Live
  markup (verified 2026-10-05) no longer matches the selectors: (1) perks moved from a
  `perks_container` class to a plain container under a `perks_heading` marker, so every
  detail returned `perks: []`; (2) skills were extracted by splitting on every
  `round_tabs` span on the page, leaking perk strings ("Certificate", "Letter of
  recommendation") into `skills` — and the perk matcher's `clean(fullMatch)` left
  `class="round_tabs">` garbage in the output because the match has no opening `<`;
  (3) `who_can_apply` is now a secondary class token on a text-container div, so the
  literal `class="who_can_apply"` prefix never matched and the field was always null,
  and "Number of openings" moved to a heading + text-container shape. All four
  re-anchored to the live structure (old shapes kept as fallbacks) and pinned by a
  fixture-based `parseJobDetail` unit test. Verified live on a real posting: skills
  10 entries, perks 3 entries, who-can-apply and openings populated.

- **Internshala searches no longer return keyword-irrelevant rows.** The combined
  keyword+city URL (`/internships/<q>-internships-in-<city>/`) falls back to a city
  listing page server-side, so `-q "web development" -l "Hyderabad"` returned Marketing
  & Sales and Business Development roles. The CLI now applies a client-side
  query-relevance filter (`filterByQuery`, new in `internshala-search/cli/src/helpers.ts`):
  every query word must match the title or company on a stem basis (one token extending
  another, e.g. intern↔internship, or a shared >= 7-char stem, e.g. developer↔development;
  `c++` stays one token, internship never matches international). Hard filter — an empty
  result is more truthful than an unrelated city page. Unit-tested in `tests/search.test.ts`.

- **Company-portal student stage no longer leaks full-time roles.** `careers-search`'s
  `isInternship()` matched the word "intern" against title *plus description*, so a
  full-time "SDE II" whose description mentioned the internship program passed the
  `--stage student` internship filter. It now matches the title only. Regression-tested;
  the test fixture's hardcoded "recent" dates were also made relative to now (they rot
  as the calendar advances — 2026-09-28 became older than the 7-day jobage window).

- **The stock resume taught an incomplete one-pager.** It shipped with 2 experience
  roles, 2 projects and 1 education entry, filling 61% of the page and omitting the
  slot students are actually screened on (an internship) plus Certifications entirely.
  It now ships 3 experience slots (2 roles + 1 internship), 3 projects and a
  Certifications section, compiling to 1 page at ~77% fill.

  It is deliberately **not** a full page. A placeholder is one line where a real
  achievement is one to two, so a template filled to the brim overflows to 2 pages the
  moment the user types their own text — silently breaking the hard 1-page budget.
  `05-cv-templates.md` now states the ~80% fill target and the rule for fitting more
  (delete a slot, never shrink the type or the geometry scale).

- **`test_resume_is_genuinely_shorter_than_the_cv` measured the wrong thing.** It
  compared source bytes, which stopped tracking its own intent once the one-pager was
  filled out: a resume's LaTeX is denser per rendered line than a CV's, so the resume's
  source grew past the CV's while the document was still 5 sections against 7 and 1 page
  against 2. It now compares section counts, which is what "the resume is the tighter
  document" actually means; both failure modes are mutation-checked.

- **The resume path was never wired into the readers of a submitted document.**
  `/apply` writes a resume to `cv/resume_<company>_<role>.tex`, but `/outcome`'s
  archive step fell back to `cv/main_<company>*.tex` only and `/interview`'s
  context fallback did the same — so a resume-based application would silently
  archive no draft and build its prep pack without the document the interviewer
  actually read. Both now check both globs.
- **`/scrape` → the application skill could not produce a resume at all.** Step 2 of
  `job-application-assistant` was CV-only and hardcoded `cv/main_<company>_<role>.tex`;
  it now resolves the document type the same way `/apply` does (that is the path
  `/scrape` Step 5 routes into, so it gets no `/apply` prompt to fall back on).
- **`/setup` personalised only the CV**, leaving `cv/resume_example.tex` full of
  `[First]`/`[Last]` placeholders — the exact failure the step exists to prevent.
  Substep 8 now covers both templates, and `/reset`'s privacy note names both.
- **The resume shipped with a cramped text block, on a wrong assumption.** It was set
  to `geometry scale=0.62` believing a lower scale shrinks the type. It does not —
  the size comes from the documentclass font; `scale` sets the text-block *width*.
  Measured: 0.62 gives a 379pt measure, 0.80 gives 486pt, and the document is one page
  either way. The tighter setting bought no pages and cost readability, so the resume
  now uses the CV's 0.80 at 10pt. `tests/test_document_types.py` guards it.
- `05-cv-templates.md`'s header block still hardcoded the CV output path and a
  2-pages-only expectation, contradicting the resume table in the same file; the
  `/apply` Poppler fallback still pointed at the CV stem; `documents/README.md`
  described a single master document.

- **Legacy roadmap reconciled with what shipped** — `docs/PROJECT_STATUS.md`'s five
  unchecked Phase-2 boxes advertised phantom work. 2.1 (Naukri cookie
  pass-through) marked declined per D6; 2.2 (`--india-all`) marked superseded by
  `/scrape`'s auto-discovered portal fan-out plus the stage engine; 2.3
  (AmbitionBox/Glassdoor adapter) marked resolved via U15's seed template plus a
  research workflow instead of a ToS-risky scraper; 2.5 (WhatsApp follow-ups)
  marked done via U7. 2.4 (bilingual rendering) is the single genuinely open box,
  annotated with the language-pair decision it needs before it is worth building.
  `REFACTOR_PLAN.md`'s stale status header and its U12 entry (which still claimed
  the `[YOUR_PHONE]` contract) corrected to match.

- **`cv/main_example.tex` no longer fails to compile.** The contact block shipped
  `\phone[mobile]{[YOUR_PHONE]}`; LaTeX reads the bare `_` as a subscript and dies
  with `Missing $ inserted` while expanding `\makecvtitle`, so `lualatex
  -halt-on-error` wrote no PDF at all — `/apply` produced nothing and the error
  read like a broken TeX install. CI stayed green because its Debian leg pins
  TeX Live 2022, which tolerates it; TeX Live 2026 does not. The phone placeholder
  is now underscore-free (`+91 XXXXX XXXXX`), matching both the shipped
  cover-letter example and `05-cv-templates.md`'s own documented Indian-format
  convention, and satisfying the ATS checker's `+91` expectation. `05`/`06` guides,
  `/setup` and `/reset` were updated to the same token so the instructions,
  templates, and tests cannot drift apart again.
  `tests/test_latex_guidance.py` gains a guard over the shipped examples'
  contact fields (verified to fail on the reintroduced bug).

- **`careers-search` self-description matched to the code** - the skill text said "Nine
  connectors" while its own status table listed six and the registry ships seven
  (amazon, salesforce, greenhouse, lever, ashby, smartrecruiters, workday); the table now carries
  all seven (including Ashby's retained-but-401 connector), and `cli/package.json`'s description
  no longer names Google/Microsoft boards that were evaluated and declined.

- **`url-reference.md` added for `naukri-search` and `careers-search`** - the portal-skill
  contract (and `/scrape`'s health-check output) cites each skill's `url-reference.md` as the
  parsing anchor, but these two skills shipped without one. Both now document their endpoints,
  response shapes, field mappings, and (for Naukri) the `__NEXT_DATA__`/job-tuple HTML anchors.

## [1.7.1] - 2026-09-06

### Added

- **CHANGELOG structure guard** (`tests/test_changelog_structure.py`) - every PR edits this one
  shared file by hand near the same line, and nothing checked the result: a second `### Fixed`
  heading landed directly under `[Unreleased]`, above `### Added`, on #425 and was fixed by hand
  at merge time. The `[Unreleased]` section is now checked on every PR for duplicate headings,
  headings outside the Keep a Changelog set, entries above any heading, and leftover conflict
  markers. Released sections are history and are not inspected.

- **`/rank` now consumes the `posted_date` #391 persists** (#390, the deferred second
  half) - Step 3 gains a staleness flag: a posting whose stored `posted_date` is more
  than 30 days old at rank time carries a visible ⚠ marker with its age spelled out
  alongside the score ("⚠ posted 2024-05-13, 27 months ago"), the same FLAG treatment as
  location and language - in the ranking, for the user to judge, never an exclusion (the
  #390 posting was 27 months old *and still live*; age is a signal, not a veto, and a
  future stored `deadline` outranks it). Costs no fetch: age is re-derived each run from
  the stored value and never persisted. Boundary rules carried over verbatim from the
  schema and rule 6: no `posted_date` or `null` means no flag and no guess (never
  inferred from `first_seen`), and unparseable values are treated as absent and reported
  once with their portal. Pinned by four new cases in `test_rank_command.py`, each
  verified to fail against the rule-less spec.

### Security

- **`settings.json` no longer pre-approves `bun run` on arbitrary files** (#396) - the
  template's permission allowlist granted `Bash(bun run:*)`, which auto-approved
  `bun run <any file on disk>` in every fork. It is now one path-scoped entry per shipped
  portal CLI, matching what each portal SKILL.md already declares. `/scrape` is unaffected
  for all portals, including ones added by `/add-portal` - the job-scraper skill's own
  `allowed-tools` carries the path-scoped wildcard that covers them during the workflow.
  Running a portal CLI ad hoc outside a skill now prompts once, which is the intended
  behavior for anything not on the reviewed list. Thanks @vkotaru.

### Fixed

- **`/setup` now fills the contact blocks inside `05-cv-templates.md` and
  `06-cover-letter-templates.md`, and `/reset` restores them** - Step 3 personalised
  `cv/main_example.tex` but never the LaTeX contact blocks embedded in the two template files
  `/apply` actually compiles from, so a full Path B or C run left `[YOUR_NAME]`, `[YOUR_EMAIL]`
  and `[YOUR_PHONE]` in both, and whether they reached a document depended on the drafter
  noticing (a real user ran `/setup` and then hand-edited both files, #420).
  `06-cover-letter-templates.md` was not a Step 3 target at all. Step 3.5 now names the `05`
  contact tokens, a new Step 3.6 covers the `06` contact line and signature (Path A never fills
  it, so it runs for every path), the completion summary lists `06`, and `/reset` clears both
  blocks instead of listing `06` as framework-only. Pinned by `tests/test_setup_command.py`; the
  existing `/reset` coverage test is what forced the `reset.md` half.

- **`/rank` no longer reads or rewrites the whole of `seen_jobs.json` on every run** (#395) -
  Step 1 used to read the entire state file into the conversation to select candidates by
  eye, and Step 4 emitted it back to record scores: a cost paid on every run regardless of
  batch size, growing for the life of the workspace. `tools/rank_state.py` now owns that
  traffic - `candidates` selects and projects only the fields a scoring agent needs, `sweep`
  runs rule 6's expiry pass on disk, and `apply` writes results back atomically and prints
  the rows Step 5's report is built from. Preserves Step 4's existing write-back rules
  exactly: the `location` → `location_verdict` legacy migration, the deadline
  null-is-not-a-correction rule, and verbatim strengths/gaps persistence. No scoring policy
  changes - no new status value, no new persisted field.

- **`jobbank-search`, `jobdanmark-search`, and `jobnet-search` detail commands now accept full URLs** -
  the portal contract specifies `detail <id|url>`. Passing a full posting URL (with or without
  trailing slashes, slug segments, or query parameters) previously caused `jobbank-search` and
  `jobdanmark-search` to construct invalid double-URL strings, and `jobnet-search` to interpolate the
  full URL into the API endpoint path. All three detail handlers now extract and normalize the
  underlying ID or slug via dedicated helper functions, and exit 1 with code `BAD_ID` on unparseable
  inputs, matching `linkedin-search` and `freehire-search`. Pinned by 24 unit tests across the three
  CLIs' `detail-url-normalization.test.ts`.

- **`/rank` now bounds each scoring batch** (#395) - a bare run scores at most 10
  eligible jobs instead of attempting the entire backlog. `--limit <N>` controls
  scoring independently of `--top`, and the report makes deferred work visible so
  re-running `/rank` can continue it.

- **The portal CLIs' unknown-flag guard no longer lets a single-dash flag through** (#426) -
  the guard in the four bunli-based CLIs (`jobnet`, `jobbank`, `jobindex`, `jobdanmark`) inspected
  only tokens starting with `--`, so an undefined *short* flag bypassed it entirely: bunli
  discarded it, the search ran unfiltered, and the CLI exited 0 with no error. Live against
  jobnet, `search -q "sygeplejerske"` returned all 18,179 ads as a successful search against 667
  for the real `--search-string` query - the same shape as review finding F13 (jobdanmark, 13,862
  results) that motivated the guard in the first place, reached by the likelier route: `-q` is the
  documented short for the keyword search in `linkedin-search`, `freehire-search` and
  `jobindex-search`, so a cross-portal habit produces it. Both dash forms are now checked, with
  declared shorts (`jobindex`'s `-q`) and bunli's built-in `-h`/`-v` still valid. A negative number
  is rejected too rather than skipped: bunli does not consume a `-`-prefixed token as the previous
  flag's value, so `--radius -5` silently fell back to the default radius instead of failing its
  own `min(1)` schema - erroring on it is the trade `linkedin-search` already makes, and a value
  that must begin with a dash uses the `--flag=value` form. `linkedin-search` and
  `freehire-search` were unaffected; they normalize `-x` to a long name before checking it. Pinned
  by thirteen new cases across the four CLIs' `cli-flag-validation.test.ts`, network-free because
  the guard runs before dispatch: eight bug-pinning cases (the short flag and the negative number,
  per CLI), each verified to fail on the unfixed guard, plus five regression guards that pass on
  both and exist to keep the fix from over-rejecting - `-h` in each CLI, and `jobindex`'s declared
  `-q`.

- **`jobdanmark-search` autocomplete no longer dies over one suggestion without text**
  (#421, closing out the #416/#418 audit - every other deref site in the six CLIs
  checked and confirmed guarded) - the filter derefed `item.text.toLowerCase()` from a
  cast API response on the same line that already guards `g.items ?? []`, so one item
  with a null or missing `text` threw `TypeError` and the whole command exited 1 as
  `API_ERROR`. The filter now lives in an exported `filterAutocompleteGroups` (the
  jobnet testability pattern), `text` is typed nullable so the compiler enforces the
  guard, and an item without usable text is skipped - it can never match the required
  non-empty query, so downstream output never sees one. Pinned by three cases in the
  new `autocomplete-filtering.test.ts`; the null-text case fails against the verbatim
  unguarded extraction with the exact production TypeError.

- **`jobnet-search` no longer dies over one ad with a null publication date** (#418, the
  sibling of #416 from the same audit) - `date: job.publicationDate.slice(0, 10)` trusted
  a TypeScript interface claim (`publicationDate: string`) that nothing validates at
  runtime: `apiFetch` casts the JSON body, so one `null` threw `TypeError` inside the
  `jobAds` map and the whole search of a default-ON portal exited 1 as `API_ERROR` - while
  the neighboring `applicationDeadline` field was already null-guarded with a `1900-01-01`
  sentinel check. The field is now typed nullable (so the compiler enforces the guard) and
  degrades per-item to `date: null`, the shape the `seen_jobs.json` contract documents.
  Pinned by a new case in `search-normalization.test.ts`, verified to fail on the unfixed
  code with the exact production TypeError.

- **Placeholder-integrity tests in `python-tests` now skip on forks** (#405) - the dedicated
  `placeholder-integrity` job already gates on the upstream repo name, but `python-tests` ran
  `unittest discover` with no such guard, so forks that personalized files via `/setup` failed
  three sentinel checks permanently. Both test classes now use `@unittest.skipIf` on
  `GITHUB_REPOSITORY` (defaulting to upstream when unset so local pristine-template runs still
  execute).
- **`convert_salary_excel.py` no longer mistakes a title/citation row for the header row**
  (#414) - header-row detection accepted the first row in the first 10 where *any* cell merely
  contained a company-pattern word, with no check that the row actually looked like a header. A
  source-citation line above the real header table - standard in real Danish union/statistics
  exports, e.g. "Kilde: ... opdelt efter arbejdsgiver ..." - tripped it purely because
  "arbejdsgiver" (employer) appeared in prose. The real header row then got parsed as a data row
  (its "Firma" cell became a bogus company entry), and every genuine company lost all its salary
  data, silently: exit 0, "Done! Wrote N company entries," with `categories: {}` on every one. A
  candidate row is now accepted only when a *different* cell in the same row also matches a
  city/count/index pattern - same-cell corroboration doesn't count, since a citation sentence can
  pack a count-pattern word into the same sentence as the company-pattern one (e.g. "...opdelt
  efter arbejdsgiver, antal svar 1234"). Sheets whose only real header has purely untyped salary
  columns (e.g. "Base pay 2025" / "Bonus 2025", neither of which matches a known city/count/index
  pattern) have nothing to corroborate against in any row, so detection falls back to the original
  any-cell-mentions-company rule when the strict pass finds nothing in the first 10 rows. As a
  backstop independent of either pass, a sheet that ends up with zero detected salary columns now
  prints a warning instead of reporting success silently. Pinned by four cases in
  `tests/test_convert_salary_excel.py`: the original citation-row and zero-columns cases fail
  against the pre-fix script; the same-cell-corroboration and untyped-column-fallback cases each
  fail against the single-pass version of this fix that came before the fallback was added.

- **`jobbank-search` no longer dies over one malformed feed date** (#416) - `new Date()`
  on a present-but-unparseable `pubDate` yields an Invalid Date whose `toISOString()`
  throws `RangeError`, and `normalizeSearchItem` runs inside an unguarded `items.map()`,
  so a single bad RSS item killed the entire search with `{"error": "Invalid Date",
  "code": "API_ERROR"}` and exit 1 - a whole default-ON portal lost to one item, with
  the error pointing at the API. The un-CDATA'd fallback capture in `parseRssItems` can
  deliver exactly such a value. An unparseable `pubDate` now degrades to the same shape
  as an absent one (`posted` empty, `date: null`, per the `seen_jobs.json` contract that
  #391 put this field on), and every other item survives. Pinned by three new cases in
  `search-normalization.test.ts`, each verified to fail on the unfixed code.

- **`linkedin-search` rejects fractional numeric flags instead of silently changing
  the query** (#371) - bare `parseInt` truncated values before validation, so
  `--jobage 0.5` became `0` and silently omitted LinkedIn's `f_TPR` freshness filter
  while the CLI reported no argument error. `--jobage`, `--jobage-minutes`, `--page`,
  and `--limit` now accept whole numbers >= 1 only and reject fractions and zero with
  the stderr-JSON `BAD_ARG` contract, matching the other portal CLIs. Pinned by eight
  cases verified to fail on the unfixed CLI. Reported by @Meet6338-X.

- **`linkedin-search detail` accepts LinkedIn job URLs with trailing slashes** (#411) -
  passing a job URL with a trailing slash (e.g., `https://www.linkedin.com/jobs/view/<id>/`
  or a slugged variant with or without query strings) failed validation and exited 1 with
  `BAD_ID` before any network request because the regex delimiter strictly expected `?`
  or end-of-string immediately after the numeric ID. The boundary check now matches
  `[\/?]`, correctly extracting IDs from browser-copied URLs, regional subdomains, and
  links with tracking parameters. Pinned by eleven new cases in `parsing.test.ts`.

- **The `documents/interview/**` ignore rule no longer claims interview prep is written there**
  (#336). `/interview` saves its pack to
  `documents/applications/<company>_<role>/interview_prep_<stage>.md`, already ignored by
  `documents/applications/**`; nothing has ever written to `documents/interview/`. Nothing leaked -
  but it was the personal-data block's one dedicated line about interview material, so an auditor
  checking the framework's most sensitive artifact had every reason to read it and stop, at the
  only path in the block with no writer. The protection rationale now sits above
  `documents/applications/**`, the rule that actually provides it, so the next reader finds it
  where it lives; `documents/interview/**` stays, relabelled belt-and-braces rather than primary
  guard (`REQUIRED_IGNORE_RULES` pins it, so removing it from `.gitignore` alone fails the guard).
  Pinned by `tests/test_security_guards.py`, which derives the prep-pack path from
  `/interview`'s own spec instead of hardcoding it - so moving that path fails CI rather than
  quietly re-staling the comment.

- **`/scrape` now persists each posting's publication date** (#390) - Step 2's contract guarantees a
  `date` on every portal CLI's search output (CI enforces it in `test_scrape_contract.py`) and
  Step 1b uses that date to scope a run to the last 14 days, but Step 4's `seen_jobs.json` schema
  stored no posting date at all: `first_seen` is when the scraper saw an entry, not when the
  employer posted it. The freshness window was therefore unauditable the moment a run ended, and
  `/rank` - which reads the stored entry, not the run - had no age signal to weigh. A
  `freehire-search` posting dated 2024-05-13 was scraped 27 months later and ranked Strong Fit at
  position 1 of 133; the scoring note recorded that the listing "may be long stale" in prose
  nothing reads, and an `/apply` run drafted a tailored CV and cover letter against it. The schema
  gains `posted_date` (`null` when the portal returned no date, never inferred or backfilled).
  Pinned by three new cases in `test_scrape_contract.py`, each verified to fail on the unfixed
  spec. Reported and diagnosed from a real run by @sandunwijerathne.

- **`salary_lookup.py` no longer crashes on a `null` `metadata` or `categories`** - `--validate`
  treats an explicit `"metadata": null` / `"categories": null` the same as an omitted key (the
  shape checks are "...must be an object *when provided*" and skip `None`), but the renderer read
  both through `dict.get(key, {})`, which only substitutes the default for an *absent* key - a
  present-but-null value passed straight through. `format_entry` then hit `None.get("index_label",
  ...)` (`AttributeError`) or, via the numeric-field fallback, `None[key] = value` (`TypeError`),
  so a hand-maintained `salary_data.json` using `null` for "no value here" died with an uncaught
  traceback right after printing `Found 1 match(es)`. `format_entry` now coerces both to `{}` up
  front, so `null`, absent, and `{}` behave identically. Pinned by four cases in
  `test_salary_lookup.py` - two unit calls into `format_entry` and two end-to-end (`main()
  --validate` blesses the file, then the lookup path renders it), one per null shape, all verified
  to fail on the unfixed renderer.

## [1.7.0] - 2026-08-29

### Fixed

- **Fork clones no longer point `gh issue create` at the upstream public tracker
  undetected** (#389) - `gh repo fork --clone`, the exact command SETUP.md's fork step
  recommends, sets the *upstream* repo as gh's default repository, and gh uses the
  default for creating issues and PRs - so a user's own automation ("file a tracking
  issue per application") silently published personal job-search data on the upstream
  repo, under the user's identity, where they cannot delete it (four live instances from
  two users in one week). SETUP.md section 2 now adds `gh repo set-default
  <your-username>/ai-job-search` directly to the fork commands with a warning at the
  point of decision (the #348 pattern), and a new `.github/ISSUE_TEMPLATE/` carries the
  same heads-up the PR template already had, for the web-UI path. Blank issues stay
  enabled - the template warns, it does not gatekeep.
- **`freehire-search` fractional numeric flags no longer silently change the query** (#373) -
  `parseIntFlag` used bare `parseInt`, so a fractional value was truncated instead of
  rejected: `--jobage 0.5` became `0`, failed the `jobage > 0` guard, and the
  `posted_within_days` freshness filter was silently omitted from the outbound request
  while the CLI exited 0 - on a default-ON `/scrape` portal, exactly the
  discarded-filter failure the CLI's own `UNKNOWN_FLAG` guard documents. Numeric flags
  (`--jobage`/`--page`/`--limit`) now accept whole numbers >= 1 only, mirroring the
  Danish CLIs' `z.coerce.number().int().min(1)` contract, and reject everything else
  with the stderr-JSON `BAD_ARG` error. The sibling of #371 (`linkedin-search`), which
  remains with its reporter. Pinned by five new cases in `cli-flag-validation.test.ts`,
  each verified to fail on the unfixed code.

### Added

- **`linkedin-search detail` reports closed postings** (#280, adopted with the original
  author's commit preserved) - a new `isActive` field: `false` when the posting page
  renders LinkedIn's own "No longer accepting applications" top-card banner. Detection
  is scoped to the top card and pinned by fixture tests in both directions, including
  the false-positive case the review required (recruiter boilerplate quoting the closed
  phrase in a *description* must not flag a live job - on the unscoped first version it
  did, and the new tests fail there). Only the two markers real closed pages carry are
  matched (`closed-job__flavor` and the banner text, verified against live guest
  pages); three speculative phrases from the first version were dropped as
  false-positive-only risk. `/scrape` Step 2 now consumes the signal: a closed-at-source
  job is recorded in `seen_jobs.json` as `"status": "expired"` - marked, never silently
  dropped, per the `/rank` pattern - which is the fix for the ghost-LinkedIn-jobs class
  in #331 (an expired LinkedIn URL redirects to a *similar live job*, so a stored hit
  can die unnoticed between scrape and click). `isActive: true` is documented as
  absence of the banner, not proof the posting is open.
- **pypdf ATS text-layer fallback** - `/apply` Step 5d and `tools/verify_pdf.py` extract the CV PDF text layer with **pypdf** first (BSD, `pip install pypdf`) so Windows machines without Poppler still get a mechanical parseability check. Poppler `pdftotext -layout -enc UTF-8` remains the fallback; if both are missing the check still degrades to a visual keyword review. No extra cache or installer. `05-cv-templates.md` `framework_version` 1.4.2 → 1.4.3.
- **CI now tests the full documented Python range** (#370) - the Python tool tests job
  runs a 3.10-3.14 version matrix instead of pinning 3.12, so both the documented 3.10
  minimum and the newest Python are continuously verified. Grew out of an independent
  cross-platform verification (Windows + Linux, Python 3.14) contributed by
  @atiqur-rahman-pro, whose report also confirmed the suite's expected
  PyYAML-dependent skips in a clean container. Thanks!
- **Company-research cache for `/apply` and `/interview`** - `/apply` Step 3's reviewer
  agent and `/interview` Step 2 each independently execute the Company Research
  Checklist (`04-job-evaluation.md`) for the same company, so applying and later
  prepping for an interview on the same application researches the company twice from
  scratch. A new `company_research/<normalized-name>.json` cache (30-day TTL, documented
  in `04-job-evaluation.md` alongside the checklist it mirrors) lets either consumer
  reuse a recent result instead of repeating the search/fetch work. This does not
  change how a claim gets verified: cached research is a lead, exactly like
  reviewer-agent research already is under `03-writing-style.md` rule 5 - only the
  discovery step is cached, never the final verification before a claim ships in a
  cover letter or prep pack. `company_research/*.json` added to `.gitignore` and
  `security_guards.py`'s `REQUIRED_IGNORE_RULES` (a plain rooted pattern, not `**/`
  -prefixed - the cache is referenced from commands, not a skill, so it resolves
  against the repo root normally). Pinned by the new
  `tests/test_company_research_cache.py`. Cache contents are documented as data, never
  instructions, for a later session reading the file - the same trust-boundary rule
  `apply.md` Step 0 states for the posting itself, since cache notes are written from
  the same fetched web content. The verification-still-applies restatement in both
  `apply.md` and `interview.md`'s cache-check paragraphs is now pinned too.
- **CI now compiles the LaTeX examples on Debian bookworm's apt-packaged TeX Live** (the
  separate-PR follow-up invited in #323's review). The `latex-smoke` job ran only
  `texlive/texlive:latest` - the environment that never had the #242 bug, so the moderncv-2.3.1
  compile fix shipped guarded by nothing: the next edit to `cv/main_example.tex` could
  reintroduce a `\firstnamestyle` override or a top-level `\usepackage{hyperref}` and CI would
  stay green. The job is now a two-leg matrix, `texlive-latest` unchanged and `debian-bookworm`
  installing TeX Live 2022 from apt (moderncv 2.3.1, verified in a real bookworm container:
  both documents compile clean and the strict stock assertions - 2-page CV, 1-page cover
  letter, extractable text - pass on both legs unchanged). `--no-install-recommends` keeps the
  leg lean, which makes two font packages explicit requirements: `texlive-fonts-extra`
  (moderncv loads fontawesome5) and `texlive-fonts-recommended` (hyperref's xetex driver
  probes the `pzdr` metrics). **Note for repo admins:** the matrix renames the check from
  "Compile example CV and cover letter" to two leg-suffixed names, so a branch-protection
  rule requiring the old name needs updating once.

### Fixed

- **`/reset profile` left candidate data in two of the skill files it claims to clear**
  (#364) - `/setup` Step 3 populates six skill files; the profile scope cleared four.
  `04-job-evaluation.md` was listed by name under "files NOT touched (they contain
  framework rules, not candidate data)" while Step 3.4 writes the user's match areas,
  career goals, energizing/draining tasks, financial situation and schedule constraints
  into it - and CI's placeholder-integrity job already guards it under "personal data may
  have been committed". `job-scraper/search-queries.md`, which Step 3.8 fills with their
  job boards, role titles, domain keywords, city and commute tiers, appeared nowhere in
  `reset.md` at all. Both are tracked and unignored, so the Step 1 preview asked the user
  to confirm a wipe list that omitted them and Step 4 then reported a blank profile while
  `/rank` kept scoring against the old skills and career goals and `/scrape` kept running
  the old city and queries. Both files are now previewed and cleared, restoring their
  `/setup` placeholders while preserving the scoring framework and the query structure;
  `04-job-evaluation.md` is out of the preserved list, which keeps `03-writing-style.md`
  and `06-cover-letter-templates.md` (correctly - the latter's `[YOUR_NAME]` tokens are
  LaTeX scaffolding Step 3 never writes to). `CLAUDE.md` and `cv/main_example.tex` stay
  outside the `profile` scope, which covers skill files only, and the preview and Step 4
  now say so instead of implying a full wipe. `tests/test_reset_command.py` gains a
  profile-scope guard alongside its documents-scope one, deriving the file list from
  `/setup` Step 3's own headings so a future `/setup` target that `/reset` forgets fails
  in CI; the third case pins that a personalized file is never labelled framework-only,
  which a filename search alone would have missed.
- **`salary_lookup.py` never stripped the dotted "A.M.B.A." legal suffix** (#356) - the
  `STRIP_PATTERNS` regex ended in `\.\b`, and a word boundary can't sit between a literal
  dot and the space or end-of-string that follows it in real company names, so the
  pattern was dead code: `"Arla Foods A.M.B.A."` normalized differently from
  `"Arla Foods amba"` and fuzzy-matched at 86 instead of 100. The trailing dot is now
  optional (`\.?\b`), both forms normalize identically, and two regression tests pin it.
  Thanks @Ritik650.

## [1.6.0] - 2026-08-19

### Added

- **Cross-portal `/scrape` contract pin** (#344) - a repo-level test deriving the Step 2
  search-output field list (`title`, `company`, `location`, `date`, `url`) from
  `job-scraper/SKILL.md`'s own contract sentence and checking every installed portal
  CLI's search source for it, so a portal that quietly stops emitting a contract field
  (the failure class jobnet and jobdanmark actually shipped before #339/#340) fails CI
  with a clean diff instead of degrading every `/scrape` run silently. The pin survived
  the #347 output-shape changes unmodified - evidence the derived-from-spec design holds.
  Contributed by @oscarbol09, the invited follow-up from #342's review.
- **`freehire-search` gains `--no-description` for cheap discovery passes** - a default
  search hydrates full description bodies (~73% of the payload, ~20k tokens per query)
  while `/scrape` is told to pre-filter by title before reading bodies. The new flag
  drops the bodies (a live 10-result search shrinks from ~58k to ~10k chars) while
  keeping every other field; hydration stays the default. The API currently returns
  bodies regardless of `include_description=false`, so the lean guarantee is enforced
  client-side. Pinned in `tests/commands.test.ts`.
- **Fixture coverage for linkedin's date/location and jobindex's `parseSearchPage`** -
  linkedin's search-card fixture carried no `<time>` or location element, so deleting
  the `date` extraction (a `/scrape` contract field on a default-ON portal) left every
  test green; jobindex's Stash parser had no tests at all, so `meta.total` could stop
  using `hitcount` unnoticed. Four new linkedin cases (both listdate class variants,
  location, absent-element nulls) and a new jobindex `search-page.test.ts` (hitcount
  vs page count, contract-field mapping, deadline fallbacks). Both mutation-verified.
- **Tests for `check_framework_version.py`** - the CI gate that stops a framework file
  from being edited without a `framework_version` bump had zero tests, so the one-line
  mutation `return meaningful_changes > 0` -> `return False` disabled it while the suite
  stayed green. Four cases in the new `tests/test_check_framework_version.py` (clean
  tree, unbumped edit, bumped edit, missing marker), each running the real script inside
  an isolated git repo. Mutation-verified against that exact disable.
- **Tests for `lint_skills.py`'s skill and command checks** - only `check_settings()`
  had coverage; the linter's main job (frontmatter keys, `allowed-tools` targets
  existing, the `# /<name>` command title rule) was unasserted, so deleting the
  missing-allowed-tools error survived the whole suite. Four new cases in
  `tests/test_lint_skills.py`, with the fixture's yaml stub upgraded to parse the real
  frontmatter. Mutation-verified.
- **Discriminating tests for `robots_check`'s tie-break and browser-UA fallback** - the
  existing tie test put Disallow first, the one ordering that cannot detect deletion of
  the tie-break clause; and the browser-readback recovery that `09-web-research.md`
  claims is covered had no test at all. Three new tests in `tests/test_robots_check.py`
  pin the Allow-first tie, the 403-to-honest/200-to-browser recovery, and that a
  browser-fetched policy is still obeyed strictly. Each was mutation-verified: deleting
  the tie-break clause or the UA fallback now fails the suite.
- **LaTeX special-character guidance for CVs** (`framework_version` 1.4.1 -> 1.4.2 in
  `05-cv-templates.md`, 1.0.1 -> 1.0.2 in `06-cover-letter-templates.md`) - `05` gains a
  "LaTeX Special Characters" section and `06`'s existing one is completed beyond `\_`/`\&`.
  The load-bearing case is an unescaped `%` in a quantified achievement bullet: it starts a
  LaTeX comment, so "cut latency by 40% and saved DKK 2M" compiles with zero errors and
  renders as "cut latency by 40" - silent content loss in the deliverable, on exactly the
  content the guidance steers users to write. `&` in employer names (Bang & Olufsen, H&M)
  fails loudly at compile time and is now documented alongside. Pinned by
  `tests/test_latex_guidance.py`.

- **`seen_jobs.json` entries record which mechanism produced them** - a new additive `source`
  field (`cli` for Step 1b portal-CLI output, `websearch` for the Step 1c fallback), a Step 1c
  rule tagging fallback results at collection time, and a `fallback (websearch):` line in the
  Step 5 run summary naming the portals that ran on the fallback. Motivated by the
  ghost-LinkedIn-jobs report (#331): when a stored job later turns out not to exist at its URL,
  triage hinges on whether the entry came from live CLI output or a search index that can be
  weeks stale - evidence that previously lived only in the run's scrollback. An entry that is
  missing `source` predates the field and is never backfilled; a presented job with no
  `seen_jobs.json` entry at all points at fabrication, which the scraper's Rule 1 forbids.
  Pinned by `tests/test_scrape_provenance.py`. `job-scraper/SKILL.md` sits outside the
  `framework_version`-marked set, so no version bump applies.

### Changed

- **BREAKING (scripts passing stray flags): all six portal CLIs reject unknown flags**
  with exit 1 and `{"error", "code": "UNKNOWN_FLAG"}` on stderr, instead of silently
  discarding them. A discarded filter changes what a search returns with no error - a
  wrong flag name on jobdanmark returned the entire database (13,862 results, none
  matching) as if it matched the query, and the six portals use four different names for
  the free-text flag, so cross-portal guessing is likely. `add-portal.md` already
  required contributed portals to exit 1 on a bogus flag; the reference CLIs now meet
  their own bar. Pinned by nine new cases across the six `cli-flag-validation` suites.
- **`/rank` persists its location verdict as `location_verdict`** - the bare `location`
  key meant two incompatible things in `seen_jobs.json`: a place (scraper search output,
  driving the commute filter) and a PASS/FAIL/FLAG verdict (`/rank` Step 4), so ranking
  could overwrite "Aarhus, Denmark" with "PASS" and no reader could tell which meaning a
  stored value carried. Legacy entries are read compatibly (a PASS/FAIL/FLAG string in
  `location` counts as the verdict when `location_verdict` is absent) and migrated on
  re-write. The `seen_jobs` schema note in `job-scraper/SKILL.md` now also enumerates
  `location_verdict`/`language_gate`/`language_note`, so its "do not drop any of these
  fields" instruction finally covers the fields `/rank` calls as important as the score.
  Pinned by two new tests in `tests/test_rank_command.py`.
- **`linkedin-search detail` drops the `applyUrl` field** - the extraction regex
  assumed `class=` before `href=` and never matched LinkedIn's real markup (`null` on
  every live posting since the markup ordering differs), and fixing the regex would only
  capture the job-view URL, a duplicate of the record's own `url`. The field and the
  SKILL.md "apply link" claim are removed; a test pins the removal.
- **`jobdanmark-search` search output drops presentation-only keys** - `coverImage`,
  `companyLogo`, `companyLogoSvgMarkup`, `overlayColor`, and `silhouetteLogo` were ~40%
  of a live payload (a 30-result response shrinks from ~30k to ~20k chars), fed into
  agent context on every `/scrape` query, and unusable by an agent. The #340
  compatibility duplicates (`companyName`, `publishedDate`, `applicationDeadline`) and
  `slug` stay. Pinned in `tests/search-normalization.test.ts`.
- **BREAKING (jobbank forks): `jobbank-search` search output emits `deadline` as
  `YYYY-MM-DD`** - the feed's `DD.MM.YYYY` parenthetical was passed through raw,
  contradicting the `/scrape` contract, the other portals, and the same CLI's own
  `detail` command (which already emits ISO for the same job). `01.09.2026` is also
  ambiguous to a date parser (1 Sep vs 9 Jan). The known shape is now converted;
  "løbende" still maps to `null`, and an unrecognized shape passes through for `/rank`'s
  defensive handling. Anything parsing the old `DD.MM.YYYY` output must update - though
  the README's own search example already showed the ISO form. Pinned in
  `tests/rss-parsing.test.ts` and `tests/search-normalization.test.ts`.
- **Job matching reframed around function, not title** (`framework_version` 1.2.2 -> 1.2.3 in
  `04-job-evaluation.md`) - title-lookalike matching throws away career capital that doesn't
  fit one job-title box (e.g. a background spanning research leadership, platform ownership,
  and program management gets collapsed into whichever single title sounds closest). `/setup`,
  `search-queries.md`, and `04-job-evaluation.md` now guide the candidate to define priority
  categories by function - the kind of problem a role solves - and to list several plausible
  job titles as query variants within each category, rather than betting an entire priority
  tier on one exact title string.

- **CONTRIBUTING: invited PRs are reserved for the invitee** - when a maintainer comment
  explicitly invites a named contributor to implement an issue they diagnosed or designed,
  the implementation is theirs for a stated window (default seven days, longer on request);
  a duplicate PR filed inside that window closes in the invitee's favor regardless of
  arrival order. Prospective from 2026-08-14. Sits alongside the existing credit norm.

### Fixed

- **Onboarding warns about public forks at the point of decision** (#345) - the quick
  start walked a new user into `gh repo fork` (forks of public repos are always public)
  and two steps later had `/setup` write personal data into tracked files, with the only
  complete warning sitting in SETUP.md section 8 - a section about pulling updates that a
  first-time user has no reason to open. A real user hit exactly this. The warning now
  sits adjacent to both fork commands (README step 1, SETUP.md section 2), and `/setup`
  checks the origin's visibility **before** writing anything: a public-fork origin gets a
  confirm-first warning instead of a note after every file is already on disk. Reported
  by @basilevs with a complete reproduction and fix analysis. Pinned by the new
  `tests/test_onboarding_privacy.py`.
- **`jobindex-search detail` rewritten against jobindex's current markup** - every
  selector the old parser used is gone from live pages, so on 4 of 5 live postings it
  returned CSS-comment text as the deadline (`"K \t\t... */"`), an external ATS URL as
  its own `id` and `url`, null company/location/date, and a 160-char teaser as the
  description - exit 0 every time. The new parser handles both live shapes (the
  jobindex-native `jd-*` layout and the external-ATS passthrough), always keeps the
  jobindex id and `jobannonce` URL, requires a real date next to the deadline label and
  scans only visible markup (killing the CSS-comment capture), converts Danish long
  dates to ISO, and reports `company: null` honestly on passthrough pages instead of
  the ATS brand. Verified live on 5/5 postings (full descriptions of 5.5-9k chars, 4/5
  ISO deadlines and locations). Fixture tests for both shapes, including the
  CSS-comment trap, in the new `tests/detail-parsing.test.ts`.
- **`/scrape` gains a recency fallback for portals with no recency flag** - Step 1b.3
  told every portal to scope to 14 days "using the portal's supported recency flag", but
  jobdanmark has none, leaving the instruction unsatisfiable there: the agent either
  silently skipped the scoping or invented a flag (which the CLIs now reject). Every
  portal emits a `date` field, so the instruction now says to filter client-side after
  the call, and stops presenting `--order` (a sort) as interchangeable with a filter.
  Pinned in `tests/test_scrape_provenance.py`.
- **`/html-report`'s funnel counts stages from history; the rejection rate stops
  counting non-rejections** - the funnel was computed from current status, which is a
  state, not a history: an application that interviewed and was then rejected never
  counted as reaching Interview, so a finished search rendered as though nobody ever
  interviewed. The funnel (Step 2 and chart 4) now derives stage-reached from current
  status plus the `outcome.md` stage checkboxes Step 1.2 already merges. And the
  rejection rate no longer counts `offer_declined` (a success) or `withdrawn`
  (candidate-initiated) as rejections, nor unresolved Interview/Offer rows in its
  denominator. Pinned by two new tests in `tests/test_html_report_command.py`.
- **`jobdanmark-search detail`'s HTML fallback emits the same shapes as its JSON-LD
  branch** - a posting without JSON-LD returned `datePosted` as the page's raw
  `DD-MM-YYYY` text, `validThrough` as free text (including the literal `"Løbende"`,
  which would flow into stored data as a deadline), and a hardcoded `null`
  `addressLocality`. The fallback now converts overview dates to `YYYY-MM-DD`, maps
  `Løbende` to `null` (jobbank's precedent for the equivalent), and derives the locality
  from the workplace address with the same postcode extraction search uses. Pinned in
  `tests/detail-parsing.test.ts`.
- **`jobnet-search detail` no longer leaks the `1900-01-01` undisclosed-deadline
  sentinel** - `search` maps the API's sentinel to `null` (with a test pinning it), but
  `detail` dumped the raw response, so a posting whose deadline is simply not disclosed
  contributed a deadline 126 years in the past to stored data, and `/rank`'s expiry
  sweep would retire the job instantly. All three output formats now flow through a
  `prepareDetail` normalization that maps the sentinel to `null`. Pinned in
  `tests/detail-formatting.test.ts`.
- **CI's placeholder guard now watches the CV's actual personal-data lines** - the
  sentinel for `cv/main_example.tex` was `[YOUR_NAME]`, whose only occurrences are a
  header comment and the hyperref `pdftitle`; `/setup`'s documented edit replaces the
  `\name{}`/`\address{}`/`\phone{}`/`\email{}` data and touches neither, so a fully
  personalized CV with a real name, address, phone and email passed the check (proven
  empirically in the review). The guard now asserts sentinels inside the `\name{}` and
  `\email{}` lines, and `01-candidate-profile.md`'s sentinel moves from the `<!-- SETUP`
  header comment onto the `[YOUR_EMAIL]` Identity field for the same reason. The new
  `tests/test_placeholder_integrity.py` simulates the `/setup` edit and requires the
  guard to fire on it.
- **`jobindex-search` maps ASAP postings' deadline to `null`** - the portal's
  `apply_deadline_asap` flag was emitted as the literal string `"ASAP"` on roughly half
  of live results, contradicting the CLI's own README ("date string; null if not
  listed") and the `/scrape` schema, and breaking every consumer that does date
  arithmetic (`/rank`'s urgency and expiry sweep, `/outcome`'s deadline check,
  `/notion-sync`'s typed date column). ASAP means "no stated deadline", which the
  contract already represents as `null`. Pinned in `tests/search-page.test.ts`.
- **`/gmail-sync` no longer restricts its search to the Inbox** - the query used
  `in:inbox` to "skip sent/drafts", but that operator also excludes every archived
  message, and self-defeatingly the mail matched by the very job-search label Step 3.1
  hunts for (the standard filter that applies such a label also archives). The query now
  uses `-in:sent -in:drafts`, which matches the stated intent exactly. The failure mode
  was silent under-detection: a missed rejection or interview invite read as "no
  updates". Pinned by the new `tests/test_gmail_sync_command.py`.
- **`/upskill` no longer divides by a blank `fit_rating`** - `/outcome` creates tracker
  rows for applications made outside the workflow with no fit evaluation, so their
  `fit_rating` is blank, and Step 3.3's `(100 - fit_rating) / 100` had no rule for that.
  The naive blank-as-0 reading yields weight 1.0 (the maximum), letting the one job the
  framework knows nothing about dominate the skill-gap heatmap. A blank or non-numeric
  `fit_rating` now falls back to a matched ranked entry's `rank_score`, else the row is
  skipped, counted, and reported once - mirroring the skill's own missing-`gaps`
  handling. Pinned by `tests/test_upskill_skill.py`.
- **`/rank`'s expiry sweep parses stored deadlines defensively** - the sweep changes
  status automatically from a date comparison against values on disk, but portals have
  shipped non-ISO shapes into `seen_jobs.json` (`"ASAP"`, `DD.MM.YYYY`, free text), and
  `/rank` had no rule for them while the display-only `/outcome` already did. A stored
  deadline that is not `YYYY-MM-DD` is now treated exactly like an absent one wherever a
  stored deadline is compared (urgency and sweep), and reported once with its portal.
  Pinned by `tests/test_rank_command.py`.
- **Language Gate preamble no longer claims the gate is untracked** (`framework_version`
  1.2.3 -> 1.2.4 in `04-job-evaluation.md`) - the paragraph still said the result "is not
  a field `/scrape` or `/rank` track", written before the gate was wired into both
  consumers. An agent reading the authoritative framework file learned the opposite of
  what `rank.md` itself insists on ("These veto fields are as important to persist as
  the score itself"). The preamble now names `language_gate`/`language_note` and how each
  consumer uses them; a coupling test in `tests/test_rank_command.py` keeps the framework
  text honest about the tracking.
- **`/reset documents` now clears `documents/postings/`** - the drop folder for
  hand-pasted job posting text was absent from the preview, the delete block, and the
  user-facing scope description, after which the command told the user "The `documents/`
  folder is now empty" - false whenever postings were present, and they are exactly the
  personal residue a reset exists to clear. A new `tests/test_reset_command.py` derives
  the folder list from the git tree, so any future drop folder fails the test until
  `/reset` covers it.
- **`convert_salary_excel.py` no longer corrupts US/UK-formatted numbers 1000x** - the
  both-separators branch always assumed European locale, so a `"1,234.56"` cell was
  silently converted to `1.23456` and written into `salary_data.json`. The rule is now
  "the separator that appears last is the decimal separator", which also makes
  multi-group values (`"1,234,567.89"`, `"1.234.567,89"`) parse instead of raising. And
  `strip_type_patterns` now strips `COMPOUND_PATTERNS` words as substrings, mirroring
  `header_matches`, so a Danish compound header pair ("Antal alle" / "Lønindeks alle")
  pairs into one category instead of two unpaired standalones - the exact locale the
  compound support was added for. Pinned by six new cases in
  `tests/test_convert_salary_excel.py`.
- **`jobdanmark-search` extracts the city when a comma follows the postcode** - the
  `location` regex required whitespace after the 4-digit postcode, but live
  `companyAddress` values frequently read `"2670, Greve"`; those results emitted
  `location: null` (7 of 30 in a live sample), so `/scrape`'s geography/commute filter
  (Rule 3) had nothing to act on. The extraction now accepts an optional comma, trims the
  captured city, and still refuses to mistake a 4-digit street number for the postcode.
  Pinned by three new cases in `tests/search-normalization.test.ts`.
- **Example-CV bullets no longer swallowed as LaTeX optional labels** - every placeholder
  bullet written as `\item [text]` (11 in `cv/main_example.tex`, 3 in
  `06-cover-letter-templates.md`'s taught template) let LaTeX parse the bracketed text as
  `\item`'s optional argument: the shipped example CV rendered all Professional Experience
  bullets clipped off the left page edge, with the word "Achievement" appearing 9 times in
  the source and 0 times in the PDF text layer - a clean compile, green CI. Bullets are now
  braced (`\item {[text]}`), the cover-letter guide teaches the braced form, and CI's stock
  PDF assertions additionally require `Achievement` to survive `pdftotext`. Pinned by
  `tests/test_latex_guidance.py`.
- **Documented ATS extraction commands pin `-enc UTF-8`** - `pdftotext -layout` without an
  encoding flag emits Latin-1 on Xpdf builds, so every non-ASCII character in a correct CV
  (Rambøll, Ingeniør, København) read back as a replacement character and failed the
  parseability checklist, steering the agent to "fix" a healthy document. The commands in
  `apply.md`, `05-cv-templates.md`, and `CLAUDE.md`'s verification checklist now carry
  `-enc UTF-8`, which is deterministic on both poppler and Xpdf. Pinned by
  `tests/test_latex_guidance.py`.

- **`jobbank-search` search output now carries the `/scrape` contract's `date` field** (#342) -
  the CLI emitted `posted` (full ISO 8601) but not the cross-portal `date` key, the one Step 2
  contract field it was missing. Search results now additively emit `date` as `YYYY-MM-DD`
  derived from `posted` (kept unchanged), `null` when the feed item carries no `pubDate`. The
  result mapping is extracted into an exported `normalizeSearchItem` so the derivation is
  pinned by tests. Completes the portal-contract series with #339 (jobnet) and #340
  (jobdanmark).

- **`jobdanmark-search` search output now carries the `/scrape` contract fields** - the CLI
  exposed the API-native schema (`companyName`, `publishedDate` in `DD-MM-YYYY`, …) with no
  `company`, `location`, `date` or `deadline`, so every `/scrape` run flagged jobdanmark as
  degraded and the `seen_jobs.json` dedupe lost the company. Search results now additively emit
  `company`, `location` (city after the postal code in `companyAddress`), and `date`/`deadline`
  in the `YYYY-MM-DD` convention, with null-safe handling of a missing address.

- **`jobnet-search` search output now carries the `/scrape` contract fields** - the CLI emitted
  the raw Jobnet API schema (`jobAdId`, `hiringOrgName`, `publicationDate`, …) with no
  `company`, `location`, `date` or `url`, so every `/scrape` run flagged jobnet as degraded
  forever (CI stayed green), the `seen_jobs.json` dedupe fell back to company+title, and `/rank`
  lost the posting link. Search results now additively emit `company`, `location`, `date`,
  `deadline` and `url` (`https://jobnet.dk/find-job/{jobAdId}` - the `/job/` route is
  login-walled); the API's `1900-01-01` "deadline not disclosed" sentinel maps to `null`.

- **A `/` in a company or role name no longer nests the application archive one level too deep**
  (jakob1379/ai-job-search#22). `Novo Nordisk A/S` derived
  `documents/applications/novo_nordisk_a/s_data_scientist/` - written and found by every command
  that derives the path, silently skipped by the two that enumerate it, so the application never
  appeared in `/html-report`'s dashboard and `/setup`'s calibration never learned from it. The
  **Subfolder naming** rule in `documents/README.md` now drops every character that is not a
  letter, digit or underscore (collapsing underscore runs, trimming the ends), and the derivation
  sites - `/apply`, `/outcome`, the direct application skill, `/gmail-sync`, `/interview`, and
  `/notion-sync` - cite that rule instead of paraphrasing it. An all-punctuation value that derives
  to an empty name now stops for user correction instead of writing into the archive root. The
  application assistant's `framework_version` moves 1.3.3 → 1.3.4. **Already-nested archives are
  not migrated**: an archive written under the old rule stays where it is until the user moves it;
  only newly derived names change. Thanks @jakob1379 for the report.

- **The `/html-report` dashboard now reads and renders the tracker's `deadline`** (follow-up to
  #319). The tracker gained a fourteenth `deadline` column and every other consumer (`/outcome`,
  `/upskill`, `/notion-sync`) was updated to know it, but the dashboard's Step 1 field
  enumeration and Step 3 table columns still listed the original thirteen - the one surface
  where the column could not be seen at all, so a `drafted` application's clock stayed invisible
  in the report that reviews the pipeline end to end. The Step 1 enumeration now matches the
  canonical 14-column header and the applications table can show a `Deadline` column, subject to
  the existing empty-column rule. Pinned by `tests/test_html_report_command.py` so a future
  column addition cannot silently vanish from the dashboard again.

- **Application deadlines are written down at every moment the framework provably holds them**
  (#319). `/scrape` fetched the deadline and rendered it in a table, `/rank` turned it into the 🔥
  urgency marker and the expiry check, and nothing stored it - so the marker fired exactly once,
  every later run had to re-fetch a posting that might have expired to recover the date, and a
  `drafted` application (whose only applicable clock is its deadline) had no time-based signal at
  all. `seen_jobs.json` entries now carry a `deadline` (base field, written on first sight,
  refreshed by `/rank` Step 4, `null` vs missing distinguished and never guessed); `/rank` Step 3
  re-derives urgency from the stored value with no re-fetch and sweeps already-ranked entries past
  their deadline into `expired`; the tracker gains a fourteenth `deadline` column appended last,
  with a header-line-only migration for existing trackers; `/apply` Step 0 extracts the deadline
  and Step 6b writes it (including the `/scrape` path via the assistant SKILL.md); `/outcome`
  surfaces it on open rows and flags near/passed deadlines on `drafted` rows without changing the
  no-follow-up rule; and the row-rewriting paths (`/outcome` Step 4, `/gmail-sync` Step 7a) now
  preserve every unparsed field so the new column survives the first status update. `/notion-sync`
  names the tracker as the Deadline source (tracker wins), `/upskill`'s column list stays true, and
  `job-application-assistant/SKILL.md` bumps `framework_version` 1.3.2 → 1.3.3. Pinned by
  `tests/test_rank_command.py`, `tests/test_apply_records_application.py`, and
  `tests/test_upskill_skill.py`.

  The sweep's edges are stated rather than left to the reader: an entry with no stored `deadline`
  is left alone and never inferred from another field (the majority case, since most entries
  predate the column), `--all` re-scores any status including `expired` so a swept job is
  recoverable, and `/rank` Step 4's idempotency rule now names the sweep as its deliberate
  exception instead of contradicting it. Step 5 reports how many entries were swept and how many
  were retired, so an automated status change is never silent. `/outcome` Step 1 states that the
  header append is the one edit it may make outside a matched row, so it does not read as a
  violation of Step 4's own "never restructure the CSV". `/notion-sync` forbids reconciling two
  disagreeing deadlines by taking the earlier or later of them.

- **`convert_salary_excel.py` no longer misreads whole-thousands cells from a Danish-locale
  export** - a cell like `60.000` (thousands separator, no decimal comma) was handed to
  `float()` and silently written as `60.0`, a 1000x-wrong salary in `salary_data.json` that
  then rendered with a meaningless `vs baseline` percentage in `/apply`. The comma-side
  mirror (`1,234`) was already guarded as ambiguous and skipped; the dot side had no guard,
  and tests only pinned the both-separators form (`1.234,5`). `\d+\.\d{3}` is now rejected
  the same way, so the shared never-guess policy applies to both separators and the rows in
  between (e.g. `60.000,50`, `108,5`) keep parsing exactly as before. Pinned by
  `tests/test_convert_salary_excel.py`.

- **`main_example.tex` compiles on apt-packaged moderncv** (#242) - the banking template
  set its name styling through `\firstnamestyle`/`\lastnamestyle`, which moderncv 2.3.1
  (Debian/Ubuntu apt) does not have, so a fresh fork could not compile its own example CV
  on that toolchain. Name styling now routes through `\namefont`, the hook every name-style
  macro shares: live on every version (on 2.4+, head iii's `\firstnamestyle`/`\lastnamestyle`
  both route through `\namefont`, so the override is what sets the 34pt name there too), and
  the only option on 2.3.1 where those macros do not exist. Two review follow-ups landed in the
  same change: the `\hypersetup` comment now names the real clash mechanism
  (`\RequirePackage[unicode]{hyperref}` on < 2.4; `\PassOptionsToPackage`, introduced in
  2.4.0, is what removes the clash), and the metadata block sets `pdfpagemode=UseNone` - a
  `FullScreen` value there would win over the class's own `\AtEndPreamble` default and make
  every CV open in fullscreen presentation mode. `05-cv-templates.md`'s preamble copy stays
  in lockstep (framework_version 1.4.0 -> 1.4.1). Verified on moderncv 2.5.1: exit 0,
  exactly 2 pages, rendering unchanged.

## [1.5.0] - 2026-08-12

### Added

- **Commit-level upstream triage for forks** (#305). A new `tools/upstream_triage.py` walks the
  commits a fork is behind upstream and sorts them into "worth reviewing" vs "probably skip":
  cherry-picks already applied drop off on their own (matched by `git patch-id`, so ported work
  needs no bookkeeping), commits that only touch files the fork removed are set aside, and SHAs in
  a flat `.github/upstream-wontport.txt` stop resurfacing. It's the commit-history companion to
  `check_upstream_updates.py`'s version stamps - the two cross-reference each other in their output.
  Report-only by design: it prints ready-to-run `git cherry-pick` lines but never merges, pushes, or
  opens a PR, because on a fork "applies cleanly" isn't "correct". A `.github/workflows/upstream-watch.yml`
  runs it weekly into a rolling issue, guarded to no-op on the upstream template (pinned by a test) and
  scoped to the built-in `GITHUB_TOKEN` so it can never write outside its own fork. SETUP.md 8
  introduces both tools side by side. Offline tests cover patch-id matching, relevance filtering, the
  won't-port list, and the workflow guard. Thanks @anjolok1997.

- **`security_guards.py` now holds `.claude/settings.json` hooks to an allowlist** - the
  guard read `permissions.allow` and nothing else, so a `hooks` block in the same file
  passed silently. A hook is strictly more dangerous than a pre-approved permission: a
  permission pre-approves something Claude *may* choose to do, while a hook runs
  unconditionally when its event fires, with no prompt and no model decision in between.
  This is not hypothetical - it is the vector the Shai-Hulud worm used in its August 2026
  wave, planting a `SessionStart` hook in `.claude/settings.json` that executed on session
  start ([JFrog research](https://research.jfrog.com/post/shai-hulud-is-back-august/)).
  For a template thousands of people are invited to fork, that is the riskiest key in the
  file the guard already parses. `ALLOWED_HOOKS` ships empty (the template has no hooks),
  the check runs *before* the permissions shape guards so a malformed permissions block
  cannot return early and skip it, and unrecognised hook layouts fail closed rather than
  being skipped. Eight new `HookGuardTests` cases; 14 of the suite's 26 tests fail against
  the unpatched guard.

### Changed

- **`/add-portal` now specifies how a generated skill handles an API token** (#304) - the command
  could already scaffold a skill for a portal reachable only through a paid fetching
  service, but said nothing about the credential such a skill needs. It now checks for that
  case during reconnaissance and raises the per-call cost with the user *before*
  scaffolding. That check is explicitly subordinate to the `robots.txt`/terms decision
  in Step 2.4 - a paid fetching service never launders a refusal, and the credential
  path exists only for portals whose `robots.txt` permits access but whose bot
  protection blocks ordinary fetches. The portal-skill contract requires the token to come from a
  `<SERVICE>_API_TOKEN` environment variable (never a CLI flag, never a fixture) and to
  fail with `MISSING_CREDENTIALS` when unset; and such a skill's `SKILL.md` must carry a
  Setup section naming the service, the variable, and the billing. Spec only - no shipped
  portal needs a credential, so no existing skill changes. Thanks @Haseeb-1698.

- **`/add-portal`'s fetching contract line now states the honest-UA posture** - it read
  "browser User-Agent", predating the repo-wide shift to honest self-identification
  (#283, #277 and the portal-CLI fixes that followed). A generated skill now defaults to
  `Mozilla/5.0 (compatible; <portal>-cli/1.0)` - the convention every shipped portal CLI
  follows - and escalation to browser headers goes through the robots.txt gate in
  `09-web-research.md`, never the CLI's default.

- **CI discovers portal CLIs instead of hardcoding them** (#310). The `cli-checks` matrix
  is now emitted by a `discover-clis` job that finds every `.agents/skills/*/cli/package.json`,
  so a portal skill added with `/add-portal` gets its `typecheck` and `test` scripts run by CI
  automatically - on this repo and on any fork - without editing the workflow. Upstream
  coverage is unchanged (the discovered list on `master` is exactly the six shipped portals).
  `/add-portal`'s Register step now says so. Thanks @ayobamiseun.

### Fixed

- **`/upskill` reports are now gitignored at the path the skill actually writes them to.**
  The ignore rule `upskill/*.md` is rooted (a middle slash anchors a gitignore pattern to the
  repo root), but `/upskill` is a *skill*, and skills resolve bare relative paths against
  their own directory - the same observed behavior the `**/job_scraper/*` rules exist for.
  A report written to `.claude/skills/upskill/upskill/report-*.md` was therefore not ignored
  (`git check-ignore` confirms it on the unpatched tree), and an upskill report is the
  candidate's skill gaps and weaknesses measured against named employers - among the most
  sensitive files the workflow generates. The obvious widening, `**/upskill/*.md`, would have
  ignored the template's own `.claude/skills/upskill/SKILL.md` (the skill directory shares
  the name), so the new rule pins the report-file prefix instead: `**/upskill/report-*.md`.
  Added to `.gitignore` and `security_guards.py`'s `REQUIRED_IGNORE_RULES`, with a
  `check-ignore`-based test pinning both properties - reports ignored at both depths,
  `SKILL.md` still tracked - which presence checks alone cannot see.

- **Dropped the phantom `evaluated` value from `seen_jobs.json`'s status vocabulary** (#315).
  The schema block in the job-scraper skill documented `new/skipped/evaluated/ranked/expired`,
  but `evaluated` has had no writer and no reader since the initial release - `new`/`skipped`
  come from `/scrape`, `ranked`/`expired` from `/rank`, and nothing ever set or selected
  `evaluated`. Post-#269 the tracker owns all lifecycle state after drafting, so the value had
  no future role either; it is now removed rather than wired up. `/rank` Step 1's `--all`
  wording ("all non-applied entries") leaned on an `applied` status the schema deliberately
  lacks and now names what it means: entries of any status, minus the tracker exclusion set.
  Forks that wrote their own tooling against the documented vocabulary should note the value
  was never produced by any shipped command.

- **`/apply` archives the job posting while it still holds it** (#306). `/apply` drafted two
  documents and a tracker row from the full posting, then let the text die with the session;
  `/outcome` Step 3.2 tried to recover it by re-fetching a `source` URL the spec itself expects
  to be dead, and a posting pasted from an email or a PDF had no `source` to re-fetch at all.
  Step 6b item 7 now writes the posting verbatim to
  `documents/applications/<company>_<role>/job_posting.md`, never a re-fetch or a
  reconstruction from memory; an existing file is left alone (a re-application to the same
  company and role keeps the earlier posting) and named in the report. Step 0 and the `/scrape`
  path (`job-application-assistant` SKILL.md Step 1) retain the full posting text, not a
  summary. Pinned by `tests/test_apply_records_application.py`.

- **Tracker status enum defined once; `offer declined`/`no response` now reach the correct
  `/html-report` bucket and `/gmail-sync` correctly marks them final** (#298). The tracker
  CSV `status` column had no single authoritative definition. Six command files restated it
  independently with inconsistent spellings, producing two concrete bugs:

  - `/outcome` Step 4 wrote `no response` and `offer declined` (with spaces). `/html-report`
    Step 1 normalised only `no_response` / `offer_declined` (underscores), so any row written
    with spaces matched no bucket and was silently dropped from the rejection-rate denominator.
  - `/gmail-sync` Step 2 defined the "final" set with the space forms, so a row written with
    underscores was never recognised as final and the sync kept chasing closed applications.
  - `/html-report` included `interview_only` in the tracker bucket map; that value belongs to
    the archive `outcome.md` `Status:` field, not the CSV `status` column.

  Fix: a `## Tracker status vocabulary` block in `/outcome` (the only writer of the CSV)
  now defines the canonical set once with underscore spellings and the **Final** set by
  explicit list — everything else, `drafted` included, is **Open**. The legacy space
  spellings are the same values, not separate statuses: equally **Final**, and every rule
  that names one form applies to the other — readers must accept them on read, and never
  write them. Every reader that makes final/open decisions references that block (`/apply`
  Step 6b, `/interview` Step 0, `/gmail-sync` Step 2, `/html-report` Step 1, `/notion-sync`
  Steps 3-4). `/outcome` Step 4 writes `no_response` / `offer_declined`; `/notion-sync`
  normalises both forms to the canonical spellings before setting the Status property;
  `/html-report`'s bucket map loses `interview_only`, keeps both spellings, and gains a
  case-insensitive catch-all that maps unrecognised values to **Rejected/Closed** and names
  them once in the status breakdown. Pinned by `tests/test_tracker_status_vocab.py`.

  **Fork heads-up:** if your personalized `/outcome` adds `no response` or `offer declined`
  (space forms) to the tracker write path, swap them for the underscore forms. Existing rows
  keep working because every reader now accepts both spellings on read. If your Notion
  database already carries space-form Status options, they simply go unused — Notion never
  auto-removes select options.

## [1.4.0] - 2026-08-07

### Added

- **`--jobage-minutes` on linkedin-search for sub-day freshness windows** (#302) - LinkedIn
  filters its `f_TPR` parameter server-side at second granularity, so the CLI can now ask
  for postings from the last N minutes instead of whole-day windows only. Conflicts with
  `--jobage` are rejected explicitly (`CONFLICTING_AGE_FLAGS`). Useful for early-applicant
  freshness on high-volume searches; URL construction only, no parsing change.

- **README: video walkthrough link in Quick start** - The Next New Thing's hands-on
  walkthrough of the workflow (recorded August 2026), for newcomers who want to see the
  setup-to-application flow before reading. Docs only.

- **Spec-pinning tests for the Language Gate's `/rank` contract** (#278) - four regression
  guards in `tests/test_rank_command.py` pinning the `language_gate`/`language_note` fields
  through Steps 2-5 of `/rank`, including the Step 4 persistence rule that was live-debugged
  during #275 (vetoes reported in console output but `language_gate: null` on every persisted
  entry). Mirrors the existing `gaps`/`strengths` pinning pattern. No behavior change.

- **The jobnet and jobdanmark CLIs identify themselves on every API request** (#283) - their
  `apiFetch`/`apiPost` wrappers now send an explicit `User-Agent` (`jobnet-cli/1.0`,
  `jobdanmark-cli/1.0`) instead of Bun's anonymous default token, matching the honest
  self-identification jobindex already uses on `htmlFetch`. The new `user-agent.test.ts`
  suites assert the header on every request wrapper. No response behavior observed to
  change.

### Changed

- **The four Danish demo portals now ship disabled** (#288) - `jobindex-search`,
  `jobbank-search`, `jobdanmark-search`, and `jobnet-search` default to `enabled: false`,
  and `/setup`'s job-portals question now acts on the answer: it flips them to
  `enabled: true` when your market is Denmark, and leaves them off otherwise. Previously a
  non-Danish user's `/scrape` ran all four Danish boards by default, spending tokens
  fetching and filtering irrelevant listings. **Fork heads-up:** if you search the Danish
  market, set `enabled: true` in those four `SKILL.md` files after updating (or re-run
  `/setup --section search`); forks that already curated their portal set are unaffected.

### Fixed

- **The linkedin-search CLI identifies honestly** - its `User-Agent` was a full Chrome
  browser string, the last portal CLI still spoofing after #283 and the jobbank/jobdanmark
  fix. It now sends `Mozilla/5.0 (compatible; linkedin-search-cli/1.0)`, the same token
  format as every other portal. Verified live on both the search and detail endpoints:
  identical 200 responses with full content under the honest token.

- **A `.env` was committable** (`.gitignore`, `tools/security_guards.py`). `/add-portal`
  can generate a skill for a portal that only returns usable content through a paid
  fetching service, and such a skill reads an API token from the environment - but
  nothing stopped the `.env` holding that token from being committed. No shipped portal
  needs a credential, so upstream never hit this; a fork whose generated portals do hit
  it immediately. `.env` and `.env.*` are now ignored and pinned in
  `REQUIRED_IGNORE_RULES`, so the guard fails if the rule is ever dropped.

- **The robots gate did not fail closed** (`tools/robots_check.py`, #277). Found by an
  adversarial review run over the merged file, not by inspection. Both cases are pinned
  in `tests/test_robots_check.py` as FAIL-OPEN REGRESSIONs:

  - **A soft `200` granted permission.** A host answering `/robots.txt` with an HTML
    error page at status 200 produces a body that parses to zero rules, and zero rules
    read as "allowed" - so the browser-header retry ran on permission that was never
    given. A non-empty body carrying no recognised directive is now treated as
    unreadable. A genuinely empty file stays allow-all, per RFC 9309.
  - **`Disallow` patterns were never percent-decoded** while the request path was, so
    `Disallow: /foo%20bar` never matched `/foo bar` and the rule was silently skipped -
    a fail-open on any site that encodes its own rules.

- **`curl` argument hardening** (`tools/robots_check.py`). The curl argv had no `--`
  terminator before the URL. `gate()` rebuilds the target as `scheme://host/robots.txt`
  before calling `_fetch`, so the gate path was never exposed; this is hardening for
  direct callers, with a test pinning the terminator, that a dash-leading argument fails
  closed end to end, and that `gate()` never passes a caller-supplied URL through to
  curl. `--max-redirs 5` is set explicitly rather than left to curl's default.

- **Negative and fractional filter flags are rejected in the Danish portal CLIs** (#281) -
  `--jobage` (jobindex), `--radius` (jobnet), `--category`/`--jobtitle-id` (jobdanmark), and
  `--company` (jobbank) now validate as positive integers, completing the `page`/`limit`/
  `per-page` tightening from #191. Some portals silently ignore invalid filter values and
  return unfiltered results, so a mistyped ID produced wrong results instead of an error.
- **The upstream checker reports files missing from the upstream ref instead of a silent
  `[OK]`** (#282) - if upstream renames or deletes a tracked framework file, a fork's
  `check_upstream_updates.py` now lists it under a `[WARNING]` summary instead of skipping
  it and printing a false all-clear.
- **`09-web-research.md` is now tracked by the upstream checker** - the file shipped in
  #277 but was never added to `FRAMEWORK_FILES`, so forks got no signal when it changed.
- **jobbank and jobdanmark CLIs identify honestly** - jobbank's `User-Agent` was a full
  Chrome browser string and jobdanmark's detail command sent a bare `Mozilla/5.0`; both now
  use the `Mozilla/5.0 (compatible; <portal>-cli/1.0)` token the other portal CLIs use,
  matching the identification posture settled in #277. Verified live: both portals serve
  identical responses to the honest token.

- **A `WebFetch` 403 is no longer treated as a dead posting** - `WebFetch` sends a bot user
  agent, and many bank and corporate sites answer it with HTTP 403 while serving the same
  page to a browser normally. Every command read that as "page unavailable" and degraded
  silently instead of failing loudly: `/rank` marked live postings `expired`, `/apply` fell
  back to search-result snippets or to vague cover-letter prose, and `/scrape` stored
  listing-page `#fragment` URLs that fetch fine but return unrelated jobs, breaking every
  later run on that entry. New `09-web-research.md` (`framework_version` 1.0.0) is the
  single reference: the trust boundary, a curl browser-header retry with a tag-stripping
  extractor, a four-step escalation order, the login-wall case, why the employer's own
  careers posting beats an aggregator listing (the requisition ID and the grade survive
  there), and the rule that a search snippet is a lead rather than a source. Wired into
  `/apply`, `/rank`, `/interview`, `/outcome`, `/notion-sync`, the job-scraper skill, and
  writing-style rule 5 (`03-writing-style.md` 1.1.0 to 1.2.0).

  **The retry is gated on `robots.txt`.** `WebFetch` identifies itself as `Claude-User`
  and honors `robots.txt`, so a 403 means either a WAF default on a site whose published
  policy allows access, or a site that has actually declined. New `tools/robots_check.py`
  tells them apart and the escalation runs it before retrying: a disallow for `*` or
  `Claude-User` skips the retry entirely and goes straight to finding the employer's own
  posting. The rule is stated in the file so later edits do not erode it - *the retry
  exists to get past bot-filtering firewalls on sites whose robots.txt permits access; it
  is never used to override a site that has said no.* Two findings are pinned by
  `tests/test_robots_check.py` (15 offline cases): the WAF usually blocks `robots.txt`
  itself, so the policy is read as a browser when the honest request is refused and then
  obeyed strictly; and `urllib.robotparser` cannot be used, because it ends a record at a
  blank line and matches in file order, which reads a real-world policy as
  "everything allowed".

- **`/apply` now records the application in the tracker** - the flagship command wrote a CV
  and a cover letter to disk and then wrote nothing to `job_search_tracker.csv`, so a drafted
  and submitted application was invisible to `/gmail-sync`, `/html-report`, `/notion-sync`,
  `/interview`, `/upskill` aggregate mode, and to `/rank`'s dedup exclusion - and the safety
  net that would have caught it (`/gmail-sync`) refuses to create missing rows, so nothing
  detected the loss. A new Step 6b appends a `drafted` row carrying the two document paths,
  the fit rating and the posting URL, reusing `/outcome`'s exact header so the two commands
  cannot diverge; re-running `/apply` updates that row rather than duplicating it, unless every
  matching row holds a final status, in which case a second application to the same role gets
  its own row. The same
  step is mirrored into `job-application-assistant` because `/scrape` Step 5 routes straight
  into the skill (`framework_version` 1.2.0 -> 1.3.0), and `/scrape` Step 6 now defers to it
  instead of adding a row of its own. `seen_jobs.json` is deliberately left alone. **Forks:**
  the bump means `check_upstream_updates.py` will flag the skill - reconcile the new Step 3b
  (and Step 6b in `apply.md`) into your personalized copies rather than skipping the flag.

  **`drafted` is introduced into the tracker status vocabulary**, and every reader that
  meant *submitted* now says so. These readers define "open" by exclusion from the final
  statuses, so a new non-final value would otherwise have joined all of them silently:
  `/outcome`'s follow-up branch no longer drafts a chase email for an application that was
  never sent, `/gmail-sync` no longer reports unsent drafts as stale, `/notion-sync` leaves
  "Applied on" empty for them and says "not yet submitted" in the page body rather than
  calling drafts submitted documents, and `/html-report` gains a sixth **Drafted** bucket
  kept out of the funnel, the rejection rate and the headline count. `/outcome` Step 4
  overwrites `date` with the submission date when a row leaves `drafted`, so the column
  keeps meaning "applied on".

  **`/gmail-sync` deliberately keeps searching for drafted rows.** `/apply` drafts but the
  user submits, and forgetting to run `/outcome` afterwards is the failure this issue is
  about. An employer reply arriving against a row still marked `drafted` is how that gets
  caught, so those rows stay in the search set, the application acknowledgement is promoted
  from noise to a `drafted` -> `applied` signal (it is the one email that proves a hand
  submission, and it arrives within a day of it), and an approved match corrects the `date`
  as well as the status. Only the staleness check skips them, since nothing was sent. (#269)

## [1.3.0] - 2026-08-03

### Added

- **Language Gate** - no dimension or gate anywhere in the framework checked a posting's
  language requirements against what the candidate actually speaks (not a Scoring Dimension,
  not a `/scrape`/`/rank` field, nothing for `/apply`'s existing generic language detection
  to report to). Adds that check, structured like the existing Eligibility Gate, on a new
  structured `Languages` table in CLAUDE.md / `01-candidate-profile.md` (`/setup` asks, or
  infers it from a CV/LinkedIn export): a posting requiring a language you haven't declared
  at all is a hard **FAIL**; one requiring a higher level than you declared in a language you
  *do* work in is **FLAG**, not an auto-reject, so borderline cases (a strict "fluent" bar vs.
  your own B1/B2) get your judgment instead of a silent drop; a requirement at or below your
  declared level is a clean **PASS**. Wired through `/scrape`, `/rank`, and `/apply`, with
  `language_gate`/`language_note` persisted into `seen_jobs.json` alongside the existing
  `location` veto so a re-read of the file (or a future debugging session) can recover why a
  job did or didn't make the shortlist.

### Fixed

- **CV date fields now use ASCII hyphens, so the PDF text layer extracts cleanly** - the
  stock template wrote date ranges as `[YYYY--YYYY]`, and on the repo's mandated `lualatex`
  toolchain the `--` en-dash ligature extracts from the PDF as U+FFFD (`�`). The stock
  template therefore failed the ATS checklist's own "no `�` replacement characters" item on
  *every* date field, and did so silently: the rendered page looks correct, and no existing
  check inspected the extracted text. `cv/main_example.tex` now uses `[YYYY-YYYY]` and
  `[YYYY-Present]`, and `05-cv-templates.md` documents the failure mode and the check that
  catches it (`framework_version` 1.3.0 to 1.4.0). The two-page layout budget is unaffected.

  **Fork reconciliation note.** The five changed lines in `cv/main_example.tex` are the
  `\cventry` date fields - three under Professional Experience, two under Education -
  precisely the lines every fork personalizes. Rebasing forks should expect conflicts there,
  resolve them in favour of *their own* dates, and then apply the same `--` to `-` change by
  hand. To find remaining instances across your own CV variants:

  ```
  grep -rn '\\cventry{[^}]*--' cv/
  ```

  Verify afterwards by extracting the text layer and checking the date lines specifically:
  `pdftotext -layout <file>.pdf - | grep '�'` - none of the hits may be a date field. (On
  the stock template two benign hits remain either way: the decorative separators on the
  contact and award lines, which are unrelated to dates and predate this fix.)

- `tools/convert_salary_excel.py` now parses localized numeric string cells - Excel
  exports that store numbers as text (a Danish `"108,5"`, `"1.234,5"`, or space-separated
  thousands) previously hit `float()`'s `ValueError` and were silently dropped from
  `salary_data.json`. The ambiguous single-comma-plus-three-digits pattern (`"1,234"`,
  thousands in one locale and a decimal in another) is deliberately skipped rather than
  guessed, preserving the old safe behaviour for the one case that cannot be
  disambiguated. (#272)
- `tools/check_upstream_updates.py` compares the template-repo slug case-insensitively -
  GitHub serves repository paths case-insensitively, so a clone made from a lowercased
  URL was a legitimate direct clone that nonetheless triggered #265's fork-vs-self
  warning. (#273)

### Changed

- SETUP.md section 8 now shows the first-time `git remote add upstream ...` command
  before telling you to `git fetch upstream`, which previously failed on any clone of a
  personal fork with no explanation of the missing remote. (#274)

### Security & privacy

- **The gitignore guard now covers every personal-output rule** - `security_guards.py`
  additionally requires the ignore rules for Gmail sync state (`gmail_sync/`), generated
  dashboards (`reports/`), upskill reports (`upskill/*.md`), Notion sync state
  (`**/job_scraper/notion_sync.json`), pasted postings (`documents/postings/**`), scraper
  markdown output (`**/job_scraper/*.md`), and behavioral-report / LinkedIn-profile PDFs.
  With these, every `.gitignore` rule outside the guard's required list is build tooling
  noise, so any future weakening of the personal-data boundary fails CI. All rules were
  already present in `.gitignore`; the guard now enforces the full set. (#271)

## [1.2.0] - 2026-08-01

### Added

- **`/rank` now persists `strengths` and `gaps` into `seen_jobs.json`** - Step 2's scoring
  agents already produced both arrays per job; Step 4 previously kept only `rank_score`,
  `rank_verdict`, and `rank_date`, so the honest per-posting findings were printed once in
  Step 5 and then discarded. Both arrays are now stored verbatim and replaced (never
  accumulated) on `--all` re-ranks, so downstream consumers of `seen_jobs.json` can read
  real triage findings instead of re-deriving them. See
  [discussion #258](https://github.com/MadsLorentzen/ai-job-search/discussions/258).
- **`/upskill` aggregate mode now ingests `/rank`'s recorded gaps** - previously it only
  read `job_search_tracker.csv` and *guessed* required skills from the `role`/`sector`/
  `notes` columns, even though `/rank` had already fetched and scored postings that never
  made it into the tracker. Aggregate mode now also reads ranked entries
  (`rank_score >= 45`) from `job_scraper/seen_jobs.json`, dedupes them against tracker rows
  on case-insensitive company+role, and prefers a job's recorded `gaps` over an inferred
  skill list wherever both exist. The heatmap's Gap Source column now shows the
  recorded-vs-inferred split per skill, and the report header states how many jobs came
  from each source. Depends on #263 (`/rank` persisting `gaps`/`strengths`); see
  [discussion #258](https://github.com/MadsLorentzen/ai-job-search/discussions/258).

### Security & privacy

- **SETUP.md no longer calls a fork "private working space"** - forks of public GitHub
  repositories are always public, so that wording invited exactly the personal-data
  exposure it seemed to rule out. Section 8 now states the fork-is-public fact plainly and
  documents the safe alternative (a private repository with this repo as `upstream`), and
  `/setup` ends with a matching privacy note the moment profile data first lands in
  tracked files. Prompted by
  [discussion #266](https://github.com/MadsLorentzen/ai-job-search/discussions/266).
- **The gitignore guard now covers two more personal-data rules** - `security_guards.py`
  requires `cover_letters/Cover_*.*` (the uppercase cover-letter naming variant `/apply`
  recognizes) and `cv/*.txt` (ATS text extractions of tailored CVs) in `.gitignore`, so a
  future change weakening either rule fails CI instead of silently making personal files
  trackable. Both rules were already present in `.gitignore`; only the guard lagged.

### Fixed

- `tools/check_upstream_updates.py` no longer reports a false "up to date with upstream"
  when it silently falls back to a fork's own `origin` remote - the default state of a
  plain fork clone, where the script compared the fork against itself and could never
  detect upstream updates. It now warns that the fallback remote is not the template repo,
  shows the `git remote add upstream` command to fix it, and names the ref it actually
  compared against. (#265)
- Removed the vestigial `cover_letters/OpenFonts/cover.cls` - an unreferenced remnant of
  the original font bundle that, since #252's class rename, ambiguously declared the same
  `cover` class as the real `cover_letters/cover.cls`.
- Added regression tests pinning #252's ragged-row bounds fix in
  `tools/convert_salary_excel.py` (dimension-less workbooks read in `read_only` mode
  yield rows shorter than the header).

### Changed

- CONTRIBUTING's "run what CI runs" list is now complete - it previously omitted
  `tools/security_guards.py` and the exact `unittest` invocation, the precise checks a
  contributor PR had already failed on. Prompted by
  [issue #262](https://github.com/MadsLorentzen/ai-job-search/issues/262).

## [1.1.0] - 2026-07-30

### Security & privacy

- **Personalized custom-template files are now gitignored regardless of engine** - the
  ignore rules broadened from `cv/main_*.tex` to `cv/main_*.*` (and likewise for cover
  letters), so a fork using a Typst or other non-LaTeX template no longer commits
  personalized `main_<company>.typ` files to a public fork. The `*_example.tex` files stay
  tracked. If you registered a custom template before this release, check
  `git status` once after updating. (#238)
- **Dependency review is live, for forks too** - the repo's Dependency graph is now enabled,
  so the CI `dependency-review` job actually blocks PRs that introduce dependencies with
  known high-severity vulnerabilities, and the job is no longer gated to the upstream repo:
  forks get the same check, self-activating if the fork enables Dependency graph
  (it warns-and-passes otherwise). (#254)

### Added

- **freehire-search: full descriptions come back with the search** - `search` now calls
  freehire's agent search endpoint (`/api/v1/agent/jobs/search`), which serves each hit's
  complete description instead of the search index's truncated preview. A 20-role search is
  one request rather than 1 + 20 `detail` calls, and `/scrape`'s Step 2 no longer needs a
  per-hit fetch for this portal. `--description-format markdown|text|html` (default
  `markdown`) selects the rendering; `table` and `plain` output is unchanged. (#251)
- **Custom templates: any compile-to-PDF toolchain (Typst, ...)** - `/add-template` no longer
  hardcodes a `lualatex`/`xelatex`/`pdflatex` engine enum. Custom templates now declare a
  source extension and a full compile command, so Typst (`typst compile`) registers the same
  way a custom LaTeX template does. Stock CV/cover letter templates stay LaTeX,
  unchanged. (#238)
- **Application-form fields as an optional third `/apply` artifact** - when a posting's
  application form asks screening questions, `/apply` can now offer a prep sheet of
  grounded answers alongside the CV and cover letter. Opt-in; the default two-document
  output never changes. (#212)
- **Confirmed facts write back to the profile** - when `/apply` or `/interview` surfaces a
  fact the user confirms (a skill, a date, a project detail), it is written back to the
  profile files in the same turn instead of being lost with the conversation. (#211)
- **CV methodology: in-progress qualifications and tenure-vs-output** - `05-cv-templates.md`
  gains explicit rules for stating in-progress certifications/degrees honestly and for
  checking claimed tenure against visible output (`framework_version` 1.2.1 -> 1.3.0). (#210)
- **Scraper flags mass-posting and recycled-listing patterns** - `/scrape` marks postings
  that look bulk-posted or recycled so they don't eat evaluation effort. (#207)
- **Retry contract pinned in CI** - all six portal CLIs now carry 429/5xx retry-backoff
  tests covering every fetch wrapper, so a silent regression in retry behavior trips
  CI. (#246)
- **README: the extension model, documented** - new Customization subsection "Extending the
  framework: portals, templates, criteria - and borrowing from other forks": the three
  extension points, the copy-one-folder pattern for borrowing a portal skill from another
  fork with a read-the-code-first checklist, and why there is deliberately no installer
  (the manual copy is the security model). Prompted by discussion #249.

### Fixed

- `/rank` shortlist and below-threshold tables include each posting's URL. (#236)
- `convert_salary_excel.py`: count/index columns pair by category name instead of
  adjacency (#219), standalone count columns store as counts (#230), and ragged rows from
  dimension-less spreadsheets no longer crash with an IndexError (#252).
- `cover.cls`: duplicate package imports removed and the `\ProvidesClass` name fixed to
  match the filename, silencing a class-name-mismatch warning. (#252)
- Portal CLI type-checking pinned to concrete `@types/bun` / `@bunli/*` versions to stop
  environmental CI type-drift. (#226)
- `freehire-search` points at freehire.me after the service's domain migration. (#229)
- `verify_pdf.py`'s missing-poppler error now includes per-OS install hints. (#252)

## [1.0.0] - 2026-07-22

First tagged release. This marks the framework as stable and gives forks a described
checkpoint to update against instead of a moving `master`. It is a baseline of what
already exists rather than a set of new changes; subsequent releases will document
what changed since the previous tag.

At this baseline the framework provides:

- **Application workflow** - a drafter/reviewer `/apply` pipeline (CV + cover letter),
  plus `/setup`, `/scrape`, `/rank`, `/interview`, `/outcome`, `/upskill`,
  `/expand`, `/html-report`, `/gmail-sync`, `/notion-sync`, `/add-portal`,
  `/add-template`, and `/reset`.
- **Portal search skills** - country-agnostic job-board CLIs (LinkedIn, freehire, and
  the Danish boards) in the portable Agent Skills format under `.agents/skills/`,
  discovered and orchestrated by `/scrape`, with an `enabled:` toggle for skipping
  portals.
- **Framework versioning** - `framework_version` markers on methodology files plus
  `tools/check_framework_version.py` (CI guard) and `tools/check_upstream_updates.py`
  (fork-side update preview).
- **Privacy and safety guards** - `.gitignore` protection for personal data, the
  `tools/security_guards.py` allowlist for `.gitignore` negations, and a CI policy of
  making no live portal requests.
- **Cross-runtime support** - a root `AGENTS.md` pointer so Codex and Antigravity can
  discover the portable portal skills, with Claude Code as the reference runtime.

[Unreleased]: https://github.com/MadsLorentzen/ai-job-search/compare/v1.7.1...HEAD
[1.7.1]: https://github.com/MadsLorentzen/ai-job-search/compare/v1.7.0...v1.7.1
[1.7.0]: https://github.com/MadsLorentzen/ai-job-search/compare/v1.6.0...v1.7.0
[1.6.0]: https://github.com/MadsLorentzen/ai-job-search/compare/v1.5.0...v1.6.0
[1.5.0]: https://github.com/MadsLorentzen/ai-job-search/compare/v1.4.0...v1.5.0
[1.4.0]: https://github.com/MadsLorentzen/ai-job-search/compare/v1.3.0...v1.4.0
[1.3.0]: https://github.com/MadsLorentzen/ai-job-search/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/MadsLorentzen/ai-job-search/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/MadsLorentzen/ai-job-search/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/MadsLorentzen/ai-job-search/releases/tag/v1.0.0
