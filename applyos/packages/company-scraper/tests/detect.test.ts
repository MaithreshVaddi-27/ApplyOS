// Security regression tests for board URL detection.
import { describe, expect, test } from "bun:test";
import { detectBoard } from "../src/detect";

describe("detectBoard", () => {
  test("recognizes official board domains and subdomains", () => {
    expect(detectBoard("https://boards.greenhouse.io/groww/jobs/123")).toMatchObject({
      board: "greenhouse",
      slug: "groww",
    });
    expect(detectBoard("https://job-boards.greenhouse.io/stripe/jobs/456")).toMatchObject({
      board: "greenhouse",
      slug: "stripe",
    });
    expect(detectBoard("https://jobs.lever.co/cred/abc")).toMatchObject({
      board: "lever",
      slug: "cred",
    });
    expect(detectBoard("https://www.amazon.jobs/en/jobs/123456")).toMatchObject({
      board: "amazon",
    });
    expect(detectBoard("https://jiostar.wd102.myworkdayjobs.com/en-US/JioStar/job/123")).toMatchObject({
      board: "workday",
      slug: "jiostar/JioStar/102",
    });
    expect(detectBoard("https://jobs.ashbyhq.com/linear/1234-5678")).toMatchObject({
      board: "ashby",
      slug: "linear",
    });
    expect(detectBoard("https://acme.darwinbox.in/ms/candidate/careers/a?job_id=1")).toMatchObject({
      board: "darwinbox",
      slug: "acme",
    });
    expect(detectBoard("https://razorpay.keka.com/careers/jobdetails/123")).toMatchObject({
      board: "keka",
      slug: "razorpay",
    });
  });

  test("rejects lookalike/spoofed hostnames and non-HTTP schemes", () => {
    expect(detectBoard("https://greenhouse.io.attacker.com/groww/jobs/123").board).toBe("unknown");
    expect(detectBoard("https://evil-greenhouse.io/groww/jobs/123").board).toBe("unknown");
    expect(detectBoard("https://attacker.wd3.myworkdayjobs.com.evil.com/site/job/1").board).toBe("unknown");
    expect(detectBoard("https://lever.co.attacker.com/cred/abc").board).toBe("unknown");
    expect(detectBoard("https://smartrecruiters.com.evil.com/Freshworks/1").board).toBe("unknown");
    expect(detectBoard("https://darwinbox.in.evil.com/jobs").board).toBe("unknown");
    expect(detectBoard("https://evil-keka.com/careers").board).toBe("unknown");
    expect(detectBoard("file:///etc/greenhouse.io/jobs/1").board).toBe("unknown");
  });
});
