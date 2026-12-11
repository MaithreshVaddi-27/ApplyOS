import { describe, expect, test } from "bun:test"
import { normalizeTarget } from "../src/commands/detail.js"

describe("detail URL host guard (audit 0.3 SSRF)", () => {
  test("board URLs pass", () => {
    expect(normalizeTarget("https://internshala.com/job/detail/python-dev-role").id).toBe("python-dev-role")
    expect(normalizeTarget("https://www.internshala.com/job/detail/x").url).toContain("internshala.com")
  })
  test("non-board and lookalike hosts are refused", () => {
    expect(() => normalizeTarget("http://127.0.0.1:8080/admin")).toThrow(/non-board/)
    expect(() => normalizeTarget("http://169.254.169.254/latest/meta-data")).toThrow(/non-board/)
    expect(() => normalizeTarget("https://internshala.com.attacker.example/job/detail/x")).toThrow(/non-board/)
    expect(() => normalizeTarget("https://evil.example/job/detail/x")).toThrow(/non-board/)
  })
  test("bare slug still builds a board URL", () => {
    expect(normalizeTarget("python-dev-role").url).toBe("https://internshala.com/job/detail/python-dev-role")
  })
})
