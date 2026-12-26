// Origin: clean-room 2026-10-07, own rank flow. Author: OpenCode agent.
import { checkLiveness, type JobPosting, type LivenessResult } from "@applyos/core";
import { runGates, scorePosting, type Candidate, type JudgmentInput, type ScoredPosting } from "@applyos/matching";
import { runUnifiedSearch } from "./scrape";

export interface RankOptions {
  query?: string;
  location?: string;
  stage?: Candidate["stage"];
  type?: "jobs" | "internships" | "all";
  jobage?: number;
  limit?: number;
  maxPages?: number;
  skills?: string[];
  locations?: string[];
  gradYear?: number;
  stipendFloor?: number;
  ctcFloor?: number;
  maxAge?: number;
  /** Per-posting judgment keyed by posting URL (ADR-0012). Absent ⇒ incomplete score, flagged. */
  judgmentByUrl?: Record<string, JudgmentInput>;
  /**
   * Zero-token liveness pre-check (Phase 1.3): closed postings are rejected
   * before scoring; could-not-tell proceeds with a note. Off by default —
   * it costs one bounded GET per posting.
   */
  liveness?: boolean;
  /** Injected liveness probe (tests stub this; default fetches politely). */
  livenessFn?: (url: string) => Promise<LivenessResult>;
  /** Injected pool source (tests stub this; default fans out live). */
  searchFn?: (o: RankOptions) => Promise<{ results: JobPosting[] }>;
}

export interface RankedShortlist {
  ranked: (ScoredPosting & { gates: ReturnType<typeof runGates>["gates"] })[];
  rejected: { posting: JobPosting; reasons: string[] }[];
  elapsedMs: number;
}

/**
 * Batch-score a search pool: deterministic gates first (FAILs collected
 * with reasons, never silently dropped), deep scoring on survivors only.
 *
 * The search pass carries no description text, so only the stale and location
 * gates can decide a rejection here — language/batch/stipend/ctc/bond report
 * "not evaluated". Passing the floors down is still worth it: they are what
 * `apply` (which does have the text) uses, and the flags are shared.
 */
export async function runRank(o: RankOptions): Promise<RankedShortlist> {
  const started = Date.now();
  const candidate: Candidate = {
    stage: o.stage ?? "experienced",
    skills: o.skills ?? [],
    locations: o.locations ?? (o.location ? [o.location] : []),
    gradYear: o.gradYear,
    stipendFloor: o.stipendFloor,
    ctcFloor: o.ctcFloor,
  };
  const maxAge = o.maxAge ?? 30;
  const search = o.searchFn ?? ((opts: RankOptions) =>
    runUnifiedSearch({
      query: opts.query,
      location: opts.location,
      stage: opts.stage,
      type: opts.type,
      jobage: opts.jobage,
      limit: opts.limit,
      maxPages: opts.maxPages,
    }));
  const { results } = await search(o);

  const ranked: RankedShortlist["ranked"] = [];
  const rejected: RankedShortlist["rejected"] = [];
  for (const posting of results) {
    let liveNote: string | undefined;
    if (o.liveness) {
      const live = await (o.livenessFn ?? checkLiveness)(posting.url);
      if (live.status === "closed") {
        rejected.push({ posting, reasons: [`liveness: closed (${live.reason})`] });
        continue;
      }
      if (live.status === "could-not-tell") liveNote = `liveness could-not-tell: ${live.reason}`;
    }
    const gated = runGates(posting, "", candidate, maxAge);
    if (!gated.pass) {
      rejected.push({
        posting,
        reasons: gated.gates.filter((g) => g.verdict === "FAIL").map((g) => `${g.gate}: ${g.note}`),
      });
      continue;
    }
    const scored = scorePosting(gated, candidate, o.judgmentByUrl?.[posting.url]);
    if (liveNote) scored.explanation.notes.push(liveNote);
    ranked.push({ ...scored, gates: gated.gates });
  }
  ranked.sort((a, b) => b.score - a.score);
  return { ranked, rejected, elapsedMs: Date.now() - started };
}
