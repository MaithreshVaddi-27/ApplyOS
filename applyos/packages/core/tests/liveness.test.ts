// Phase 1.3 — zero-token liveness: observations, never guesses.
import { describe, expect, test } from "bun:test";
import { checkLiveness, classifyLiveness, findRepostGroups, isBlockedLivenessHost } from "../src/liveness";

const URL1 = "https://boards.greenhouse.io/acme/jobs/12345";

describe("classifyLiveness", () => {
  test("2xx same posting is open", () => {
    expect(classifyLiveness({ requestedUrl: URL1, finalUrl: URL1, httpStatus: 200 }).status).toBe("open");
  });
  test("404/410 are closed", () => {
    expect(classifyLiveness({ requestedUrl: URL1, httpStatus: 404 }).status).toBe("closed");
    expect(classifyLiveness({ requestedUrl: URL1, httpStatus: 410 }).status).toBe("closed");
  });
  test("403/429/5xx are could-not-tell, never closed (rejected client != dead posting)", () => {
    for (const s of [401, 403, 429, 500, 503]) {
      expect(classifyLiveness({ requestedUrl: URL1, httpStatus: s }).status).toBe("could-not-tell");
    }
  });
  test("network failure is could-not-tell", () => {
    const r = classifyLiveness({ requestedUrl: URL1, error: "ECONNREFUSED" });
    expect(r.status).toBe("could-not-tell");
    expect(r.reason).toContain("ECONNREFUSED");
  });
  test("closed marker in page body is closed even on 200", () => {
    const r = classifyLiveness({ requestedUrl: URL1, httpStatus: 200, bodySnippet: "<p>This position is no longer accepting applications.</p>" });
    expect(r.status).toBe("closed");
  });
  test("redirect to a generic listing page is closed; redirect keeping the posting id is open", () => {
    const closed = classifyLiveness({ requestedUrl: URL1, finalUrl: "https://boards.greenhouse.io/acme/jobs", httpStatus: 200 });
    expect(closed.status).toBe("closed");
    const open = classifyLiveness({ requestedUrl: URL1, finalUrl: "https://boards.greenhouse.io/acme/jobs/12345?utm_source=x", httpStatus: 200 });
    expect(open.status).toBe("open");
  });
});

describe("checkLiveness (stubbed fetch, zero network)", () => {
  const resp = (status: number, body = "", finalUrl = URL1) =>
    new Response(body, { status, headers: { "content-type": "text/html" } });
  // Response.url is read-only in the constructor; stub via a wrapper object.
  const stub = (r: Response, finalUrl: string): typeof fetch =>
    (async () => Object.defineProperty(r, "url", { value: finalUrl })) as unknown as typeof fetch;

  test("200 + live page => open", async () => {
    const r = await checkLiveness(URL1, { fetchImpl: stub(resp(200, "Build APIs"), URL1) });
    expect(r.status).toBe("open");
  });
  test("404 => closed", async () => {
    const r = await checkLiveness(URL1, { fetchImpl: stub(resp(404, "nope"), URL1) });
    expect(r.status).toBe("closed");
  });
  test("fetch throwing => could-not-tell", async () => {
    const r = await checkLiveness(URL1, { fetchImpl: (async () => { throw new Error("socket hang up"); }) as unknown as typeof fetch });
    expect(r.status).toBe("could-not-tell");
  });
  test("private hosts are refused without fetching", async () => {
    let called = false;
    const r = await checkLiveness("http://127.0.0.1:8080/admin", {
      fetchImpl: (async () => { called = true; return resp(200); }) as unknown as typeof fetch,
    });
    expect(r.status).toBe("could-not-tell");
    expect(called).toBe(false);
    expect(isBlockedLivenessHost("http://169.254.169.254/latest")).toBe(true);
    expect(isBlockedLivenessHost("https://boards.greenhouse.io/x")).toBe(false);
  });
});

describe("findRepostGroups", () => {
  test("same company|title|location at distinct URLs groups; singletons do not", () => {
    const a = { company: "Acme", title: "SDE Intern", location: "Bengaluru", url: "https://a/1" };
    const b = { company: "acme", title: "SDE  Intern", location: "Bengaluru", url: "https://b/2" };
    const c = { company: "Acme", title: "Other Role", location: "Bengaluru", url: "https://a/3" };
    const groups = findRepostGroups([a, b, c]);
    expect(groups).toHaveLength(1);
    expect(groups[0].urls).toEqual(["https://a/1", "https://b/2"]);
  });
});
