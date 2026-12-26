// Origin: Phase 1.2 (2026-12-10). `applyos questions` — deterministic
// never-answered summary over workspace/question_memory.jsonl. Read-only.
import { dirname, join } from "node:path";
import { existsSync } from "node:fs";
import { mkdirSync } from "node:fs";
import {
  cliFail,
  dedupeMemoryEntries,
  QUESTION_MEMORY_PATH,
  readQuestionMemory,
  summariseQuestionMemory,
  writeFileAtomic,
  type QuestionMemoryEntry,
} from "@applyos/core";
import { resolveTrackerPath } from "./tracker";

/** Question memory lives beside the tracker (both are workspace state). */
export function questionMemoryPath(): string {
  try {
    return join(dirname(resolveTrackerPath()), "question_memory.jsonl");
  } catch {
    return QUESTION_MEMORY_PATH;
  }
}

/**
 * All plausible memory locations, merged. The tracker resolver switches
 * between `./workspace/` (once a tracker exists there) and
 * `.applyos/workspace/` (before) — entries recorded before a tracker was
 * created would otherwise be stranded and invisible (manual-test finding).
 */
export function questionMemoryCandidates(): string[] {
  const cwd = process.cwd();
  const all = [
    questionMemoryPath(),
    join(cwd, "workspace/question_memory.jsonl"),
    join(cwd, ".applyos/workspace/question_memory.jsonl"),
  ];
  return [...new Set(all)];
}

export function readAllQuestionMemory(): { entries: QuestionMemoryEntry[]; paths: string[] } {
  const paths = questionMemoryCandidates().filter((p) => existsSync(p));
  const merged = dedupeMemoryEntries(paths.flatMap((p) => readQuestionMemory(p)));
  return { entries: merged, paths };
}

/**
 * Record new entries AND fold any stranded alternate-location entries into
 * the primary file (atomic rewrite), so the two locations converge instead
 * of growing in parallel. The alternate file is left untouched.
 */
export function recordAllQuestionMemory(newEntries: readonly QuestionMemoryEntry[]): number {
  const primary = questionMemoryPath();
  let existing: QuestionMemoryEntry[] = [];
  try {
    existing = readAllQuestionMemory().entries;
  } catch {
    existing = [];
  }
  const merged = dedupeMemoryEntries([...existing, ...newEntries]);
  mkdirSync(dirname(primary), { recursive: true });
  writeFileAtomic(primary, merged.map((e) => JSON.stringify(e)).join("\n") + (merged.length ? "\n" : ""));
  return merged.length;
}

export function runQuestions(format: string): void {
  const path = questionMemoryPath();
  let entries: QuestionMemoryEntry[];
  let alsoRead: string[] = [];
  try {
    const merged = readAllQuestionMemory();
    entries = merged.entries;
    alsoRead = merged.paths.filter((p) => p !== path);
  } catch (e) {
    cliFail("apply-failed", e instanceof Error ? e.message : String(e));
    return;
  }
  const summary = summariseQuestionMemory(entries);
  if (format === "json") {
    process.stdout.write(JSON.stringify({ path, alsoRead, entries: entries.length, questions: summary }, null, 2) + "\n");
    return;
  }
  if (alsoRead.length) {
    process.stdout.write(`note: also read stranded memory at ${alsoRead.join(", ")} (merged; recording now writes to ${path})\n`);
  }
  const never = summary.filter((s) => s.never_answered);
  process.stdout.write(`Question memory: ${entries.length} entr${entries.length === 1 ? "y" : "ies"}, ${summary.length} distinct question(s), ${never.length} never answered.\n`);
  for (const s of summary) {
    process.stdout.write(`  ${s.never_answered ? "NEVER" : "     "} asked=${s.asked} answered=${s.answered}  ${s.question_normalised}${s.companies.length ? `  (@${s.companies.join(", ")})` : ""}\n`);
  }
}
