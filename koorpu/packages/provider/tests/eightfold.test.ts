// F-3.4 (2026-12-11): Eightfold parser closure. Hand-authored fixtures from
// the RawEightfoldPosting shape (public tenants have no DNS, per module
// header); expected rows written from the mapping rules by hand.
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { contractSuite } from "../src/contract.js";
import { isProviderError, ProviderError } from "../src/errors.js";
import {
  createEightfoldProvider,
  eightfoldDetailUrl,
  eightfoldListUrl,
  mapEightfoldJob,
  mapEightfoldJobs,
} from "../src/eightfold.js";

const FIXTURES = join(import.meta.dir, "fixtures");
const FEED = JSON.parse(readFileSync(join(FIXTURES, "ats-eightfold-feed.json"), "utf8"));
const EXPECTED = JSON.parse(readFileSync(join(FIXTURES, "ats-eightfold-expected.json"), "utf8"));

function fixtureFetch(): typeof fetch {
  return (async (url: unknown) => {
    const href = String(url);
    const body = href.includes("/jobs/e1")
      ? JSON.stringify({ position: FEED.positions[0] })
      : JSON.stringify(FEED);
    return { status: 200, ok: true, text: async () => body, json: async () => JSON.parse(body) };
  }) as unknown as typeof fetch;
}

test("SDK rows match the hand-written expected mapping (sc_city fallback, HTML stripped)", () => {
  expect(mapEightfoldJobs("acme", FEED.positions)).toEqual(EXPECTED);
});

test("absent location and city stay null; absent id is not a posting", () => {
  expect(mapEightfoldJob("acme", { name: "No id" })).toBeNull();
  const row = mapEightfoldJob("acme", { id: "z9", name: "Analyst", location: null, date_published: "garbage" });
  expect(row?.location).toBeNull();
  expect(row?.date).toBeNull();
  expect(row?.url).toBe("https://acme.eightfold.ai/careers/z9");
});

test("tenant URLs carry the domain parameter", () => {
  expect(eightfoldListUrl("acme", 0)).toContain("acme.eightfold.ai/api/apply/v2/jobs?");
  expect(eightfoldListUrl("acme", 0)).toContain("domain=acme.ai");
  expect(eightfoldDetailUrl("acme", "e1")).toContain("/jobs/e1?domain=acme.ai");
});

test("hostile slugs are refused before any URL is built (S6)", () => {
  for (const bad of ["@evil.com", "a/b", "a b", "a..b", "a@b", ""]) {
    expect(() => eightfoldListUrl(bad, 0), bad).toThrow();
    expect(() => eightfoldDetailUrl(bad, "e1"), bad).toThrow();
  }
});

test("provider search stamps company; detail strips HTML from the body", async () => {
  const provider = createEightfoldProvider({ slug: "acme", company: "Acme", fetchImpl: fixtureFetch() });
  const page = await provider.search({});
  expect(page.total).toBe(2);
  expect(page.rows[0].company).toBe("Acme");
  const detail = await provider.detail("e1");
  expect(detail.description).toBe("Ship platforms.");
  await expect(provider.detail("missing")).rejects.toMatchObject({ code: "not-found" });
});

test("HTTP 503 is a retryable http error, not an empty board", async () => {
  const badFetch = (async () => ({ status: 503, ok: false, text: async () => "", json: async () => ({}) })) as unknown as typeof fetch;
  const provider = createEightfoldProvider({ slug: "acme", fetchImpl: badFetch });
  try {
    await provider.search({});
    throw new Error("should have thrown");
  } catch (e) {
    expect(isProviderError(e)).toBe(true);
    expect((e as ProviderError).code).toBe("http");
    expect((e as ProviderError).retryable).toBe(true);
  }
});

contractSuite(createEightfoldProvider({ slug: "acme", company: "Acme", fetchImpl: fixtureFetch() }), {
  fetchImpl: fixtureFetch(),
  knownRef: "e1",
  expectedRows: 2,
});
