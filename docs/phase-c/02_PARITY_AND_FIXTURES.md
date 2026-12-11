# Phase C — Parity Fixtures & Adversarial Cases

## Shared liveness fixture (`tests/fixtures/parity/liveness_cases.json`, 21 cases)

One observation → same status in TS `classifyLiveness` and Rust `classify_liveness`,
now pinned by fixture-generating tests on both sides (`shared_parity_fixture_cases`
in Rust core; `liveness-parity.test.ts` in TS core — test-only TS change, no src edits).

Cases: open 200/204/empty-body, closed 404/410, could-not-tell 401-class/403/429/500/503/
301-observed/error/no-response, closed markers (no-longer-accepting, applications-closed,
job-expired, position-filled — incl. an India-board phrasing), redirect-to-listing
(`/jobs`, `/careers`) closed, tracking-only and other-job redirects open (by design:
only listing redirects retire a posting).

## Adversarial fresher verification cases (benchmark E2E, local delayed server)

Seeded 12 rows (8 clean, 1 batch-fine-print, 1×404, 1×closed-marker, 1×stale-2025):

- Stored snippet clean ⇒ plain rank `pass=true`, `verified=false`, freshness fresh/stale labelled.
- `--liveness`: 404 and closed-marker rows excluded (10 scored).
- `--verify 2`: fetched full text for **batch1** flips `pass=true → false`
  (`batch-restricted to 2024 (candidate: 2026)`), `evidence_source=fetched`,
  note records the flip. Second fetched row verified with no flip.
- TS/Rust gate semantics for the flipped text are the Phase A corpus cases
  (g-014/g-015 batch range/exclusive) — same rules, now exercised post-fetch.

## Known parity boundaries (unchanged)

- TS rank gates on empty search-pass text vs Rust on stored text (documented surfaces).
- Fetch-layer differences (TS fetch in providers vs Rust detail parsers) are not
  fixture-pinned; the *classifier* and *gate* semantics are.
