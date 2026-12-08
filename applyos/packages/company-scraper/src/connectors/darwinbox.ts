// Origin: clean-room 2026-12-06, thin Darwinbox connector wrapper over @applyos/provider.
import { isoDateOnly, type JobPosting } from "@applyos/core";
import { createDarwinboxProvider, type DarwinboxRow } from "@applyos/provider";

function toJobPosting(company: string, row: DarwinboxRow): JobPosting {
  return {
    id: `darwinbox:${row.slug}:${row.id}`,
    title: row.title,
    company,
    location: row.location,
    postedDate: isoDateOnly(row.date ?? ""),
    url: row.url,
    portal: "darwinbox",
    source: "adapter" as const,
  };
}

export async function searchDarwinbox(
  company: string,
  slug: string,
  query: string,
  limit: number,
): Promise<{ rows: JobPosting[]; truncated: boolean }> {
  const provider = createDarwinboxProvider({ company, slug });
  const page = await provider.search({ query, limit });
  return { rows: page.rows.map((r) => toJobPosting(company, r)), truncated: page.truncated };
}

export async function detailDarwinbox(
  slug: string,
  id: string,
  company: string = slug,
  host?: string,
): Promise<JobPosting & { description: string }> {
  const provider = createDarwinboxProvider({ slug, company, host });
  const detail = await provider.detail(id);
  return {
    ...toJobPosting(company, detail),
    description: (detail.description ?? "").slice(0, 4000),
  };
}
