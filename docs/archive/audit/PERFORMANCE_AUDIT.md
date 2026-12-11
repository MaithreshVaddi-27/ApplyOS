# ApplyOS Performance, Reliability & Resource Audit

**Audit Date:** 2026-12-06  
**Baseline:** [BASELINE.md](BASELINE.md) (`standalone` @ `add2c23`)  
**Scope:** LLM context budgets, Python state/lookup scaling, TypeScript HTTP fetch/retry/concurrency/fan-out, and memory/disk I/O patterns.

---

## 1. Verified Performance, Concurrency & Reliability Defects

### High Findings

#### PERF-01 — LLM context-budget explosion: `/scrape`, `/notion-sync`, and `/upskill` read full `workspace/seen_jobs.json` directly
- **Severity:** High
- **Evidence:** `.claude/skills/job-scraper/SKILL.md:42, 165-200`, `.claude/commands/notion-sync.md:41`, `.claude/skills/upskill/SKILL.md:40`, compared with `.claude/commands/rank.md:28` and `tools/rank_state.py`.
- **Actual Impact & Reproduction:** `workspace/seen_jobs.json` is append-only across the life of a job search and stores full posting `description` strings (`job-scraper/SKILL.md:180`). While `/rank` delegates I/O to `tools/rank_state.py`, `/scrape`, `/notion-sync`, and `/upskill` instruct the agent to read the entire JSON file into the LLM context window (and `/scrape` edits/rewrites it in-context). At hundreds of stored entries, this saturates context tokens, increases latency/cost per turn, and risks truncated JSON writes.
- **Recommended Fix:** Add compact subcommands to `tools/rank_state.py` (or `tools/state_io.py`) for `/scrape` upsert/dedupe, `/notion-sync` filtered query (`rank_score >= min_score`), and `/upskill` gap extraction (`{title, company, rank_score, gaps}` only).
- **Acceptance Criteria:** Neither `/scrape`, `/notion-sync`, nor `/upskill` reads raw `workspace/seen_jobs.json` into LLM context; all operations go through tested Python state helpers.
- **Status:** Open (verified defect).

#### PERF-02 — Broken `/rank` description cache forces redundant network fetches on every ranking pass
- **Severity:** High
- **Evidence:** `.claude/commands/rank.md:28, 70`, `.claude/skills/job-scraper/SKILL.md:118-119, 198`, `tools/rank_state.py:176-186` (`cmd_candidates`), `tests/test_rank_state.py:75-80`.
- **Actual Impact & Reproduction:** `/scrape` caches `description`, `description_date`, and `description_url` in `seen_jobs.json` specifically so `/rank` can avoid re-fetching postings within 14 days (`rank.md:70`). However, `rank_state.py` `cmd_candidates()` strips those fields and outputs only `{key, title, company, url, portal, deadline, posted_date}`. Because `rank.md:28` forbids reading `seen_jobs.json` directly, the cache is **never** hit: `/rank` re-fetches every candidate URL while `seen_jobs.json` still pays the storage bloat.
- **Recommended Fix:** Project valid cached descriptions (`description_url == url` and `description_date` within 14 days of `--today`) in `cmd_candidates()` (or via `--include-cache`), or stop storing `description` blobs in `seen_jobs.json` and remove the dead cache step from `rank.md:70`.
- **Acceptance Criteria:** Verified unit test in `tests/test_rank_state.py` proves fresh cache hits surface `description` while stale/mismatched URLs are omitted.
- **Status:** Open (verified defect).

#### PERF-03 — `tools/robots_check.py` ReDoS and `applyos` `robotsAllows` unbounded body hang
- **Severity:** High
- **Evidence:** `tools/robots_check.py:108` (`_match`), `applyos/packages/core/src/robots.ts:42-44` (`robotsAllows`).
- **Actual Impact & Reproduction:**
  1. In `tools/robots_check.py:108`, every `*` in a `Disallow`/`Allow` rule becomes `.*` in `re.match('^...', path)`. A hostile `robots.txt` containing repeated wildcards (`Disallow: /*a*a*a...*b`) triggers catastrophic backtracking on non-matching URLs.
  2. In `applyos/packages/core/src/robots.ts:42-44`, `clearTimeout(timer)` runs right after `await fetch(...)` headers arrive and **before** `await res.text()`, so a trickle/stalled `robots.txt` response body hangs `robotsAllows` (and all subsequent company/unified scrapes) indefinitely.
- **Recommended Fix:** Collapse consecutive `*` (`re.sub(r"\*+", "*", ...)` or use a linear-time two-pointer glob matcher) in `robots_check.py`; in `applyos` `robotsAllows`, keep the `AbortController` timer active across `await res.text()` (matching `fetchText` in `core/src/fetch.ts`).
- **Acceptance Criteria:** `/*a*a*...*b` completes in `<10 ms`; a stalled `robots.txt` response body aborts within `timeoutMs`.
- **Status:** Open (verified defect).

### Medium Findings

#### PERF-04 — Unbounded fan-out & missing global deadline / AbortController cancellation (`careers-search`, `weworkremotely-search`)
- **Severity:** Medium
- **Evidence:** `.agents/skills/careers-search/cli/src/commands/search.ts:34-65`, `.agents/skills/weworkremotely-search/cli/src/commands/detail.ts:35-61`.
- **Actual Impact:**
  - `careers-search` loops sequentially across up to 17 boards × up to 3 pages (or 500 with `--max-pages 0`) × 20s timeout + retries with no overall wall-clock budget.
  - `weworkremotely-search` `runDetail` fires all 10 `CATEGORY_MAP` RSS feeds simultaneously via `Promise.allSettled` with no `AbortController` tied to its 60s `deadlineMs` (checked only before start) and swallows fetch errors into `NOT_FOUND`.
- **Recommended Fix:** Add a global `deadlineMs` budget to `careers-search` `runSearch` (matching `applyos` `runCompanySearch`); cancel in-flight RSS requests via `AbortController` on deadline/hit in `weworkremotely-search` and surface total outages as `FETCH_ERROR`.
- **Status:** Open (verified defect).

#### PERF-05 — Missing rate-limit pacing on multi-request loops & `Retry-After` disregard
- **Severity:** Medium
- **Evidence:** `applyos/packages/company-scraper/src/connectors/smartrecruiters.ts:43-53`, `applyos/packages/portals/src/weworkremotely.ts:76-82`, `applyos/apps/cli/src/apply.ts:69-121` (`runApplyBatch`), `.agents/skills/careers-search/cli/src/connectors/enterprise.ts:199-247` (`salesforceSearch`), and retry helpers across all 12 portal CLIs.
- **Actual Impact:**
  - `searchSmartRecruiters` (up to 20 pages), `salesforceSearch`, `searchWwr` (3 feeds), and `runApplyBatch` loop over sequential requests to the same host with 0 ms pacing.
  - None of the 12 portal CLIs or `applyos` `fetch.ts` honor HTTP `Retry-After` headers on `429`/`503`.
- **Recommended Fix:** Call `pace(host, 300)` between consecutive requests to the same host in `searchSmartRecruiters`, `searchWwr`, `salesforceSearch`, and `runApplyBatch`; honor numeric `Retry-After` (capped at `maxDelayMs`) when retrying `429`/`503`.
- **Status:** Open (verified defect).

#### PERF-06 — `fetchJson` retries deterministic `4xx` responses without backoff or body cancellation (`applyos`)
- **Severity:** Medium
- **Evidence:** `applyos/packages/core/src/fetch.ts:10-66` (`fetchJson`), `applyos/packages/portals/src/freehire.ts:39`.
- **Actual Impact:** Deterministic `404`/`400`/`401`/`403` responses (e.g., `freehire.me/api/jobs` returning 404 on every `applyos scrape`/`rank`) are retried immediately once with 0 ms delay and without calling `res.body?.cancel()`, wasting requests and leaking response streams.
- **Recommended Fix:** Cancel `res.body` on `!res.ok` and retry only transient `429`, `5xx`, and network/timeout errors (never `400/401/403/404/410`), matching `fetchText` error semantics.
- **Status:** Open (verified defect).

#### PERF-07 — `runApplyBatch` re-reads `profile.json` and `registry.yaml` on every item (`applyos`)
- **Severity:** Medium
- **Evidence:** `applyos/apps/cli/src/apply.ts:69-121` (`runApplyBatch`), `171-207` (`resolvePosting`).
- **Actual Impact:** For a batch of `N` postings, `loadProfile` re-reads and re-validates `profile.json` `N` times (`runApply` per item), and `loadRegistry` re-reads `registry.yaml` inside `resolvePosting` on every Lever/SmartRecruiters/Workday entry.
- **Recommended Fix:** Load and validate `profile` once before the batch loop and cache `loadRegistry()` per process/run.
- **Status:** Open (verified defect).

#### PERF-08 — `detailLever` downloads entire company job board JSON (`applyos`)
- **Severity:** Medium
- **Evidence:** `applyos/packages/company-scraper/src/connectors/lever.ts:39` (`detailLever`).
- **Actual Impact:** `detailLever` fetches `https://api.lever.co/v0/postings/${slug}?mode=json` (every open posting at the company) and searches linearly for `p.id === id` instead of fetching `/v0/postings/${slug}/${id}`.
- **Recommended Fix:** Query `/v0/postings/${slug}/${encodeURIComponent(id)}` directly (falling back only if needed).
- **Status:** Open (verified defect).

#### PERF-09 — `tools/rank_state.py` concurrent write race & pre-slice dict allocation in `cmd_candidates()`
- **Severity:** Medium
- **Evidence:** `tools/rank_state.py:71-108` (`load_state`, `save_state`), `157-190` (`cmd_candidates`), `236-240`, `396-397`.
- **Actual Impact:**
  1. `cmd_apply` and `cmd_sweep --write` perform unsynchronized read-modify-write (`load_state` → mutate → `save_state`), so concurrent runs silently overwrite each other's state despite atomic `os.replace`.
  2. `cmd_candidates` allocates projected 7-key dicts for every eligible entry in `seen_jobs.json` before discarding everything after `selected[:args.limit]`.
- **Recommended Fix:** Guard read-modify-write cycles with cross-platform file locking (`fcntl.flock` / `msvcrt.locking`); track `eligible` as an integer counter and stop appending to `selected` once `len(selected) >= args.limit` (when `limit > 0`).
- **Status:** Open (verified defect).

#### PERF-10 — `tools/salary_lookup.py` redundant regex passes in `match_score_optimized()`
- **Severity:** Medium
- **Evidence:** `tools/salary_lookup.py:171-257` (`normalize`, `extract_core_words`, `match_score_optimized`).
- **Actual Impact:** For each candidate company row, `match_score_optimized` calls `normalize(entry_name)` (13 regex passes) and then calls `extract_core_words(entry_name)` (13 more regex passes) up to 3 separate times (`lines 210, 231, 237`), plus repeated `anglicize()` comprehensions.
- **Recommended Fix:** Compute `n_words` and `n_words_ang` at most once lazily per entry.
- **Status:** Open (verified defect).

#### PERF-11 — `careers-search` retry logic retries permanent 4xx errors (`400`/`401`/`403`/`404`)
- **Severity:** Low
- **Evidence:** `.agents/skills/careers-search/cli/src/helpers.ts:34-46, 72-79`.
- **Actual Impact:** Non-429/non-5xx HTTP errors throw inside the retry `try/catch`, executing redundant retry delays on permanent 401/404 responses (and `unstop-search` / `wellfound-search` have off-by-one retry counts where `retries = 3` executes 2 retries).
- **Recommended Fix:** Break immediately on non-retryable 4xx statuses (`400, 401, 403, 404, 410`) and align retry loop bounds across CLIs.
- **Status:** Open (verified defect).

#### PERF-12 — `applyos` `freehire.ts` repeatedly polls a known-404 endpoint on every `scrape`/`rank`
- **Severity:** Low
- **Evidence:** `applyos/packages/portals/src/freehire.ts:39`, `applyos/PROVENANCE.md:23` (`freehire UNVERIFIED 404`).
- **Actual Impact:** Every `applyos scrape` or `applyos rank` (unless `--stage` excludes it) pays up to 2 HTTP requests (`fetchJson` retries the 404 once per PERF-06) against a known broken endpoint.
- **Recommended Fix:** Gate `freehire` behind an explicit opt-in or fix PERF-06 so 404 fails fast on 1 request without retry (until a verified endpoint is confirmed).
- **Status:** Open (verified defect).

---

## 2. Assumptions & Improvement Suggestions (Non-Defects)

- **Large `output/applications/` archive scaling during `/setup` Path A:** Reading every past `job_posting.md`, `cv_draft.tex`, and `outcome.md` (`setup.md:112-128`) scales linearly with career application count and may overflow smaller model context windows once archives exceed ~15–20 roles. *Suggestion:* Summarize or process archives incrementally rather than loading all drafts into one turn.
- **Sequential cross-host scraping in `applyos` (`runCompanySearch`):** `applyos/packages/company-scraper/src/search.ts:59` iterates across distinct ATS hosts sequentially. Running distinct hosts concurrently with per-host pacing (`pace(host, 300)`) would cut multi-company wall-clock latency without increasing per-host request rates.
- **Vendored skill token overhead:** `job-description-analyzer/SKILL.md:285-305` retains an excluded `COVER LETTER TALKING POINTS` section, and `offer-comparison-analyzer` / `salary-negotiation-prep` include long US-specific examples. Trimming unused prose reduces per-turn prompt overhead on `/rank` and `/apply`.
