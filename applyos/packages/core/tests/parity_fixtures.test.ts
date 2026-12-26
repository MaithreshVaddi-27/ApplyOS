// Hybrid packet H1-01: shared parity fixtures (see tests/fixtures/parity/).
// The same fixture files are asserted by the Python suite
// (tests/test_parity_fixtures.py) and the Rust suite
// (applyos-rs/crates/core/tests/parity_fixtures.rs).
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { collapseReqSpread, dedupeKey } from "../src/dedupe";
import { migrate } from "../src/state";
import { normalizeStatus } from "../src/tracker";
import { BANDS, stageWeights } from "../src/scoring";
import type { JobPosting } from "../src/types";

const FIX = join(import.meta.dir, "../../../../tests/fixtures/parity");
const readJson = (name: string) => JSON.parse(readFileSync(join(FIX, name), "utf8"));

describe("parity fixtures: dedupe keys", () => {
  const cases = readJson("dedupe_cases.json");
  for (const c of cases.key_cases) {
    test(c.name, () => {
      expect(dedupeKey({ company: c.company, title: c.title, location: c.location, url: c.url })).toBe(c.expected);
    });
  }
});

describe("parity fixtures: collapseReqSpread", () => {
  const cases = readJson("dedupe_cases.json");
  for (const c of cases.collapse_cases) {
    test(c.name, () => {
      const { rows, collapsed } = collapseReqSpread(c.rows as unknown as JobPosting[]);
      expect(collapsed).toBe(c.expected_collapsed);
      expect(rows.map((r) => r.location)).toEqual(c.expected_locations);
    });
  }
});

describe("parity fixtures: scoring tables", () => {
  const fixture = readJson("scoring_weights.json");
  test("stage weights match the shared snapshot", () => {
    for (const [stage, weights] of Object.entries(fixture.stageWeights) as [string, Record<string, number>][]) {
      const got = stageWeights(stage);
      expect(got?.technical).toBe(weights.technical);
      expect(got?.experience).toBe(weights.experience);
      expect(got?.behavioral).toBe(weights.behavioral);
      expect(got?.career).toBe(weights.career);
    }
  });
  test("bands match the shared snapshot", () => {
    expect(BANDS).toEqual(fixture.bands);
  });
});

// ADR-0016 Packet 1 (store/state+tracker): same fixtures asserted in Rust
// (applyos-rs/crates/core/tests/parity_fixtures.rs). TS is the oracle; the
// one documented known diff is canonical-status case preservation.
describe("parity fixtures: tracker status normalization (Packet 1)", () => {
  const fx = readJson("tracker_status_cases.json");
  for (const c of fx.cases) {
    test(JSON.stringify(c.input), () => {
      expect(normalizeStatus(c.input)).toBe(c.expected_ts ?? c.expected);
    });
  }
});

describe("parity fixtures: seen store migration (Packet 1)", () => {
  const fx = readJson("seen_store_cases.json");
  for (const c of fx.cases) {
    test(c.name, () => {
      if (c.expected_error_contains) {
        expect(() => migrate(c.store)).toThrow(c.expected_error_contains);
        return;
      }
      // readSeenStore accepts a bare entry map; migrate() takes the wrapper.
      const seen = c.store.seen && typeof c.store.seen === "object" ? c.store.seen : c.store;
      const got = migrate({ schemaVersion: c.store.schemaVersion, seen });
      const entries = Object.values(got.seen) as Record<string, unknown>[];
      expect(entries).toHaveLength(c.expected_imported);
      expect(entries[0].location ?? null).toBe(c.expected_location);
      if (c.expected_location_verdict_ts) {
        expect(entries[0].location_verdict).toBe(c.expected_location_verdict_ts);
      }
    });
  }
});

describe("parity fixtures: remoteok pointer", () => {
  test("feed and expected arrays have the recorded counts", () => {
    const pointer = readJson("remoteok_payload.json");
    const root = join(FIX, "../../..");
    const feed = JSON.parse(readFileSync(join(root, pointer.feed_fixture), "utf8"));
    const expected = JSON.parse(readFileSync(join(root, pointer.expected_fixture), "utf8"));
    expect(feed).toHaveLength(pointer.feed_entries);
    expect(expected).toHaveLength(pointer.expected_entries);
  });
});
