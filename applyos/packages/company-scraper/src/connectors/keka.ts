// Origin: clean-room 2026-12-06, thin Keka Hire connector wrapper over @applyos/provider.
import { isoDateOnly, type JobPosting } from "@applyos/core";
import { createKekaProvider, type KekaRow } from "@applyos/provider";

function toJobPosting(company: string, row: KekaRow): JobPosting {
  return {
    id: `keka:${row.slug}:${row.id}`,
    title: row.title,
    company,
    location: row.location,
    postedDate: isoDateOnly(row.date ?? ""),
    url: row.url,
    portal: "keka",
    source: "adapter" as const,
  };
}

export async function searchKeka(
  company: string,
  slug: string,
  query: string,
  limit: number,
): Promise<{ rows: JobPosting[]; truncated: boolean }> {
  const provider = createKekaProvider({ company, slug });
  const page = await provider.search({ query, limit });
  return { rows: page.rows.map((r) => toJobPosting(company, r)), truncated: page.truncated };
}

export async function detailKeka(
  slug: string,
  id: string,
  company: string = slug,
): Promise<JobPosting & { description: string }> {
  const provider = createKekaProvider({ slug, company });
  const detail = await provider.detail(id);
  return {
    ...toJobPosting(company, detail),
    description: (detail.description ?? "").slice(0, 4000),
  };
}
