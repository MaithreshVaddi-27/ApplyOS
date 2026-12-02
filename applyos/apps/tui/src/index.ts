// Origin: clean-room 2026-11-26, Phase 10. Author: OpenCode agent.
//
// The TUI entry point. Reads shared, read-only data and renders to stdout; it
// never writes. Views: pipeline, shortlist, detail.
//
// Two sources, because they answer two different questions:
//   - `pipeline` reads the tracker snapshot: what has been applied to.
//   - `shortlist`/`detail` read the ranked seen store: what /rank scored.
// The tracker carries no scores, and the seen store carries no application
// history, so neither can stand in for the other.
//
// `detail` shows the explanation /rank persisted: per-dimension scores with
// the quotes they came from, the gate verdicts, and the reasons an entry was
// vetoed. Every value is read from the store and shape-checked here; nothing
// is re-derived and nothing is invented, because a fabricated explanation is
// worse than no explanation.
import { buildSnapshot, readSeenStore } from "@applyos/core";
import {
  renderDetail,
  renderEmpty,
  renderPipeline,
  renderShortlist,
  type ShortlistRow,
  type StoredDimension,
  type StoredExplanation,
  type StoredGate,
} from "./render.js";

/** Where /rank writes its scores. */
export const DEFAULT_SEEN_PATH = "workspace/seen_jobs.json";

  /** Shortlist rows come from a scorer injected by the caller, never re-derived here. */
export type ScoreSource = (posting: Record<string, string>) => ShortlistRow | undefined;

  /** Centralised dimension-status constants so the run path is covered by the\   vocabulary gate and a typo must be registered, not scatter-inserted. */
export const UNATTRIBUTED = "unattributed" as const;
export const NOT_EVALUATED = "not evaluated" as const;

const DIMENSION_STATUSES = new Set(["scored", "unattributed", "not evaluated"]);

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function finite(value: unknown): number | undefined {
  return typeof value === "number" && Number.isFinite(value) ? value : undefined;
}

function strings(value: unknown): string[] | undefined {
  if (!Array.isArray(value)) return undefined;
  return value.filter((v): v is string => typeof v === "string");
}

/** One stored dimension, or undefined when the row is not usable. */
function readDimension(raw: unknown): StoredDimension | undefined {
  if (!isRecord(raw)) return undefined;
  const name = typeof raw.name === "string" ? raw.name : "";
  const weight = finite(raw.weight);
  const score = finite(raw.raw);
  const contribution = finite(raw.contribution);
  if (!name || weight === undefined || score === undefined || contribution === undefined) return undefined;
  const status = typeof raw.status === "string" && DIMENSION_STATUSES.has(raw.status)
    ? (raw.status as StoredDimension["status"])
    : score > 0 || weight > 0
      ? UNATTRIBUTED
      : "not evaluated";
  const evidence = typeof raw.evidence === "string" ? raw.evidence : null;
  return { name, weight, raw: score, contribution, evidence, status };
}

function readGate(raw: unknown): StoredGate | undefined {
  if (!isRecord(raw)) return undefined;
  if (typeof raw.gate !== "string" || typeof raw.verdict !== "string") return undefined;
  return {
    gate: raw.gate,
    verdict: raw.verdict,
    note: typeof raw.note === "string" ? raw.note : "",
  };
}

/**
 * The stored explanation, defensively parsed.
 *
 * The store is hand-editable and merge-prone, and an entry may predate the
 * explanation entirely. A malformed block is dropped rather than rendered as
 * something it is not.
 */
export function readExplanation(raw: unknown): StoredExplanation | undefined {
  if (!isRecord(raw)) return undefined;
  const dimensions = Array.isArray(raw.dimensions)
    ? raw.dimensions.map(readDimension).filter((d): d is StoredDimension => !!d)
    : [];
  const gates = Array.isArray(raw.gates)
    ? raw.gates.map(readGate).filter((g): g is StoredGate => !!g)
    : [];
  const modelVersion = typeof raw.modelVersion === "string" ? raw.modelVersion : "";
  if (!modelVersion && !dimensions.length && !gates.length) return undefined;
  const explanation: StoredExplanation = {
    modelVersion: modelVersion || "unknown",
    dimensions,
    gates,
  };
  if (typeof raw.stage === "string") explanation.stage = raw.stage;
  if (typeof raw.judgmentVersion === "string") explanation.judgmentVersion = raw.judgmentVersion;
  const notes = strings(raw.notes);
  if (notes?.length) explanation.notes = notes;
  return explanation;
}

/**
 * Why this entry was vetoed, from what the store actually recorded.
 *
 * A gate FAIL is the reason. The two veto fields are read only when no gate row
 * already covers them, so one blocker is not reported twice.
 */
export function rejectionReasons(entry: Record<string, unknown>, gates: StoredGate[]): string[] {
  const reasons: string[] = [];
  const failed = new Set<string>();
  for (const gate of gates) {
    if (gate.verdict !== "FAIL") continue;
    failed.add(gate.gate.toLowerCase());
    reasons.push(`${gate.gate} FAIL${gate.note ? ` — ${gate.note}` : ""}`);
  }
  if (entry.location_verdict === "FAIL" && !failed.has("location")) {
    const place = typeof entry.location === "string" ? ` (${entry.location})` : "";
    reasons.push(`location FAIL — outside the accepted locations${place}`);
  }
  if (entry.language_gate === "FAIL" && !failed.has("language")) {
    const note = typeof entry.language_note === "string" ? ` — ${entry.language_note}` : "";
    reasons.push(`language FAIL${note}`);
  }
  return reasons;
}

/**
 * The ranked postings, as shortlist rows.
 *
 * Only entries /rank actually scored are eligible: a `rank_score` without the
 * `ranked` status (or the reverse) is an entry mid-write or a hand edit, and
 * showing it would present a score no run stood behind.
 */
export function shortlistFromStore(path: string = DEFAULT_SEEN_PATH): ShortlistRow[] {
  const store = readSeenStore(path);
  const rows: ShortlistRow[] = [];
  for (const [key, entry] of Object.entries(store.seen ?? {})) {
    if (entry.status !== "ranked") continue;
    if (typeof entry.rank_score !== "number" || !Number.isFinite(entry.rank_score)) continue;
    const explanation = readExplanation(entry.explanation);
    rows.push({
      id: entry.url || key,
      title: entry.title || "(untitled)",
      company: entry.company || "(unknown company)",
      score: entry.rank_score,
      band: entry.rank_verdict || "",
      gaps: Array.isArray(entry.gaps) ? entry.gaps.map((g) => String(g)) : [],
      explanation,
      rejectionReasons: rejectionReasons(entry as Record<string, unknown>, explanation?.gates ?? []),
    });
  }
  // Highest score first, ties by title, so the same store always renders the
  // same list (the snapshot is deterministic; this view should be too).
  rows.sort((a, b) => b.score - a.score || a.title.localeCompare(b.title));
  return rows;
}

export function runTui(options: {
  view: "pipeline" | "shortlist" | "detail";
  band?: string;
  gap?: string;
  id?: string;
  scoreSource?: ScoreSource;
  trackerPath?: string;
  seenPath?: string;
}): string[] {
  if (options.view === "pipeline") {
    const snapshot = buildSnapshot(options.trackerPath);
    // Only the pipeline view depends on the tracker. Returning the setup hint
    // for every view hid a ranked shortlist behind a missing CSV.
    if (!snapshot.tracker.rows.length && snapshot.notes.length) return renderEmpty();
    return renderPipeline(snapshot);
  }

  let rows: ShortlistRow[];
  if (options.scoreSource) {
    rows = buildSnapshot(options.trackerPath).tracker.rows
      .map(options.scoreSource)
      .filter((r): r is ShortlistRow => !!r);
  } else {
    const seenPath = options.seenPath ?? DEFAULT_SEEN_PATH;
    try {
      rows = shortlistFromStore(seenPath);
    } catch (e) {
      // A corrupt or unreadable store is reported, never rendered as "no
      // matches" - the two failures need different fixes.
      return [`Cannot read ${seenPath}: ${e instanceof Error ? e.message : String(e)}`];
    }
    if (!rows.length) {
      return [
        `No ranked postings in ${seenPath}.`,
        "Run `applyos rank` to score the backlog, then re-run this view.",
      ];
    }
  }

  if (options.view === "shortlist") return renderShortlist(rows, { band: options.band, gap: options.gap });

  const target = rows.find((r) => r.id === options.id);
  return target
    ? renderDetail(target)
    : [`No posting with id ${options.id ?? "(none)"} among ${rows.length} ranked posting(s).`];
}

// Only run the CLI when this file is the entry point. Without the guard, any
// consumer importing the exported runTui() also parsed argv, printed a view and
// could exit(1) on its own arguments.
if (import.meta.main) {
  const view = (process.argv[2] as "pipeline" | "shortlist" | "detail") ?? "pipeline";
  if (!["pipeline", "shortlist", "detail"].includes(view)) {
    process.stderr.write("usage: applyos-tui pipeline|shortlist|detail [--band B] [--gap G] [--id ID]\n");
    process.exit(1);
  }
  const flag = (name: string): string | undefined => {
    const i = process.argv.indexOf(name);
    return i >= 0 ? process.argv[i + 1] : undefined;
  };
  for (const line of runTui({ view, band: flag("--band"), gap: flag("--gap"), id: flag("--id") })) {
    process.stdout.write(line + "\n");
  }
}
