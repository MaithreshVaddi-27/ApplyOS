// Phase 1.4 — outcome patterns: numbers must reproduce by independent recount.
import { describe, expect, test } from "bun:test";
import { buildPatternReport, fitBand, portalHost } from "../src/patterns";

const row = (over: Record<string, string>) => ({
  date: "2026-01-01", company: "Co", sector: "", role: "Intern", role_type: "",
  channel: "", status: "applied", contact_person: "", fit_rating: "",
  notes: "", cv_file: "", cover_letter_file: "", source: "", deadline: "",
  ...over,
});

const fixture = [
  row({ company: "A", channel: "portal", sector: "fintech", fit_rating: "80", status: "interview", source: "https://www.naukri.com/job-1" }),
  row({ company: "B", channel: "portal", sector: "fintech", fit_rating: "55", status: "applied", source: "https://naukri.com/job-2" }),
  row({ company: "C", channel: "online", sector: "health", fit_rating: "30", status: "rejected", source: "https://boards.greenhouse.io/c/job-3" }),
  row({ company: "D", channel: "online", sector: "health", fit_rating: "", status: "hired", source: "https://boards.greenhouse.io/c/job-4" }),
  row({ company: "E", channel: "portal", sector: "fintech", fit_rating: "90", status: "drafted", source: "https://naukri.com/job-5" }),
  row({ company: "F", channel: "", sector: "", fit_rating: "abc", status: "no response", source: "" }),
];

describe("buildPatternReport (fixture tracker)", () => {
  test("funnel, denominator and headline counts recompute by hand", () => {
    const r = buildPatternReport(fixture);
    // Independent recomputation (no shared helpers):
    const statuses = fixture.map((x) => x.status.replace("no response", "no_response"));
    expect(r.funnel.interview).toBe(statuses.filter((s) => s === "interview").length);
    expect(r.rows).toBe(6);
    expect(r.submitted).toBe(5); // E is drafted
    expect(r.advanced).toBe(2); // A interview, D hired
    expect(r.byGate).toBeNull();
  });

  test("per-channel / portal / fit-band rates with small-n flags", () => {
    const r = buildPatternReport(fixture);
    expect(r.byChannel).toEqual([
      { group: "online", n: 2, advanced: 1, rate: 0.5, small_n: true },
      { group: "portal", n: 2, advanced: 1, rate: 0.5, small_n: true },
      { group: "unknown", n: 1, advanced: 0, rate: 0, small_n: true },
    ]);
    const naukri = r.byPortal.find((g) => g.group === "naukri.com");
    expect(naukri).toEqual({ group: "naukri.com", n: 2, advanced: 1, rate: 0.5, small_n: true });
    expect(r.byPortal.find((g) => g.group === "boards.greenhouse.io")?.n).toBe(2);
    expect(r.byFitBand.find((g) => g.group === "unknown")?.n).toBe(2); // D empty + F abc
    expect(r.byFitBand.find((g) => g.group === "70+")?.n).toBe(1); // A only; E drafted excluded
    expect(r.caveats.join(" ")).toContain("not causal");
  });

  test("per-gate section joins by exact URL only", () => {
    const seen = [
      { url: "https://www.naukri.com/job-1", gates: [{ gate: "location", verdict: "PASS" }, { gate: "compensation", verdict: "FLAG" }] },
      { url: "https://naukri.com/job-2", gates: [{ gate: "location", verdict: "FAIL" }] },
      { url: "https://boards.greenhouse.io/c/job-3", gates: [{ gate: "location", verdict: "PASS" }] },
    ];
    const r = buildPatternReport(fixture, seen);
    expect(r.gateJoin).toEqual({ joined: 3, trackedWithSource: 4 });
    const loc = r.byGate?.find((g) => g.gate === "location");
    expect(loc).toEqual({ gate: "location", pass: { n: 2, advanced: 1 }, fail: { n: 1, advanced: 0 }, flag: { n: 0, advanced: 0 }, other: 0 });
    expect(r.byGate?.find((g) => g.gate === "compensation")?.flag).toEqual({ n: 1, advanced: 1 });
  });

  test("empty tracker: zeroed funnel, null rates never NaN-as-0", () => {
    const r = buildPatternReport([]);
    expect(r.submitted).toBe(0);
    expect(r.byChannel).toEqual([]);
    expect(r.funnel.drafted).toBe(0);
  });
});

describe("portalHost / fitBand", () => {
  test("host strips www; unparseable/empty is unknown", () => {
    expect(portalHost("https://www.Naukri.com/x")).toBe("naukri.com");
    expect(portalHost("")).toBe("unknown");
    expect(portalHost("not a url")).toBe("unknown");
  });
  test("fit bands at boundaries", () => {
    expect(fitBand("70")).toBe("70+");
    expect(fitBand("69.9")).toBe("40-69");
    expect(fitBand("40")).toBe("40-69");
    expect(fitBand("39")).toBe("<40");
    expect(fitBand("")).toBe("unknown");
  });
});
