# ADR-0012: Canonical score semantics — spec model wins, no renormalization

**Date**: 2026-12-10
**Status**: accepted
**Deciders**: Maintainer (approved 2026-12-10, audit Q-E: "Spec wins")

## Context

Audit 2026-12-10 (§01/§06) verified that the four carriers of scoring agree on
*weights/bands/gate names* (`framework/scoring.json`, `tools/spec_parity.py` OK)
but diverge on *semantics*:

- Spec/Python (`rank.md`, `tools/rank_state.py:513-521`): all four dimensions are
  required. A score with no quote is `unattributed` — it still counts at full
  canonical weight. A missing dimension score is an error.
- TS (`packages/matching/src/explain.ts:64-69`): a dimension with empty evidence
  is `not evaluated` and its weight is **removed from the denominator**
  (renormalized). No production caller passes a judgment input
  (`apps/cli/src/rank.ts:73`, `apply.ts:236`), so behavioural+career (45–55% of
  weight) silently vanish from every engine score.
- Rust mirrors the renormalization and adds divergences: a seniority FAIL inside
  the eligibility gate, an optional 10th `stale` gate in `runGates`-equivalent,
  and a `fresher` default stage where TS uses `experienced`.

The H1–H3 hybrid packets closed *fixture* parity on the renormalized semantics;
production paths were not on the parity path. `spec_parity.py` never parses Rust.

## Decision

**The spec model is canonical for score *semantics*, not just its tables.**

1. No renormalization anywhere. Every dimension keeps its canonical weight in
   the denominator (`framework/scoring.json` stage weights).
2. A dimension with no quoted evidence or no judgment input is `not evaluated`:
   raw 0, contribution 0, **canonical weight retained**, and the explanation
   carries an explicit incomplete-score note. It is never silently dropped.
3. Behavioural/career judgment reaches scores only through an explicit,
   versioned `JudgmentInput` (existing TS type). Engine CLIs gain
   `--judgment <file>` in both TS and Rust:
   - `apply` (single posting): `{version, dimensions:{behavioral:{score,reason}, career:{...}}}`
   - `rank` (batch): `{version, byUrl:{"<url>":{behavioral:{...}, career:{...}}}}`
   Absent judgment is legal input (deterministic-only score, flagged incomplete);
   it is no longer presented as a full four-dimension score.
4. Rust gate semantics align to TS/spec: eligibility = citizenship/residency/
   clearance only (seniority is experience-dimension evidence, not a veto);
   `stale` stays a standalone advisory (`staleGate`), never a `runGates` member;
   emitted gate ids are canonical (`notice-period`, `timezone-overlap`,
   `compensation` — `ctc` remains a code-level alias export only);
   engine candidate stage default is `experienced` (TS) in rank/apply fallbacks.
   Location matching gains the Rust city-split rule in TS (candidate
   `"San Francisco, US"` matches posting `"San Francisco"` and vice versa) —
   the one deliberate semantic *extension*, applied to both engines.
5. `tools/spec_parity.py` is extended to parse Rust gate ids and the
   no-renormalization rule, closing the blind spot that let this drift.

## Alternatives Considered

### Alternative 1: Engine wins (renormalized 2-factor is canonical)
Amend spec+Python to match. Rejected by maintainer 2026-12-10: the spec layer's
agent-judged four-dimension score is the user-facing truth (`/rank`), and two
different meanings for the same band names is the drift this ADR exists to end.

### Alternative 2: Two labelled modes (`full|fast`)
Honest but permanent dual semantics; every consumer must branch. Rejected for
the same reason as full migration in ADR-0011: complexity must be argued from a
problem that exists — one canonical semantics plus an explicit incomplete flag
covers the deterministic-only use case.

## Consequences

### Positive
- One meaning for a score on every surface; explanations sum to the score
  from canonical weights, reproducible from stored rows (as Python already does).
- Parity fixtures now pin production-path semantics in TS *and* Rust.

### Negative
- Engine scores without judgment input drop (behavioural+career contribute 0).
  Bands shift for engine-only runs; spec-agent scores with judgment are unchanged.
  Eval baseline `ranking` suite is self-referential (ρ=1 either way); gate/doc
  suites unaffected. Fixture expected scores regenerated under the new semantics.
- Callers that relied on renormalized partial scores must now supply judgment
  or read the incomplete flag.

### Migration
`score_cases.json` expected scores regenerated; test names updated. No stored
state migration: explanations are recomputed at score time from canonical rows.
