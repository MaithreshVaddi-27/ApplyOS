// Origin: clean-room 2026-12-06, Keka Hire ATS provider for @applyos/provider.
//
// Keka powers mid-market tech & SaaS hiring portals in India (`<tenant>.keka.com/careers`).
// Zero runtime dependencies; follows Provider<R>.
import { ProviderError } from "./errors.js";
import { providerFetch } from "./fetch.js";
import { asText, stripAtsHtml } from "./text.js";
import type { PostingDetail, Provider, ProviderRow, SearchPage, SearchRequest } from "./types.js";

export interface RawKekaLocation {
  city?: string;
  state?: string;
  countryName?: string;
  locationName?: string;
  name?: string;
}

/** One posting as Keka Hire's public careers endpoint states it. */
export interface RawKekaPosting {
  id?: string;
  title?: string;
  jobTitle?: string;
  jobCode?: string;
  departmentName?: string;
  jobLocations?: RawKekaLocation[];
  location?: string;
  publishedDate?: string;
  createdDate?: string;
  jobDescription?: string;
  description?: string;
  applyUrl?: string;
  url?: string;
  slug?: string;
  experience?: string;
  minExperience?: number;
  maxExperience?: number;
  employmentType?: string;
  isRemote?: boolean;
}

/** One posting in the SDK's neutral shape. */
export interface KekaRow extends ProviderRow {
  slug: string;
  department: string | null;
  remote: boolean;
}

export interface KekaOptions {
  /** Keka tenant subdomain (e.g. "razorpay" or "acme" -> acme.keka.com). */
  slug: string;
  /** Optional embed key segment used in `/careers/api/embedjobs/active/<boardKey>`. */
  boardKey?: string;
  company?: string;
  fetchImpl?: typeof fetch;
}

/** Public Keka Hire job listing URL for one tenant. */
export function kekaListUrl(slug: string, boardKey?: string): string {
  const host = `https://${encodeURIComponent(slug)}.keka.com`;
  return boardKey
    ? `${host}/careers/api/embedjobs/active/${encodeURIComponent(boardKey)}`
    : `${host}/careers/api/jobs`;
}

/** Public detail URL for a single Keka Hire opening. */
export function kekaDetailUrl(slug: string, id: string): string {
  return `https://${encodeURIComponent(slug)}.keka.com/careers/jobdetails/${encodeURIComponent(id)}`;
}

/** ISO YYYY-MM-DD from Keka date strings, or null. */
export function kekaDate(raw: string | null | undefined): string | null {
  if (!raw) return null;
  const s = String(raw).trim();
  const iso = s.match(/^(\d{4})-(\d{2})-(\d{2})/);
  if (iso) return `${iso[1]}-${iso[2]}-${iso[3]}`;
  const t = Date.parse(s);
  return Number.isNaN(t) ? null : new Date(t).toISOString().slice(0, 10);
}

function formatKekaLocation(p: RawKekaPosting): string | null {
  if (Array.isArray(p.jobLocations) && p.jobLocations.length > 0) {
    const parts = p.jobLocations
      .map((l) => asText(l.locationName) || asText(l.city) || asText(l.name) || asText(l.countryName))
      .map((x) => x.trim())
      .filter(Boolean);
    if (parts.length > 0) return [...new Set(parts)].join(", ");
  }
  const direct = asText(p.location).trim();
  return direct || null;
}

/** Map one raw Keka posting to `KekaRow`. */
export function mapKekaJob(slug: string, p: RawKekaPosting): KekaRow | null {
  if (!p || !p.id) return null;
  const id = String(p.id).trim();
  if (!id) return null;
  const title = (asText(p.title) || asText(p.jobTitle) || "Untitled").trim();
  const desc = stripAtsHtml(asText(p.jobDescription) || asText(p.description)).trim();
  const url = (asText(p.applyUrl) || asText(p.url) || kekaDetailUrl(slug, id)).trim();
  return {
    id,
    title,
    company: null,
    location: formatKekaLocation(p),
    date: kekaDate(p.publishedDate ?? p.createdDate),
    url,
    description: desc ? desc.slice(0, 1200) : null,
    department: asText(p.departmentName).trim() || null,
    remote: p.isRemote === true,
    slug,
  };
}

/** Map an array of Keka postings. */
export function mapKekaJobs(slug: string, postings: RawKekaPosting[]): KekaRow[] {
  return postings
    .map((p) => mapKekaJob(slug, p))
    .filter((row): row is KekaRow => row !== null);
}

/** Client-side filtering across title, location, department, and body. */
export function filterKeka(rows: KekaRow[], req: SearchRequest): KekaRow[] {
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

function unwrapKekaPayload(payload: unknown): RawKekaPosting[] {
  if (Array.isArray(payload)) return payload as RawKekaPosting[];
  if (payload && typeof payload === "object") {
    const obj = payload as Record<string, unknown>;
    if (Array.isArray(obj.data)) return obj.data as RawKekaPosting[];
    if (Array.isArray(obj.jobs)) return obj.jobs as RawKekaPosting[];
  }
  throw new ProviderError("parse", "the Keka listing did not carry a jobs array");
}

/** Fetch public postings for one Keka Hire tenant. */
export async function fetchKekaPostings(
  slug: string,
  boardKey?: string,
  fetchImpl?: typeof fetch,
): Promise<RawKekaPosting[]> {
  let res;
  try {
    res = await providerFetch(kekaListUrl(slug, boardKey), { fetchImpl });
  } catch (e) {
    if (e instanceof ProviderError) throw e;
    throw new ProviderError(
      "network",
      `could not reach Keka careers (${e instanceof Error ? e.message : String(e)})`,
      { cause: e },
    );
  }
  if (!res.ok) {
    throw new ProviderError("http", `Keka answered HTTP ${res.status}`, {
      retryable: res.status === 429 || (res.status >= 500 && res.status <= 599),
    });
  }
  let payload: unknown;
  try {
    payload = await res.json();
  } catch (e) {
    throw new ProviderError("parse", "Keka did not answer with JSON", { cause: e });
  }
  return unwrapKekaPayload(payload);
}

/** Human-readable plain text body. */
export function kekaBody(p: RawKekaPosting): string {
  const title = asText(p.title) || asText(p.jobTitle) || "Posting";
  const body = stripAtsHtml(asText(p.jobDescription) || asText(p.description)).trim();
  return `${title}\n\n${body || "(no description returned)"}`;
}

/** Create a Keka Hire ATS provider bound to one employer tenant. */
export function createKekaProvider(options: KekaOptions): Provider<KekaRow> {
  const slug = options.slug;
  const company = (options.company ?? slug).trim();

  return {
    id: "keka",
    version: "1.0.0",
    kind: "ats",
    displayName: `Keka: ${company}`,
    seedUrls: [kekaListUrl(slug, options.boardKey)],

    async search(req: SearchRequest): Promise<SearchPage<KekaRow>> {
      const raw = await fetchKekaPostings(slug, options.boardKey, options.fetchImpl);
      const rows = filterKeka(mapKekaJobs(slug, raw), req);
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

    async detail(ref: string): Promise<PostingDetail<KekaRow>> {
      const raw = await fetchKekaPostings(slug, options.boardKey, options.fetchImpl);
      const match = raw.find((x) => String(x.id ?? "").trim() === ref);
      if (!match) {
        throw new ProviderError("not-found", `posting ${ref} not found on keka board ${slug}`);
      }
      const row = mapKekaJob(slug, match);
      if (!row) {
        throw new ProviderError("not-found", `posting ${ref} not found on keka board ${slug}`);
      }
      const fullDesc = stripAtsHtml(asText(match.jobDescription) || asText(match.description)).trim();
      return {
        ...row,
        company,
        description: fullDesc || "(no description returned)",
      };
    },
  };
}
