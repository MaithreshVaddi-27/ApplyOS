// Phase 14 — the robots policy has a lifecycle, and sitemaps are discovery.
//
// Every test injects `fetchImpl` and the clock: no request leaves the machine.
import { beforeEach, describe, expect, test } from "bun:test";
import { __robotsCache, __robotsExpiry, discoverSitemaps, robotsAllows } from "../src/robots";

const POLICY = "User-agent: *\nDisallow: /private\n";

beforeEach(() => {
  __robotsCache.clear();
  __robotsExpiry.clear();
});

function counting(body = POLICY, status = 200): { fetchImpl: typeof fetch; calls: () => number } {
  let calls = 0;
  const fetchImpl = (async () => {
    calls++;
    return new Response(body, { status });
  }) as unknown as typeof fetch;
  return { fetchImpl, calls: () => calls };
}

describe("cache TTL", () => {
  test("a policy is reused inside its TTL and refetched after it", async () => {
    const { fetchImpl, calls } = counting();
    const first = await robotsAllows("https://ttl.example/jobs/1", { fetchImpl, now: 0, ttlMs: 1000 });
    expect(first.allowed).toBe(true);
    const within = await robotsAllows("https://ttl.example/jobs/2", { fetchImpl, now: 900, ttlMs: 1000 });
    expect(within.allowed).toBe(true);
    expect(calls()).toBe(1);
    const after = await robotsAllows("https://ttl.example/jobs/3", { fetchImpl, now: 1500, ttlMs: 1000 });
    expect(after.allowed).toBe(true);
    expect(calls()).toBe(2);
  });

  test("a refetch is what decides, not the expired copy", async () => {
    // The site tightened its policy after the first read. Serving the cached
    // permission past the TTL would fetch a page it has since closed.
    let body = "User-agent: *\nDisallow: /jobs\n";
    const fetchImpl = (async () => new Response(body, { status: 200 })) as unknown as typeof fetch;
    expect((await robotsAllows("https://tighten.example/jobs/1", { fetchImpl, now: 0, ttlMs: 10 })).allowed).toBe(false);
    body = "User-agent: *\nDisallow: /nothing\n";
    expect((await robotsAllows("https://tighten.example/jobs/1", { fetchImpl, now: 20, ttlMs: 10 })).allowed).toBe(true);
  });

  test("an expired policy that cannot be refetched denies instead of reusing it", async () => {
    let reachable = true;
    const fetchImpl = (async () => {
      if (!reachable) throw new Error("connection reset");
      return new Response(POLICY, { status: 200 });
    }) as unknown as typeof fetch;
    expect((await robotsAllows("https://flaky.example/jobs", { fetchImpl, now: 0, ttlMs: 10 })).allowed).toBe(true);
    reachable = false;
    const after = await robotsAllows("https://flaky.example/jobs", { fetchImpl, now: 20, ttlMs: 10 });
    expect(after.allowed).toBe(false);
    expect(after.reason).toContain("robots-unreachable");
  });

  test("ttl 0 disables caching", async () => {
    const { fetchImpl, calls } = counting();
    await robotsAllows("https://nocache.example/a", { fetchImpl, ttlMs: 0 });
    await robotsAllows("https://nocache.example/b", { fetchImpl, ttlMs: 0 });
    expect(calls()).toBe(2);
  });

  test("a 404 policy is cached as permission, and still expires", async () => {
    const { fetchImpl, calls } = counting("", 404);
    expect((await robotsAllows("https://nopolicy.example/a", { fetchImpl, now: 0, ttlMs: 100 })).allowed).toBe(true);
    expect((await robotsAllows("https://nopolicy.example/b", { fetchImpl, now: 50, ttlMs: 100 })).allowed).toBe(true);
    expect(calls()).toBe(1);
    expect((await robotsAllows("https://nopolicy.example/c", { fetchImpl, now: 200, ttlMs: 100 })).allowed).toBe(true);
    expect(calls()).toBe(2);
  });
});

describe("sitemap discovery", () => {
  const BODY =
    "User-agent: *\n" +
    "Disallow: /private\n" +
    "Sitemap: https://open.example/sitemap.xml\n" +
    "Sitemap: /local-sitemap.xml\n" +
    "Sitemap: file:///etc/passwd\n";

  test("declared sitemaps are returned, absolute and http(s) only", async () => {
    const { fetchImpl } = counting(BODY);
    const found = await discoverSitemaps("https://open.example/jobs/1", { fetchImpl, ttlMs: 0 });
    expect(found.reason).toBe("unknown");
    expect(found.sitemaps).toContain("https://open.example/sitemap.xml");
    // Relative declarations are resolved against the origin.
    expect(found.sitemaps).toContain("https://open.example/local-sitemap.xml");
    // A file: sitemap is not something this tool reads.
    expect(found.sitemaps.some((u) => u.startsWith("file:"))).toBe(false);
  });

  test("a sitemap declaration never widens the gate", async () => {
    // The index may list /private/job/1; the gate still refuses that path.
    const { fetchImpl } = counting(BODY);
    const found = await discoverSitemaps("https://open.example/", { fetchImpl, ttlMs: 0 });
    expect(found.sitemaps.length).toBeGreaterThan(0);
    const gate = await robotsAllows("https://open.example/private/job/1", { fetchImpl, now: 0, ttlMs: 0 });
    expect(gate.allowed).toBe(false);
  });

  test("an unreachable policy yields no sitemaps and says why", async () => {
    const fetchImpl = (async () => {
      throw new Error("dns failure");
    }) as unknown as typeof fetch;
    const found = await discoverSitemaps("https://dead.example/", { fetchImpl, ttlMs: 0 });
    expect(found.sitemaps).toEqual([]);
    expect(found.reason).toContain("robots-unreachable");
  });

  test("a non-200 policy yields no sitemaps", async () => {
    const { fetchImpl } = counting("", 403);
    const found = await discoverSitemaps("https://forbidden.example/", { fetchImpl, ttlMs: 0 });
    expect(found.sitemaps).toEqual([]);
    expect(found.reason).toContain("HTTP 403");
  });
});
