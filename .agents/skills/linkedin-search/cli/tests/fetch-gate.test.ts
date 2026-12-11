// cli-shared gatedFetch: per-hop SSRF validation for portal CLIs (mock fetch, offline).
import { describe, expect, test } from "bun:test";
import { gatedFetch, validatePublicUrl } from "../../../cli-shared/src/fetch.js";
import { htmlFetch } from "../src/helpers";

describe("validatePublicUrl (cli-shared)", () => {
  test("blocks private/metadata literals incl. unusual IPv4 forms", () => {
    for (const u of [
      "http://2130706433/admin",
      "http://0x7f000001/admin",
      "http://0177.0.0.1/admin",
      "http://127.1/admin",
      "http://[::ffff:7f00:1]/admin",
      "http://10.0.0.5/",
      "http://localhost:8080/admin",
    ]) {
      expect(() => validatePublicUrl(u)).toThrow(/blocked SSRF/);
    }
    expect(validatePublicUrl("https://www.linkedin.com/jobs-guest/jobs/api/x").hostname).toBe("www.linkedin.com");
  });
});

describe("gatedFetch (cli-shared)", () => {
  test("follows public redirects manually, blocks private hops and downgrades", async () => {
    const seen: string[] = [];
    const impl = (async (input: string | URL | Request) => {
      const u = String(input);
      seen.push(u);
      if (u.endsWith("/pub")) return new Response("", { status: 302, headers: { location: "https://other.example.test/ok" } });
      if (u.endsWith("/priv")) return new Response("", { status: 302, headers: { location: "http://127.0.0.1:9/admin" } });
      if (u.endsWith("/down")) return new Response("", { status: 302, headers: { location: "http://other.example.test/ok" } });
      return new Response("final", { status: 200 });
    }) as unknown as typeof fetch;
    const ok = await gatedFetch("https://b.example.test/pub", {}, impl);
    expect(ok.status).toBe(200);
    await expect(gatedFetch("https://b.example.test/priv", {}, impl)).rejects.toThrow(/blocked SSRF/);
    expect(seen.filter((s) => s.includes("127.0.0.1"))).toEqual([]);
    await expect(gatedFetch("https://b.example.test/down", {}, impl)).rejects.toThrow(/downgrade/);
  });

  test("linkedin htmlFetch rides the gate: redirect-to-private never connects", async () => {
    const seen: string[] = [];
    globalThis.fetch = (async (input: string | URL | Request) => {
      seen.push(String(input));
      return new Response("", { status: 302, headers: { location: "http://169.254.169.254/latest" } });
    }) as unknown as typeof fetch;
    try {
      await expect(htmlFetch("https://www.linkedin.com/jobs-guest/jobs/api/x")).rejects.toThrow();
      expect(seen.filter((s) => s.includes("169.254"))).toEqual([]);
    } finally {
      // bun test restores per-file globals between files; keep explicit anyway.
    }
  });
});
