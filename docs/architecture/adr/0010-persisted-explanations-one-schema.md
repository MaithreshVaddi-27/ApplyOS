# ADR-0010: Explanations are persisted, and one schema guards the seen store

**Date**: 2026-12-02
**Status**: accepted
**Deciders**: ApplyOS maintainers

## Context

`/rank` produced a score per posting, and the evidence behind it existed only in the ranking run's
memory. Once `tools/rank_state.py apply` wrote `rank_score` and `rank_verdict`, the quote that
justified a dimension, the gate that vetoed a posting, and the model version that produced the
number were all gone. Asking "why was this job excluded?" meant re-fetching and re-scoring — or
guessing. The TUI's detail view could only show what the store held, so it showed a number.

The store itself had the same problem in two places. The engine
(`applyos/packages/core/src/state.ts`) and the Python tooling (`tools/rank_state.py`) each encoded
the seen-store format separately, and either could accept a write the other misread. Both are
written by agents and hand-edited by candidates, so "it loaded once" is not evidence that it is
well-formed.

## Decision

**The explanation is data, not a display artefact.** Every ranked entry carries an `explanation`:
`modelVersion`, the stage row, one row per scoring dimension (`name`, `weight`, `raw`,
`contribution`, `evidence` or `null`, `status`), the validated `gates` with their verdicts and
quoted notes, and optional `judgmentVersion` and `notes`. `Σ (weight × raw) × 100` is the stored
`rank_score`, so a reader can recompute the score from the rows stored beside it.

**A dimension with a score but no quote is `unattributed`, not silently explained.** The score
counted; the reason for it is absent, and the record says which. Nothing is invented to fill the
gap, and a dimension that was never evaluated stays distinguishable from one scored at zero.

**One schema, two runtimes, one corpus.** `framework/seen_store.schema.json` is the only definition
of the store. `applyos/packages/core/src/schema.ts` and `tools/seen_schema.py` both implement it,
and both replay `tests/fixtures/seen_store_cases.json`, so a change one accepts and the other
rejects fails a test rather than a candidate's workspace.

**The write boundary validates.** `writeSeenStore` and `rank_state.py apply` check the whole
document before replacing a byte, through a temp-file-and-rename write (`atomic.ts`), so a rejected
write leaves the previous store intact. Unknown legacy fields (`first_seen`, `description`,
`description_date`) stay allowed and ignored: a store written before this ADR must still be
readable. `rank_state.py validate` runs the same check read-only, so an agent can inspect a store
before trusting a write.

## Alternatives Considered

### Re-derive the explanation on read

- **Pros**: no new stored fields.
- **Cons**: needs the posting and the judgment input again, may answer differently after a model
  change, and cannot explain an expired posting at all.
- **Why not**: the question is historical — "why was this excluded *then*" — and a re-derivation
  answers a different one.

### Keep two validators and tolerate divergence

- **Pros**: no shared fixture.
- **Cons**: the failure mode is a workspace one tool can write and the other cannot read.
- **Why not**: the fixture is cheap and makes the divergence loud.

### Reject unknown fields

- **Pros**: the strictest possible store.
- **Cons**: every existing store, and the scraper's own additive fields, would fail.
- **Why not**: strictness at the wrong boundary breaks backward compatibility; ADR-0003's
  local-first promise covers the candidate's existing workspace.

## Consequences

### Positive

- A ranked entry is auditable offline, with the model version that produced it.
- The TUI shows the stored explanation instead of reconstructing one.
- A malformed or hand-corrupted store is caught at the write, not discovered later by a reader.

### Negative

- The store grows: an explanation per ranked entry, and the gates with their notes.
- The schema is now a contract two runtimes implement together; adding a field means touching both
  and the shared fixture.

### Risks

- A bulky explanation in a table view. The TUI keeps the short band line and renders dimensions and
  gates only in `detail`.
- A schema strict enough to reject a legitimate store. The shared corpus is the guard: every
  accepted legacy shape in it is a case the schema must keep accepting.
