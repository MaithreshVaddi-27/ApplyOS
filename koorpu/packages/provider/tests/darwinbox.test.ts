// Origin: clean-room 2026-12-06, contract + unit tests for Darwinbox ATS provider.
import { describe, expect, test } from "bun:test";
import { contractSuite } from "../src/contract.js";
import {
  createDarwinboxProvider,
  darwinboxBody,
  darwinboxDate,
  darwinboxListUrl,
  mapDarwinboxJobs,
} from "../src/darwinbox.js";

const FIXTURE = {
  data: {
    jobs: [
      {
        job_id: "DBX-101",
        job_title: "Backend Engineer (Python)",
        location: ["Bengaluru", "Hyderabad"],
        published_on: "2026-12-01",
        department: "Engineering",
        employment_type: "Full Time",
        apply_url: "https://acme.darwinbox.in/ms/candidate/careers/a?job_id=DBX-101",
        job_description: "<p>Build distributed <b>Python</b> services &amp; APIs.</p>",
      },
      {
        job_id: "DBX-102",
        title: "Software Intern",
        city: "",
        created_on: "03-12-2026",
        description: "Summer internship for final-year students.",
      },
    ],
  },
};

function makeFetch(payload: unknown = FIXTURE, status = 200): typeof fetch {
  return (async () =>
    new Response(JSON.stringify(payload), {
      status,
      headers: { "Content-Type": "application/json" },
    })) as unknown as typeof fetch;
}

contractSuite(
  createDarwinboxProvider({ slug: "acme", company: "Acme Corp", fetchImpl: makeFetch() }),
  { fetchImpl: makeFetch(), knownRef: "DBX-101", expectedRows: 2 },
);

describe("darwinbox helpers", () => {
  test("parses ISO and DD-MM-YYYY dates cleanly", () => {
    expect(darwinboxDate("2026-12-01T10:00:00Z")).toBe("2026-12-01");
    expect(darwinboxDate("03-12-2026")).toBe("2026-12-03");
    expect(darwinboxDate("")).toBeNull();
  });

  test("normalizes empty locations to null and strips HTML", () => {
    const rows = mapDarwinboxJobs("acme", FIXTURE.data.jobs);
    expect(rows[0]?.location).toBe("Bengaluru, Hyderabad");
    expect(rows[0]?.description).toContain("Build distributed Python services & APIs.");
    expect(rows[1]?.location).toBeNull();
    expect(rows[1]?.date).toBe("2026-12-03");
  });

  test("filters by query and location and supports darwinbox.com host", async () => {
    const provider = createDarwinboxProvider({
      slug: "acme",
      host: "darwinbox.com",
      company: "Acme Corp",
      fetchImpl: makeFetch(),
    });
    expect(darwinboxListUrl("acme", "darwinbox.com")).toBe(
      "https://acme.darwinbox.com/ms/candidateapi/careers/jobs",
    );
    const res = await provider.search({ query: "python", location: "bengaluru" });
    expect(res.total).toBe(1);
    expect(res.rows[0]?.id).toBe("DBX-101");
    const detail = await provider.detail("DBX-101");
    expect(detail.description).toContain("Python");
    expect(darwinboxBody(FIXTURE.data.jobs[0])).toContain("Backend Engineer (Python)");
  });
});
