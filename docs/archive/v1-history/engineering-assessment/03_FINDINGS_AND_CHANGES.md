# Phase A — Loop Findings, Changes & Prompt Review

## Demonstrated bugs fixed (hypothesis → evidence → smallest fix → mirror)

| # | Bug (eval item) | Root cause | Fix | Mirror |
|---|---|---|---|---|
| F1 | g-022 false-reject: "Citizenship is not required" | TS regex `[ ^.]{0,30}?(required)` matched across the negation | Negation guard in `eligibilityGate` (inside-match + 25-char before-window), matchAll scan | Rust: token-based before-window guard (substring "citizenship required" already missed this phrasing; guard covers "no citizenship required") |
| F2 | g-023 false-accept: "Only Indian citizens may apply" | No pattern for citizens-only phrasing | Two patterns (only…citizens may/can apply; citizens only) | Rust substrings `citizens may apply`, `citizens only`, `citizen only` |
| F3 | g-020 false flag: "No service bond is required" | Bond regex matched negated term | Sentence-prefix negator skip, matchAll | Rust token before-window guard (initial `contains(" no ")` missed string-start; fixed to token split — caught by new Rust test) |
| F4 | g-014 false flag: "2025/2026 batch" candidate 2026 | Regex matchAll consumed "2025/2026 batch" capturing only 2025 | Range reader (2025/2026, 2025-2026, 2025-26) expanding spans ≤10y when a batch term is near | Rust already correct (alphanumeric tokens split the range) — pinned by new Rust test, no code change |
| F5 | g-030 missed flag: "12 LPA (3 LPA fixed…)" vs 12 floor | First LPA amount wins | Fixed/base component read first (`N LPA fixed`) | Rust: `parse_first_amount_near` with `lpa fixed` markers first |
| F6 | d-009 dedupe miss: http vs https | `normalizeUrl` kept scheme | Strip scheme in canonical key (both branches) | Rust `strip_scheme`; shared parity fixture expected keys updated + scheme case added |

## Eval-runner & tooling fixes

- **C5 attribution:** gates runner recorded every false-accept under all 4 hard gates
  (`eligibility:[0,1,0]` for a seniority case). Now per-item (`item:g-002`); metrics unchanged.
- **Baseline `measured`:** `--update-baseline` silently dropped the field; `updateBaseline`
  now stamps the date. Baseline file restored to include it.

## Non-bugs (measured, by design — no code change)

- g-002/g-032 seniority and g-033 degree false-accepts: ADR-0012 — eligibility gate is
  citizenship/clearance only; seniority/degree are score evidence. Adding veto gates would
  cross a frozen ADR boundary → **stopped, documented** (future decision, not Phase A).
- g-028 null-location reject: fail-closed gate behaviour; rubric records it as the default
  to revisit if portal null-location rates are high (OQ in `04_…`).
- Documents-suite metric drops: new corpus manifests are intentionally defective;
  the suite measures manifest quality, so rates fall by design.

## Prompt review (specs are the prompts)

No spec/prompt text changed in Phase A — correctly: the demonstrated defects were
deterministic-code bugs, not prompt defects, and specs are a frozen surface (decision #16).
Findings recorded for Phase B instead:
- Judgment-input guidance (`04-job-evaluation.md`, `rank.md`) already demands quoted evidence;
  the engines now label unevaluated dimensions — prompts need no change to stay truthful.
- Future prompt work (minimal tokens, schema adherence) should be driven by a demonstrated
  judgment-parse failure rate, measured via `parseJudgmentInput` error paths — none observed
  in Phase A scope. Do not pre-optimize prompts without that measurement.
