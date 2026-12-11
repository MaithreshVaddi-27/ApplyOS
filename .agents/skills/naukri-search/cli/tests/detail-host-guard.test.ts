import { describe, expect, test } from "bun:test"
import { normalizeTarget } from "../src/commands/detail.js"

describe("detail URL host guard (audit 0.3 SSRF)", () => {
  test("board URLs pass", () => {
    expect(normalizeTarget("https://www.naukri.com/job-listings-python-1234567").url).toContain("naukri.com")
  })
  test("non-board and lookalike hosts are refused", () => {
    expect(() => normalizeTarget("http://127.0.0.1:8080/admin")).toThrow(/non-board/)
    expect(() => normalizeTarget("http://169.254.169.254/latest/meta-data")).toThrow(/non-board/)
    expect(() => normalizeTarget("https://naukri.com.attacker.example/job-listings-x-1234567")).toThrow(/non-board/)
  })
  test("bare id still builds a board URL", () => {
    expect(normalizeTarget("1234567").url).toBe("https://www.naukri.com/job-listings-1234567")
  })
})
