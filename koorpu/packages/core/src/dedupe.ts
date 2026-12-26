// Origin: clean-room 2026-10-07, written from dedupe needs observed in audit. Author: OpenCode agent.
import type { JobPosting } from "./types";

/** Canonical key: normalized URL, else company|title|location. */
export function dedupeKey(p: Pick<JobPosting, "url" | "company" | "title" | "location">): string {
  const url = normalizeUrl(p.url);
  if (url) return url;
  return [p.company, p.title, p.location ?? ""].map((s) => s.trim().toLowerCase().replace(/\s+/g, " ")).join("|");
}

export function normalizeUrl(url: string): string {
  const u = (url ?? "").trim();
  if (!u) return "";
  try {
    const parsed = new URL(u);
    parsed.hash = "";
    // Drop common tracking params; keep the rest so distinct postings stay distinct.
    for (const k of ["utm_source", "utm_medium", "utm_campaign", "utm_term", "utm_content", "ref", "source"]) {
      parsed.searchParams.delete(k);
    }
    // Phase A (eval d-009): scheme is not identity — http and https URLs for
    // the same posting are one requisition. Strip it from the canonical key.
    return parsed.toString().replace(/\/$/, "").replace(/^https?:\/\//i, "");
  } catch {
    return u.toLowerCase().replace(/#.*$/, "").replace(/\/$/, "").replace(/^https?:\/\//, "");
  }
}

/** Merge several adapter pools, first-seen wins, key collisions counted. */
export function mergePools(pools: JobPosting[][]): { merged: JobPosting[]; duplicates: number } {
  const seen = new Map<string, JobPosting>();
  let duplicates = 0;
  for (const pool of pools) {
    for (const row of pool) {
      const key = dedupeKey(row);
      if (seen.has(key)) {
        duplicates++;
        continue;
      }
      seen.set(key, row);
    }
  }
  return { merged: [...seen.values()], duplicates };
}
/**
 * Round-robin interleave so the final slice draws from every source instead
 * of letting the first pool in merge order starve the rest.
 */
export function interleave(pools: JobPosting[][]): JobPosting[][] {
  const out: JobPosting[] = [];
  let i = 0;
  let progressed = true;
  while (progressed) {
    progressed = false;
    for (const pool of pools) {
      if (i < pool.length) {
        out.push(pool[i]);
        progressed = true;
      }
    }
    i++;
  }
  return [out];
}


/** Collapse same-requisition rows posted across cities into one row with a spread note. */
export function collapseReqSpread(rows: JobPosting[]): { rows: JobPosting[]; collapsed: number } {
  const groups = new Map<string, JobPosting[]>();
  for (const r of rows) {
    // Company is part of the key: numeric IDs collide across boards. Without a
    // readable id the URL is the identity — the same company and title is not
    // enough, because two openings can share a title and differ only by URL.
    const id = reqIdOf(r.url) ?? normalizeUrl(r.url);
    const req = `${r.company.toLowerCase()}|${id || r.title.toLowerCase()}`;
    const list = groups.get(req) ?? [];
    list.push(r);
    groups.set(req, list);
  }
  const out: JobPosting[] = [];
  let collapsed = 0;
  for (const list of groups.values()) {
    if (list.length === 1) {
      out.push(list[0]);
      continue;
    }
    // A missing location is not a city, and one city spelled "Bengaluru" and
    // "bengaluru" is still one city: count only distinct, non-blank locations.
    const cities: string[] = [];
    const seenCities = new Set<string>();
    for (const r of list) {
      const city = (r.location ?? "").trim();
      if (!city || seenCities.has(city.toLowerCase())) continue;
      seenCities.add(city.toLowerCase());
      cities.push(city);
    }
    // Duplicates that share one city get no spread note — "+0 cities: " is junk.
    // The note always hangs off a real city, so it never starts with a space.
    const location = cities.length > 1
      ? `${cities[0]} (+${cities.length - 1} cities: ${cities.slice(1).join(", ")})`
      : cities[0] ?? list[0].location;
    out.push({ ...list[0], location });
    collapsed += list.length - 1;
  }
  return { rows: out, collapsed };
}

const DATE_IN_SEGMENT = /\d{4}-\d{2}-\d{2}/;
const DATE_ONLY = /^(19|20)\d{2}(0[1-9]|1[0-2])(0[1-9]|[12]\d|3[01])$/;
/** An id token: hex only, at least eight characters, and at least one digit. */
const ID_TOKEN = /^[0-9a-f]{8,}$/;
const ID_GROUPS = /^[0-9a-f]+(?:-[0-9a-f]+)+$/;

/**
 * The requisition id in one path segment, or null. An id is a whole token, not
 * a hex-looking run inside a word: `.../facade-engineering` and
 * `.../facade-experience` both yield `facade-e`, and reading that as an id
 * merged two unrelated postings at the same company. Calendar dates keep their
 * own exclusion.
 */
function reqIdInSegment(segment: string): string | null {
  const seg = segment.toLowerCase();
  if (!seg || DATE_IN_SEGMENT.test(seg) || DATE_ONLY.test(seg)) return null;
  // A hyphenated id as the whole segment: `dead-beef-1234`, `abc-123-def`.
  if (ID_GROUPS.test(seg) && seg.replace(/-/g, "").length >= 8 && /\d/.test(seg)) return seg;
  for (const token of seg.split(/[-.]/)) {
    // An id embedded in a slug is still a whole token: `senior-engineer-9f8e7d6c5b4a`.
    if (ID_TOKEN.test(token) && /\d/.test(token) && !DATE_ONLY.test(token)) return token;
    // A bare digit run is an id wherever it sits: `SR12345678`.
    const digits = token.match(/\d{8,}/);
    if (digits && !DATE_ONLY.test(digits[0])) return digits[0];
  }
  return null;
}

function reqIdOf(url: string): string | null {
  let path: string;
  try {
    path = new URL(url).pathname;
  } catch {
    path = (url ?? "").split(/[?#]/)[0];
  }
  for (const seg of path.split("/")) {
    const id = reqIdInSegment(seg);
    if (id) return id;
  }
  return null;
}
