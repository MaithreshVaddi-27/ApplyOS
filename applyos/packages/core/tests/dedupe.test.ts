// Origin: clean-room 2026-10-07, own fixtures, no network. Author: OpenCode agent.
import { describe, expect, test } from "bun:test";
import { dedupeKey, mergePools, collapseReqSpread, normalizeUrl, interleave } from "../src/dedupe";
import type { JobPosting } from "../src/types";

const row = (over: Partial<JobPosting> = {}): JobPosting => ({
  id: "1",
  title: "SDE Intern",
  company: "Example",
  location: "Bengaluru",
  postedDate: "2026-10-01",
  url: "https://example.com/jobs/abc-123",
  portal: "mock",
  source: "adapter",
  ...over,
});

describe("dedupeKey", () => {
  test("strips tracking params and fragments", () => {
    expect(dedupeKey(row({ url: "https://example.com/jobs/abc-123?utm_source=x#frag" }))).toBe(
      dedupeKey(row({ url: "https://example.com/jobs/abc-123" })),
    );
  });
  test("falls back to company/title/location when url is empty", () => {
    expect(dedupeKey(row({ url: "" }))).toBe("example|sde intern|bengaluru");
  });
});

describe("mergePools", () => {
  test("first-seen wins and duplicates are counted", () => {
    const a = row();
    const b = row({ portal: "other" });
    const c = row({ id: "2", url: "https://example.com/jobs/other" });
    const { merged, duplicates } = mergePools([[a, c], [b]]);
    expect(merged).toHaveLength(2);
    expect(merged[0].portal).toBe("mock");
    expect(duplicates).toBe(1);
  });
});

describe("collapseReqSpread", () => {
  test("collapses same-req multi-city rows with a spread note", () => {
    const rows = [row({ location: "Bengaluru" }), row({ id: "2", location: "Pune" })];
    const { rows: out, collapsed } = collapseReqSpread(rows);
    expect(out).toHaveLength(1);
    expect(collapsed).toBe(1);
    expect(out[0].location).toContain("+1 cities");
  });
  test("same-city duplicates collapse without a junk spread suffix", () => {
    const rows = [
      row({ url: "https://example.com/jobs/abc123def456", location: "Bengaluru" }),
      row({ id: "2", url: "https://example.com/jobs/abc123def456?x=1", location: "Bengaluru" }),
    ];
    const { rows: out, collapsed } = collapseReqSpread(rows);
    expect(out).toHaveLength(1);
    expect(collapsed).toBe(1);
    expect(out[0].location).toBe("Bengaluru");
  });
  test("date-shaped URL segments are not req ids: different titles stay separate", () => {
    const rows = [
      row({ title: "SDE Intern", url: "https://example.com/archive/2026-10-05/post-a", location: "Bengaluru" }),
      row({ id: "2", title: "PM Intern", url: "https://example.com/archive/2026-10-05/post-b", location: "Pune" }),
    ];
    const { rows: out, collapsed } = collapseReqSpread(rows);
    expect(out).toHaveLength(2);
    expect(collapsed).toBe(0);
  });
  test("a blank first location never yields a leading-space spread note", () => {
    const rows = [
      row({ url: "https://example.com/jobs/9f8e7d6c5b4a", location: null }),
      row({ id: "2", url: "https://example.com/jobs/9f8e7d6c5b4a", location: "Pune" }),
    ];
    const { rows: out, collapsed } = collapseReqSpread(rows);
    expect(out).toHaveLength(1);
    expect(collapsed).toBe(1);
    expect(out[0].location).toBe("Pune");
  });
  test("blank locations are not counted as extra cities", () => {
    const rows = [
      row({ url: "https://example.com/jobs/9f8e7d6c5b4a", location: null }),
      row({ id: "2", url: "https://example.com/jobs/9f8e7d6c5b4a", location: "Pune" }),
      row({ id: "3", url: "https://example.com/jobs/9f8e7d6c5b4a", location: "  " }),
    ];
    const { rows: out, collapsed } = collapseReqSpread(rows);
    expect(out).toHaveLength(1);
    expect(collapsed).toBe(2);
    expect(out[0].location).toBe("Pune");
  });
  test("one city spelled two ways is not a spread", () => {
    const rows = [
      row({ url: "https://example.com/jobs/9f8e7d6c5b4a", location: "Bengaluru" }),
      row({ id: "2", url: "https://example.com/jobs/9f8e7d6c5b4a", location: "bengaluru" }),
    ];
    const { rows: out, collapsed } = collapseReqSpread(rows);
    expect(out).toHaveLength(1);
    expect(collapsed).toBe(1);
    expect(out[0].location).toBe("Bengaluru");
  });
  test("the same title at one company is not an id: different URLs stay separate", () => {
    const rows = [
      row({ title: "Analyst", url: "https://example.com/jobs/2026-11-07/analyst", location: "Pune" }),
      row({ id: "2", title: "Analyst", url: "https://example.com/jobs/2026-11-08/analyst", location: "Pune" }),
    ];
    const { rows: out, collapsed } = collapseReqSpread(rows);
    expect(out).toHaveLength(2);
    expect(collapsed).toBe(0);
  });
  test("a hex-looking word inside a slug is not a requisition id", () => {
    const rows = [
      row({ title: "Frontend Engineer", url: "https://example.com/careers/facade-engineering", location: "Bengaluru" }),
      row({ id: "2", title: "Backend Engineer", url: "https://example.com/careers/facade-experience", location: "Pune" }),
    ];
    const { rows: out, collapsed } = collapseReqSpread(rows);
    expect(out).toHaveLength(2);
    expect(collapsed).toBe(0);
  });
  test("an id embedded in a slug still collapses across cities", () => {
    const rows = [
      row({ url: "https://example.com/careers/senior-engineer-9f8e7d6c5b4a", location: "Bengaluru" }),
      row({ id: "2", url: "https://example.com/careers/senior-engineer-9f8e7d6c5b4a?ref=x", location: "Pune" }),
    ];
    const { rows: out, collapsed } = collapseReqSpread(rows);
    expect(out).toHaveLength(1);
    expect(collapsed).toBe(1);
    expect(out[0].location).toContain("+1 cities");
  });
  test("a hyphenated id with a digit is still an id", () => {
    const rows = [
      row({ url: "https://example.com/jobs/dead-beef-1234", location: "Bengaluru" }),
      row({ id: "2", url: "https://example.com/jobs/dead-beef-1234?ref=x", location: "Pune" }),
    ];
    const { rows: out, collapsed } = collapseReqSpread(rows);
    expect(out).toHaveLength(1);
    expect(collapsed).toBe(1);
  });
  test("true hex req ids still collapse across cities", () => {
    const rows = [
      row({ title: "SDE Intern", url: "https://example.com/jobs/9f8e7d6c5b4a", location: "Bengaluru" }),
      row({ id: "2", title: "SDE Intern", url: "https://example.com/jobs/9f8e7d6c5b4a?ref=x", location: "Pune" }),
    ];
    const { rows: out, collapsed } = collapseReqSpread(rows);
    expect(out).toHaveLength(1);
    expect(collapsed).toBe(1);
    expect(out[0].location).toContain("+1 cities");
  });
});

describe("normalizeUrl", () => {
  test("empty input stays empty", () => {
    expect(normalizeUrl("")).toBe("");
  });
});

describe("interleave", () => {
  test("round-robins pools so no source starves the slice", () => {
    const a = [row({ id: "a1" }), row({ id: "a2" }), row({ id: "a3" })];
    const b = [row({ id: "b1" })];
    const [out] = interleave([a, b]);
    expect(out.map((r) => r.id)).toEqual(["a1", "b1", "a2", "a3"]);
  });
});
