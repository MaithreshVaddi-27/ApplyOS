// Origin: clean-room 2026-11-26, Phase 7 of docs/PROJECT_BLUEPRINT.md. Author: OpenCode agent.
//
// `applyos tracker` — the thin CLI over the shared tracker contract.
// list is read-only; set is idempotent and never prompts (the agent asks the
// human); migrate is dry-run by default.
import { existsSync } from "node:fs";
import {
  cliArg, cliFail,
  loadTrackerFile, migrateTracker, resolvePaths, TRACKER_SIDECAR, writeFileAtomic, writeTracker, writeTrackerFile,
} from "@applyos/core";

export function resolveTrackerPath(): string {
  const scope = process.argv.includes("--global") ? "global" : process.argv.includes("--project") ? "project" : "auto";
  if (scope === "auto" && existsSync("workspace/job_search_tracker.csv")) {
    return "workspace/job_search_tracker.csv";
  }
  return resolvePaths({ scope, moduleDir: import.meta.dir }).trackerPath;
}

const TRACKER = "workspace/job_search_tracker.csv";

export function runTrackerList(format: string, status?: string): void {
  const trackerFile = resolveTrackerPath();
  const doc = loadTrackerFile(trackerFile);
  const rows: Array<Record<string, string>> = doc.rows
    .filter((r) => !status || r.status === status)
    .map((r) => ({ ...r.fields, status: r.status }));
  if (format === "json") {
    process.stdout.write(JSON.stringify({ version: doc.version, rows }, null, 2) + "\n");
    return;
  }
  if (!rows.length) {
    process.stdout.write("No matching applications.\n");
    return;
  }
  const pad = (s: string, w: number): string => s.length > w ? s.slice(0, w - 1) + "…" : s.padEnd(w);
  const header = `${pad("DATE", 12)} ${pad("COMPANY", 20)} ${pad("ROLE", 26)} ${pad("STATUS", 16)}`;
  process.stdout.write(header + "\n" + "-".repeat(header.length) + "\n");
  for (const r of rows) {
    process.stdout.write(`${pad(r.date, 12)} ${pad(r.company, 20)} ${pad(r.role, 26)} ${pad(r.status, 16)}\n`);
  }
}

export function runTrackerSet(company: string, role: string): void {
  const trackerFile = resolveTrackerPath();
  if (!existsSync(trackerFile)) cliFail("tracker-not-found", `${trackerFile} not found — run /apply first`);
  const doc = loadTrackerFile(trackerFile);
  const updated = writeTracker(doc, {
    company,
    role,
    status: cliArg("--status"),
    notes: cliArg("--notes"),
    date: cliArg("--date"),
  });
  writeTrackerFile(trackerFile, updated);
  process.stdout.write(`Updated ${company} / ${role}\n`);
}

export function runTrackerMigrate(): void {
  const trackerFile = resolveTrackerPath();
  const to = cliArg("--to");
  if (!to || !/^\d+$/.test(to)) cliFail("missing-arg", "tracker migrate --to N [--dry-run]");
  const dryRun = !process.argv.includes("--write");
  if (!existsSync(trackerFile)) cliFail("tracker-not-found", `${trackerFile} not found — run /apply first`);
  const doc = loadTrackerFile(trackerFile);
  const raw = doc.lines.join(doc.eol);
  const migrated = migrateTracker(doc.version, Number(to), raw);
  if (dryRun) {
    process.stdout.write(`Would migrate tracker ${doc.version} -> ${to} (dry-run; pass --write to apply)\n`);
    return;
  }
  writeTrackerFile(trackerFile, migrated);
  // The sidecar names the schema the CSV is now in. A truncated one fails the
  // next read loudly, so it gets the same atomic replacement as the CSV.
  writeFileAtomic(TRACKER_SIDECAR, `${to}\n`);
  process.stdout.write(`Migrated tracker ${doc.version} -> ${to}\n`);
}

export function isTrackerStatus(value: string): boolean {
  return loadTrackerFile(resolveTrackerPath()).rows.some((r) => r.status === value);
}
