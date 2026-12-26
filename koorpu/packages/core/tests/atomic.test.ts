// Origin: clean-room 2026-11-29, Phase 13 audit. Offline only.
import { describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { writeFileAtomic } from "../src/atomic";

function scratch(): string {
  return mkdtempSync(join(tmpdir(), "applyos-atomic-"));
}

describe("writeFileAtomic", () => {
  test("creates a new file with exactly the given bytes", () => {
    const dir = scratch();
    try {
      const path = join(dir, "new.csv");
      writeFileAtomic(path, "a,b\r\n1,2\r\n");
      expect(readFileSync(path, "utf8")).toBe("a,b\r\n1,2\r\n");
      expect(readdirSync(dir)).toEqual(["new.csv"]);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("replaces an existing file and leaves no temp file", () => {
    const dir = scratch();
    try {
      const path = join(dir, "tracker.csv");
      writeFileSync(path, "old contents\n");
      writeFileAtomic(path, "new contents\n");
      expect(readFileSync(path, "utf8")).toBe("new contents\n");
      expect(readdirSync(dir)).toEqual(["tracker.csv"]);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("fails loudly instead of truncating the target in place", () => {
    // A directory where the file should be is the portable stand-in for a
    // target that cannot be replaced. The old code fell back to writing the
    // path directly, which on Windows is exactly the truncation window this
    // module exists to close.
    const dir = scratch();
    try {
      const path = join(dir, "job_search_tracker.csv");
      mkdirSync(path);
      expect(() => writeFileAtomic(path, "new contents\n")).toThrow(/cannot replace/);
      // The target is untouched and the temp file is gone: nothing was lost.
      expect(readdirSync(dir)).toEqual(["job_search_tracker.csv"]);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
