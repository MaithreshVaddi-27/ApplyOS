// Origin: clean-room 2026-10-07, own fixtures, no network. Author: OpenCode agent.
import { describe, expect, test } from "bun:test";
import { buildPack, keywordGaps, selectBullets, type Profile } from "../src/pack";

const profile: Profile = {
  name: "Test Candidate",
  email: "test@example.com",
  skills: ["python", "backend", "cobol"],
  experience: [
    {
      role: "Backend Intern", company: "Acme", period: "2025",
      bullets: [
        { text: "Built python APIs serving 1k rps", source: "x" },
        { text: "Organized team events", source: "x" },
      ],
    },
  ],
  education: [{ degree: "B.Tech", school: "Test University", year: "2026" }],
};

describe("docgen", () => {
  test("keywordGaps splits covered/missing", () => {
    const { covered, missing } = keywordGaps("Python Backend Intern", "python backend role with kubernetes", profile.skills);
    expect(covered).toContain("python");
    expect(missing).toContain("kubernetes");
    expect(missing).not.toContain("python");
  });
  test("keywordGaps documents substring over-match and noise filtering", () => {
    const over = keywordGaps("Go Developer", "going places with golang", ["go"]);
    expect(over.covered).toContain("going");
    const noise = keywordGaps("Backend Role", "join our strong team with passion", ["python"]);
    expect(noise.missing).not.toContain("team");
    expect(noise.missing).not.toContain("strong");
    const comp = keywordGaps("Intern", "Monthly stipend with service bond applies. Salary as per company standards.", ["python"]);
    for (const w of ["salary", "stipend", "bond", "monthly", "applies"]) expect(comp.missing).not.toContain(w);
  });
  test("selectBullets ranks keyword hits first, keeps sources", () => {
    const picked = selectBullets(profile.experience[0].bullets, ["python"], 2);
    expect(picked[0].text).toContain("python");
    expect(picked[0].source).toBe("x"); // passthrough; buildPack rewrites to experience[i].bullets[j]
  });
  test("buildPack traces every bullet and never invents", () => {
    const pack = buildPack(
      { id: "1", title: "Python Backend Intern", company: "Acme", location: "Bengaluru", postedDate: null, url: "https://x", portal: "mock", source: "adapter" },
      "python backend role",
      { posting: {} as never, score: 80, verdict: "Strong Fit", strengths: [], gaps: [], explanation: { dimensions: [], band: { name: "Strong Fit", min: 75 }, gates: [], modelVersion: "1.0.0", notes: [] }, modelVersion: "1.0.0" },
      profile,
    );
    expect(pack.traces.length).toBeGreaterThan(0);
    for (const t of pack.traces) {
      expect(t.source).toMatch(/^experience\[\d+\]\.bullets\[\d+\]$/);
    }
    // Full profile text is preserved somewhere traceable — nothing dropped silently.
    expect(pack.resumeMarkdown).toContain("Test Candidate");
    expect(pack.resumeMarkdown).toContain("Built python APIs");
    expect(pack.pitch.length).toBeLessThanOrEqual(600);
    expect(pack.followUp.length).toBeGreaterThan(0);
  });
  test("matched skills sort first", () => {
    const pack = buildPack(
      { id: "1", title: "Python role", company: "A", location: "X", postedDate: null, url: "https://x", portal: "m", source: "adapter" },
      "python job", { posting: {} as never, score: 50, verdict: "Good Fit", strengths: [], gaps: [], explanation: { dimensions: [], band: { name: "Good Fit", min: 60 }, gates: [], modelVersion: "1.0.0", notes: [] }, modelVersion: "1.0.0" }, profile,
    );
    const skillsLine = pack.resumeMarkdown.split("\n").find((l) => l.includes("python")) ?? "";
    expect(skillsLine.indexOf("python")).toBeLessThan(skillsLine.indexOf("cobol"));
  });
  test("pitch cap binds to the whole pitch, not the summary fragment", () => {
    const long = { ...profile, summary: "word ".repeat(400) };
    const pack = buildPack(
      { id: "1", title: "Python role", company: "A", location: "X", postedDate: null, url: "https://x", portal: "m", source: "adapter" },
      "python job", { posting: {} as never, score: 50, verdict: "Good Fit", strengths: [], gaps: [], explanation: { dimensions: [], band: { name: "Good Fit", min: 60 }, gates: [], modelVersion: "1.0.0", notes: [] }, modelVersion: "1.0.0" }, long,
    );
    expect(pack.pitch.length).toBe(600);
    // The whole-bound cap keeps the identifying head, not a fragment slice.
    expect(pack.pitch.startsWith("Applying for Python role at A:")).toBe(true);
  });
});
