// Hybrid packet H3-explain-parity: shared cases in tests/fixtures/parity/explain_cases.json.
// The Rust suite asserts the same weights/contributions/scores
// (applyos-rs/crates/core/src/scoring.rs `explain_dimensions_match_shared_fixture`).
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { explainDimensions, explainedScore, type DimensionSource, type ScoreExplanation } from "../src/explain";

interface ExplainCase {
  name: string;
  inputs: { name: string; canonicalWeight: number; raw: number; evidence: string; source?: DimensionSource }[];
  expected_score: number;
  expected: { name: string; status: string; weight: number; contribution: number; source?: DimensionSource }[];
}

const fixture = JSON.parse(
  readFileSync(new URL("../../../../tests/fixtures/parity/explain_cases.json", import.meta.url), "utf8"),
) as { cases: ExplainCase[] };

describe("explain parity fixtures", () => {
  for (const c of fixture.cases) {
    test(c.name, () => {
      const dimensions = explainDimensions(c.inputs);
      const explanation: ScoreExplanation = { dimensions, band: { name: "Poor Fit", min: 0 }, gates: [], modelVersion: "1.0.0", notes: [] };
      expect(explainedScore(explanation)).toBe(c.expected_score);
      for (const exp of c.expected) {
        const dim = dimensions.find((d) => d.name === exp.name)!;
        expect(dim.status as string).toBe(exp.status);
        expect(dim.weight).toBeCloseTo(exp.weight, 9);
        expect(dim.contribution).toBeCloseTo(exp.contribution, 9);
        if (exp.source !== undefined) expect(dim.source).toBe(exp.source);
      }
    });
  }
});
