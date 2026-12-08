// Hybrid packet H3 gate-parity: shared cases in tests/fixtures/parity/gate_cases.json.
// The Rust suite asserts the same verdicts (applyos-rs/crates/core/tests/parity_fixtures.rs).
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import {
  batchGate,
  bondGate,
  compensationGate,
  eligibilityGate,
  languageGate,
  locationGate,
  stipendGate,
  type Candidate,
} from "../src/gates";

interface GateCase {
  name: string;
  gate: string;
  location: string | null;
  description: string;
  candidate: {
    stage: Candidate["stage"];
    locations?: string[];
    gradYear?: number;
    stipendFloor?: number;
    ctcFloor?: number;
    noticePeriodDays?: number;
    timezone?: string;
  };
  expected_verdict: string;
  expected_note_contains?: string;
}

const fixture = JSON.parse(
  readFileSync(new URL("../../../../tests/fixtures/parity/gate_cases.json", import.meta.url), "utf8"),
) as { cases: GateCase[] };

function toCandidate(c: GateCase["candidate"]): Candidate {
  return {
    stage: c.stage,
    skills: [],
    locations: c.locations ?? [],
    gradYear: c.gradYear,
    stipendFloor: c.stipendFloor,
    ctcFloor: c.ctcFloor,
    noticePeriodDays: c.noticePeriodDays,
    timezone: c.timezone,
  };
}

describe("gate parity fixtures", () => {
  for (const c of fixture.cases) {
    test(c.name, () => {
      const cand = toCandidate(c.candidate);
      const result =
        c.gate === "location"
          ? locationGate({ location: c.location } as never, cand)
          : c.gate === "language"
            ? languageGate(c.description)
            : c.gate === "eligibility"
              ? eligibilityGate(c.description)
              : c.gate === "batch"
                ? batchGate(c.description, cand)
                : c.gate === "stipend"
                  ? stipendGate(c.description, cand)
                  : c.gate === "compensation"
                    ? compensationGate(c.description, cand)
                    : bondGate(c.description);
      expect(result.verdict as string).toBe(c.expected_verdict);
      if (c.expected_note_contains) expect(result.note).toContain(c.expected_note_contains);
    });
  }
});
