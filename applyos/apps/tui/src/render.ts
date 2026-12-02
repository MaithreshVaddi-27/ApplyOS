// Origin: clean-room 2026-11-26, Phase 10 of docs/PROJECT_BLUEPRINT.md. Author: OpenCode agent.
//
// Pure TUI rendering over the Phase 10 snapshot. No framework, no ANSI state
// beyond a few colour codes, and — critically — no write path. The tracker has
// five writers already; a read-only view is the whole design.
//
// Everything printed here comes from a scraped posting or a hand-editable
// store, so it is untrusted: `safeText` strips ANSI/control sequences and
// collapses whitespace before a single character reaches the terminal. A job
// title must never be able to move the cursor, clear the screen, or forge a
// second line of output.
import type { Snapshot } from "@applyos/core";

/** One stored dimension row: a score, its weight, and the quote behind it. */
export interface StoredDimension {
  name: string;
  weight: number;
  raw: number;
  contribution: number;
  /** A quote from the posting, or null when the run supplied none. */
  evidence: string | null;
  status: "scored" | "unattributed" | "not evaluated";
}

export interface StoredGate {
  gate: string;
  verdict: string;
  note: string;
}

/** The persisted explanation of one score. */
export interface StoredExplanation {
  modelVersion: string;
  stage?: string;
  judgmentVersion?: string;
  dimensions: StoredDimension[];
  gates: StoredGate[];
  notes?: string[];
}

export interface ShortlistRow {
  id: string;
  title: string;
  company: string;
  score: number;
  band: string;
  gaps: string[];
  /** Read from the seen store; absent when the entry predates explanations. */
  explanation?: StoredExplanation;
  /** Why the entry was vetoed, from its stored gate verdicts and gates. */
  rejectionReasons?: string[];
}

export interface FitFilter {
  band?: string;
  gap?: string;
}

/**
 * Make untrusted text safe for one terminal line.
 *
 * ANSI escape sequences are removed rather than escaped (a terminal that
 * interprets them is the whole risk), C0/C1 controls become spaces, and runs
 * of whitespace collapse so a newline in a posting cannot forge a new row.
 */
export function safeText(value: unknown, max = 160): string {
  // Only a string is text. Coercing anything else would print "[object Object]"
  // (or a number's formatting) as if it came from the posting.
  if (typeof value !== "string") return "";
  const cleaned = value
    // CSI/SGR and the short two-byte escapes: what a terminal would execute.
    .replace(/\u001b\[[0-9;?]*[ -/]*[@-~]/g, "")
    .replace(/\u001b[@-_]/g, "")
    .replace(/[\u0000-\u001f\u007f-\u009f]/g, " ")
    .replace(/\s+/g, " ")
    .trim();
  return cleaned.length > max ? `${cleaned.slice(0, Math.max(0, max - 1))}…` : cleaned;
}

/** A finite number, or a dash. Stored data may be anything. */
function num(value: unknown): string {
  return typeof value === "number" && Number.isFinite(value) ? value.toFixed(2) : "—";
}

/** Group the tracker by status, using the counts from the shared schema. */
export function renderPipeline(snapshot: Snapshot): string[] {
  const lines: string[] = ["PIPELINE", "======== ", ""];
  const groups = new Map<string, number>();
  for (const row of snapshot.tracker.rows) {
    const status = safeText(row.status) || "unknown";
    groups.set(status, (groups.get(status) ?? 0) + 1);
  }
  for (const status of [...groups.keys()].sort()) {
    lines.push(`  ${status.padEnd(18)} ${groups.get(status)}`);
  }
  if (!groups.size) lines.push("  (no applications yet)");
  lines.push("", `${snapshot.tracker.rows.length} row(s) · tracker v${snapshot.tracker.version}`);
  return lines;
}

export function renderShortlist(rows: ShortlistRow[], filter: FitFilter = {}): string[] {
  const selected = rows.filter((r) => {
    if (filter.band && r.band.toLowerCase() !== filter.band.toLowerCase()) return false;
    if (filter.gap && !r.gaps.some((g) => g.toLowerCase().includes(filter.gap!.toLowerCase()))) return false;
    return true;
  });
  const lines = ["SHORTLIST", "=========", ""];
  const head = `  ${"SCORE".padEnd(6)} ${"BAND".padEnd(14)} ${"TITLE / COMPANY".padEnd(36)} GAPS`;
  lines.push(head, "  " + "-".repeat(head.length));
  for (const row of selected) {
    const band = safeText(row.band, 14);
    const label = `${safeText(row.title, 60)} — ${safeText(row.company, 40)}`;
    const gaps = row.gaps.slice(0, 2).map((g) => safeText(g, 40)).join("; ");
    lines.push(
      `  ${String(row.score).padEnd(6)} ${band.padEnd(14)} ${label.slice(0, 36).padEnd(36)} ${gaps}`,
    );
  }
  if (!selected.length) lines.push("  (no postings match this filter)");
  lines.push("", `${selected.length} of ${rows.length} shown`);
  return lines;
}

/** The line under a dimension: its quote, or why there is none. */
function evidenceLine(dimension: StoredDimension): string {
  const quote = dimension.evidence == null ? "" : safeText(dimension.evidence, 300);
  if (dimension.status === "not evaluated") {
    return "      not evaluated: no quoted evidence from the posting";
  }
  if (quote) return `      "${quote}"`;
  // A score that counted without a quote is recorded honestly. Inventing a
  // reason here is exactly the fabrication this view exists to prevent.
  return "      (no quoted evidence recorded for this dimension)";
}

/**
 * Posting detail: the stored explanation, gates and quoted evidence.
 *
 * `explanation` defaults to the row's own stored explanation, so the CLI path
 * cannot render a detail view that silently loses the evidence it just read.
 */
export function renderDetail(row: ShortlistRow, explanation: StoredExplanation | undefined = row.explanation): string[] {
  const lines = [
    safeText(row.title) || "(untitled)",
    safeText(row.company) || "(unknown company)",
    `${row.score} · ${safeText(row.band)}`,
    "",
  ];
  if (explanation) {
    if (explanation.stage) lines.push(`stage ${safeText(explanation.stage, 40)}`, "");
    lines.push("DIMENSIONS");
    for (const d of explanation.dimensions) {
      const mark = d.status === "scored" ? " " : "-";
      lines.push(
        `  ${mark} ${safeText(d.name, 12).padEnd(12)} raw ${num(d.raw)}  weight ${num(d.weight)}  contrib ${num(d.contribution)}`,
      );
      lines.push(evidenceLine(d));
    }
    if (!explanation.dimensions.length) lines.push("  (no dimension rows were recorded)");
    lines.push("", `GATES (${explanation.gates.length})`);
    for (const g of explanation.gates) {
      const note = g.note ? ` — ${safeText(g.note, 300)}` : "";
      lines.push(`  ${safeText(g.verdict, 5).padEnd(5)} ${safeText(g.gate, 20)}${note}`);
    }
    for (const note of explanation.notes ?? []) lines.push(`  note: ${safeText(note, 300)}`);
    lines.push("", `model ${safeText(explanation.modelVersion, 40)}`);
    if (explanation.judgmentVersion) lines.push(`judgment ${safeText(explanation.judgmentVersion, 40)}`);
  } else {
    lines.push("(no explanation recorded for this posting)", "Re-score it with `applyos rank` to store one.");
  }
  const reasons = row.rejectionReasons ?? [];
  if (reasons.length) {
    lines.push("", `REJECTED (${reasons.length})`);
    for (const reason of reasons) lines.push(`  - ${safeText(reason, 300)}`);
  }
  if (row.gaps.length) {
    lines.push("", "GAPS");
    for (const g of row.gaps) lines.push(`  - ${safeText(g, 300)}`);
  }
  return lines;
}

/** An empty state with the setup hint, not a crash. */
export function renderEmpty(): string[] {
  return [
    "No tracker found.",
    "",
    "Run /setup to create your profile, then /scrape and /rank to build a shortlist.",
    "This view is read-only: writes go through `applyos tracker set` or the specs.",
  ];
}
