// Phase 1.1 — answer pack: fabricated quotes fail closed; refusals pre-model.
import { describe, expect, test } from "bun:test";
import {
  buildAnswerPack,
  parseAnswerCandidates,
  profileCorpus,
  refusalCategory,
  renderAnswerPackMarkdown,
  type Profile,
} from "../src/index.js";

const profile: Profile = {
  name: "Asha Rao",
  email: "asha@example.com",
  skills: ["Python", "SQL"],
  experience: [{
    role: "Intern", company: "Acme", period: "2025",
    bullets: [{ text: "Built Python ETL cutting latency by 40%", source: "experience[0].bullets[0]" }],
  }],
  education: [{ degree: "B.Tech", school: "State University", year: "2026" }],
};
const corpus = profileCorpus(profile);

describe("buildAnswerPack verification", () => {
  test("verbatim quote fills; whitespace/case differences still verify", () => {
    const pack = buildAnswerPack([
      { question: "Describe relevant experience", suggestion: "I built an ETL pipeline that cut latency 40%.", evidenceQuote: "built python etl cutting latency by 40%", source: "experience[0].bullets[0]" },
    ], corpus);
    expect(pack.entries[0].verdict).toBe("filled");
    expect(pack.entries[0].suggestion).toContain("cut latency 40%");
    expect(pack.counts).toEqual({ filled: 1, yours: 0, failed: 0 });
  });

  test("fabricated quote is rejected and the suggestion is dropped (acceptance)", () => {
    const pack = buildAnswerPack([
      { question: "Describe relevant experience", suggestion: "I led a team of 12 engineers shipping payments.", evidenceQuote: "led a team of 12 engineers", source: "experience[0].bullets[0]" },
    ], corpus);
    expect(pack.entries[0].verdict).toBe("failed");
    expect(pack.entries[0].reason).toContain("not found verbatim");
    expect(pack.entries[0].suggestion).toBeUndefined();
    const md = renderAnswerPackMarkdown(pack, "Acme", "Intern");
    expect(md).not.toContain("team of 12");
  });

  test("verified quote without a source label fails closed", () => {
    const pack = buildAnswerPack([
      { question: "Experience?", suggestion: "ETL work.", evidenceQuote: "Built Python ETL cutting latency by 40%" },
    ], corpus);
    expect(pack.entries[0].verdict).toBe("failed");
    expect(pack.entries[0].suggestion).toBeUndefined();
  });

  test("no suggestion is 'yours', empty question fails loudly in-entry", () => {
    const pack = buildAnswerPack([{ question: "Why this company?" }, { question: "  " }], corpus);
    expect(pack.entries.map((e) => e.verdict)).toEqual(["yours", "failed"]);
  });
});

describe("pre-model refusals (D-A12 defaults)", () => {
  const EVIDENCED = { suggestion: "Yes.", evidenceQuote: "asha@example.com", source: "profile.email" };
  const cases: [string, import("../src/index.js").RefusalCategory][] = [
    ["What is your gender?", "eeo-self-id"],
    ["Are you a veteran?", "eeo-self-id"],
    ["Do you have a disability?", "eeo-self-id"],
    ["Are you authorised to work in India?", "work-authorisation"],
    ["Will you require visa sponsorship?", "work-authorisation"],
    ["What is your expected salary?", "salary"],
    ["Please read and agree to the privacy policy", "policy-acknowledgement"],
    ["What is your date of birth?", "government-id"],
  ];
  for (const [q, cat] of cases) {
    test(`refused even with a verifiable quote: ${q}`, () => {
      expect(refusalCategory(q)).toBe(cat);
      const pack = buildAnswerPack([{ question: q, ...EVIDENCED }], corpus);
      expect(pack.entries[0].verdict).toBe("yours");
      expect(pack.entries[0].reason).toContain(cat);
      expect(pack.entries[0].suggestion).toBeUndefined();
      expect(pack.refusals).toHaveLength(1);
    });
  }
  test("ordinary questions are not refused", () => {
    expect(refusalCategory("Tell us about a project you shipped")).toBeNull();
    expect(refusalCategory("What is your strongest technical skill?")).toBeNull();
  });
});

describe("parseAnswerCandidates (loud validation)", () => {
  test("rejects non-array, non-object, empty question, non-string fields", () => {
    expect(() => parseAnswerCandidates({})).toThrow(/expected a JSON array/);
    expect(() => parseAnswerCandidates([42])).toThrow(/answers\[0\]: expected an object/);
    expect(() => parseAnswerCandidates([{ suggestion: "x" }])).toThrow(/question/);
    expect(() => parseAnswerCandidates([{ question: "q", suggestion: 3 }])).toThrow(/suggestion must be a string/);
  });
  test("round-trips a valid file", () => {
    expect(parseAnswerCandidates([{ question: "q", suggestion: "s" }])).toEqual([{ question: "q", suggestion: "s", evidenceQuote: undefined, source: undefined }]);
  });
});
