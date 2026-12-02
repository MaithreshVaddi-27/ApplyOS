// Origin: clean-room 2026-10-07, derived from RFC 9309 + live robots.txt files. Author: OpenCode agent.
//
// The gate the engine applies before it touches a site. It answers ONE
// question - may this path be fetched? - and every ambiguity resolves to "no":
// the product's promise is that it never fetches a page a site has closed.
//
// It is the same policy `tools/robots_check.py` applies to the web-research
// retry, and `tests/fixtures/robots_cases.json` pins both implementations to
// the same answers so the two gates cannot drift apart.
//
// Where RFC 9309 and caution disagree - an Allow and a Disallow for the SAME
// pattern, i.e. equal specificity - caution wins: Disallow does. Google
// resolves that tie to Allow. Fetching a page a site asked us not to fetch is
// not recoverable; skipping a source is, and it is reported.
//
// Lifecycle: a parsed policy is cached per origin for a bounded TTL. Before
// this the cache had no expiry, so a long-lived process applied the policy it
// read at startup for the rest of its life - and a site that tightened its
// rules was never re-read. An expired entry is refetched, and a refetch that
// fails denies (never falls back to the stale copy: a stale permission is a
// permission the site has since withdrawn).
import { UA } from "./fetch.js";

/** How long a parsed policy is reused before it is fetched again. */
export const DEFAULT_ROBOTS_TTL_MS = 60 * 60 * 1000;

/** The rules one origin published for `*`, in file order. */
export interface RobotsRules {
  allow: string[];
  disallow: string[];
  /** `Sitemap:` declarations, as written (absolute URLs, or relative to the origin). */
  sitemaps?: string[];
}

/** Options for a policy read. All optional; the defaults are the product policy. */
export interface RobotsOptions {
  timeoutMs?: number;
  /** 0 disables caching: every call reads the policy. */
  ttlMs?: number;
  /** Injectable clock (tests advance past the TTL without sleeping). */
  now?: number;
  fetchImpl?: typeof fetch;
}

/** One entry per origin, parsed once and reused until it expires. */
const cache = new Map<string, RobotsRules>();
/** When each cached policy stops being trusted. A seeded test entry has no expiry. */
const expires = new Map<string, number>();

/**
 * Parse the `*` groups out of a robots.txt (RFC 9309 §2.1).
 *
 * Consecutive `User-agent` lines form ONE group header, so a `*` among them
 * applies to every rule that follows. A `User-agent` line after a rule starts a
 * new group. Blank lines do not end a group (RFC 9309's grammar allows them
 * inside a group; Python's urllib.robotparser gets this wrong and drops the
 * rules, which fails open).
 *
 * A directive before any `User-agent` line is malformed but real. It is
 * attributed to `*` so it still counts - dropping it left an empty rule set,
 * and an empty rule set means "fetch everything".
 *
 * `Sitemap:` is not a group rule (RFC 9309 §2.2.4): it is collected wherever it
 * appears, and it is only ever a hint about WHERE a sitemap lives - it never
 * grants access to a path.
 */
export function parseRobots(robotsTxt: string): RobotsRules {
  const rules: RobotsRules = { allow: [], disallow: [], sitemaps: [] };
  let hasAgent = false;
  let sawRule = false;
  let applies = false;
  for (const raw of robotsTxt.split(/\r?\n/)) {
    const line = raw.split("#")[0].trim();
    if (!line) continue;
    const m = line.match(/^([A-Za-z-]+)\s*:\s*(.*)$/);
    if (!m) continue;
    const field = m[1].toLowerCase();
    const value = m[2].trim();
    if (field === "sitemap") {
      if (value) rules.sitemaps!.push(value);
      continue;
    }
    if (field === "user-agent") {
      if (sawRule) {
        hasAgent = false;
        sawRule = false;
        applies = false;
      }
      hasAgent = true;
      if (value === "*") applies = true;
      continue;
    }
    if (field !== "allow" && field !== "disallow") continue; // crawl-delay, host
    sawRule = true;
    if (!hasAgent) applies = true; // orphan block: attribute it to `*`
    if (!applies) continue;
    // An empty rule matches nothing ("Disallow:" means allow everything), and a
    // pattern that starts with neither "/" nor "*" is non-conforming.
    if (!value || !/^[/\*]/.test(value)) continue;
    (field === "allow" ? rules.allow : rules.disallow).push(value);
  }
  return rules;
}

/** The disallow patterns alone. Kept for callers that only need those. */
export function parseDisallows(robotsTxt: string): string[] {
  return parseRobots(robotsTxt).disallow;
}

function safeDecode(value: string): string {
  try {
    return decodeURIComponent(value);
  } catch {
    return value;
  }
}

function escapeRegExp(value: string): string {
  return value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/**
 * Match length for a pattern: its length without the end anchor, wildcards
 * included. Both this and robots_check.py's `_match` count the same way, which
 * is what makes their tie-break agree.
 */
function specificity(pattern: string): number {
  return safeDecode(pattern).replace(/\$$/, "").length;
}

/** RFC 9309 §2.2.2: `*` matches any sequence, a trailing `$` anchors the end. */
function matches(pattern: string, path: string): boolean {
  const decoded = safeDecode(pattern);
  const anchored = decoded.endsWith("$");
  const body = anchored ? decoded.slice(0, -1) : decoded;
  const source = "^" + body.split("*").map(escapeRegExp).join(".*") + (anchored ? "$" : "");
  return new RegExp(source).test(path);
}

/**
 * May `target` be fetched under `rules`?
 *
 * Longest match wins; on equal specificity Disallow wins (see the header).
 * `target` is a decoded path, optionally including its query string.
 */
export function isAllowedBy(rules: RobotsRules, target: string): boolean {
  const path = safeDecode(target);
  let allowedAt = -1;
  let deniedAt = -1;
  for (const pattern of rules.allow) {
    if (matches(pattern, path)) allowedAt = Math.max(allowedAt, specificity(pattern));
  }
  for (const pattern of rules.disallow) {
    if (matches(pattern, path)) deniedAt = Math.max(deniedAt, specificity(pattern));
  }
  if (deniedAt < 0) return true;
  return allowedAt > deniedAt;
}

const DIRECTIVES = new Set(["user-agent", "allow", "disallow", "sitemap", "crawl-delay", "host"]);

/**
 * Does this body actually look like a robots.txt?
 *
 * A misconfigured host can answer /robots.txt with 200 and an HTML error page.
 * That body parses to zero rules, and zero rules read as permission that was
 * never given. An empty body IS a valid allow-all (RFC 9309) and stays allowed.
 */
export function looksLikeRobots(text: string): boolean {
  if (!text.trim()) return true;
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.split("#")[0].trim().toLowerCase();
    const colon = line.indexOf(":");
    if (colon > 0 && DIRECTIVES.has(line.slice(0, colon).trim())) return true;
  }
  return false;
}

/** Normalise the two accepted call shapes: a bare timeout, or the options object. */
function optionsOf(options: number | RobotsOptions): RobotsOptions {
  return typeof options === "number" ? { timeoutMs: options } : options;
}

type PolicyRead = { rules: RobotsRules } | { reason: string };

/**
 * Read (or reuse) one origin's policy.
 *
 * Cached rules are reused until their TTL ends. A 404/410 means "no published
 * policy" and is cached as permission (RFC 9309 §2.3.1). An UNREACHABLE policy
 * file, a non-200 status, or a body that is not a robots.txt is a refusal that
 * is NOT cached - and a policy that expired and cannot be refetched is a
 * refusal too, never the stale copy.
 */
async function readPolicy(origin: string, options: RobotsOptions): Promise<PolicyRead> {
  const now = options.now ?? Date.now();
  const ttl = Math.max(0, options.ttlMs ?? DEFAULT_ROBOTS_TTL_MS);
  const cached = cache.get(origin);
  if (cached) {
    const until = expires.get(origin);
    // A seeded entry (no expiry recorded) is trusted; only a fetched policy
    // expires. `ttlMs: 0` must not resurrect a cached copy either.
    if (until === undefined ? true : until > now) {
      if (until !== undefined || ttl > 0) return { rules: cached };
    }
    cache.delete(origin);
    expires.delete(origin);
  }

  const timeoutMs = Math.max(1, options.timeoutMs ?? 10_000);
  const ctrl = new AbortController();
  const timer = setTimeout(() => ctrl.abort(), timeoutMs);
  let res: Response | undefined;
  let body = "";
  try {
    const doFetch = options.fetchImpl ?? fetch;
    res = await doFetch(`${origin}/robots.txt`, {
      headers: { "User-Agent": UA },
      signal: ctrl.signal,
    });
    if (res.ok) body = await res.text();
  } catch (e) {
    // Not cached: a later run may reach the host.
    const why = e instanceof Error ? e.message : String(e);
    return { reason: `robots-unreachable:${why}` };
  } finally {
    clearTimeout(timer);
  }

  const status = res?.status ?? 0;
  let rules: RobotsRules;
  if (status === 404 || status === 410) {
    rules = { allow: [], disallow: [], sitemaps: [] };
  } else if (status !== 200) {
    // 401/403/429/5xx and anything unexpected: permission was never
    // confirmed. Same answer robots_check.py gives.
    return { reason: `robots-unreachable:HTTP ${status}` };
  } else if (!looksLikeRobots(body)) {
    return { reason: "robots-unreadable" };
  } else {
    rules = parseRobots(body);
  }
  if (ttl > 0) {
    cache.set(origin, rules);
    expires.set(origin, now + ttl);
  }
  return { rules };
}

function splitTarget(targetUrl: string): { origin: string; target: string } | null {
  try {
    const url = new URL(targetUrl);
    // §2.2.2 matches against the path AND the query, not the path alone.
    return { origin: url.origin, target: (url.pathname || "/") + url.search };
  } catch {
    return null;
  }
}

/**
 * RFC 9309 §2.3.1: a 404 means no published policy (permission), and an
 * UNREACHABLE policy file means complete disallow. The distinction matters:
 * treating every failure as "no rules" turned a timeout into a permanent,
 * cached grant.
 */
export async function robotsAllows(
  targetUrl: string,
  options: number | RobotsOptions = {},
): Promise<{ allowed: boolean; reason: string }> {
  const parts = splitTarget(targetUrl);
  if (!parts) return { allowed: false, reason: "unparseable-url" };

  const policy = await readPolicy(parts.origin, optionsOf(options));
  if ("reason" in policy) return { allowed: false, reason: policy.reason };

  return isAllowedBy(policy.rules, parts.target)
    ? { allowed: true, reason: "unknown" }
    : { allowed: false, reason: `robots-disallow:${parts.target}` };
}

/**
 * The sitemaps an origin declares in its robots.txt.
 *
 * Discovery only: this returns URLs, it never fetches them, and it never
 * widens the gate. `Sitemap:` tells a crawler where an index lives; the
 * postings listed in that index are still subject to `robotsAllows` one by
 * one, because a declaration is not a permission for every path it mentions.
 *
 * Relative declarations are resolved against the origin (the spec expects
 * absolute URLs, and real files are not always conforming). Non-HTTP(S) values
 * are dropped: a `file:` or `data:` sitemap is not something this tool reads.
 */
export async function discoverSitemaps(
  targetUrl: string,
  options: number | RobotsOptions = {},
): Promise<{ origin: string; sitemaps: string[]; reason: string }> {
  const parts = splitTarget(targetUrl);
  if (!parts) return { origin: "", sitemaps: [], reason: "unparseable-url" };
  const policy = await readPolicy(parts.origin, optionsOf(options));
  if ("reason" in policy) return { origin: parts.origin, sitemaps: [], reason: policy.reason };

  const seen = new Set<string>();
  for (const declaration of policy.rules.sitemaps ?? []) {
    let resolved: URL;
    try {
      resolved = new URL(declaration, parts.origin);
    } catch {
      continue;
    }
    if (resolved.protocol !== "http:" && resolved.protocol !== "https:") continue;
    seen.add(resolved.href);
  }
  return { origin: parts.origin, sitemaps: [...seen], reason: "unknown" };
}

/** Test hook: seed or clear the in-memory robots cache. A seeded entry never expires. */
export const __robotsCache = cache;
/** Test hook: the TTL bookkeeping behind `__robotsCache`. */
export const __robotsExpiry = expires;
