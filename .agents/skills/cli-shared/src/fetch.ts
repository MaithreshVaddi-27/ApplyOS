// SSRF-gated fetch for portal CLIs: manual redirect following with per-hop
// public-URL validation (string stage). Mirrors the Rust engine gate
// (crates/core/src/security.rs) at the layer fetch() can enforce: scheme,
// private-hostname, and literal-IP/mapped-IPv6 classification. fetch()
// cannot pin DNS to the validated answer, so hostname rebinding between
// check and connect remains possible — first-hop origins here are fixed
// portal hosts, and every redirect hop is re-validated before connecting.
// Mirrored copies: applyos/packages/provider/src/fetch.ts,
// applyos/packages/core/src/fetch.ts (repo policy-mirroring pattern).

function isDisallowedIpv4(host: string): boolean | null {
  const parts = host.split(".");
  if (parts.length !== 4 || parts.some((p) => !/^\d+$/.test(p))) return null;
  const [a, b, c] = parts.map(Number);
  if ([a, b, c, parts[3] ? Number(parts[3]) : -1].some((n) => n > 255)) return null;
  const d = parts[3] ? Number(parts[3]) : -1;
  return (
    a === 127 || // loopback 127.0.0.0/8
    a === 10 || // private 10/8
    (a === 172 && b >= 16 && b <= 31) || // private 172.16/12
    (a === 192 && b === 168) || // private 192.168/16
    (a === 169 && b === 254) || // link-local (cloud metadata) 169.254/16
    a === 0 || // 0.0.0.0/8 "this network" (incl. unspecified)
    (a === 255 && b === 255 && c === 255 && d === 255) || // broadcast
    (a >= 224 && a <= 239) || // multicast 224/4
    (a === 100 && b >= 64 && b <= 127) || // CGNAT 100.64/10
    (a === 192 && b === 0 && c === 2) || // TEST-NET-1
    (a === 198 && (b === 18 || b === 19)) || // benchmarking 198.18/15
    (a === 198 && b === 51 && c === 100) || // TEST-NET-2
    (a === 203 && b === 0 && c === 113) // TEST-NET-3
  );
}

function isDisallowedIpv6(host: string): boolean | null {
  const h = host.toLowerCase();
  if (!h.includes(":")) return null;
  // v4-mapped / v4-compatible trailing dotted quad or hex pair.
  const dotted = h.match(/(\d+\.\d+\.\d+\.\d+)$/);
  if (dotted && (h.startsWith("::ffff:") || h.startsWith("::"))) {
    return isDisallowedIpv4(dotted[1]) ?? true;
  }
  const mapped = h.match(/^::ffff:([0-9a-f]{1,4}):([0-9a-f]{1,4})$/);
  if (mapped) {
    const hi = parseInt(mapped[1], 16);
    const lo = parseInt(mapped[2], 16);
    return isDisallowedIpv4(`${hi >> 8}.${hi & 255}.${lo >> 8}.${lo & 255}`) ?? true;
  }
  if (h === "::1" || h === "::") return true; // loopback / unspecified
  const first = parseInt(h.split(":")[0] || "0", 16);
  return (
    (first & 0xffc0) === 0xfe80 || // fe80::/10 link-local
    (first & 0xfe00) === 0xfc00 || // fc00::/7 unique-local
    first >= 0xff00 // multicast ff00::/8
  );
}

/** Validate a URL for outbound fetch: http(s) only, no private hosts/IPs. */
export function validatePublicUrl(raw: string): URL {
  let url: URL;
  try {
    url = new URL(raw);
  } catch {
    throw new Error(`blocked SSRF: invalid URL: ${raw}`);
  }
  if (url.protocol !== "http:" && url.protocol !== "https:") {
    throw new Error(`blocked SSRF: unsupported scheme ${url.protocol} in ${raw}`);
  }
  const host = url.hostname.replace(/^\[|\]$/g, "").toLowerCase();
  const trimmed = host.replace(/\.$/, "");
  if (
    trimmed === "localhost" ||
    trimmed.endsWith(".localhost") ||
    trimmed.endsWith(".local") ||
    trimmed.endsWith(".internal")
  ) {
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
const MAX_REDIRECTS = 5;

/**
 * Fetch with manually followed redirects: every hop is re-validated,
 * https→http downgrades are blocked, 301/302/303 downgrade to GET,
 * 307/308 preserve method+body, auth/cookie headers are stripped on
 * cross-host hops. `redirect: "manual"` is forced on the wire call.
 */
export async function gatedFetch(
  url: string,
  init: RequestInit = {},
  fetchImpl: typeof fetch = fetch,
): Promise<Response> {
  let current = validatePublicUrl(url);
  let method = (init.method ?? "GET").toUpperCase();
  let body = init.body ?? undefined;
  const baseHeaders = toHeaderRecord(init.headers);
  for (let hop = 0; hop <= MAX_REDIRECTS; hop++) {
    const headers = { ...baseHeaders };
    if (method === "GET" || method === "HEAD") {
      deleteHeader(headers, "content-type");
      deleteHeader(headers, "content-length");
    }
    const res = await fetchImpl(current, {
      ...init,
      method,
      body,
      headers,
      redirect: "manual",
    });
    if (!REDIRECT_STATUSES.has(res.status)) return res;
    const location = res.headers?.get?.("location");
    void res.body?.cancel?.()?.catch(() => {});
    if (!location) return res;
    if (hop >= MAX_REDIRECTS) throw new Error(`blocked SSRF: too many HTTP redirects for ${url}`);
    let next: URL;
    try {
      next = validatePublicUrl(new URL(location, current).toString());
    } catch (e) {
      throw new Error(`blocked SSRF redirect target: ${e instanceof Error ? e.message : String(e)}`);
    }
    if (current.protocol === "https:" && next.protocol === "http:") {
      throw new Error(`blocked SSRF redirect downgrade: https -> http for ${url}`);
    }
    if (next.host !== current.host) {
      deleteHeader(baseHeaders, "authorization");
      deleteHeader(baseHeaders, "cookie");
    }
    if (res.status !== 307 && res.status !== 308) {
      method = "GET";
      body = undefined;
    }
    current = next;
  }
  throw new Error(`blocked SSRF: too many HTTP redirects for ${url}`);
}
