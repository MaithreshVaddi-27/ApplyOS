// Origin: clean-room 2026-10-07, own apply flow. Author: OpenCode agent.
import type { JobPosting } from "@applyos/core";
import { runGates, scorePosting, type Candidate, type JudgmentInput } from "@applyos/matching";
import {
  buildPack, defaultProfile, loadProfileFile, parseAnswerCandidates,
  type AnswerCandidate, type Profile, type ApplicationPack,
} from "@applyos/docgen";
import { detectBoard } from "@applyos/company-scraper/detect";
import { detailGreenhouse } from "@applyos/company-scraper/connectors/greenhouse";
import { detailLever } from "@applyos/company-scraper/connectors/lever";
import { detailSmartRecruiters } from "@applyos/company-scraper/connectors/smartrecruiters";
import { detailAmazon } from "@applyos/company-scraper/connectors/amazon";
import { detailWorkday } from "@applyos/company-scraper/connectors/workday";
import { detailAshby } from "@applyos/company-scraper/connectors/ashby";
import { detailDarwinbox } from "@applyos/company-scraper/connectors/darwinbox";
import { detailKeka } from "@applyos/company-scraper/connectors/keka";
import { loadRegistry } from "@applyos/company-scraper/registry";

export interface ApplyOptions {
  ref: string;
  profilePath?: string;
  description?: string;
  judgment?: JudgmentInput;
  /** Batch form (ADR-0012): resolved posting URL → judgment. */
  judgmentByUrl?: Record<string, JudgmentInput>;
  /** Phase 1.1 form-question candidates; verified against the profile corpus. */
  answers?: AnswerCandidate[];
  /** Q-C cover-letter mode. Default OFF; emitted only from traced bullets. */
  cover?: boolean;
  skills?: string[];
  locations?: string[];
  stage?: Candidate["stage"];
  maxAge?: number;
  /** Batch/stipend/ctc floors. Without these the batch, stipend and ctc gates
   *  cannot fire at all — supply them (or put them in the profile) or those
   *  three of the nine gates are inert. */
  gradYear?: number;
  stipendFloor?: number;
  ctcFloor?: number;
}

export interface ApplyOutcome {
  pack: ApplicationPack;
  gated: ReturnType<typeof runGates>["gates"];
}

export interface BatchEntry {
  ref: string;
  description?: string;
  /** Phase 1.1 form-question candidates for this entry (validated loudly). */
  answers?: AnswerCandidate[];
  /** Q-C cover mode for this entry. Default OFF. */
  cover?: boolean;
}

export interface BatchSharedOptions {
  profilePath?: string;
  /** Per-posting judgment keyed by resolved posting URL (ADR-0012). */
  judgmentByUrl?: Record<string, JudgmentInput>;
  skills?: string[];
  locations?: string[];
  stage?: Candidate["stage"];
  maxAge?: number;
  gradYear?: number;
  stipendFloor?: number;
  ctcFloor?: number;
}

export type BatchItemOutcome =
  | { ref: string; ok: true; pack: ApplicationPack; gated: ReturnType<typeof runGates>["gates"]; elapsedMs: number }
  | { ref: string; ok: false; error: string; code: string; elapsedMs: number };

export interface BatchOutcome {
  items: BatchItemOutcome[];
  built: number;
  failed: number;
  elapsedMs: number;
}

/**
 * Map an apply failure's message to a registered error code.
 *
 * The profile reader prefixes its errors deliberately; a caller that flattened
 * every failure into `apply-failed` would hide the one distinction an agent can
 * act on (fix the path vs. fix the file vs. retry the fetch).
 */
export function applyErrorCode(message: string): string {
  return /^profile not found/.test(message)
    ? "profile-not-found"
    : /^profile invalid/.test(message)
      ? "profile-invalid"
      : /^answers(\[|$)/.test(message)
        ? "answers-file"
        : "apply-failed";
}

/**
 * Batch packs for S17: one pack per entry, sequential in file order.
 * Sequential (never Promise.all): board-URL entries fetch live ATS pages,
 * and fan-out against employer boards would break the politeness budget.
 * Per-item isolation mirrors the scrape contract — one dead entry never
 * aborts the batch; its failure is a row, not an exception.
 */
export async function runApplyBatch(o: BatchSharedOptions & { entries: BatchEntry[] }): Promise<BatchOutcome> {
  if (!Array.isArray(o.entries) || o.entries.length === 0) {
    throw new Error("batch is empty: --batch <file.json> must hold a non-empty array of {ref, description?}");
  }
  const started = Date.now();
  const items: BatchItemOutcome[] = [];
  for (const [index, entry] of o.entries.entries()) {
    // Row isolation: a schema-invalid entry is an error row, never an abort —
    // one bad item must not kill the in-order packs around it.
    if (!entry || typeof entry.ref !== "string" || !entry.ref.trim()) {
      items.push({
        ref: typeof (entry as BatchEntry | undefined)?.ref === "string"
          ? (entry as BatchEntry).ref
          : `entry#${index}`,
        ok: false,
        error: "batch entry is missing its ref: every entry needs {ref, description?}",
        code: "batch-file",
        elapsedMs: 0,
      });
      continue;
    }
    const itemStarted = Date.now();
    try {
      const { pack, gated } = await runApply({
        ref: entry.ref,
        profilePath: o.profilePath,
        description: entry.description,
        answers: entry.answers ? parseAnswerCandidates(entry.answers) : undefined,
        cover: entry.cover === true,
        judgmentByUrl: o.judgmentByUrl,
        judgment: entry.ref.startsWith("http") ? o.judgmentByUrl?.[entry.ref] : undefined,
        skills: o.skills,
        locations: o.locations,
        stage: o.stage,
        maxAge: o.maxAge,
        gradYear: o.gradYear,
        stipendFloor: o.stipendFloor,
        ctcFloor: o.ctcFloor,
      });
      items.push({ ref: entry.ref, ok: true, pack, gated, elapsedMs: Date.now() - itemStarted });
    } catch (e) {
      const message = e instanceof Error ? e.message : String(e);
      items.push({ ref: entry.ref, ok: false, error: message, code: applyErrorCode(message), elapsedMs: Date.now() - itemStarted });
    }
  }
  return {
    items,
    built: items.filter((i) => i.ok).length,
    failed: items.filter((i) => !i.ok).length,
    elapsedMs: Date.now() - started,
  };
}

/**
 * Phase 6: the engine uses the shared profile reader. The error prefixes
 * `profile not found:` and `profile invalid:` are preserved exactly — cli.ts
 * maps them to error codes, and a change there would break a caller.
 */
function loadProfile(path: string | undefined): Profile {
  return path ? loadProfileFile(path).profile : defaultProfile();
}

async function resolvePosting(ref: string, fallbackDescription: string): Promise<{ posting: JobPosting; description: string }> {
  const detected = detectBoard(ref);
  if (detected.board === "greenhouse") {
    const slug = detected.slug ?? "";
    const id = ref.match(/(\d+)(?!.*\d)/)?.[1] ?? ref;
    const d = await detailGreenhouse(slug, id);
    return { posting: d, description: d.description };
  }
  if (detected.board === "amazon") {
    const id = ref.match(/(\d{5,})/)?.[1] ?? ref;
    const d = await detailAmazon(id);
    return { posting: d, description: d.description };
  }
  if (detected.board === "lever") {
    const slug = detected.slug ?? "";
    const id = ref.split("/").filter(Boolean).pop() ?? ref;
    const company = loadRegistry().find((e) => e.slug.toLowerCase() === slug.toLowerCase())?.company ?? slug;
    const d = await detailLever(slug, id, company);
    return { posting: d, description: d.description };
  }
  if (detected.board === "smartrecruiters") {
    const slug = ref.match(/smartrecruiters\.com\/([^/]+)/i)?.[1] ?? "";
    const id = ref.match(/([0-9a-f-]{8,})/i)?.[1] ?? ref.split("/").filter(Boolean).pop() ?? ref;
    const company = loadRegistry().find((e) => e.slug.toLowerCase() === slug.toLowerCase())?.company ?? slug;
    const d = await detailSmartRecruiters(company || slug, slug, id);
    return { posting: d, description: d.description };
  }
  if (detected.board === "workday") {
    // Slug packs tenant/site/instance (detectBoard workday branch).
    const [tenant = "", site = "", instance = "3"] = (detected.slug ?? "").split("/");
    if (!tenant || !site) throw new Error(`cannot resolve workday posting: no tenant/site in ${ref}`);
    const company = loadRegistry().find(
      (e) => e.board === "workday" && e.slug.toLowerCase().startsWith(`${tenant.toLowerCase()}/`),
    )?.company ?? tenant;
    const d = await detailWorkday(company, { tenant, site, instance: `wd${instance}` }, ref);
    return { posting: d, description: d.description };
  }
  if (detected.board === "ashby") {
    const slug = detected.slug ?? "";
    const id = ref.split("/").filter(Boolean).pop() ?? ref;
    const d = await detailAshby(slug, id, slug);
    return { posting: d, description: d.description };
  }
  if (detected.board === "darwinbox") {
    const slug = detected.slug ?? "";
    const u = new URL(ref);
    const id = u.searchParams.get("job_id") ?? u.searchParams.get("id") ?? (ref.split("/").filter(Boolean).pop() ?? ref);
    const host = u.hostname.endsWith(".com") ? "darwinbox.com" : "darwinbox.in";
    const d = await detailDarwinbox(slug, id, slug, host);
    return { posting: d, description: d.description };
  }
  if (detected.board === "keka") {
    const slug = detected.slug ?? "";
    const id = ref.split("/").filter(Boolean).pop() ?? ref;
    const d = await detailKeka(slug, id, slug);
    return { posting: d, description: d.description };
  }
  if (fallbackDescription) {
    // Derive a readable title from the URL slug when the ref is a URL, so the
    // pack does not present a truncated URL as the job title (which also
    // polluted the keyword-gap list with host tokens). Company is only
    // claimed when the slug literally carries an "-at-<company>" segment.
    let fbTitle = ref.slice(0, 80);
    let fbCompany = "Unknown";
    if (/^https?:\/\//i.test(ref)) {
      try {
        const seg = new URL(ref).pathname.split("/").filter(Boolean).pop() ?? "";
        const clean = seg.replace(/\d+$/, "").replace(/-+$/, "");
        const words = clean.split("-").filter(Boolean);
        if (words.length > 1) {
          fbTitle = words.map((w) => (w.length <= 2 ? w.toUpperCase() : w[0].toUpperCase() + w.slice(1))).join(" ").slice(0, 80);
          const at = words.lastIndexOf("at");
          if (at > 0 && at < words.length - 1) {
            const c = words.slice(at + 1).join(" ");
            fbCompany = c[0].toUpperCase() + c.slice(1);
          }
        }
      } catch { /* keep the raw ref as the title */ }
    }
    return {
      posting: {
        id: `pasted:${ref.slice(0, 40)}`, title: fbTitle, company: fbCompany,
        // A pasted posting states no location. `null` is the honest value and
        // the one locationGate reports on; the literal string "Unknown" would
        // be a fabricated location that reads like a real place.
        location: null, postedDate: null, url: ref, portal: "pasted", source: "fallback",
      },
      description: fallbackDescription,
    };
  }
  throw new Error(
    `cannot resolve posting: ${detected.hint}. Paste the description with --description <text> for boards without a detail connector.`,
  );
}

/** Full single-application flow: resolve → gate → score → tailored pack. */
export async function runApply(o: ApplyOptions): Promise<ApplyOutcome> {
  const profile = loadProfile(o.profilePath);
  const { posting, description } = await resolvePosting(o.ref, o.description ?? "");
  // Empty arrays mean "not given" (CLI flag parsing yields []), so the
  // profile remains the fallback instead of being silently overridden.
  // The numeric floors fall back to the profile for the same reason: the
  // batch/stipend/ctc gates read nothing else, and an unpopulated floor makes
  // those three gates silently pass everything.
  const candidate: Candidate = {
    stage: o.stage ?? profile.stage ?? "experienced",
    skills: o.skills?.length ? o.skills : profile.skills,
    locations: o.locations?.length ? o.locations : profile.location ? [profile.location] : [],
    gradYear: o.gradYear ?? profile.gradYear ?? profile.graduationYear,
    stipendFloor: o.stipendFloor ?? profile.stipendFloor ?? profile.salary?.stipendFloor,
    ctcFloor: o.ctcFloor ?? profile.ctcFloor ?? profile.salary?.ctcFloor,
  };
  const gated = runGates(posting, description, candidate, o.maxAge ?? 90);
  const scored = scorePosting(gated, candidate, o.judgment ?? o.judgmentByUrl?.[posting.url]);
  return { pack: buildPack(posting, description, scored, profile, o.answers, o.cover === true), gated: gated.gates };
}
