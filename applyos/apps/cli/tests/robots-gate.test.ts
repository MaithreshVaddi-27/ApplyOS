// Origin: clean-room 2026-10-10, offline (robots cache seeded → zero fetches). Author: OpenCode agent.
import { describe, expect, test, afterEach } from "bun:test";
import { __robotsCache } from "@applyos/core/robots";
import { loadRegistry } from "@applyos/company-scraper/registry";
import { gatedPortalRun, portalSeedUrls, runUnifiedSearch } from "../src/scrape";

afterEach(() => {
  __robotsCache.clear();
});

describe("gatedPortalRun", () => {
  test("a disallowed seed skips the source loudly without calling fetch", async () => {
    __robotsCache.set("https://remoteok.com", { allow: [], disallow: ["/"] });
    let called = false;
    const out = await gatedPortalRun("remoteok", async () => {
      called = true;
      return { rows: [], truncated: false };
    });
    expect(called).toBe(false);
    expect(out.error).toMatch(/robots disallow/);
    expect(out.rows).toHaveLength(0);
  });
  test("an allowed seed runs the fetch", async () => {
    __robotsCache.set("https://remoteok.com", { allow: [], disallow: ["/private/"] });
    const out = await gatedPortalRun("remoteok", async () => ({ rows: [], truncated: false }));
    expect(out.error).toBeUndefined();
  });
  test("every aggregator portal has a seed URL", () => {
    for (const p of ["remoteok", "remotive", "weworkremotely", "unstop", "freehire", "arbeitnow"]) {
      expect(portalSeedUrls[p]).toMatch(/^https:\/\//);
    }
  });
  test("an unreachable robots.txt fails closed and is not cached", async () => {
    // RFC 9309 §2.3.1.4: when the policy file cannot be read the crawler MUST
    // assume a complete disallow. The old gate cached "no rules" instead, so a
    // single timeout became a permanent grant for the rest of the run.
    const { robotsAllows } = await import("@applyos/core/robots");
    const realFetch = globalThis.fetch;
    let calls = 0;
    globalThis.fetch = (async () => {
      calls++;
      throw new Error("network down");
    }) as unknown as typeof fetch;
    try {
      const gate = await robotsAllows("https://unreachable.invalid/jobs");
      expect(gate.allowed).toBe(false);
      expect(gate.reason).toContain("robots-unreachable");
      // Not cached: the next run gets a fresh attempt at the policy file.
      await robotsAllows("https://unreachable.invalid/jobs");
      expect(calls).toBe(2);
    } finally {
      globalThis.fetch = realFetch;
    }
  });

  test("a 404 robots.txt is permission and is cached", async () => {
    const { robotsAllows } = await import("@applyos/core/robots");
    const realFetch = globalThis.fetch;
    let calls = 0;
    globalThis.fetch = (async () => {
      calls++;
      return new Response("not found", { status: 404 });
    }) as unknown as typeof fetch;
    try {
      const gate = await robotsAllows("https://no-policy.invalid/jobs");
      expect(gate.allowed).toBe(true);
      await robotsAllows("https://no-policy.invalid/other");
      expect(calls).toBe(1);
    } finally {
      globalThis.fetch = realFetch;
    }
  });

  test("a 200 HTML error page grants nothing", async () => {
    const { robotsAllows } = await import("@applyos/core/robots");
    const realFetch = globalThis.fetch;
    globalThis.fetch = (async () =>
      new Response("<html><body>Not Found</body></html>", { status: 200 })) as unknown as typeof fetch;
    try {
      const gate = await robotsAllows("https://soft-200.invalid/jobs");
      expect(gate.allowed).toBe(false);
      expect(gate.reason).toBe("robots-unreadable");
    } finally {
      globalThis.fetch = realFetch;
    }
  });
});

describe("runUnifiedSearch robots gate (offline)", () => {
  test("root-disallowed everywhere yields an empty, loud run with zero fetches", async () => {
    // Block every aggregator origin plus every company-board origin.
    const block = { allow: [], disallow: ["/"] };
    for (const url of Object.values(portalSeedUrls)) {
      __robotsCache.set(new URL(url).origin, block);
    }
    __robotsCache.set("https://boards-api.greenhouse.io", block);
    __robotsCache.set("https://api.lever.co", block);
    __robotsCache.set("https://api.smartrecruiters.com", block);
    __robotsCache.set("https://www.amazon.jobs", block);
    for (const e of loadRegistry()) {
      if (e.board === "workday") {
        const [tenant = "", , n = "3"] = e.slug.split("/");
        __robotsCache.set(`https://${tenant}.wd${n}.myworkdayjobs.com`, block);
      }
    }
    let fetched = false;
    const realFetch = globalThis.fetch;
    globalThis.fetch = (async (..._args: unknown[]) => {
      fetched = true;
      throw new Error("network must not be touched");
    }) as unknown as typeof fetch;
    try {
      const { results, meta } = await runUnifiedSearch({ query: "intern", limit: 10 });
      expect(results).toHaveLength(0);
      expect(fetched).toBe(false);
      expect(meta.notes.length).toBeGreaterThan(0);
      expect(meta.notes.every((n) => !n.ok)).toBe(true);
      expect(meta.notes.some((n) => n.error?.includes("robots"))).toBe(true);
      // Audit 0.2: CLI-only portals are named as skipped, never silently dropped.
      for (const portal of ["linkedin", "naukri", "internshala", "cutshort", "wellfound", "wayup"]) {
        const note = meta.notes.find((n) => n.portal === portal);
        expect(note, portal).toBeTruthy();
        expect(note?.error).toContain("skipped (engine)");
      }
    } finally {
      globalThis.fetch = realFetch;
    }
  });
});
