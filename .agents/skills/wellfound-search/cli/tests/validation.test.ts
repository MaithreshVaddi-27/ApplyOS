import { describe, expect, test } from "bun:test"
import { parseNextDataJobs } from "../src/helpers.js"
import { runCLI } from "./helpers.js"

describe("wellfound validation and honest null location", () => {
  test("does not invent Remote when locationNames is empty and remote is false", () => {
    const payload = {
      props: {
        pageProps: {
          apolloState: {
            data: {
              "StartupResult:1": {
                __typename: "StartupResult",
                id: "1",
                name: "Acme",
                slug: "acme",
                highlightedJobListings: [{ __ref: "JobListingSearchResult:10" }, { __ref: "JobListingSearchResult:11" }],
              },
              "JobListingSearchResult:10": {
                __typename: "JobListingSearchResult",
                id: "10",
                title: "Engineer",
                slug: "engineer",
                locationNames: [],
                remote: false,
              },
              "JobListingSearchResult:11": {
                __typename: "JobListingSearchResult",
                id: "11",
                title: "Remote Engineer",
                slug: "remote-engineer",
                locationNames: [],
                remote: true,
              },
            },
          },
        },
      },
    }
    const html = `<script id="__NEXT_DATA__" type="application/json">${JSON.stringify(payload)}</script>`
    const rows = parseNextDataJobs(html)
    expect(rows).toHaveLength(2)
    expect(rows.find((r) => r.id === "10-engineer")?.location).toBeNull()
    expect(rows.find((r) => r.id === "11-remote-engineer")?.location).toBe("Remote")
  })

  test("rejects non-numeric and negative --experience and --salary loudly", async () => {
    for (const args of [
      ["search", "--experience", "abc"],
      ["search", "--experience", "-1"],
      ["search", "--salary", "abc"],
      ["search", "--salary", "-500"],
    ]) {
      const res = await runCLI(args)
      expect(res.exitCode).toBe(1)
      expect(JSON.parse(res.stderr).code).toBe("INVALID_ARG")
    }
  })
})
