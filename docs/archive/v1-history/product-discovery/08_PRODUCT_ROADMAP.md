# 08 — Product Roadmap

> Sequenced for a solo maintainer on M2/8GB. No dates promised — phases gate on metrics
> (decided: accuracy first), not calendar. Surface frozen throughout P0/P1 (decided);
> all-platforms-equal via Rust binary + existing 3-OS CI (decided — no per-platform features).

## Phase A — Consolidate & measure (foundation, no new surface)
1. Inventory TS-only surfaces; freeze TS feature work; parity fixtures become contract tests for Rust.
2. Expand eval corpus: India fresher gate cases (batch/stipend/bond/CTC), liveness cases. Publish baselines.
3. Salary path: ship starter data guidance OR downgrade CTC gate copy to flag-only honesty.

Gate: baselines committed; `spec_parity`/eval CI green with new cases.

## Phase B — P0 wedge: guided + verified (v1)
1. Rust guided wizard: setup questions → profile files (+JSON twin), search config; works with no agent/Bun/Python.
2. Fetch-verify top-N in rank flow: liveness + full-JD gate re-check; shortlist shows verification status + unevaluated-dimension labels.
3. Fallback apply pack (Markdown/HTML) with same grounding verifier; LaTeX remains dev path.
4. Windows install smoke as first-class CI evidence (binary path, no toolchains).

Gate: gate false-reject ≈0 on expanded corpus; liveness accuracy measured; fresh-machine Windows smoke passes.

## Phase C — P1 advantage
1. Outcome intelligence on existing surfaces: stuck-patterns + never-answered questions in report/shortlist (no new commands).
2. Cover mode in guided flow (opt-in, manifest-verified).
3. Repost/ghost heuristics beyond dedupe.

Gate: outcome metrics actually computed from tracker data in eval/fixtures; no new surface shipped.

## Phase D — P2 (only on evidence)
Interview/upskill revival, Gmail/Notion guided bindings, seeded-company growth via contributions,
dashboard only if non-dev adoption demands it, local/BYOK judgment revisit.

## Kill / pivot criteria
- If guided wizard adoption ≈0 among non-dev testers → dashboard decision forced (revisit B).
- If liveness fetch proves unreliable vs portal blocking → verification claim downgraded to snippet+flag honesty.
- If Rust port stalls → TS freeze revisited with evidence (do not silently dual-maintain again).
