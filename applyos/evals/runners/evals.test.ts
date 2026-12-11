import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { compare, corpusHash, runAll, updateBaseline } from "../runner";
import { runGatesEval } from "../runners/gates";
import { runDedupeEval } from "../runners/dedupe";
import { runDocumentsEval } from "../runners/documents";
import { runRankingEval } from "../runners/ranking";

const load = (s: string) => JSON.parse(readFileSync(`evals/corpus/${s}.json`, "utf8"));

test("every suite runs offline against the committed corpus", () => {
  expect(runGatesEval(load("gates")).labels).toBe(33);
  expect(runDedupeEval(load("dedupe")).labels).toBe(12);
  expect(runDocumentsEval(load("documents")).labels).toBe(5);
  expect(runRankingEval(load("ranking")).labels).toBe(18);
});

test("the headline gate metric is measured, not assumed", () => {
  const r = runGatesEval(load("gates"));
  expect(r.metrics.falseRejectRate).toBe(0);
  // The corpus contains false accepts the gates did not veto (seniority and
  // degree cases — ADR-0012: no such veto by design) — proof the evaluation
  // measures the contract rather than rubber-stamping it. Phase A: recorded
  // per item, not smeared across the hard gates.
  expect(r.metrics.falseAcceptRate).toBeGreaterThan(0);
  expect(r.distribution["item:g-002"]).toEqual([0, 1, 0]);
  expect(r.distribution.eligibility).toBeUndefined();
});

test("the dedupe corpus keeps every near-miss pair apart", () => {
  const r = runDedupeEval(load("dedupe"));
  expect(r.metrics.recall).toBe(1);
  // Each near-miss probe must predict "distinct": no merge that a human would not make.
  expect(r.distribution["shared-id-different-company"]).toEqual([0, 0]);
  expect(r.distribution["date-shaped-segment"]).toEqual([0, 0]);
  expect(r.distribution["hex-word-in-slug"]).toEqual([0, 0]);
  expect(r.distribution["scheme-variant"]).toEqual([1, 1]);
  expect(r.metrics.falseMergeRate).toBe(0);
});

test("the document metrics come from manifests and extracted text", () => {
  const r = runDocumentsEval(load("documents"));
  expect(r.metrics.claimInPdfRate).toBeCloseTo(5 / 7);
  expect(r.metrics.ungroundedRate).toBeGreaterThan(0);
  expect(r.metrics.pageBudgetCompliance).toBeCloseTo(3 / 5);
});

test("ranking is invariant to input row order", () => {
  const r = runRankingEval(load("ranking"));
  expect(r.metrics.spearman).toBe(1);
  expect(r.metrics.topKOverlap).toBe(1);
  expect(r.metrics.bandChurn).toBe(0);
  expect(r.metrics.scoreSigma).toBe(0);
  // Phase E deterministic relevance quality (judgment-free; RUBRIC labels).
  expect(r.metrics.precisionAt3).toBe(1);
  expect(r.metrics.recallAt3).toBeCloseTo(3 / 11);
  expect(r.metrics.precisionAt5).toBeCloseTo(0.8);
  expect(r.metrics.recallAt5).toBeCloseTo(4 / 11);
  expect(r.metrics.abstentionRate).toBe(1);
});

test("the committed baseline matches a fresh run with no breaches", () => {
  const { results, baseline, breaches } = runAll();
  expect(results).toHaveLength(4);
  expect(breaches).toEqual([]);
  expect(baseline.corpusHash).toBe(corpusHash());
  expect(updateBaseline(results).corpusHash).toBe(baseline.corpusHash);
});

test("a metric outside its tolerance is a breach", () => {
  const { results, baseline } = runAll();
  const moved = structuredClone(baseline);
  moved.suites.gates.metrics.falseRejectRate = 0.5;
  expect(compare(results, moved).some((b) => b.includes("gates.falseRejectRate"))).toBe(true);
  expect(compare(results, baseline)).toEqual([]);
});
