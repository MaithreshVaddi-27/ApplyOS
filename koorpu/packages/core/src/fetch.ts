// Origin: clean-room 2026-10-07, derived from polite-crawl practice. Author: OpenCode agent.
//
// One request policy for every outbound call, in three parts:
//
//   per-attempt timeout  - a stalled socket cannot hold a run open;
//   TOTAL deadline       - three 20s attempts plus backoff is a minute of a run
//                          spent on one host, so a retry that cannot finish
//                          inside the budget is never started;
//   bounded retries      - exponential backoff with jitter, Retry-After
//                          honoured, and a permanent 4xx never retried.
//
// Before this, each attempt got the full timeout and the retry was immediate,
// so a dead host cost retries × timeout with no ceiling and a rate-limited one
// was retried immediately - the pattern that earns a block.
export const DEFAULT_TIMEOUT_MS = 20_000;
export const DEFAULT_PACING_MS = 300;
/** Delay before the second attempt; doubles per attempt, capped. */
export const DEFAULT_BACKOFF_MS = 250;
export const DEFAULT_MAX_BACKOFF_MS = 5_000;
/** ±fraction of each delay. 0.5 spreads concurrent callers over half the window. */
export const DEFAULT_JITTER = 0.5;
/** A retry loop never runs more times than this, whatever the caller asks for. */
export const MAX_RETRIES = 5;
/** A server may ask for minutes; the deadline still wins. */
const MAX_RETRY_AFTER_MS = 120_000;

/** Canonical User-Agent for all outbound traffic (personal-use identification). */
export const UA = "applyos/0.1 (personal use)";

const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

/** Everything that shapes one request's retry policy. All injectable for tests. */
export interface FetchOptions {
  /** Per-attempt timeout. */
  timeoutMs?: number;
  /** Total budget for all attempts plus backoff. Defaults to timeoutMs × (retries + 1). */
  deadlineMs?: number;
  retries?: number;
  backoffMs?: number;
  maxBackoffMs?: number;
  jitter?: number;
  init?: RequestInit;
  /** Injected so tests never touch the network. */
  fetchImpl?: typeof fetch;
  now?: () => number;
  sleep?: (ms: number) => Promise<void>;
  /** 0..1 source for the jitter; 0.5 means "no jitter" in tests. */
  random?: () => number;
}

interface Policy {
  timeoutMs: number;
  deadlineMs: number;
  retries: number;
  backoffMs: number;
  maxBackoffMs: number;
  jitter: number;
}

function policyFor(o: FetchOptions): Policy {
  const timeoutMs = Math.max(1, o.timeoutMs ?? DEFAULT_TIMEOUT_MS);
  const retries = Math.min(MAX_RETRIES, Math.max(0, Math.floor(o.retries ?? 1)));
  const jitter = Math.min(1, Math.max(0, o.jitter ?? DEFAULT_JITTER));
  return {
    timeoutMs,
    // A caller that only names a per-attempt timeout keeps the old total
    // ceiling (one full budget per attempt) instead of gaining a longer one.
    deadlineMs: Math.max(1, o.deadlineMs ?? timeoutMs * (retries + 1)),
    retries,
    backoffMs: Math.max(0, o.backoffMs ?? DEFAULT_BACKOFF_MS),
    maxBackoffMs: Math.max(0, o.maxBackoffMs ?? DEFAULT_MAX_BACKOFF_MS),
    jitter,
  };
}

// --- SSRF-gated redirects (mirror of cli-shared/src/fetch.ts; internal) ---
function isDisallowedIpv4(host: string): boolean | null {
  const parts = host.split(".");
  if (parts.length !== 4 || parts.some((p) => !/^\d+$/.test(p))) return null;
  const [a, b, c, d] = parts.map(Number);
  if ([a, b, c, d].some((n) => n > 255)) return null;
  return (
    a === 127 || a === 10 || (a === 172 && b >= 16 && b <= 31) || (a === 192 && b === 168) ||
    (a === 169 && b === 254) || a === 0 || (a === 255 && b === 255 && c === 255 && d === 255) ||
    (a >= 224 && a <= 239) || (a === 100 && b >= 64 && b <= 127) ||
    (a === 192 && b === 0 && c === 2) || (a === 198 && (b === 18 || b === 19)) ||
    (a === 198 && b === 51 && c === 100) || (a === 203 && b === 0 && c === 113)
  );
}
function isDisallowedIpv6(host: string): boolean | null {
  const h = host.toLowerCase();
  if (!h.includes(":")) return null;
  const dotted = h.match(/(\d+\.\d+\.\d+\.\d+)$/);
  if (dotted && (h.startsWith("::ffff:") || h.startsWith("::"))) return isDisallowedIpv4(dotted[1]) ?? true;
  const mapped = h.match(/^::ffff:([0-9a-f]{1,4}):([0-9a-f]{1,4})$/);
  if (mapped) {
    const hi = parseInt(mapped[1], 16), lo = parseInt(mapped[2], 16);
    return isDisallowedIpv4(`${hi >> 8}.${hi & 255}.${lo >> 8}.${lo & 255}`) ?? true;
  }
  if (h === "::1" || h === "::") return true;
  const first = parseInt(h.split(":")[0] || "0", 16);
  return (first & 0xffc0) === 0xfe80 || (first & 0xfe00) === 0xfc00 || first >= 0xff00;
}
function validatePublicUrl(raw: string): URL {
  let url: URL;
  try { url = new URL(raw); } catch { throw new Error(`blocked SSRF: invalid URL: ${raw}`); }
  if (url.protocol !== "http:" && url.protocol !== "https:") {
    throw new Error(`blocked SSRF: unsupported scheme ${url.protocol} in ${raw}`);
  }
  const host = url.hostname.replace(/^\[|\]$/g, "").toLowerCase();
  const trimmed = host.replace(/\.$/, "");
  if (trimmed === "localhost" || trimmed.endsWith(".localhost") || trimmed.endsWith(".local") || trimmed.endsWith(".internal")) {
    throw new Error(`blocked SSRF: private hostname ${host} in ${raw}`);
  }
  if (isDisallowedIpv4(trimmed) || isDisallowedIpv6(host)) {
    throw new Error(`blocked SSRF: private/metadata IP ${host} in ${raw}`);
  }
  return url;
}
function toHeaderRecord(h: RequestInit["headers"]): Record<string, string> {
  const out: Record<string, string> = {};
  if (!h) return out;
  if (h instanceof Headers) h.forEach((v, k) => { out[k] = v; });
  else if (Array.isArray(h)) for (const [k, v] of h) out[k] = v;
  else Object.assign(out, h);
  return out;
}
function deleteHeader(rec: Record<string, string>, name: string): void {
  for (const k of Object.keys(rec)) if (k.toLowerCase() === name) delete rec[k];
}

const REDIRECT_STATUSES = new Set([301, 302, 303, 307, 308]);
async function gatedFetch(fetchImpl: typeof fetch, url: string, init: RequestInit = {}): Promise<Response> {
  let parsed: URL;
  try { parsed = new URL(url); } catch { parsed = null as unknown as URL; }
  // Inert schemes (offline tests, inline data) cannot redirect anywhere.
  if (parsed && (parsed.protocol === "data:" || parsed.protocol === "blob:")) {
    return fetchImpl(url, init);
  }
  let current = validatePublicUrl(url);
  let method = (init.method ?? "GET").toUpperCase();
  let body = init.body ?? undefined;
  const baseHeaders = toHeaderRecord(init.headers);
  for (let hop = 0; hop <= 5; hop++) {
    const headers = { ...baseHeaders };
    if (method === "GET" || method === "HEAD") { deleteHeader(headers, "content-type"); deleteHeader(headers, "content-length"); }
    const res = await fetchImpl(current, { ...init, method, body, headers, redirect: "manual" });
    if (!REDIRECT_STATUSES.has(res.status)) return res;
    const location = res.headers?.get?.("location");
    void res.body?.cancel?.()?.catch(() => {});
    if (!location) return res;
    if (hop >= 5) throw new Error(`blocked SSRF: too many HTTP redirects for ${url}`);
    let next: URL;
    try { next = validatePublicUrl(new URL(location, current).toString()); }
    catch (e) { throw new Error(`blocked SSRF redirect target: ${e instanceof Error ? e.message : String(e)}`); }
    if (current.protocol === "https:" && next.protocol === "http:") {
      throw new Error(`blocked SSRF redirect downgrade: https -> http for ${url}`);
    }
    if (next.host !== current.host) { deleteHeader(baseHeaders, "authorization"); deleteHeader(baseHeaders, "cookie"); }
    if (res.status !== 307 && res.status !== 308) { method = "GET"; body = undefined; }
    current = next;
  }
  throw new Error(`blocked SSRF: too many HTTP redirects for ${url}`);
}

/**
 * Is this status worth another attempt?
 *
 * A 4xx says the request itself is wrong: the same URL will answer the same way,
 * so the retry only doubles the traffic a site sees for a 404 or a 403 and
 * delays the failure the caller needs. 408/425/429 and 5xx are the statuses that
 * describe a temporary condition.
 */
function isRetryableStatus(status: number): boolean {
  return status === 408 || status === 425 || status === 429 || status >= 500;
}

/**
 * How long the server asked us to wait, in ms. `Retry-After` is either a
 * number of seconds or an HTTP date (RFC 9110 §10.2.3); anything else is
 * ignored rather than guessed at.
 */
function retryAfterMs(res: Response, now: number): number | null {
  const raw = res.headers?.get?.("retry-after");
  if (!raw) return null;
  const trimmed = raw.trim();
  if (/^\d+$/.test(trimmed)) return Math.min(Number(trimmed) * 1000, MAX_RETRY_AFTER_MS);
  const at = Date.parse(trimmed);
  if (Number.isNaN(at)) return null;
  return Math.min(Math.max(0, at - now), MAX_RETRY_AFTER_MS);
}

/** Exponential backoff with ±jitter. `random()` returning 0.5 yields the base. */
function backoffFor(attempt: number, p: Policy, random: () => number): number {
  const base = Math.min(p.maxBackoffMs, p.backoffMs * 2 ** attempt);
  if (base <= 0) return 0;
  const spread = base * p.jitter;
  return Math.max(0, Math.round(base - spread + random() * spread * 2));
}

/** One error wording for both fetchers: always names the URL exactly once. */
function frame(error: unknown, url: string): string {
  const message = error instanceof Error ? error.message : String(error);
  return message.includes(url) ? message : `${message} for ${url}`;
}

/** Parse the body inside whatever is left of the attempt's budget. */
async function readWithBudget<T>(
  res: Response,
  parse: (res: Response) => Promise<T>,
  budgetMs: number,
  url: string,
): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  // Some runtimes do not abort an in-flight body read when the request signal
  // fires, so the signal alone cannot bound a stalled transfer - the race can.
  const guard = new Promise<never>((_, reject) => {
    timer = setTimeout(() => {
      try {
        void res.body?.cancel()?.catch(() => {});
      } catch {
        /* cleanup only */
      }
      reject(new Error(`body timeout for ${url}`));
    }, budgetMs);
  });
  try {
    return await Promise.race([parse(res), guard]);
  } finally {
    if (timer) clearTimeout(timer);
  }
}

/** The one retry loop. `parse` reads the body of a successful response. */
async function request<T>(
  url: string,
  opts: FetchOptions,
  parse: (res: Response) => Promise<T>,
): Promise<{ value: T; attempts: number }> {
  const p = policyFor(opts);
  const fetchImpl = opts.fetchImpl ?? fetch;
  const now = opts.now ?? Date.now;
  const wait = opts.sleep ?? sleep;
  const random = opts.random ?? Math.random;
  const startedAt = now();
  let attempts = 0;
  let lastError = "unknown fetch error";

  for (let attempt = 0; attempt <= p.retries; attempt++) {
    const remaining = p.deadlineMs - (now() - startedAt);
    if (remaining <= 0) {
      lastError = `deadline of ${p.deadlineMs}ms exceeded${attempt ? ` after ${attempt} attempt(s)` : ""} for ${url}`;
      break;
    }
    const attemptBudget = Math.min(p.timeoutMs, remaining);
    const ctrl = new AbortController();
    const timer = setTimeout(() => ctrl.abort(), attemptBudget);
    attempts++;
    try {
      const res = await gatedFetch(fetchImpl, url, {
        ...opts.init,
        // The canonical UA identifies personal-use traffic on every outbound
        // request. fetchText set it; the JSON path once did not, so portal API
        // calls went out as the runtime's default client instead.
        headers: { "User-Agent": UA, ...opts.init?.headers },
        signal: ctrl.signal,
      });
      if (!res.ok) {
        clearTimeout(timer);
        lastError = `HTTP ${res.status} for ${url}`;
        if (!isRetryableStatus(res.status) || attempt === p.retries) break;
        const asked = retryAfterMs(res, now());
        const left = p.deadlineMs - (now() - startedAt);
        if (asked !== null && asked >= left) {
          // Sleeping past the deadline would turn the retry into a stall; the
          // caller gets the status and the request it should slow down for.
          lastError =
            `HTTP ${res.status} for ${url} (Retry-After ${Math.ceil(asked / 1000)}s ` +
            `exceeds the remaining deadline)`;
          break;
        }
        await wait(asked ?? Math.min(backoffFor(attempt, p, random), Math.max(0, left)));
        continue;
      }
      const bodyBudget = Math.max(1, Math.min(p.timeoutMs, p.deadlineMs - (now() - startedAt)));
      const value = await readWithBudget(res, parse, bodyBudget, url);
      clearTimeout(timer);
      return { value, attempts };
    } catch (e) {
      clearTimeout(timer);
      lastError = frame(e, url);
      if (attempt === p.retries) break;
      const left = p.deadlineMs - (now() - startedAt);
      if (left <= 0) {
        lastError = `deadline of ${p.deadlineMs}ms exceeded after ${attempts} attempt(s) for ${url}`;
        break;
      }
      await wait(Math.min(backoffFor(attempt, p, random), left));
    }
  }
  throw new Error(lastError);
}

/** GET/POST JSON with a bounded retry policy. Errors are data, never throws for HTTP status. */
export async function fetchJson(
  url: string,
  opts: FetchOptions = {},
): Promise<{ json: unknown; attempts: number }> {
  const { value, attempts } = await request(url, opts, (res) => res.json());
  return { json: value as unknown, attempts };
}

/** GET text (RSS/HTML) with the same policy. Throws when every attempt fails. */
export async function fetchText(url: string, opts: FetchOptions = {}): Promise<{ text: string; attempts: number }> {
  const { value, attempts } = await request(url, opts, (res) => res.text());
  return { text: value, attempts };
}

/** Enforce ≥ `pacingMs` between successive host calls. Returns actual waited ms. */
export async function pace(lastCallAt: number, pacingMs: number = DEFAULT_PACING_MS): Promise<number> {
  const wait = Math.max(0, pacingMs - (Date.now() - lastCallAt));
  if (wait > 0) await sleep(wait);
  return wait;
}

/** Clamp a caller limit to a sane range. 0 means "no cap" and passes through. */
export function clampLimit(limit: number | undefined, fallback: number, max: number): number {
  if (limit === 0) return 0;
  if (limit === undefined || Number.isNaN(limit)) return fallback;
  return Math.min(Math.max(1, Math.floor(limit)), max);
}

/**
 * Parse a CLI numeric flag through clampLimit: missing/NaN → fallback,
 * 0 passes through ("no cap"), negatives clamp to 1, capped at max.
 */
export function parseNumArg(raw: string | undefined, fallback: number, max: number): number {
  if (raw === undefined) return fallback;
  const n = Number(raw);
  return clampLimit(Number.isNaN(n) ? undefined : n, fallback, max);
}

export function ageInDays(postedDate: string | null, now = new Date()): number | null {
  if (!postedDate) return null;
  const t = Date.parse(postedDate);
  if (Number.isNaN(t)) return null;
  return Math.floor((now.getTime() - t) / 86_400_000);
}

/** True when the row is older than maxAgeDays (or undated when `flagUndated` is set). Never drops the row itself. */
export function isStale(postedDate: string | null, maxAgeDays: number, now = new Date(), flagUndated = true): boolean {
  const age = ageInDays(postedDate, now);
  if (age === null) return flagUndated;
  return age > maxAgeDays;
}

/** Test hook: the retry delay for a given attempt, so the schedule is checkable. */
export const __backoffFor = backoffFor;
/** Test hook: whether a status is retried at all. */
export const __isRetryableStatus = isRetryableStatus;
