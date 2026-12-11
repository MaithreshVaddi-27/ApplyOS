// ADR-0013: description-level required-years floor extraction (score evidence only).
import { describe, expect, test } from "bun:test";
import { requiredYearsFloor, scorePosting } from "../src/index";

describe("ADR-0013 requiredYearsFloor", () => {
  test("explicit required floors count", () => {
    expect(requiredYearsFloor("Minimum 5+ years of experience with Python required.")).toContain("Minimum 5+ years");
    expect(requiredYearsFloor("At least 3 years of Python experience required.")).not.toBeNull();
    expect(requiredYearsFloor("Experience: 4+ years (mandatory) with Python.")).not.toBeNull();
    expect(requiredYearsFloor("Candidates with 5 years or more of experience required.")).not.toBeNull();
  });

  test("negations, soft preferences, low ranges, incidental mentions never count", () => {
    expect(requiredYearsFloor("Our team brings 50+ years of combined experience.")).toBeNull();
    expect(requiredYearsFloor("No 5+ years requirement here.")).toBeNull();
    expect(requiredYearsFloor("5+ years preferred, but freshers welcome.")).toBeNull();
    expect(requiredYearsFloor("2-5 years of experience required.")).toBeNull();
    expect(requiredYearsFloor("Founded in 2019, over 7 years we grew.")).toBeNull();
    expect(requiredYearsFloor("Service bond of 2 years applies.")).toBeNull();
  });

  test("floor discount never compounds with the senior-title discount and quotes its sentence", () => {
    const cand = { stage: "fresher", skills: ["Python", "SQL"], locations: ["Bengaluru"], gradYear: 2026 } as never;
    const mk = (title: string, description: string) =>
      scorePosting(
        { posting: { id: "1", title, company: "C", location: "Bengaluru", postedDate: null, url: "https://example.com/1", portal: "t", source: "adapter" }, description, gates: [], pass: true } as never,
        cand,
      );
    const floored = mk("Python Backend Engineer", "Minimum 5+ years of experience with Python and SQL required.");
    const exp = floored.explanation.dimensions.find((d) => d.name === "experience")!;
    expect(exp.raw).toBe(0.125);
    expect(exp.evidence).toContain("Minimum 5+ years");
    const senior = mk("Senior Python Engineer", "Minimum 5+ years of experience with Python and SQL required.");
    expect(senior.explanation.dimensions.find((d) => d.name === "experience")!.raw).toBe(0.125);
    expect(senior.score).toBe(floored.score);
  });

  test("unevaluated experience stays unevaluated when the floor is the only signal", () => {
    const cand = { stage: "fresher", skills: ["Python", "SQL"], locations: ["Bengaluru"], gradYear: 2026 } as never;
    const scored = scorePosting(
      { posting: { id: "1", title: "Backend Engineer", company: "C", location: "Bengaluru", postedDate: null, url: "https://example.com/1", portal: "t", source: "adapter" }, description: "Minimum 5+ years of experience with Python and SQL required.", gates: [], pass: true } as never,
      cand,
    );
    const exp = scored.explanation.dimensions.find((d) => d.name === "experience")!;
    expect(exp.status).toBe("not evaluated");
    expect(exp.raw).toBe(0);
  });
});
