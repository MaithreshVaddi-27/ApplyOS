# 06 — Accuracy & Performance

> Success criterion (decided): **accuracy metrics first.** Baselines below are the repo's
> measured numbers (ledger 2026-12-11 / Q8 Phase-10 measurements) — re-measure before
> citing externally. No latency/cost claims invented here.

## Accuracy — current state & gaps

| Area | State | Gap → action |
|---|---|---|
| Resume/profile extraction | Markdown profile = source of truth; JSON twin validated (`schemaVersion 1`); bullets without source warn | Wizard must preserve field-named errors; test with real-world messy resumes (eval corpus) |
| JD extraction | Portal SDK normalizes; `/apply` parses URL or pasted text; integrity gate flags hidden/instruction text | Fetch-verify (P0) re-extracts full JD from live page for top-N — snippet ≠ posting |
| Freshness/liveness | `rank --liveness` zero-token; staleness flag (>30d in spec flow) | Default-on for shortlist candidates; outcome must be open/closed/could-not-tell, never guessed |
| Eligibility/location gates | 9 canonical gates, deterministic | Re-run gates on fetched full text (bond/batch/CTC live in fine print snippets drop) |
| Dedupe | URL normalisation + requisition-spread collapse; measured false-merge 0.0 on labelled pairs (ledger) | Repost-with-new-ID remains (P1) |
| Skill synonym/transferable match | Deterministic token/skill overlap (technical/experience) | No synonym graph today; add only with eval cases proving false-negatives, not vibes |
| Explainable ranking | Contributions+quotes per dimension; unevaluated labelled | UI copy must carry the label to non-dev guided mode |
| Fabrication prevention | Quote verifier, manifest vs PDF text, page budgets | Extend same verifier to fallback pack + cover mode |

Eval harness exists (4 offline runners, corpus hash in ledger, CI gate); scoring/gate/dedupe
suites measured. **Expand with India-fresher cases** (batch gating, stipend floor, bond
wording, CTC split formats) before claiming "eligibility-verified" in marketing copy.

## Performance — measured baselines (Phase 10, reference machine)

Offline commands (5 runs): `eval` ~55ms (budget 500ms), `contract` ~50ms (500ms),
`snapshot` ~46–53ms (500ms), `doctor` ~1032–1153ms (3000ms). `rank`/`apply`/`scrape`
deliberately unbudgeted: they touch boards/agents; a ceiling would incentivize impolite
fetching. Per-call constants: 20s timeout, retries w/ backoff+`Retry-After`, 300ms pacing,
3-page default cap.

## Design rules going forward

- Deterministic first; LLM only via agent judgment (decided: no built-in LLM). Verification
  path (fetch + rules) is zero-token by design.
- Bounded work: fetch-verify top-N only (≈30), never whole scrape; cache by URL+content hash;
  reuse provider SDK fetch policy (timeouts/retries/robots) — no parallel fetch stacks.
- M2/8GB budget: Rust binary idle footprint small; avoid Node/Bun resident servers; eval +
  parity suites stay offline. Parallelism = portal fan-out with pacing, not unbounded threads.
- Measure before optimizing: add timings to wizard/verify paths when built; budgets only
  where the command is offline/deterministic (precedent: Q8).
- Cost: ₹0 marginal for core pipeline (user's agent subscription aside). BYOK/local-model
  options rejected for judgment in v1 (decided) — revisit only with demand evidence.
