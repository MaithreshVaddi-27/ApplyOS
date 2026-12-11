import { describe, expect, test } from "bun:test"
import { buildDetailUrl } from "../src/commands/detail.js"

describe("detail URL host guard (audit 0.3 SSRF)", () => {
  test("board URLs pass", () => {
    expect(buildDetailUrl("https://www.wayup.com/some-job-abc123/")).toContain("wayup.com")
  })
  test("non-board and lookalike hosts are refused", () => {
    expect(() => buildDetailUrl("http://127.0.0.1:8080/admin")).toThrow(/non-board/)
    expect(() => buildDetailUrl("http://169.254.169.254/latest/meta-data")).toThrow(/non-board/)
    expect(() => buildDetailUrl("https://wayup.com.attacker.example/x")).toThrow(/non-board/)
  })
  test("bare slug still builds a board URL", () => {
    expect(buildDetailUrl("some-job-abc123")).toBe("https://www.wayup.com/some-job-abc123/")
  })
})
