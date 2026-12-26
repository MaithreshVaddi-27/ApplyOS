// Origin: Phase C (2026-12-11). Shared fixture with the Rust classifier:
// tests/fixtures/parity/liveness_cases.json must yield identical statuses
// in TS classifyLiveness and Rust classify_liveness.
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { classifyLiveness } from "../src/liveness";

const fixture = JSON.parse(
  readFileSync(new URL("../../../../tests/fixtures/parity/liveness_cases.json", import.meta.url), "utf8"),
) as { cases: any[] };

test("shared liveness parity fixture: every case matches the Rust classifier", () => {
  expect(fixture.cases.length).toBeGreaterThanOrEqual(20);
  for (const c of fixture.cases) {
    const r = classifyLiveness({
      requestedUrl: c.requestedUrl,
      finalUrl: c.finalUrl ?? null,
      httpStatus: c.httpStatus ?? null,
      bodySnippet: c.bodySnippet ?? null,
      error: c.error ?? null,
    });
    expect({ case: c.name, status: r.status }).toEqual({ case: c.name, status: c.expectedStatus });
  }
});
