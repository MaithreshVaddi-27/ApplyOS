// Regression tests for CLI profile validate error envelope and flag-before-ref handling in apply.
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { join } from "node:path";

const cliPath = join(import.meta.dir, "..", "src", "cli.ts");
const cliDirectory = join(import.meta.dir, "..");

function runCli(args: string[]) {
  const result = spawnSync(process.execPath, ["run", cliPath, ...args], {
    cwd: cliDirectory,
    encoding: "utf8",
    timeout: 30_000,
  });
  expect(result.error).toBeUndefined();
  return result;
}

test("applyos profile validate emits structured JSON error on missing file", () => {
  const result = runCli(["profile", "validate", "no-such-profile.json", "--format", "json"]);
  expect(result.status).toBe(1);
  expect(result.stdout.trim()).toBe("");
  const err = JSON.parse(result.stderr.trim());
  expect(err.code).toBe("profile-not-found");
  expect(err.error).toContain("no-such-profile.json");
});

test("applyos apply accepts flags before positional ref while still rejecting missing ref", () => {
  const withRefAfterFlag = runCli([
    "apply",
    "--format",
    "json",
    "--profile",
    "no-such-profile.json",
    "https://example.com/jobs/1",
  ]);
  expect(withRefAfterFlag.status).toBe(1);
  expect(JSON.parse(withRefAfterFlag.stderr.trim()).code).toBe("profile-not-found");

  const missingRef = runCli(["apply", "--profile", "no-such-profile.json"]);
  expect(missingRef.status).toBe(1);
  expect(JSON.parse(missingRef.stderr.trim()).code).toBe("missing-arg");
});
