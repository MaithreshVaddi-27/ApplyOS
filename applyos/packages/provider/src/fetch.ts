// Origin: clean-room 2026-11-13, Phase 4 of docs/PROJECT_BLUEPRINT.md. Author: OpenCode agent.
//
// The shared fetch policy.
//
// Every provider fetches the same way: one timeout, a bounded number of
// attempts, exponential backoff with jitter, and an honest User-Agent.
//
// These values are the engine's outbound policy, copied from
// `applyos/packages/core/src/fetch.ts` (DEFAULT_TIMEOUT_MS, retries: 1,
// UA). The SDK cannot import the core - it has zero runtime dependencies, and
// it is consumed from outside the engine workspace by the provider CLIs - so
// the numbers are mirrored here rather than imported. `docs/design/provider-sdk.md`
// §5 states this policy; a test asserts the two stay in step.
//
// The UA matters. The 2026-10-09 audit recorded a "Chrome-UA convention" as
// a REGRESSION, not an improvement: a CLI sending `*-cli/1.0` identifies
// itself honestly, and impersonating a browser to slip past a block is both
// dishonest and the kind of behaviour that gets a user banned.
//
// RemoteOK's public API answers an honest UA with HTTP 200 (verified
// 2026-11-13), so nothing needs to be faked.

export const PROVIDER_UA = "applyos/0.1 (personal use)";

/** One attempt's budget. A hung portal must never hang a search. */
export const PROVIDER_TIMEOUT_MS = 20_000;

/** The total attempts, including the first. The core's policy is one retry. */
export const PROVIDER_ATTEMPTS = 2;

/** The base backoff, doubled each attempt, plus jitter. */
export const PROVIDER_BACKOFF_MS = 500;

// --- SSRF-gated redirects (mirror of cli-shared/src/fetch.ts; the SDK is
// consumed standalone so it cannot import the shared copy) ---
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
/** Validate a URL for outbound fetch: http(s) only, no private hosts/IPs. */
export function validatePublicUrl(raw: string): URL {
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
/** Manual per-hop validated redirects (see cli-shared/src/fetch.ts). */
export async function gatedFetch(fetchImpl: typeof fetch, url: string, init: RequestInit = {}): Promise<Response> {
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

export interface FetchOptions {
  /** Extra headers, merged over the defaults. */
  readonly headers?: Record<string, string>;
  /** The HTTP method. Defaults to GET; a few ATS boards need POST. */
  readonly method?: string;
  /** The request body, for a board that needs one. */
  readonly body?: string;
  /** The attempt budget. Defaults to PROVIDER_ATTEMPTS. */
  readonly attempts?: number;
  /** The per-attempt timeout. Defaults to PROVIDER_TIMEOUT_MS. */
  readonly timeoutMs?: number;
  /**
   * A hard deadline for the WHOLE operation, including retries and backoff.
   * A per-request timeout is not a timeout: five 15-second attempts plus
   * backoff can hold a fan-out for over a minute. Phase 11 (P-M12) requires a
   * total deadline on every fan-out path.
   */
  readonly deadlineMs?: number;
  /**
   * Whether a network failure is retried. Defaults to true.
   *
   * A board that wants an outage to degrade the source quickly rather than
   * hold the caller sets this to false: the connection is refused now, and
   * waiting to find out that it will be refused again is slower, not safer.
   */
  readonly retryOnNetworkFailure?: boolean;
  /** The backoff doubles each attempt up to this ceiling. Defaults to no cap. */
  readonly backoffCapMs?: number;
  /** Called between attempts, so a test can avoid real waiting. */
  readonly onRetry?: (attempt: number, delayMs: number) => void;
  /** The injected sleep, so a test can avoid real waiting. */
  readonly sleep?: (ms: number) => Promise<void>;
  /** The fetch implementation, so a test can inject a response. */
  readonly fetchImpl?: typeof fetch;
}

export interface ProviderResponse {
  readonly status: number;
  readonly ok: boolean;
  text(): Promise<string>;
  json(): Promise<unknown>;
}

const defaultSleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

/**
 * Race a response against a wall-clock deadline. A fetch implementation that
 * ignores its AbortSignal must not be able to overrun the operation budget.
 */
function withDeadline<T>(work: Promise<T>, ms: number, error: () => Error): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  return Promise.race([
    work.finally(() => { if (timer !== undefined) clearTimeout(timer); }),
    new Promise<never>((_, reject) => {
      timer = setTimeout(() => reject(error()), ms);
    }),
  ]);
}

/**
 * Fetch a URL with the shared provider policy.
 *
 * Retries only on a network failure, a timeout, a 429, or a 5xx. A 4xx is
 * the caller's mistake or the board's answer, and retrying it just wastes the
 * candidate's time.
 */
export async function providerFetch(url: string, options: FetchOptions = {}): Promise<ProviderResponse> {
  const attempts = options.attempts ?? PROVIDER_ATTEMPTS;
  const timeoutMs = options.timeoutMs ?? PROVIDER_TIMEOUT_MS;
  const sleep = options.sleep ?? defaultSleep;
  const doFetch = options.fetchImpl ?? fetch;
  const retryOnNetworkFailure = options.retryOnNetworkFailure ?? true;
  const backoffCapMs = options.backoffCapMs ?? Number.POSITIVE_INFINITY;
  const deadline = options.deadlineMs === undefined ? null : Date.now() + options.deadlineMs;
  const expired = (): boolean => deadline !== null && Date.now() >= deadline;
  const timeoutError = (): Error => {
    const err = new Error(`operation exceeded its ${options.deadlineMs}ms deadline for ${url}`) as Error & { code?: string };
    err.code = "timeout";
    return err;
  };

  const backoff = (attempt: number): number =>
    Math.min(PROVIDER_BACKOFF_MS * 2 ** attempt, backoffCapMs);

  let lastError: unknown;
  for (let attempt = 0; attempt < attempts; attempt++) {
    if (expired()) throw timeoutError();
    const remaining = deadline === null ? timeoutMs : Math.max(1, Math.min(timeoutMs, deadline - Date.now()));
    try {
      const res = await withDeadline(
        gatedFetch(doFetch, url, {
          method: options.method ?? "GET",
          body: options.body,
          headers: {
            "User-Agent": PROVIDER_UA,
            Accept: "application/json, text/html, */*",
            ...options.headers,
          },
          signal: AbortSignal.timeout(remaining),
        }),
        remaining,
        timeoutError,
      );
      if (res.status === 429 || (res.status >= 500 && res.status <= 599)) {
        lastError = new Error(`HTTP ${res.status} for ${url}`);
        if (attempt < attempts - 1) {
          const delay = backoff(attempt) + Math.random() * 200;
          if (expired()) throw timeoutError();
          if (deadline !== null && delay > deadline - Date.now()) throw timeoutError();
          options.onRetry?.(attempt, delay);
          await sleep(delay);
          continue;
        }
      }
      return res as unknown as ProviderResponse;
    } catch (e) {
      lastError = e;
      if (retryOnNetworkFailure && attempt < attempts - 1) {
        const delay = backoff(attempt);
        if (expired() || (deadline !== null && delay > deadline - Date.now())) throw timeoutError();
        options.onRetry?.(attempt, delay);
        await sleep(delay);
      } else {
        throw lastError instanceof Error ? lastError : new Error(String(lastError));
      }
    }
  }
  throw lastError instanceof Error ? lastError : new Error(String(lastError));
}

/** Fetch and parse JSON, with the shared policy. */
export async function providerJson(url: string, options: FetchOptions = {}): Promise<unknown> {
  const res = await providerFetch(url, options);
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} for ${url}`);
  }
  try {
    return await res.json();
  } catch (e) {
    throw new Error(`the response from ${url} is not valid JSON: ${e instanceof Error ? e.message : String(e)}`);
  }
}
