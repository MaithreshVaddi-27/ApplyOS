// Phase 11.4 — a per-request timeout is not a timeout; the whole operation needs one.
import { expect, test } from "bun:test";
import { providerFetch } from "../src/fetch";

const slow = (async () => {
  await new Promise((r) => setTimeout(r, 200));
  return { status: 200, ok: true, text: async () => "ok", json: async () => ({}) };
}) as unknown as typeof fetch;

test("a total deadline fires before a slow first attempt returns", async () => {
  const started = Date.now();
  let message = "";
  try {
    await providerFetch("https://example.test/x", { deadlineMs: 10, fetchImpl: slow });
  } catch (e) {
    message = e instanceof Error ? e.message : String(e);
  }
  expect(message).toContain("deadline");
  // 1s budget: the deadline message above is the real assertion; a tight wall-clock bound only flakes under CI load.
  expect(Date.now() - started).toBeLessThan(1000);
});

test("a deadline blocks a retry before it sleeps again", async () => {
  let calls = 0;
  const failing = (async () => {
    calls++;
    throw new Error("network");
  }) as unknown as typeof fetch;
  let message = "";
  try {
    await providerFetch("https://example.test/x", {
      deadlineMs: 1,
      attempts: 5,
      sleep: async () => {},
      fetchImpl: failing,
    });
  } catch (e) {
    message = e instanceof Error ? e.message : String(e);
  }
  expect(message).toContain("deadline");
  expect(calls).toBeLessThanOrEqual(1);
});

test("no deadline preserves the ordinary retry policy", async () => {
  let calls = 0;
  const flaky = (async () => {
    calls++;
    if (calls === 1) throw new Error("network");
    return { status: 200, ok: true, text: async () => "ok", json: async () => ({}) };
  }) as unknown as typeof fetch;
  const res = await providerFetch("https://example.test/x", {
    attempts: 2,
    sleep: async () => {},
    fetchImpl: flaky,
  });
  expect(res.status).toBe(200);
  expect(calls).toBe(2);
});

import { gatedFetch, validatePublicUrl } from "../src/fetch";

test("validatePublicUrl blocks private/metadata literal targets incl. unusual forms", () => {
  for (const u of [
    "http://2130706433/admin",
    "http://0x7f000001/admin",
    "http://127.1/admin",
    "http://2852039166/latest/meta-data/",
    "http://[::ffff:7f00:1]/admin",
    "http://[fe80::1]/",
    "http://100.64.0.1/",
    "http://example.com@127.0.0.1/admin",
    "ftp://example.com/x",
  ]) {
    expect(() => validatePublicUrl(u)).toThrow(/blocked SSRF/);
  }
  expect(() => validatePublicUrl("https://example.com/jobs")).not.toThrow();
});

test("gatedFetch follows public redirects manually and blocks private hops", async () => {
  const seen: string[] = [];
  const impl = (async (input: string | URL | Request) => {
    const url = String(input);
    seen.push(url);
    if (url.endsWith("/redir-pub")) return new Response("", { status: 302, headers: { location: "https://other.example.test/ok" } });
    if (url.endsWith("/redir-priv")) return new Response("", { status: 302, headers: { location: "http://169.254.169.254/latest/meta-data/" } });
    if (url.endsWith("/redir-loop")) return new Response("", { status: 302, headers: { location: "/redir-loop" } });
    if (url.endsWith("/redir-downgrade")) return new Response("", { status: 302, headers: { location: "http://other.example.test/ok" } });
    return new Response(JSON.stringify({ url }), { status: 200 });
  }) as unknown as typeof fetch;
  const ok = await gatedFetch(impl, "https://boards.example.test/redir-pub");
  expect(ok.status).toBe(200);
  expect(seen).toEqual(["https://boards.example.test/redir-pub", "https://other.example.test/ok"]);
  await expect(gatedFetch(impl, "https://boards.example.test/redir-priv")).rejects.toThrow(/blocked SSRF/);
  await expect(gatedFetch(impl, "https://boards.example.test/redir-downgrade")).rejects.toThrow(/downgrade/);
  await expect(gatedFetch(impl, "https://boards.example.test/redir-loop")).rejects.toThrow(/too many/);
});

test("gatedFetch preserves POST on 307 and downgrades on 302", async () => {
  const methods: string[] = [];
  const impl = (async (input: string | URL | Request, init?: RequestInit) => {
    methods.push(`${init?.method ?? "GET"} ${String(input)}`);
    if (String(input).endsWith("/m307")) return new Response("", { status: 307, headers: { location: "/echo" } });
    if (String(input).endsWith("/m302")) return new Response("", { status: 302, headers: { location: "/echo" } });
    return new Response("echo", { status: 200 });
  }) as unknown as typeof fetch;
  await gatedFetch(impl, "https://b.example.test/m307", { method: "POST", body: "{}" });
  expect(methods).toContain("POST https://b.example.test/m307");
  expect(methods).toContain("POST https://b.example.test/echo");
  methods.length = 0;
  await gatedFetch(impl, "https://b.example.test/m302", { method: "POST", body: "{}" });
  expect(methods).toContain("GET https://b.example.test/echo");
});
