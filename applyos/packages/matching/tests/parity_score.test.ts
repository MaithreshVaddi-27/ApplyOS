// Hybrid packet H3-score-parity: shared cases in tests/fixtures/parity/score_cases.json.
// Expected scores were recorded from this TS implementation (the canonical
// oracle); the Rust suite asserts the same scores via evaluate_posting
// (applyos-rs/crates/core/tests/parity_fixtures.rs `score_cases_match_ts`).
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import type { JobPosting } from "@applyos/core";
import { scorePosting, type Candidate } from "../src/index";

interface ScoreCase {
  name: string;
  candidate: { stage: string; skills: string[]; locations: string[]; gradYear?: number };
  title: string;
  description: string;
  location: string;
  expected_score: number;
}

const fixture = JSON.parse(
  readFileSync(new URL("../../../../tests/fixtures/parity/score_cases.json", import.meta.url), "utf8"),
) as { cases: ScoreCase[] };

describe("score parity fixtures", () => {
  for (const c of fixture.cases) {
    test(c.name, () => {
      const posting: JobPosting = {
        id: "parity",
        title: c.title,
        company: "ParityCo",
        location: c.location,
        postedDate: null,
        url: "https://example.com/parity",
        portal: "parity",
        source: "adapter",
      };
      const candidate = {
        stage: c.candidate.stage,
        skills: c.candidate.skills,
        locations: c.candidate.locations,
        gradYear: c.candidate.gradYear,
      } as Candidate;
      const scored = scorePosting({ posting, description: c.description, gates: [], pass: true }, candidate);
      expect(scored.score).toBe(c.expected_score);
      // The explanation must always sum back to the score (no judgment input).
      const explained = Math.round(100 * scored.explanation.dimensions.reduce((n, d) => n + d.contribution, 0));
      expect(explained).toBe(scored.score);
    });
  }
});
