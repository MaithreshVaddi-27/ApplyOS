// Origin: clean-room 2026-12-06, thin Ashby connector wrapper over @applyos/provider.
import { isoDateOnly, type JobPosting } from "@applyos/core";
import { createAshbyProvider, type AshbyRow } from "@applyos/provider";

function toJobPosting(company: string, row: AshbyRow): JobPosting {
  return {
    id: `ashby:${row.slug}:${row.id}`,
    title: row.title,
    company,
    location: row.location,
    postedDate: isoDateOnly(row.date ?? ""),
    url: row.url,
    portal: "ashby",
    source: "adapter" as const,
  };
}

export async function searchAshby(
  company: string,
  slug: string,
  query: string,
  limit: number,
): Promise<{ rows: JobPosting[]; truncated: boolean }> {
  const provider = createAshbyProvider({ company, slug });
  const page = await provider.search({ query, limit });
  return { rows: page.rows.map((r) => toJobPosting(company, r)), truncated: page.truncated };
}

export async function detailAshby(
  slug: string,
  id: string,
  company: string = slug,
): Promise<JobPosting & { description: string }> {
  const provider = createAshbyProvider({ slug, company });
  const detail = await provider.detail(id);
  return {
    ...toJobPosting(company, detail),
    description: (detail.description ?? "").slice(0, 4000),
  };
}
