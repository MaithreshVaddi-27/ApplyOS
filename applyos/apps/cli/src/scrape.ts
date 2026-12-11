// Origin: clean-room 2026-10-07, own fan-in design. Author: OpenCode agent.
import {
  mergePools,
  interleave,
  collapseReqSpread,
  robotsAllows,
  applyStageFilters,
  type JobPosting,
  type SearchMeta,
  type CandidateStage,
} from "@applyos/core";
import { runCompanySearch } from "@applyos/company-scraper/search";
import { searchRemoteOk } from "@applyos/portals/remoteok";
import { searchRemotive } from "@applyos/portals/remotive";
import { searchWwr } from "@applyos/portals/weworkremotely";
import { searchUnstop } from "@applyos/portals/unstop";
import { searchFreehire } from "@applyos/portals/freehire";
import { searchArbeitnow } from "@applyos/portals/arbeitnow";

export interface UnifiedSearchOptions {
  query?: string;
  location?: string;
  stage?: CandidateStage;
  type?: "jobs" | "internships" | "all";
  jobage?: number;
  limit?: number;
  maxPages?: number;
}

/**
 * Stage-aware client filters live in `@applyos/core` (shared with
 * company-search). Re-exported here so existing import sites keep working.
 */
export { applyStageFilters } from "@applyos/core";

type PoolOutcome = { rows: JobPosting[]; truncated: boolean; portal: string; error?: string };

/**
 * Portals that exist only as standalone `.agents/skills/*-search` CLIs — no
 * provider-SDK implementation, so the engine cannot fan out to them (audit
 * 0.2). Engine runs name them as skipped instead of silently dropping them;
 * the spec `/scrape` workflow runs their CLIs directly.
 */
export const CLI_ONLY_PORTALS = ["linkedin", "naukri", "internshala", "cutshort", "wellfound", "wayup"] as const;

/** First URL each aggregator hits — robots-gated like company boards. */
export const portalSeedUrls: Record<string, string> = {
  remoteok: "https://remoteok.com/api",
  remotive: "https://remotive.com/api/remote-jobs",
  weworkremotely: "https://weworkremotely.com/categories/remote-programming-jobs.rss",
  unstop: "https://unstop.com/api/public/opportunity/search-result",
  freehire: "https://freehire.me/api/v1/agent/jobs/search",
  arbeitnow: "https://www.arbeitnow.com/api/job-board-api",
};

async function safeRun(portal: string, fn: () => Promise<{ rows: JobPosting[]; truncated: boolean }>): Promise<PoolOutcome> {
  try {
    const r = await fn();
    return { ...r, portal };
  } catch (e) {
    // Per-source isolation: one dead source never aborts the run.
    return { rows: [], truncated: false, portal, error: e instanceof Error ? e.message : String(e) };
  }
}

/**
 * Aggregator fetches hit documented public JSON/RSS endpoints, but those
 * paths are still crawlable site paths — so the robots gate applies exactly
 * as it does for company boards. A disallow skips the source loudly.
 */
export async function gatedPortalRun(
  portal: string,
  fn: () => Promise<{ rows: JobPosting[]; truncated: boolean }>,
): Promise<PoolOutcome> {
  const seed = portalSeedUrls[portal];
  if (seed) {
    const gate = await robotsAllows(seed);
    if (!gate.allowed) {
      // "disallow" and "could not read the policy" are different notes: the
      // first is the site's decision, the second is ours to retry later.
      const what = gate.reason.startsWith("robots-disallow") ? "robots disallow" : "robots unconfirmed";
      return { rows: [], truncated: false, portal, error: `${what} (${gate.reason})` };
    }
  }
  return safeRun(portal, fn);
}

/**
 * Round-robin interleave (moved to `@applyos/core` so company search shares
 * the same fair-slice semantics). Re-exported here so existing import sites
 * keep working.
 */
export { interleave } from "@applyos/core";

/**
 * Fan out across company boards + aggregator portals, then merge, dedupe,
 * filter by stage, and page. Portals run concurrently (distinct hosts);
 * company boards keep their sequential polite pacing internally.
 */
export async function runUnifiedSearch(o: UnifiedSearchOptions): Promise<{ results: JobPosting[]; meta: SearchMeta }> {
  const started = Date.now();
  const query = (o.query ?? "").trim();
  const limit = o.limit ?? 20;
  // Over-fetch per source so the merged pool has breadth before the final
  // slice — otherwise the first pool in merge order starves the rest.
  const fetchCap = limit === 0 ? 50 : Math.min(200, Math.max(limit * 3, 30));

  const [company, remoteok, remotive, wwr, unstop, freehire, arbeitnow] = await Promise.all([
    safeRun("company-boards", () =>
      runCompanySearch({
        query,
        location: o.location,
        stage: o.stage,
        type: o.type,
        jobage: 0, // age filtering happens once, globally, below
        limit: fetchCap,
        maxPages: o.maxPages,
      }).then((r) => ({ rows: r.results, truncated: r.meta.truncated, boardNotes: r.meta.notes })),
    ),
    gatedPortalRun("remoteok", () => searchRemoteOk(query, fetchCap)),
    gatedPortalRun("remotive", () => searchRemotive(query, fetchCap)),
    gatedPortalRun("weworkremotely", () => searchWwr(query, fetchCap)),
    gatedPortalRun("unstop", () => searchUnstop(query, fetchCap)),
    gatedPortalRun("freehire", () => searchFreehire(query, fetchCap)),
    gatedPortalRun("arbeitnow", () => searchArbeitnow(query, fetchCap)),
  ]);

  const notes: SearchMeta["notes"] = [];
  // Keep per-board company notes visible, not just the aggregate.
  const boardNotes = (company as PoolOutcome & { boardNotes?: SearchMeta["notes"] }).boardNotes;
  if (boardNotes && boardNotes.length) notes.push(...boardNotes);
  else {
    notes.push({
      portal: "company-boards",
      ok: !company.error,
      truncated: company.truncated,
      ...(company.error ? { error: company.error } : {}),
    });
  }
  const outcomes = [remoteok, remotive, wwr, unstop, freehire, arbeitnow];
  for (const p of outcomes) {
    notes.push({ portal: p.portal, ok: !p.error, truncated: p.truncated, ...(p.error ? { error: p.error } : {}) });
  }
  for (const portal of CLI_ONLY_PORTALS) {
    notes.push({
      portal,
      ok: false,
      error: `skipped (engine): standalone CLI only — bun run .agents/skills/${portal}-search/cli/src/cli.ts search`,
    });
  }

  const { merged } = mergePools(interleave([company.rows, remoteok.rows, remotive.rows, wwr.rows, unstop.rows, freehire.rows, arbeitnow.rows]));
  const { rows: collapsed } = collapseReqSpread(merged);
  const filtered = applyStageFilters(collapsed, o);
  const sliced = limit === 0 ? filtered : filtered.slice(0, limit);
  return {
    results: sliced,
    meta: { total: filtered.length, truncated: filtered.length > sliced.length, notes, elapsedMs: Date.now() - started },
  };
}
