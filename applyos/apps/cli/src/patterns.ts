// Origin: Phase 1.4 (2026-12-10). `applyos patterns` — outcome-pattern
// report over the tracker, with per-gate verdicts joined by exact URL from
// workspace/seen_jobs.json when present. Read-only.
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { buildPatternReport, cliFail, loadTrackerFile, type SeenGateEntry } from "@applyos/core";
import { resolveTrackerPath } from "./tracker";

/** Extract exact-URL gate entries from seen_jobs.json; malformed entries are counted, never guessed at. */
export function seenGateEntries(seenPath: string): { entries: SeenGateEntry[]; skipped: number } {
  const doc = JSON.parse(readFileSync(seenPath, "utf8")) as { seen?: Record<string, unknown> } | Record<string, unknown>;
  const seen = (doc as { seen?: unknown }).seen ?? doc;
  const entries: SeenGateEntry[] = [];
  let skipped = 0;
  if (!seen || typeof seen !== "object" || Array.isArray(seen)) return { entries, skipped: 1 };
  for (const [key, value] of Object.entries(seen as Record<string, unknown>)) {
    if (!value || typeof value !== "object") { skipped++; continue; }
    const e = value as Record<string, unknown>;
    const url = typeof e.url === "string" && e.url ? e.url : key;
    const expl = e.explanation as Record<string, unknown> | undefined;
    const gatesRaw = expl?.gates;
    if (!Array.isArray(gatesRaw)) { skipped++; continue; }
    const gates = gatesRaw
      .filter((g) => g && typeof g === "object")
      .map((g) => g as Record<string, unknown>)
      .filter((g) => typeof g.gate === "string" && typeof g.verdict === "string")
      .map((g) => ({ gate: g.gate as string, verdict: g.verdict as string }));
    entries.push({ url, gates });
  }
  return { entries, skipped };
}

export function runPatterns(format: string): void {
  const trackerPath = resolveTrackerPath();
  if (!existsSync(trackerPath)) cliFail("tracker-not-found", `${trackerPath} not found — run /apply first`);
  const doc = loadTrackerFile(trackerPath);
  const rows = doc.rows.map((r) => ({ ...r.fields, status: r.status }));
  const seenPath = join(dirname(trackerPath), "seen_jobs.json");
  let report;
  try {
    report = existsSync(seenPath)
      ? buildPatternReport(rows, seenGateEntries(seenPath).entries)
      : buildPatternReport(rows);
  } catch (e) {
    cliFail("apply-failed", e instanceof Error ? e.message : String(e));
    return;
  }
  if (format === "json") {
    process.stdout.write(JSON.stringify(report, null, 2) + "\n");
    return;
  }
  const fmt = (label: string, groups: typeof report.byChannel) => {
    process.stdout.write(`\nBy ${label}:\n`);
    if (!groups.length) process.stdout.write("  (none)\n");
    for (const g of groups) {
      process.stdout.write(`  ${g.group}: n=${g.n} advanced=${g.advanced} rate=${g.rate === null ? "—" : g.rate}${g.small_n ? " (small n)" : ""}\n`);
    }
  };
  process.stdout.write(`Outcome patterns: ${report.rows} tracker row(s), ${report.submitted} submitted, ${report.advanced} advanced (interview/offer/hired).\n`);
  process.stdout.write(`Funnel: ${Object.entries(report.funnel).map(([s, n]) => `${s}=${n}`).join(" ")}\n`);
  fmt("channel", report.byChannel);
  fmt("portal (source host)", report.byPortal);
  fmt("sector", report.bySector);
  fmt("fit band", report.byFitBand);
  process.stdout.write("\nBy gate (joined by exact source URL):\n");
  if (!report.byGate) process.stdout.write("  (no seen_jobs.json — omitted rather than guessed)\n");
  else for (const g of report.byGate) {
    process.stdout.write(`  ${g.gate}: PASS ${g.pass.advanced}/${g.pass.n} · FLAG ${g.flag.advanced}/${g.flag.n} · FAIL ${g.fail.advanced}/${g.fail.n} advanced\n`);
  }
  for (const c of report.caveats) process.stdout.write(`note: ${c}\n`);
}
