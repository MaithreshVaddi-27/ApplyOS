// Phase 14 — one schema, two runtimes, pinned by one corpus.
//
// tests/fixtures/seen_store_cases.json is read by this file and by
// tests/test_seen_schema.py. Each side asserts the same expected paths, so the
// TypeScript validator and the Python one cannot disagree about what a valid
// store is.
import { describe, expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { seenStoreSchema, validateAgainstSeenSchema, validateSeenStore } from "../src/schema";
import { __robotsCache } from "../src/robots";
import { readSeenStore, writeSeenStore } from "../src/state";

interface Case {
  why: string;
  expected_paths: string[];
  doc: unknown;
}

const corpus: { cases: Case[] } = JSON.parse(
  readFileSync(new URL("../../../../tests/fixtures/seen_store_cases.json", import.meta.url), "utf8"),
);

describe("the shared schema corpus", () => {
  test("the corpus is not a stub", () => {
    expect(corpus.cases.length).toBeGreaterThan(15);
    expect(corpus.cases.every((c) => typeof c.why === "string" && c.why.length > 0)).toBe(true);
  });

  for (const c of corpus.cases) {
    test(`${c.expected_paths.length ? "invalid" : "valid"}: ${c.why}`, () => {
      const paths = validateAgainstSeenSchema(c.doc).map((v) => v.path).sort();
      expect(paths).toEqual([...c.expected_paths].sort());
    });
  }
});

describe("the schema document", () => {
  test("it declares a root type and the seen map", () => {
    const schema = seenStoreSchema();
    expect(schema.types[schema.root]).toBeDefined();
    expect(schema.types[schema.root].seen).toBeDefined();
  });

  test("unknown fields are additive, not a violation", () => {
    // The scraper writes first_seen/description; /rank does not own them.
    expect(validateAgainstSeenSchema({ seen: { a: { first_seen: "2026-10-01", extra: [1, 2] } } })).toEqual([]);
  });

  test("onlyKeys narrows the report to the entries being written", () => {
    const doc = { seen: { good: { title: "A" }, legacy: { rank_score: "nope" } } };
    expect(validateSeenStore(doc).map((v) => v.path)).toContain('seen["legacy"].rank_score');
    expect(validateSeenStore(doc, ["good"])).toEqual([]);
    // A root-level problem concerns every entry, so it is never filtered away.
    expect(validateSeenStore({ seen: [] }, ["good"]).map((v) => v.path)).toEqual(["seen"]);
  });
});

describe("the write boundary", () => {
  function tempStore(): { dir: string; path: string } {
    const dir = mkdtempSync(join(tmpdir(), "applyos-schema-"));
    return { dir, path: join(dir, "seen_jobs.json") };
  }

  test("a conforming store round-trips", () => {
    const { dir, path } = tempStore();
    try {
      writeSeenStore(path, {
        seen: {
          a: {
            title: "Backend Engineer",
            status: "ranked",
            rank_score: 72,
            explanation: {
              modelVersion: "1.0.0",
              dimensions: [
                { name: "technical", weight: 0.3, raw: 0.8, contribution: 0.24, evidence: "python", status: "scored" },
              ],
              gates: [{ gate: "location", verdict: "PASS", note: "" }],
            },
          },
        },
      });
      expect(readSeenStore(path).seen.a.rank_score).toBe(72);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("a store that breaks the schema is refused, naming the path", () => {
    const { dir, path } = tempStore();
    try {
      const bad = { seen: { a: { strengths: "not an array" } } } as never;
      expect(() => writeSeenStore(path, bad)).toThrow(/seen_store\.schema\.json/);
      expect(() => writeSeenStore(path, bad)).toThrow(/seen\["a"\]\.strengths/);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});

describe("robots cache isolation", () => {
  test("the robots cache clears without leaving the module dirty", () => {
    __robotsCache.clear();
    expect(__robotsCache.size).toBe(0);
  });
});
