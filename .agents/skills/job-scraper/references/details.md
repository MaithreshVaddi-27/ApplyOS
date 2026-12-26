# Job Scraper — Detailed Rationale & Schema Notes

Companion reference to [SKILL.md](../SKILL.md). Split out to keep `SKILL.md`
under Antigravity's 24 KB preloaded-body limit while preserving every contract
rationale verbatim.

## Engine delegation & field-name details (Step 1b)

- **`engine: off`** (default) — agent runs portal CLIs directly.
- **`engine: shadow`** — run the engine fan-in alongside and report diffs in the
  summary; engine writes nothing.
- **`engine: on`** — engine fan-in produces rows:
  `bun run applyos/apps/cli/src/cli.ts scrape --format json --stage <stage> --type <type>`.
- Scoring stays with `04-job-evaluation.md` / `/rank`. Since ADR-0012 the engine
  shares canonical scoring semantics (`tools/spec_parity.py` reports 0 known
  differences); without a versioned judgment input, treat engine scores as
  deterministic-only partial scores.
- Field-name boundaries differ across layers: provider result `date`, engine row
  `postedDate`, seen store `posted_date`. Inspect
  `bun run applyos/apps/cli/src/cli.ts contract --format json` rather than guessing.

## `seen_jobs.json` field rationale (Step 4)

- **`portal`**: records which CLI skill produced the job (used by Step 4.75 health
  checks). Never backfill entries predating this field.
- **`source`**: `cli` for Step 1b portal-CLI output, `websearch` for Step 1c
  fallback. Keeps ghost-job reports diagnosable after scrollback is gone; never
  backfill because the mechanism was not recorded.
- **`/rank` additive fields**: `rank_score` (0–100), `rank_verdict`, `rank_date`,
  `location_verdict` (PASS/FAIL/FLAG), `language_gate` (PASS/FAIL), `language_note`,
  `strengths`/`gaps` (1–3 verbatim bullets each), `status: "ranked"`. Do not drop
  these when re-writing entries. Legacy `location` strings holding PASS/FAIL/FLAG
  are read as `location_verdict` only when `location_verdict` is absent.
- **`deadline`**: base field from Step 2 detail fetch (`null` = none stated;
  missing key = predates field). Never infer or backfill.
- **`posted_date`**: posting's own publication date from the portal CLI `date`
  field (`null` = omitted; missing key = predates field). Distinct from
  `first_seen`. Prevents stale postings (e.g. a 2024-05-13 listing ranking #1)
  from going unnoticed. Never infer or backfill.
- **`description` / `description_date` / `description_url`**: Step 2 detail-fetch
  cache. `/rank` reuses it when `description_url` matches `url` and
  `description_date` is within 14 days; re-fetches otherwise.

## Referral contact-link rationale (Step 4.5)

- Deliberately link-generation only: no scraping, no third-party API, zero runtime
  dependencies or credentials.
- **Referral first**: always present link A (recruiters/TA) before link B (role/team
  peers). For the `student` stage, also point at college alumni groups (and batch
  WhatsApp groups when `market: india`).

## Portal health-check rationale (Step 4.75)

- Scraper CLIs can exit 0 with empty/garbled output when markup changes; the free
  pass inspects current-run results (`company` null/empty, empty titles, undecoded
  `&amp;`/HTML, off-portal URLs) and yield history against `seen_jobs.json`.
- Escalation is bounded to one sentinel probe (example query from portal SKILL.md,
  limit 3, `--format json`) and at most one broader single-word retry. A 429 or
  block page is **inconclusive (rate-limited)**, never evidence of breakage.
- Probe-only mode (`/scrape health [portal]`): probe installed portals (enabled by
  default; disabled only when named explicitly), plus one `detail` fetch per
  healthy portal.
