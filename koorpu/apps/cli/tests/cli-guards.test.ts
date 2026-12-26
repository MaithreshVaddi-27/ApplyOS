// Origin: clean-room 2026-11-29, Phase 13 audit fix. Offline: both failures
// happen before any provider call.
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { join } from "node:path";

const cliPath = join(import.meta.dir, "..", "src", "cli.ts");
const cliDirectory = join(import.meta.dir, "..");

function runCli(...args: string[]) {
  return spawnSync(process.execPath, ["run", cliPath, ...args], {
    cwd: cliDirectory,
    encoding: "utf8",
    timeout: 60_000,
  });
}

test("a non-numeric gate floor fails loudly instead of disabling the gate", () => {
  // `Number("thirty")` is NaN, and a NaN floor made the gate silently inert.
  const result = runCli("rank", "--stipend-floor", "thirty");
  expect(result.status).toBe(1);
  expect(JSON.parse(result.stderr)).toEqual({
    error: expect.stringContaining("--stipend-floor"),
    code: "bad-number",
  });
  expect(result.stdout).toBe("");
});

test("a missing profile on the single-apply path keeps its registered code", () => {
  const result = runCli(
    "apply",
    "https://example.com/jobs/1",
    "--profile",
    "/no/such/profile.json",
    "--format",
    "json",
  );
  expect(result.status).toBe(1);
  expect(JSON.parse(result.stderr).code).toBe("profile-not-found");
  expect(result.stderr).toMatch(/profile not found/);
});
