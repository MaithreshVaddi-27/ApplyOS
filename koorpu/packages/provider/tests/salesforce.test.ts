// F-3.4 (2026-12-11): Salesforce (Phenom widgets) parser closure.
// Hand-authored fixtures from the RawSalesforceJob shape (the widgets
// endpoint answered 503 during capture, per module header); expected rows
// written from the mapping rules by hand.
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { contractSuite } from "../src/contract.js";
import { isProviderError, ProviderError } from "../src/errors.js";
import {
  createSalesforceProvider,
  mapSalesforceJob,
  mapSalesforceJobs,
  SALESFORCE_WIDGET_URL,
  salesforceDate,
  salesforceDetailText,
} from "../src/salesforce.js";

const FIXTURES = join(import.meta.dir, "fixtures");
const FEED = JSON.parse(readFileSync(join(FIXTURES, "ats-salesforce-feed.json"), "utf8"));
const EXPECTED = JSON.parse(readFileSync(join(FIXTURES, "ats-salesforce-expected.json"), "utf8"));

const DETAIL_HTML = `<html><head><title>Account Executive | Salesforce Careers</title></head><body><div class="job-description"><p>${"Build customer relationships and grow accounts. ".repeat(6)}</p></div></body></html>`;

function fixtureFetch(): typeof fetch {
  return (async (url: unknown) => {
    const href = String(url);
    if (href.includes("SALESFORCE_WIDGET") || href.includes("tpAppTK__JobSearch")) {
      const body = JSON.stringify(FEED);
      return { status: 200, ok: true, text: async () => body, json: async () => JSON.parse(body) };
    }
    if (!href.includes("/jobs/s1/") && !href.includes("/jobs/s2/")) {
      return { status: 404, ok: false, text: async () => "not found", json: async () => ({}) };
    }
    return { status: 200, ok: true, text: async () => DETAIL_HTML, json: async () => ({}) };
  }) as unknown as typeof fetch;
}

test("SDK rows match the hand-written expected mapping (ts fallback date, null location)", () => {
  expect(mapSalesforceJobs(FEED.data.jobs)).toEqual(EXPECTED);
});

test("missing id is not a posting; dates never invented", () => {
  expect(mapSalesforceJob({} as never)).toBeNull();
  expect(salesforceDate(null)).toBeNull();
  expect(salesforceDate("garbage")).toBeNull();
  expect(salesforceDate("2026-11-05")).toBe("2026-11-05");
});

test("detail text uses a substantial JD block, else the honest client-rendered fallback", () => {
  const rich = salesforceDetailText("s1", DETAIL_HTML);
  expect(rich).toContain("Build customer relationships");
  expect(rich).not.toContain("client-rendered");
  const thin = salesforceDetailText("s9", "<html><head><title>Engineer | Salesforce</title></head><body>hi</body></html>");
  expect(thin).toContain("client-rendered");
  expect(thin).toContain("Engineer | Salesforce");
});

test("provider search stamps company and queries by title/place", async () => {
  const provider = createSalesforceProvider({ fetchImpl: fixtureFetch() });
  expect(SALESFORCE_WIDGET_URL).toContain("salesforce.my.site.com");
  const page = await provider.search({ query: "account" });
  expect(page.rows).toHaveLength(1);
  expect(page.rows[0].company).toBe("Salesforce");
  const detail = await provider.detail("s1");
  expect(detail.description).toContain("Build customer relationships");
});

test("HTTP 429 is a retryable http error", async () => {
  const badFetch = (async () => ({ status: 429, ok: false, text: async () => "", json: async () => ({}) })) as unknown as typeof fetch;
  const provider = createSalesforceProvider({ fetchImpl: badFetch });
  try {
    await provider.search({});
    throw new Error("should have thrown");
  } catch (e) {
    expect(isProviderError(e)).toBe(true);
    expect((e as ProviderError).code).toBe("http");
    expect((e as ProviderError).retryable).toBe(true);
  }
});

contractSuite(createSalesforceProvider({ fetchImpl: fixtureFetch() }), {
  fetchImpl: fixtureFetch(),
  knownRef: "s1",
  expectedRows: 2,
});
