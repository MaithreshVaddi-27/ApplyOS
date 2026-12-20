# Phase E — Regression Results & Known Issues

## Gate verdict: **PASS** (next phase awaits approval)

## Regression (post-change)

| Suite | Result |
|---|---|
| TS `bun test` | **899 pass / 0 fail** (73 files; +2 matching, +1 explain fixture case, +1 liveness-parity file vs Phase D) |
| TS typecheck | 9/9 exit 0 |
| Rust workspace | **57 pass / 0 fail** (incl. relevance mirror + parity fixtures) |
| Clippy (cli/core/docgen) | clean |
| Python | 691 OK (1 skipped) |
| spec_parity / security_guards | OK (0 known differences) |
| Eval baseline | regenerated (`eval --update-baseline`); ranking suite 18 labels, new metrics within tolerance |

## Changed files

TS: `matching/src/{score,explain}.ts` (discount, source), `evals/runners/ranking.ts`
(relevance metrics + rank in distribution), tests/fixtures. Rust: `core/src/scoring.rs`
(discount, source, relevance mirror test, explain source assert). Corpus:
`ranking.json` (18 items, relevance labels), `RUBRIC.md` (Phase E rules),
`score_cases.json` (p5, reformatted by script), `explain_cases.json` (source case),
baseline regen. No commits.

## Known issues / trade-offs (documented, not hidden)

1. **Recall@k is tie-limited:** most relevant fresher items score 35 (technical full,
   experience 0 because skill words aren't in the title), tying with irrelevant
   senior-by-years items. P@5/R@5 therefore don't move with the title discount.
   A description-aware experience proxy is a dimension redesign — future ADR.
2. **Description-level seniority** ("5+ years required") remains gate-pass by ADR-0012
   and score-visible only via missing experience evidence.
3. **Degree semantics absent** from `Candidate` — see `00_…`; needs ADR to change.
4. **abstentionRate = 1.0** in deterministic mode is the honest ceiling: behavioral/
   career (45–55% of weight by stage) always abstain without agent judgment.
   Scores must be read as partial (explanation notes say so on every row).
5. **Corpus size:** 18 relevance items is small; P@k swings ±0.09 per item swap.
   Expand labels before treating decimals as stable quality guarantees.

## Deviations
None: no gates/weights/schema changes, no new commands, judgment remains optional.
