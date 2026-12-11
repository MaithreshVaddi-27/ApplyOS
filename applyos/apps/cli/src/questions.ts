// Origin: Phase 1.2 (2026-12-10). `applyos questions` — deterministic
// never-answered summary over workspace/question_memory.jsonl. Read-only.
import { dirname, join } from "node:path";
import {
  cliFail,
  QUESTION_MEMORY_PATH,
  readQuestionMemory,
  summariseQuestionMemory,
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

export function runQuestions(format: string): void {
  const path = questionMemoryPath();
  let entries;
  try {
    entries = readQuestionMemory(path);
  } catch (e) {
    cliFail("apply-failed", e instanceof Error ? e.message : String(e));
    return;
  }
  const summary = summariseQuestionMemory(entries);
  if (format === "json") {
    process.stdout.write(JSON.stringify({ path, entries: entries.length, questions: summary }, null, 2) + "\n");
    return;
  }
  const never = summary.filter((s) => s.never_answered);
  process.stdout.write(`Question memory: ${entries.length} entr${entries.length === 1 ? "y" : "ies"}, ${summary.length} distinct question(s), ${never.length} never answered.\n`);
  for (const s of summary) {
    process.stdout.write(`  ${s.never_answered ? "NEVER" : "     "} asked=${s.asked} answered=${s.answered}  ${s.question_normalised}${s.companies.length ? `  (@${s.companies.join(", ")})` : ""}\n`);
  }
}
