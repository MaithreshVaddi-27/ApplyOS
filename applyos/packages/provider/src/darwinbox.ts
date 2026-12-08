// Origin: clean-room 2026-12-06, Darwinbox ATS provider for @applyos/provider.
//
// Darwinbox powers careers portals across Indian enterprises (`<tenant>.darwinbox.in`
// and `<tenant>.darwinbox.com`). Zero runtime dependencies; follows Provider<R>.
import { ProviderError } from "./errors.js";
import { providerFetch } from "./fetch.js";
import { asText, stripAtsHtml } from "./text.js";
import type { PostingDetail, Provider, ProviderRow, SearchPage, SearchRequest } from "./types.js";

/** One posting as Darwinbox's public careers endpoint states it. */
export interface RawDarwinboxPosting {
  id?: string | number;
  job_id?: string | number;
  _id?: string;
  title?: string;
  job_title?: string;
  location?: string | string[];
  city?: string;
  created_on?: string;
  published_on?: string;
  updated_at?: string;
  jd_url?: string;
  apply_url?: string;
  url?: string;
  job_description?: string;
  description?: string;
  department?: string;
  employment_type?: string;
  experience?: string;
}

/** One posting in the SDK's neutral shape. */
export interface DarwinboxRow extends ProviderRow {
  slug: string;
  department: string | null;
  employmentType: string | null;
}

export interface DarwinboxOptions {
  /** Subdomain tenant slug, e.g. "acme" for acme.darwinbox.in. */
  slug: string;
  company?: string;
  /** Optional host domain ("darwinbox.in" default, or "darwinbox.com"). */
  host?: string;
  fetchImpl?: typeof fetch;
}

function baseOrigin(slug: string, host = "darwinbox.in"): string {
  const cleanHost = host.replace(/^https?:\/\//i, "").replace(/\/+$/, "");
  if (cleanHost.startsWith(`${slug}.`)) return `https://${cleanHost}`;
  return `https://${encodeURIComponent(slug)}.${cleanHost}`;
}

/** Public listing endpoint for a Darwinbox careers tenant. */
export function darwinboxListUrl(slug: string, host = "darwinbox.in"): string {
  return `${baseOrigin(slug, host)}/ms/candidateapi/careers/jobs`;
}

/** Public detail endpoint for a single Darwinbox posting. */
export function darwinboxDetailUrl(slug: string, id: string, host = "darwinbox.in"): string {
  return `${baseOrigin(slug, host)}/ms/candidateapi/careers/job?job_id=${encodeURIComponent(id)}`;
}

/** ISO date YYYY-MM-DD from Darwinbox timestamps, or null. */
export function darwinboxDate(raw: string | null | undefined): string | null {
  if (!raw) return null;
  const s = String(raw).trim();
  const iso = s.match(/^(\d{4})-(\d{2})-(\d{2})/);
  if (iso) return `${iso[1]}-${iso[2]}-${iso[3]}`;
  const dmy = s.match(/^(\d{2})[/-](\d{2})[/-](\d{4})/);
  if (dmy) return `${dmy[3]}-${dmy[2]}-${dmy[1]}`;
  const t = Date.parse(s);
  return Number.isNaN(t) ? null : new Date(t).toISOString().slice(0, 10);
}

function normalizeLocation(raw: string | string[] | undefined, city?: string): string | null {
  if (Array.isArray(raw)) {
    const joined = raw.map((x) => asText(x).trim()).filter(Boolean).join(", ");
    return joined || null;
  }
  const primary = asText(raw).trim() || asText(city).trim();
  return primary || null;
}

function extractDescription(p: RawDarwinboxPosting): string | null {
  const raw = asText(p.job_description) || asText(p.description);
  const plain = stripAtsHtml(raw).trim();
  return plain ? plain.slice(0, 1200) : null;
}

/** Map one raw Darwinbox item into `DarwinboxRow`. Returns null if id is missing. */
export function mapDarwinboxJob(
  slug: string,
  p: RawDarwinboxPosting,
  host = "darwinbox.in",
): DarwinboxRow | null {
  if (!p) return null;
  const rawId = p.job_id ?? p.id ?? p._id;
  if (rawId === undefined || rawId === null || String(rawId).trim() === "") return null;
  const id = String(rawId).trim();
  const title = (asText(p.job_title) || asText(p.title) || "Untitled").trim();
  const fallbackUrl = `${baseOrigin(slug, host)}/ms/candidate/careers/a?job_id=${encodeURIComponent(id)}`;
  const url = (asText(p.apply_url) || asText(p.jd_url) || asText(p.url) || fallbackUrl).trim();
  return {
    id,
    title,
    company: null,
    location: normalizeLocation(p.location, p.city),
    date: darwinboxDate(p.published_on ?? p.created_on ?? p.updated_at),
    url,
    description: extractDescription(p),
    department: asText(p.department).trim() || null,
    employmentType: asText(p.employment_type).trim() || null,
    slug,
  };
}

/** Map a list of Darwinbox items. */
export function mapDarwinboxJobs(
  slug: string,
  postings: RawDarwinboxPosting[],
  host = "darwinbox.in",
): DarwinboxRow[] {
  return postings
    .map((p) => mapDarwinboxJob(slug, p, host))
    .filter((row): row is DarwinboxRow => row !== null);
}

/** Client-side filtering across title, location, department, and description. */
export function filterDarwinbox(rows: DarwinboxRow[], req: SearchRequest): DarwinboxRow[] {
  let out = rows;
  const q = req.query?.trim().toLowerCase();
  if (q) {
    out = out.filter((r) =>
      `${r.title} ${r.location ?? ""} ${r.department ?? ""} ${r.description ?? ""}`
        .toLowerCase()
        .includes(q),
    );
  }
  const loc = req.location?.trim().toLowerCase();
  if (loc) {
    out = out.filter((r) => (r.location ?? "").toLowerCase().includes(loc));
  }
  return out;
}

function unwrapJobs(payload: unknown): RawDarwinboxPosting[] {
  if (Array.isArray(payload)) return payload as RawDarwinboxPosting[];
  if (payload && typeof payload === "object") {
    const obj = payload as Record<string, unknown>;
    if (Array.isArray(obj.jobs)) return obj.jobs as RawDarwinboxPosting[];
    if (Array.isArray(obj.message)) return obj.message as RawDarwinboxPosting[];
    if (obj.data && typeof obj.data === "object") {
      const data = obj.data as Record<string, unknown>;
      if (Array.isArray(data.jobs)) return data.jobs as RawDarwinboxPosting[];
      if (Array.isArray(data.openings)) return data.openings as RawDarwinboxPosting[];
    }
    if (Array.isArray(obj.data)) return obj.data as RawDarwinboxPosting[];
  }
  throw new ProviderError("parse", "the Darwinbox listing did not carry a jobs array");
}

async function darwinboxFetchJson(url: string, fetchImpl?: typeof fetch): Promise<unknown> {
  let res;
  try {
    res = await providerFetch(url, { fetchImpl });
  } catch (e) {
    if (e instanceof ProviderError) throw e;
    throw new ProviderError(
      "network",
      `could not reach Darwinbox careers (${e instanceof Error ? e.message : String(e)})`,
      { cause: e },
    );
  }
  if (!res.ok) {
    throw new ProviderError("http", `Darwinbox answered HTTP ${res.status}`, {
      retryable: res.status === 429 || (res.status >= 500 && res.status <= 599),
    });
  }
  try {
    return await res.json();
  } catch (e) {
    throw new ProviderError("parse", "Darwinbox did not answer with JSON", { cause: e });
  }
}

/** Fetch public postings for one Darwinbox tenant. */
export async function fetchDarwinboxPostings(
  slug: string,
  host = "darwinbox.in",
  fetchImpl?: typeof fetch,
): Promise<RawDarwinboxPosting[]> {
  const payload = await darwinboxFetchJson(darwinboxListUrl(slug, host), fetchImpl);
  return unwrapJobs(payload);
}

/** Human-readable plain text body. */
export function darwinboxBody(p: RawDarwinboxPosting): string {
  const title = asText(p.job_title) || asText(p.title) || "Posting";
  const body = stripAtsHtml(asText(p.job_description) || asText(p.description)).trim();
  return `${title}\n\n${body || "(no description returned)"}`;
}

/** Create a Darwinbox ATS provider bound to one employer tenant. */
export function createDarwinboxProvider(options: DarwinboxOptions): Provider<DarwinboxRow> {
  const slug = options.slug;
  const host = options.host ?? "darwinbox.in";
  const company = (options.company ?? slug).trim();

  return {
    id: "darwinbox",
    version: "1.0.0",
    kind: "ats",
    displayName: `Darwinbox: ${company}`,
    seedUrls: [darwinboxListUrl(slug, host)],

    async search(req: SearchRequest): Promise<SearchPage<DarwinboxRow>> {
      const raw = await fetchDarwinboxPostings(slug, host, options.fetchImpl);
      const rows = filterDarwinbox(mapDarwinboxJobs(slug, raw, host), req);
      const limit = req.limit ?? 20;
      const page = Math.max(1, req.page ?? 1);
      const start = limit === 0 ? 0 : (page - 1) * limit;
      const sliced = limit === 0 ? rows : rows.slice(start, start + limit);
      return {
        rows: sliced.map((r) => ({ ...r, company })),
        total: rows.length,
        page,
        truncated: rows.length > start + sliced.length,
      };
    },

    async detail(ref: string): Promise<PostingDetail<DarwinboxRow>> {
      const raw = await fetchDarwinboxPostings(slug, host, options.fetchImpl);
      const match = raw.find((x) => String(x.job_id ?? x.id ?? x._id ?? "").trim() === ref);
      if (!match) {
        throw new ProviderError("not-found", `posting ${ref} not found on darwinbox board ${slug}`);
      }
      const row = mapDarwinboxJob(slug, match, host);
      if (!row) {
        throw new ProviderError("not-found", `posting ${ref} not found on darwinbox board ${slug}`);
      }
      const fullDesc = stripAtsHtml(asText(match.job_description) || asText(match.description)).trim();
      return {
        ...row,
        company,
        description: fullDesc || "(no description returned)",
      };
    },
  };
}
