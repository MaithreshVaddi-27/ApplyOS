# Phase B — Pipeline Integration

```
wizard/flags ─▶ profile.json ─▶ init (import seen/tracker) ─▶ scrape (existing boards)
            ─▶ rank [--liveness] ─▶ apply [--fetch|--compile] ─▶ tracker/report
```

No new machinery was added to the pipeline; Phase B connects the wizard to it and
closes the one fallback gap (INC2).

## How each stage is reached without an agent

| Stage | Command (existing) | Agent-free behaviour |
|---|---|---|
| Profile | `setup` (wizard/flags/import) | Validated `profile.json`; rank/apply read it via `load_profile_or_default` |
| Discovery | `scrape` (native boards/ATS; portal CLIs remain spec-layer) | Unchanged; engine-only portals are named as skipped warnings, never silent |
| Fetch | `apply --fetch`, `detail` | Full posting fetched over HTTPS into store when description empty |
| Liveness | `rank --liveness` | Closed excluded pre-scoring; could-not-tell scored **with note** (abstention labelled) |
| Eligibility | 9 gates in `evaluate_posting` (canonical `scoring.json`) | FAIL ⇒ `pass=false`; apply refuses pack without `--force` (veto reasons quoted) |
| Ranking | `rank` | Deterministic dims scored; behavioral/career/experience-without-evidence labelled `not evaluated` in explanation — never implied semantic |
| Documents | `apply` | Pack `.md/.tex/pitch/manifest` always written for passing postings; compile failure/no-engine now recorded as `compileNote` (JSON) / printed note, exit 0; tracker row still written |

## Honesty guarantees (verified in E2E, `05_…`)

- Ineligible (citizenship) posting: rank `pass=false` + eligibility FAIL note quoted;
  apply returns `vetoed:true` and writes **no pack** (`--force` is the explicit override).
- Eligible posting without judgment: score from deterministic dims only; explanation
  rows show `not evaluated: no quoted evidence from the posting`.
- Compile requested but unavailable/failed: `compileNote` states it; Markdown remains
  the deliverable. (Unit-verified for the note; engine-present compile verified live.)

## Known boundaries (unchanged, documented)

- Rank gates read the **stored** (scrape-time) description; full-page re-verification
  happens via `--liveness` (status) and `apply --fetch` (full text → gates). A rank-time
  fetch-verify for top-N remains future work (P0 roadmap item, not Phase B scope creep).
- Salary floors only flag/pass per gate semantics with user-supplied floors; no salary
  data claims (the `salary_data.json` path stays `PARTIAL`, untouched).
- Cover mode stays opt-in/off in specs; Rust `apply` pack has no cover output in this phase.
