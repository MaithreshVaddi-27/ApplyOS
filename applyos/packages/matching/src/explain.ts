// Origin: clean-room 2026-11-26, Phase 5 of docs/PROJECT_BLUEPRINT.md. Author: OpenCode agent.
//
// Every score carries an explanation.
//
// A dimension's evidence is a quote from the posting, never a manufactured
// strength. A dimension with no evidence is not scored: it is reported as
// "not evaluated" and contributes 0 — but its canonical weight stays in the
// denominator (ADR-0012: no renormalization; the spec model is canonical).
// Renormalizing would silently present a two-dimension partial score as a
// full four-dimension score.
import type { GateResult } from "./gates.js";
import type { ScoringBand } from "./weights.js";

export type DimensionStatus = "scored" | "not evaluated";

export type DimensionSource = "deterministic" | "judgment" | "none";

export interface ExplainedDimension {
  name: string;
  /** Phase E: how this row was produced — deterministic core, agent judgment, or not evaluated. */
  source: DimensionSource;
  /** Weight in the score sum. Always the canonical weight — never renormalized (ADR-0012). */
  weight: number;
  /** The weight from framework/scoring.json. Identical to `weight`. */
  canonicalWeight: number;
  /** 0..1. Zero for an unevaluated dimension. */
  raw: number;
  /** weight × raw. Σ contribution × 100 is the score. */
  contribution: number;
  /** A quote from the posting, or the literal "not evaluated" marker. */
  evidence: string;
  status: DimensionStatus;
}

export interface ScoreExplanation {
  dimensions: ExplainedDimension[];
  band: ScoringBand;
  gates: GateResult[];
  modelVersion: string;
  /** The agent's judgment version, when a judgment input was supplied. */
  judgmentVersion?: string;
  /** Advisories that inform but never veto (for example posting age). */
  notes: string[];
}

/** A dimension the core did not evaluate. Canonical weight retained; contributes 0 (ADR-0012). */
export function notEvaluated(name: string, canonicalWeight: number): ExplainedDimension {
  return {
    name,
    source: "none",
    weight: canonicalWeight,
    canonicalWeight,
    raw: 0,
    contribution: 0,
    evidence: "not evaluated: no quoted evidence from the posting",
    status: "not evaluated",
  };
}

export interface DimensionInput {
  name: string;
  canonicalWeight: number;
  raw: number;
  evidence: string;
  /** Defaults to "deterministic"; judgment-supplied dims pass "judgment". */
  source?: DimensionSource;
}

/**
 * Build the dimension rows. An empty quote means "not evaluated".
 * Weights are canonical and never renormalized (ADR-0012): an unevaluated
 * dimension keeps its weight in the sum and contributes 0, so Σweight = 1
 * and a partial (judgment-free) score is visibly incomplete, not inflated.
 */
export function explainDimensions(inputs: DimensionInput[]): ExplainedDimension[] {
  return inputs.map((d) => {
    if (d.evidence.trim().length === 0) return notEvaluated(d.name, d.canonicalWeight);
    return {
      name: d.name,
      source: d.source ?? "deterministic",
      weight: d.canonicalWeight,
      canonicalWeight: d.canonicalWeight,
      raw: d.raw,
      contribution: d.canonicalWeight * d.raw,
      evidence: d.evidence,
      status: "scored" as const,
    };
  });
}

/** Σ contribution × 100, rounded the same way the score is. */
export function explainedScore(explanation: ScoreExplanation): number {
  return Math.round(100 * explanation.dimensions.reduce((sum, d) => sum + d.contribution, 0));
}
