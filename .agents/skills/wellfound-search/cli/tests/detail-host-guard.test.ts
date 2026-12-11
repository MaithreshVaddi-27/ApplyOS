import { describe, expect, test } from "bun:test"
import { buildDetailUrl } from "../src/commands/detail.js"

describe("detail URL host guard (audit 0.3 SSRF)", () => {
  test("board URLs pass", () => {
    expect(buildDetailUrl("https://wellfound.com/jobs/123")).toBe("https://wellfound.com/jobs/123")
  })
  test("non-board and lookalike hosts are refused", () => {
    expect(() => buildDetailUrl("http://127.0.0.1:8080/admin")).toThrow(/non-board/)
    expect(() => buildDetailUrl("http://169.254.169.254/latest/meta-data")).toThrow(/non-board/)
    expect(() => buildDetailUrl("https://wellfound.com.attacker.example/jobs/1")).toThrow(/non-board/)
  })
  test("bare id still builds a board URL", () => {
    expect(buildDetailUrl("123")).toBe("https://wellfound.com/jobs/123")
  })
})
