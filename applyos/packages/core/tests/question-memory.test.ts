// Phase 1.2 — question memory: deterministic counts, loud corruption.
import { describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  appendQuestionMemory,
  dedupeMemoryEntries,
  memoryEntryFromAnswer,
  normaliseQuestion,
  readQuestionMemory,
  recordQuestionMemory,
  summariseQuestionMemory,
} from "../src/question-memory";

describe("normaliseQuestion", () => {
  test("case/punctuation/please-describe variants collapse to one key", () => {
    expect(normaliseQuestion("Describe your experience?")).toBe("your experience");
    expect(normaliseQuestion("please describe your experience")).toBe("your experience");
    expect(normaliseQuestion("  Your   Experience?! ")).toBe("your experience");
  });
  test("genuinely different wordings stay different (conservative)", () => {
    expect(normaliseQuestion("Why this company?")).not.toBe(normaliseQuestion("Why this role?"));
  });
});

describe("summariseQuestionMemory (acceptance: exact counts on a fixture)", () => {
  test("counts reproduce by hand; never-answered list is exact", () => {
    const entries = [
      memoryEntryFromAnswer("Describe your experience?", false, { company: "Acme", askedAt: "2026-01-01" }),
      memoryEntryFromAnswer("your experience", true, { company: "Beta", askedAt: "2026-01-02" }),
      memoryEntryFromAnswer("Why this company?", false, { company: "Acme", askedAt: "2026-01-01" }),
      memoryEntryFromAnswer("Why this company?", false, { company: "Gamma", askedAt: "2026-01-03" }),
      memoryEntryFromAnswer("Why this role?", true, { company: "Acme", askedAt: "2026-01-01" }),
    ];
    const summary = summariseQuestionMemory(entries);
    expect(summary).toEqual([
      { question_normalised: "why this company", asked: 2, answered: 0, never_answered: true, companies: ["Acme", "Gamma"] },
      { question_normalised: "your experience", asked: 2, answered: 1, never_answered: false, companies: ["Acme", "Beta"] },
      { question_normalised: "why this role", asked: 1, answered: 1, never_answered: false, companies: ["Acme"] },
    ]);
    // Deterministic: same input, same output, every run.
    expect(summariseQuestionMemory(entries)).toEqual(summary);
  });
});

describe("JSONL round-trip + loud corruption", () => {
  test("append then read returns exactly what was written; dedupe upgrades answered", () => {
    const dir = mkdtempSync(join(tmpdir(), "applyos-qmem-"));
    try {
      const path = join(dir, "nested", "question_memory.jsonl");
      appendQuestionMemory(path, [memoryEntryFromAnswer("Why this company?", false, { company: "Acme", role: "Intern", askedAt: "2026-01-01" })]);
      appendQuestionMemory(path, [
        memoryEntryFromAnswer("Why this company?", false, { company: "Acme", role: "Intern", askedAt: "2026-01-01" }),
        memoryEntryFromAnswer("Why this company?", true, { company: "Acme", role: "Intern", askedAt: "2026-01-01" }),
      ]);
      const read = readQuestionMemory(path);
      expect(read).toHaveLength(3);
      const deduped = dedupeMemoryEntries(read);
      expect(deduped).toHaveLength(1);
      expect(deduped[0].answered).toBe(true);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("recordQuestionMemory is idempotent across re-runs of the same archive", () => {
    const dir = mkdtempSync(join(tmpdir(), "applyos-qmem-"));
    try {
      const path = join(dir, "question_memory.jsonl");
      const batch = [
        memoryEntryFromAnswer("Why this company?", false, { company: "Acme", role: "Intern", askedAt: "2026-01-01" }),
        memoryEntryFromAnswer("Your experience?", true, { company: "Acme", role: "Intern", askedAt: "2026-01-01" }),
      ];
      expect(recordQuestionMemory(path, batch)).toBe(2);
      expect(recordQuestionMemory(path, batch)).toBe(2);
      expect(readQuestionMemory(path)).toHaveLength(2);
      // A later verified answer upgrades the earlier not-answered record.
      recordQuestionMemory(path, [memoryEntryFromAnswer("Why this company?", true, { company: "Acme", role: "Intern", askedAt: "2026-01-01" })]);
      const summary = summariseQuestionMemory(readQuestionMemory(path));
      expect(summary.find((s) => s.question_normalised === "why this company")?.never_answered).toBe(false);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("missing file reads as empty; malformed line fails with its line number", () => {
    const dir = mkdtempSync(join(tmpdir(), "applyos-qmem-"));
    try {
      expect(readQuestionMemory(join(dir, "nope.jsonl"))).toEqual([]);
      const path = join(dir, "bad.jsonl");
      writeFileSync(path, `${JSON.stringify({ question_normalised: "x", answered: true })}\n{nope\n`);
      expect(() => readQuestionMemory(path)).toThrow(/line 2/);
      writeFileSync(path, `${JSON.stringify({ answered: true })}\n`);
      expect(() => readQuestionMemory(path)).toThrow(/question_normalised/);
      writeFileSync(path, `${JSON.stringify({ question_normalised: "x", answered: "yes" })}\n`);
      expect(() => readQuestionMemory(path)).toThrow(/boolean answered/);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
