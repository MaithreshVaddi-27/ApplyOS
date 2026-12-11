// Origin: Phase 1.2 (2026-12-10), question memory.
//
// Append-only JSONL of form questions seen across applications. Counting is
// a pure function over the file — no model, no fuzzy matching beyond one
// documented normalisation — so "asked N×, never answered" reproduces
// exactly from the same bytes every time.

import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { dirname } from "node:path";
import { writeFileAtomic } from "./atomic.js";

/** Canonical location next to the tracker (workspace state, gitignored). */
export const QUESTION_MEMORY_PATH = "workspace/question_memory.jsonl";

export interface QuestionMemoryEntry {
  question_normalised: string;
  question?: string;
  company?: string;
  role?: string;
  asked_at?: string;
  answered: boolean;
}

export interface QuestionMemorySummary {
  question_normalised: string;
  asked: number;
  answered: number;
  never_answered: boolean;
  companies: string[];
}

/**
 * Normalise a form question for counting: lowercase, curly quotes folded,
 * punctuation dropped, whitespace collapsed, one trailing "?" removed.
 * Deliberately conservative — two different wordings stay two questions.
 */
export function normaliseQuestion(raw: string): string {
  return raw
    .replace(/[‘’]/g, "'")
    .replace(/[“”]/g, '"')
    .toLowerCase()
    .replace(/[^a-z0-9' ]/g, " ")
    .replace(/\s+/g, " ")
    .trim()
    .replace(/^(please\s+)?(describe|tell us|explain)\s+(about\s+)?/, "")
    .trim();
}

export function memoryEntryFromAnswer(
  question: string,
  answered: boolean,
  ctx: { company?: string; role?: string; askedAt?: string } = {},
): QuestionMemoryEntry {
  return {
    question_normalised: normaliseQuestion(question),
    question: question.trim(),
    ...(ctx.company ? { company: ctx.company } : {}),
    ...(ctx.role ? { role: ctx.role } : {}),
    ...(ctx.askedAt ? { asked_at: ctx.askedAt } : {}),
    answered,
  };
}

/** Deterministic summary: sorted by asked desc, then normalised question. */
export function summariseQuestionMemory(entries: readonly QuestionMemoryEntry[]): QuestionMemorySummary[] {
  const byQ = new Map<string, QuestionMemorySummary>();
  for (const e of entries) {
    const key = e.question_normalised || normaliseQuestion(e.question ?? "");
    if (!key) continue;
    const row = byQ.get(key) ?? { question_normalised: key, asked: 0, answered: 0, never_answered: false, companies: [] };
    row.asked += 1;
    if (e.answered) row.answered += 1;
    if (e.company && !row.companies.includes(e.company)) row.companies.push(e.company);
    byQ.set(key, row);
  }
  const out = [...byQ.values()];
  for (const r of out) {
    r.never_answered = r.asked > 0 && r.answered === 0;
    r.companies.sort();
  }
  out.sort((a, b) => b.asked - a.asked || a.question_normalised.localeCompare(b.question_normalised));
  return out;
}

/** Append entries as JSONL (read-modify-write through the atomic writer). Creates parent dirs. */
export function appendQuestionMemory(path: string, entries: readonly QuestionMemoryEntry[]): void {
  if (!entries.length) return;
  mkdirSync(dirname(path), { recursive: true });
  const existing = existsSync(path) ? readFileSync(path, "utf8") : "";
  const lines = entries.map((e) => JSON.stringify(e)).join("\n");
  writeFileAtomic(path, existing && !existing.endsWith("\n") ? `${existing}\n${lines}\n` : `${existing}${lines}\n`);
}

/** Read JSONL. Malformed lines fail loudly with their line number — silent skips corrupt counts. */
export function readQuestionMemory(path: string): QuestionMemoryEntry[] {
  if (!existsSync(path)) return [];
  const raw = readFileSync(path, "utf8");
  const out: QuestionMemoryEntry[] = [];
  raw.split("\n").forEach((line, i) => {
    if (!line.trim()) return;
    let parsed: unknown;
    try {
      parsed = JSON.parse(line);
    } catch {
      throw new Error(`question memory line ${i + 1} is not valid JSON: ${path}`);
    }
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
      throw new Error(`question memory line ${i + 1} is not an object: ${path}`);
    }
    const o = parsed as Record<string, unknown>;
    if (typeof o.question_normalised !== "string" || !o.question_normalised.trim()) {
      throw new Error(`question memory line ${i + 1} has no question_normalised: ${path}`);
    }
    if (typeof o.answered !== "boolean") {
      throw new Error(`question memory line ${i + 1} has no boolean answered: ${path}`);
    }
    out.push(parsed as QuestionMemoryEntry);
  });
  return out;
}

/**
 * Record entries into the file: read (loud on corruption), merge, dedupe,
 * atomic rewrite. Re-recording the same archive is safe and idempotent.
 */
export function recordQuestionMemory(path: string, entries: readonly QuestionMemoryEntry[]): number {
  const merged = dedupeMemoryEntries([...readQuestionMemory(path), ...entries]);
  mkdirSync(dirname(path), { recursive: true });
  writeFileAtomic(path, merged.map((e) => JSON.stringify(e)).join("\n") + (merged.length ? "\n" : ""));
  return merged.length;
}

/**
 * Drop exact duplicates (same normalised question + company + role + date)
 * so re-running /apply over the same archive cannot double-count. Keeps the
 * first occurrence; an `answered:true` duplicate upgrades an earlier false.
 */
export function dedupeMemoryEntries(entries: readonly QuestionMemoryEntry[]): QuestionMemoryEntry[] {
  const seen = new Map<string, QuestionMemoryEntry>();
  for (const e of entries) {
    const key = [e.question_normalised, e.company ?? "", e.role ?? "", e.asked_at ?? ""].join("|");
    const prev = seen.get(key);
    if (!prev) seen.set(key, { ...e });
    else if (e.answered && !prev.answered) prev.answered = true;
  }
  return [...seen.values()];
}
