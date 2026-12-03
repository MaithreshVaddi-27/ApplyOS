import { describe, expect, test } from "bun:test"
import { detectBoards } from "../src/detect.js"

describe("careers-cli detectBoards", () => {
  test("detects supported board URLs accurately", () => {
    expect(detectBoards("https://job-boards.greenhouse.io/swiggy/jobs/1004321")[0]).toEqual({
      board: "greenhouse",
      slug: "swiggy",
      id: "1004321",
    })
    expect(detectBoards("https://jobs.eu.lever.co/acme/abc-123")[0]).toEqual({
      board: "lever",
      slug: "acme",
      id: "abc-123",
    })
    expect(detectBoards("https://jiostar.wd102.myworkdayjobs.com/en-US/JioStar/job/123")[0]).toEqual({
      board: "workday",
      slug: "jiostar/JioStar",
      id: "123",
    })
  })

  test("rejects spoofed domains and non-HTTP URLs", () => {
    expect(detectBoards("https://boards.greenhouse.io.evil.com/swiggy/jobs/1004321")).toEqual([])
    expect(detectBoards("https://evil.com/?next=https://jobs.lever.co/acme/123")).toEqual([])
    expect(detectBoards("https://tenant.wd3.myworkdayjobs.com.attacker.com/site/job/1")).toEqual([])
    expect(detectBoards("file:///etc/greenhouse.io/swiggy/jobs/1")).toEqual([])
  })
})
