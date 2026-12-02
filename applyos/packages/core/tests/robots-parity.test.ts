// Origin: clean-room 2026-11-29, Phase 13 audit. Offline: reads one shared
// corpus, makes no requests.
//
// The engine's crawl gate (packages/core/src/robots.ts) and the web-research
// retry gate (tools/robots_check.py) must answer the same question the same way.
// They are separate implementations in separate languages, so they are pinned
// to one corpus: tests/fixtures/robots_cases.json. The Python half of this pin
// is tests/test_robots_parity.py.
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { isAllowedBy, looksLikeRobots, parseRobots } from "../src/robots";

interface Case {
  why: string;
  body: string;
  path: string;
  allowed: boolean;
}

const corpus: { cases: Case[] } = JSON.parse(
  readFileSync(new URL("../../../../tests/fixtures/robots_cases.json", import.meta.url), "utf8"),
);

describe("robots parity corpus", () => {
  test("the corpus is not empty", () => {
    expect(corpus.cases.length).toBeGreaterThan(10);
  });

  for (const c of corpus.cases) {
    test(`${c.allowed ? "allow" : "deny"} ${c.path} — ${c.why}`, () => {
      expect(isAllowedBy(parseRobots(c.body), c.path)).toBe(c.allowed);
    });
  }
});

describe("Allow rules", () => {
  test("a longer Allow unblocks a root Disallow", () => {
    const rules = parseRobots("User-agent: *\nDisallow: /\nAllow: /jobs/\n");
    expect(rules.disallow).toEqual(["/"]);
    expect(rules.allow).toEqual(["/jobs/"]);
  });

  test("the query string is part of the matched path", () => {
    const rules = parseRobots("User-agent: *\nDisallow: /*?page=\n");
    expect(isAllowedBy(rules, "/jobs?page=2")).toBe(false);
    expect(isAllowedBy(rules, "/jobs")).toBe(true);
  });
});

describe("looksLikeRobots", () => {
  test("an HTML error page served at 200 is not a policy", () => {
    expect(looksLikeRobots("<html><body>404 Not Found</body></html>")).toBe(false);
    expect(looksLikeRobots('{"error":"not found"}')).toBe(false);
  });

  test("an empty body is a valid allow-all", () => {
    expect(looksLikeRobots("")).toBe(true);
    expect(looksLikeRobots("\n\n   \n")).toBe(true);
  });

  test("a real policy is recognised", () => {
    expect(looksLikeRobots("User-agent: *\nDisallow: /cs/\n")).toBe(true);
  });
});
