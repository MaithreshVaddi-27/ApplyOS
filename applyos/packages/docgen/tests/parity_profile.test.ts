// Hybrid packet H3 profile parity: shared cases in tests/fixtures/parity/profile_cases.json.
// The Rust suite asserts the same needles (applyos-rs/crates/docgen/tests/parity_profile.rs).
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { validateProfile } from "../src/profile";

const fixture = JSON.parse(
  readFileSync(new URL("../../../../tests/fixtures/parity/profile_cases.json", import.meta.url), "utf8"),
) as {
  valid: Record<string, unknown>;
  invalid: { name: string; patch: Record<string, unknown>; needle: string }[];
  warning_patch: Record<string, unknown>;
  warning_needle: string;
};

test("valid profile passes with no warnings", () => {
  const r = validateProfile(fixture.valid, false);
  expect(r.warnings).toEqual([]);
});

for (const c of fixture.invalid) {
  test(`invalid: ${c.name}`, () => {
    const input = { ...fixture.valid, ...c.patch };
    let message = "";
    try {
      validateProfile(input, true);
    } catch (e) {
      message = (e as Error).message;
    }
    expect(message.startsWith("profile invalid: ")).toBe(true);
    expect(message).toContain(c.needle);
  });
}

test("bullet without source warns but does not fail", () => {
  const r = validateProfile({ ...fixture.valid, ...fixture.warning_patch }, false);
  expect(r.warnings).toHaveLength(1);
  expect(r.warnings[0]).toContain(fixture.warning_needle);
});
