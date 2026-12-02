// Origin: clean-room 2026-11-29, Phase 13 audit. Author: OpenCode agent.
//
// One way to replace a file that holds the candidate's own data.
//
// `workspace/seen_jobs.json` is the search history and
// `workspace/job_search_tracker.csv` is the application history. Both were
// written in place: a crash mid-write, a full disk, or a power cut truncated
// them, and a truncated store is not recoverable from inside the tool.
//
// Write beside the target, flush it to disk, then rename over the target.
// Rename is atomic within a directory on every supported platform, so a reader
// sees either the old file or the new one and never a partial one.
//
// There is deliberately NO "if the rename fails, just write in place" fallback.
// That fallback reintroduced exactly the truncation window this module exists to
// close, on the one platform (Windows) where the rename is most likely to be
// momentarily refused. A refused rename is now retried briefly (an antivirus or
// indexer holding the file is transient) and then reported loudly, with the
// original file untouched and the temp file removed.
import { closeSync, fsyncSync, openSync, renameSync, unlinkSync, writeSync } from "node:fs";

/** Rename attempts before giving up: 3 tries, 20ms then 40ms apart. */
const RENAME_ATTEMPTS = 3;
const RENAME_BACKOFF_MS = 20;

/**
 * A synchronous pause, used only between rename attempts.
 *
 * The CLI's write paths are synchronous by design (they run inside a command
 * that must finish before it exits), and neither Node nor Bun exposes a
 * synchronous sleep. `Atomics.wait` on a throwaway buffer is the portable way
 * to block for a bounded few milliseconds without a dependency or a busy loop.
 */
function pause(ms: number): void {
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
}

function removeQuietly(path: string): void {
  try {
    unlinkSync(path);
  } catch {
    /* an orphaned temp file is untidy, never harmful */
  }
}

/**
 * Replace `path` with `text`, atomically and durably.
 *
 * Throws if the replacement cannot be made; in that case `path` still holds
 * whatever it held before and no `path.tmp` is left behind.
 */
export function writeFileAtomic(path: string, text: string): void {
  const tmp = `${path}.tmp`;
  const fd = openSync(tmp, "w");
  try {
    writeSync(fd, text);
    // The rename orders the directory entry, not the data blocks: without this
    // flush a crash can leave a renamed file whose contents never landed.
    fsyncSync(fd);
  } catch (e) {
    closeSync(fd);
    removeQuietly(tmp);
    throw e;
  }
  closeSync(fd);

  let lastError: unknown;
  for (let attempt = 0; attempt < RENAME_ATTEMPTS; attempt++) {
    try {
      renameSync(tmp, path);
      return;
    } catch (e) {
      lastError = e;
      if (attempt < RENAME_ATTEMPTS - 1) pause(RENAME_BACKOFF_MS * (attempt + 1));
    }
  }
  removeQuietly(tmp);
  const why = lastError instanceof Error ? lastError.message : String(lastError);
  throw new Error(`cannot replace ${path} atomically: ${why}`);
}
