// Origin: Phase 1.3 (2026-12-10), zero-token posting liveness.
// A dead posting must never consume model scoring. Liveness is an
// observation, not a verdict machine: "could not tell" is a first-class
// answer (403/429/5xx/network failure) and never retires a posting —
// only a definite HTTP 404/410, a redirect to a listing page, or an
// explicit closed marker in the page does (rank.md escalation order).

export type LivenessStatus = "open" | "closed" | "could-not-tell";

export interface LivenessResult {
  status: LivenessStatus;
  reason: string;
  httpStatus: number | null;
  finalUrl: string | null;
}

export interface LivenessObservation {
  requestedUrl: string;
  finalUrl?: string | null;
  httpStatus?: number | null;
  bodySnippet?: string | null;
  error?: string | null;
}

const CLOSED_MARKERS = [
  "no longer accepting applications",
  "position has been filled",
  "job has expired",
  "posting has expired",
  "this job is no longer available",
  "applications are closed",
  "this position is closed",
  "role has been filled",
];

const LISTING_PATH_RE = /\/(jobs|job-listings|search|careers|openings|positions|vacancies)\/?$/i;

function pathSegments(url: string): string[] {
  try {
    return new URL(url).pathname.split("/").filter(Boolean).map((s) => s.toLowerCase());
  } catch {
    return [];
  }
}

function stripTracking(url: string): string {
  try {
    const u = new URL(url);
    u.hash = "";
    u.search = "";
    return u.toString().replace(/\/$/, "");
  } catch {
    return url.replace(/\/$/, "");
  }
}

/**
 * Classify one HTTP observation. Pure and deterministic — the same
 * observation always yields the same verdict, in TS and Rust alike.
 */
export function classifyLiveness(obs: LivenessObservation): LivenessResult {
  const finalUrl = obs.finalUrl ?? null;
  const httpStatus = obs.httpStatus ?? null;
  if (obs.error) {
    return { status: "could-not-tell", reason: `fetch failed: ${obs.error}`, httpStatus, finalUrl };
  }
  if (httpStatus === null) {
    return { status: "could-not-tell", reason: "no HTTP response observed", httpStatus, finalUrl };
  }
  if (httpStatus === 404 || httpStatus === 410) {
    return { status: "closed", reason: `HTTP ${httpStatus}`, httpStatus, finalUrl };
  }
  if (httpStatus < 200 || httpStatus >= 300) {
    // 403 is a rejected client, not a missing page (rank.md): never closed.
    return { status: "could-not-tell", reason: `HTTP ${httpStatus} (client/verdict unsafe)`, httpStatus, finalUrl };
  }
  const snippet = (obs.bodySnippet ?? "").toLowerCase();
  for (const marker of CLOSED_MARKERS) {
    if (snippet.includes(marker)) {
      return { status: "closed", reason: `page states: "${marker}"`, httpStatus, finalUrl };
    }
  }
  if (finalUrl && stripTracking(finalUrl) !== stripTracking(obs.requestedUrl)) {
    const finalSegs = pathSegments(finalUrl);
    const reqSegs = pathSegments(obs.requestedUrl);
    const finalPath = `/${finalSegs.join("/")}`;
    const droppedLastSegment = reqSegs.length > 0 && !finalSegs.includes(reqSegs[reqSegs.length - 1]);
    if (LISTING_PATH_RE.test(finalPath) && finalSegs.length < reqSegs.length && droppedLastSegment) {
      return { status: "closed", reason: `redirected to listing page ${finalUrl}`, httpStatus, finalUrl };
    }
  }
  return { status: "open", reason: `HTTP ${httpStatus}`, httpStatus, finalUrl };
}

/** Literal private/loopback hosts are never fetched (SSRF floor, mirrors Rust validate_public_url). */
export function isBlockedLivenessHost(url: string): boolean {
  let host: string;
  try {
    host = new URL(url).hostname.toLowerCase();
  } catch {
    return true;
  }
  if (host === "localhost" || host.endsWith(".localhost") || host.endsWith(".local") || host.endsWith(".internal")) return true;
  const v4 = host.match(/^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/);
  if (v4) {
    const [a, b] = [Number(v4[1]), Number(v4[2])];
    if (a === 10 || a === 127 || a === 0) return true;
    if (a === 172 && b >= 16 && b <= 31) return true;
    if (a === 192 && b === 168) return true;
    if (a === 169 && b === 254) return true;
    if (a === 100 && b >= 64 && b <= 127) return true;
  }
  if (host.startsWith("[") || host.includes(":")) {
    const h = host.replace(/^\[|\]$/g, "");
    if (h === "::1" || h.startsWith("fe80:") || h.startsWith("fc") || h.startsWith("fd")) return true;
  }
  return false;
}

export interface LivenessOptions {
  timeoutMs?: number;
  fetchImpl?: typeof fetch;
}

/** One bounded GET (redirects followed by fetch), snippet-capped at 8k chars. Zero model tokens. */
export async function checkLiveness(url: string, opts: LivenessOptions = {}): Promise<LivenessResult> {
  let parsed: URL;
  try {
    parsed = new URL(url);
  } catch {
    return { status: "could-not-tell", reason: `unparseable URL: ${url}`, httpStatus: null, finalUrl: null };
  }
  if (parsed.protocol !== "https:" && parsed.protocol !== "http:") {
    return { status: "could-not-tell", reason: `unsupported scheme: ${parsed.protocol}`, httpStatus: null, finalUrl: null };
  }
  if (isBlockedLivenessHost(url)) {
    return { status: "could-not-tell", reason: `blocked private host: ${parsed.hostname}`, httpStatus: null, finalUrl: null };
  }
  const fetchImpl = opts.fetchImpl ?? fetch;
  const ctrl = new AbortController();
  const timer = setTimeout(() => ctrl.abort(), opts.timeoutMs ?? 10_000);
  try {
    const res = await fetchImpl(url, {
      headers: { "User-Agent": "applyos/0.1 (personal use)" },
      signal: ctrl.signal,
      redirect: "follow",
    });
    let snippet = "";
    try {
      const reader = res.body?.getReader();
      if (reader) {
        const dec = new TextDecoder();
        let total = 0;
        while (total < 8000) {
          const { done, value } = await reader.read();
          if (done) break;
          total += value.byteLength;
          snippet += dec.decode(value, { stream: true });
          if (total >= 8000) { await reader.cancel().catch(() => {}); break; }
        }
      } else {
        snippet = (await res.text()).slice(0, 8000);
      }
    } catch {
      snippet = "";
    }
    return classifyLiveness({ requestedUrl: url, finalUrl: res.url || url, httpStatus: res.status, bodySnippet: snippet });
  } catch (e) {
    return classifyLiveness({ requestedUrl: url, error: e instanceof Error ? e.message : String(e) });
  } finally {
    clearTimeout(timer);
  }
}

/**
 * Repost signal: distinct URLs for the same company|title|location.
 * Deterministic grouping only — a repost candidate is an observation for
 * the shortlist note, never an automatic drop (dedube keeps first-seen).
 */
export function findRepostGroups<T extends { company: string; title: string; location: string | null; url: string }>(
  postings: readonly T[],
): { key: string; urls: string[]; postings: T[] }[] {
  const groups = new Map<string, T[]>();
  for (const p of postings) {
    const key = [p.company, p.title, p.location ?? ""]
      .map((s) => s.trim().toLowerCase().replace(/\s+/g, " "))
      .join("|");
    const list = groups.get(key) ?? [];
    list.push(p);
    groups.set(key, list);
  }
  return [...groups.entries()]
    .filter(([, list]) => new Set(list.map((p) => p.url)).size > 1)
    .map(([key, list]) => ({ key, urls: [...new Set(list.map((p) => p.url))], postings: list }));
}
