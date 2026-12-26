// Origin: clean-room 2026-10-09, S-M2 loud-fail fix. Offline only (data: URL + refused port).
import { describe, expect, test, afterEach } from "bun:test";
import { fetchText, fetchJson, UA } from "../src/fetch";

const realFetch = globalThis.fetch;
afterEach(() => {
  globalThis.fetch = realFetch;
});

describe("fetchText", () => {
  test("returns body text with timeout and retry budget", async () => {
    const { text, attempts } = await fetchText("data:text/plain,hello");
    expect(text).toBe("hello");
    expect(attempts).toBe(1);
  });
  test("throws after retries when every attempt fails", async () => {
    let error = "";
    try {
      await fetchText("http://127.0.0.1:1/", { timeoutMs: 500 });
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
    expect(error).toContain("http://127.0.0.1:1/");
  });
  test("canonical UA identifies personal-use traffic", () => {
    expect(UA).toContain("applyos");
  });
  test("a hanging response body cannot outlive the timeout", async () => {
    // Stub a 200 with a body that never yields a byte: without the body
    // parse inside the abort race this would hang past the timeout budget.
    globalThis.fetch = (async () =>
      new Response(new ReadableStream({}), { status: 200 })) as unknown as typeof fetch;
    const started = Date.now();
    let error = "";
    try {
      await fetchJson("https://example.com/hanging", { timeoutMs: 200, retries: 0 });
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
    expect(error).not.toBe("");
    expect(Date.now() - started).toBeLessThan(5000);
  });
});

describe("fetchJson", () => {
  test("sends the canonical UA, like fetchText", async () => {
    const box: { ua: string | null } = { ua: null };
    globalThis.fetch = (async (_url: string, init?: RequestInit) => {
      box.ua = new Headers(init?.headers).get("User-Agent");
      return new Response("{}", { status: 200 });
    }) as unknown as typeof fetch;
    await fetchJson("https://example.com/api");
    expect(box.ua).toBe(UA);
  });

  test("a network failure names the URL, as fetchText does", async () => {
    // fetchJson's outer catch used to drop the URL entirely, so a caller with a
    // fan-out of sources could not tell which one failed.
    let error = "";
    try {
      await fetchJson("http://127.0.0.1:1/", { timeoutMs: 500 });
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
    expect(error).toContain("http://127.0.0.1:1/");
  });

  test("a 4xx is not retried: the same URL would answer the same way", async () => {
    let calls = 0;
    globalThis.fetch = (async () => {
      calls++;
      return new Response("gone", { status: 404 });
    }) as unknown as typeof fetch;
    let error = "";
    try {
      await fetchJson("https://example.com/api");
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
    expect(calls).toBe(1);
    expect(error).toBe("HTTP 404 for https://example.com/api");
  });

  test("a 5xx and a 429 are retried", async () => {
    for (const status of [500, 429]) {
      let calls = 0;
      globalThis.fetch = (async () => {
        calls++;
        return new Response("busy", { status });
      }) as unknown as typeof fetch;
      await expect(fetchJson("https://example.com/api")).rejects.toThrow(`HTTP ${status}`);
      expect(calls).toBe(2);
    }
  });

  test("a caller header wins over the default UA", async () => {
    const box: { ua: string | null } = { ua: null };
    globalThis.fetch = (async (_url: string, init?: RequestInit) => {
      box.ua = new Headers(init?.headers).get("User-Agent");
      return new Response("{}", { status: 200 });
    }) as unknown as typeof fetch;
    await fetchJson("https://example.com/api", { init: { headers: { "User-Agent": "custom/1" } } });
    expect(box.ua).toBe("custom/1");
  });
});

/**
 * A clock the test controls: `sleep` advances it and records the wait. No test
 * below waits in real time, so the backoff schedule is asserted exactly.
 */
function manualClock() {
  let time = 0;
  const waits: number[] = [];
  return {
    waits,
    now: () => time,
    sleep: async (ms: number) => {
      waits.push(ms);
      time += ms;
    },
  };
}

function always(status: number, headers: Record<string, string> = {}): typeof fetch {
  return (async () => new Response("nope", { status, headers })) as unknown as typeof fetch;
}

describe("retry policy", () => {
  test("backoff doubles per attempt and stops at the cap", async () => {
    const clock = manualClock();
    let calls = 0;
    const fetchImpl = (async () => {
      calls++;
      return new Response("busy", { status: 500 });
    }) as unknown as typeof fetch;
    await expect(
      fetchJson("https://example.com/x", {
        fetchImpl,
        retries: 3,
        backoffMs: 100,
        maxBackoffMs: 1500,
        jitter: 0,
        now: clock.now,
        sleep: clock.sleep,
      }),
    ).rejects.toThrow("HTTP 500");
    expect(calls).toBe(4);
    expect(clock.waits).toEqual([100, 200, 400]);
  });

  test("jitter moves the delay but never past half the base either way", async () => {
    const clock = manualClock();
    await expect(
      fetchJson("https://example.com/x", {
        fetchImpl: always(503),
        retries: 1,
        backoffMs: 100,
        jitter: 0.5,
        random: () => 1,
        now: clock.now,
        sleep: clock.sleep,
      }),
    ).rejects.toThrow("HTTP 503");
    expect(clock.waits).toEqual([150]);
  });

  test("Retry-After is honoured for the next attempt", async () => {
    const clock = manualClock();
    let calls = 0;
    const fetchImpl = (async () => {
      calls++;
      return new Response("slow down", { status: 429, headers: { "Retry-After": "2" } });
    }) as unknown as typeof fetch;
    await expect(
      fetchJson("https://example.com/x", { fetchImpl, retries: 1, now: clock.now, sleep: clock.sleep }),
    ).rejects.toThrow("HTTP 429");
    expect(calls).toBe(2);
    expect(clock.waits).toEqual([2000]);
  });

  test("a Retry-After date is read as a date, not as seconds", async () => {
    const clock = manualClock();
    const at = new Date(5_000).toUTCString();
    await expect(
      fetchJson("https://example.com/x", {
        fetchImpl: always(503, { "Retry-After": at }),
        retries: 1,
        now: clock.now,
        sleep: clock.sleep,
      }),
    ).rejects.toThrow("HTTP 503");
    expect(clock.waits).toEqual([5000]);
  });

  test("a Retry-After longer than the deadline fails instead of stalling", async () => {
    const clock = manualClock();
    let calls = 0;
    const fetchImpl = (async () => {
      calls++;
      return new Response("wait", { status: 429, headers: { "Retry-After": "30" } });
    }) as unknown as typeof fetch;
    const error = await fetchJson("https://example.com/x", {
      fetchImpl,
      retries: 3,
      deadlineMs: 1000,
      now: clock.now,
      sleep: clock.sleep,
    }).catch((e: Error) => e.message);
    expect(calls).toBe(1);
    expect(error).toContain("Retry-After");
    expect(clock.waits).toEqual([]);
  });

  test("the total deadline stops the retry loop", async () => {
    const clock = manualClock();
    let calls = 0;
    const fetchImpl = (async () => {
      calls++;
      throw new Error("connection reset");
    }) as unknown as typeof fetch;
    const error = await fetchJson("https://example.com/x", {
      fetchImpl,
      retries: 5,
      timeoutMs: 50,
      deadlineMs: 100,
      backoffMs: 40,
      jitter: 0,
      now: clock.now,
      sleep: clock.sleep,
    }).catch((e: Error) => e.message);
    expect(calls).toBe(2);
    expect(error).toContain("deadline of 100ms exceeded");
    expect(clock.waits).toEqual([40, 60]);
  });

  test("retries are bounded even when a caller asks for more", async () => {
    const clock = manualClock();
    let calls = 0;
    const fetchImpl = (async () => {
      calls++;
      return new Response("busy", { status: 500 });
    }) as unknown as typeof fetch;
    await expect(
      fetchJson("https://example.com/x", {
        fetchImpl,
        retries: 99,
        backoffMs: 0,
        now: clock.now,
        sleep: clock.sleep,
      }),
    ).rejects.toThrow("HTTP 500");
    expect(calls).toBe(6); // 1 attempt + MAX_RETRIES
  });

  test("a permanent 4xx is never retried, whatever the budget", async () => {
    for (const status of [400, 401, 403, 404, 410, 422]) {
      let calls = 0;
      const fetchImpl = (async () => {
        calls++;
        return new Response("no", { status });
      }) as unknown as typeof fetch;
      const clock = manualClock();
      await expect(
        fetchJson("https://example.com/x", { fetchImpl, retries: 5, now: clock.now, sleep: clock.sleep }),
      ).rejects.toThrow(`HTTP ${status}`);
      expect(calls).toBe(1);
      expect(clock.waits).toEqual([]);
    }
  });
});

describe("SSRF-gated redirects (core fetch)", () => {
  test("redirect to a metadata literal is blocked before connecting", async () => {
    const seen: string[] = [];
    const fetchImpl = (async (input: string | URL | Request) => {
      seen.push(String(input));
      return new Response("", { status: 302, headers: { location: "http://169.254.169.254/latest/meta-data/" } });
    }) as unknown as typeof fetch;
    await expect(fetchText("https://boards.example.test/jobs", { fetchImpl, retries: 0 })).rejects.toThrow(/blocked SSRF/);
    expect(seen).toEqual(["https://boards.example.test/jobs"]);
  });

  test("public redirect is followed and final body returned", async () => {
    const fetchImpl = (async (input: string | URL | Request) => {
      const u = String(input);
      if (u.endsWith("/start")) return new Response("", { status: 301, headers: { location: "/final" } });
      return new Response("hello", { status: 200 });
    }) as unknown as typeof fetch;
    const { text } = await fetchText("https://boards.example.test/start", { fetchImpl, retries: 0 });
    expect(text).toBe("hello");
  });

  test("literal private URLs are refused at the gate", async () => {
    await expect(fetchText("http://2130706433/admin", { retries: 0 })).rejects.toThrow(/blocked SSRF/);
  });
});
