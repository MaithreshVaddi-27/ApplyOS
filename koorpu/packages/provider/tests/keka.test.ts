// Origin: clean-room 2026-12-06, contract + unit tests for Keka Hire ATS provider.
import { describe, expect, test } from "bun:test";
import { contractSuite } from "../src/contract.js";
import {
  createKekaProvider,
  kekaBody,
  kekaDate,
  kekaListUrl,
  mapKekaJobs,
} from "../src/keka.js";

const FIXTURE = {
  data: [
    {
      id: "keka-901",
      title: "Platform Engineer",
      departmentName: "Platform",
      jobLocations: [{ city: "Pune" }, { city: "Bengaluru" }],
      publishedDate: "2026-12-02T09:30:00Z",
      jobDescription: "<div>Work on TypeScript &amp; Bun services.</div>",
      applyUrl: "https://razorpay.keka.com/careers/jobdetails/keka-901",
      isRemote: false,
    },
    {
      id: "keka-902",
      jobTitle: "SDE Intern",
      location: "   ",
      createdDate: "2026-11-28",
      description: "Remote-friendly internship",
      isRemote: true,
    },
  ],
};

function makeFetch(payload: unknown = FIXTURE, status = 200): typeof fetch {
  return (async () =>
    new Response(JSON.stringify(payload), {
      status,
      headers: { "Content-Type": "application/json" },
    })) as unknown as typeof fetch;
}

contractSuite(
  createKekaProvider({ slug: "razorpay", boardKey: "active-embed", company: "Razorpay", fetchImpl: makeFetch() }),
  { fetchImpl: makeFetch(), knownRef: "keka-901", expectedRows: 2 },
);

describe("keka helpers", () => {
  test("builds embed and public URLs and parses dates", () => {
    expect(kekaListUrl("razorpay")).toBe("https://razorpay.keka.com/careers/api/jobs");
    expect(kekaListUrl("razorpay", "abc123")).toBe(
      "https://razorpay.keka.com/careers/api/embedjobs/active/abc123",
    );
    expect(kekaDate("2026-12-02T09:30:00Z")).toBe("2026-12-02");
  });

  test("maps locations cleanly and converts blank locations to null", () => {
    const rows = mapKekaJobs("razorpay", FIXTURE.data);
    expect(rows[0]?.location).toBe("Pune, Bengaluru");
    expect(rows[0]?.description).toContain("TypeScript & Bun services.");
    expect(rows[1]?.location).toBeNull();
    expect(rows[1]?.remote).toBe(true);
  });

  test("searches and retrieves full detail body", async () => {
    const provider = createKekaProvider({ slug: "razorpay", company: "Razorpay", fetchImpl: makeFetch() });
    const page = await provider.search({ query: "typescript" });
    expect(page.total).toBe(1);
    const detail = await provider.detail("keka-901");
    expect(detail.company).toBe("Razorpay");
    expect(detail.description).toContain("TypeScript");
    expect(kekaBody(FIXTURE.data[0])).toContain("Platform Engineer");
  });
});
