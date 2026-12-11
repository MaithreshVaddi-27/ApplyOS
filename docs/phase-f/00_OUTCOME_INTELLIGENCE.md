# Phase F — Outcome Intelligence (existing surfaces only)

## What exists, now surfaced deterministically

No new commands, schemas, or services. Two existing surfaces enriched:

### 1. Salary-label honesty (both engines)

Compensation gate notes now distinguish **advertised** figures (parsed from
posting text) from **not advertised** (absent):

- `CTC ~8.0 LPA < floor 12 LPA (advertised in posting)`
- `no CTC stated (not advertised)`

Applied in TS `gates.ts` and Rust `scoring.rs` (mirrored wording). Verdicts and
floors unchanged — labels only. `salary_data.json` estimates remain
**unintegrated** into ranking by design (flag-only honesty, locked decision);
the report and doctor now say so explicitly instead of implying coverage.

### 2. Rust `report` outcome insights (`crates/cli/src/skills.rs`)

The HTML report previously showed only the raw applications table. It now adds,
computed from the same tracker rows:

- **Funnel**: counts per canonical status (9 TS statuses, mirrored) plus any
  non-canonical status verbatim.
- **Conversion**: advanced (interview/offer/hired) ÷ submitted (non-empty,
  non-drafted), always printed with its `n`; `n < 8` flagged
  “small n, treat as indicative only”.
- **By portal**: submitted/advanced per URL host (www-stripped) — the tracker
  has no portal column, so host-of-URL is the only honest join available.
- **Follow-ups due**: `applied` rows older than 7 days (the `/outcome` default
  cadence), company/role/age inlined.
- **Compensation line**: states whether advertised-only or `salary_data.json`
  present (estimates available via `tools/salary_lookup.py`, never ranked).

`doctor` gains `salaryData: bool` (cwd `salary_data.json` presence, matching the
repo-root convention used by `tools/salary_lookup.py`).

Semantics mirror TS `patterns.ts` (submitted/advanced/small-n<8) so both
engines describe the same funnel; no inferred joins and no causal language.

## Evidence

- Unit tests (`skills.rs`): 6-row fixture → submitted 4, advanced 1,
  conversion 0.25, small_n true; per-host splits exact; stale list contains
  only the 10-day-old applied row; empty-set and both salary lines pinned.
- Binary spot-check (temp project): `doctor` prints `"salaryData": false`;
  `report` renders “No salary_data.json found — no estimates are shown” and
  “Conversion: — (no submitted rows)”.
- TS matching tests updated for the new note wording; 899 pass.
