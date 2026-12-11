// Phase 1 — CLI surfaces: questions summary, patterns report, memory recording on apply --answers.
import { expect, test } from "bun:test";
import { spawnSync, type SpawnSyncReturns } from "node:child_process";
import { existsSync, mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { TRACKER_COLUMNS } from "@applyos/core";

const cliPath = join(import.meta.dir, "..", "src", "cli.ts");

function workspace(): { dir: string; run: (...args: string[]) => SpawnSyncReturns<string> } {
  const dir = mkdtempSync(join(tmpdir(), "applyos-phase1-"));
  mkdirSync(join(dir, "workspace"), { recursive: true });
  return {
    dir,
    run: (...args: string[]) => spawnSync(process.execPath, ["run", cliPath, ...args], { cwd: dir, encoding: "utf8", timeout: 60_000 }),
  };
}

const HEADER = TRACKER_COLUMNS.join(",");

test("patterns: tracker-only report reproduces fixture counts (Phase 1.4)", () => {
  const { dir, run } = workspace();
  try {
    writeFileSync(join(dir, "workspace/job_search_tracker.csv"), [
      HEADER,
      "2026-01-01,Acme,fintech,Intern,full-time,portal,interview,,80,,cv,,https://www.naukri.com/job-1,",
      "2026-01-02,Beta,fintech,Intern,full-time,portal,applied,,55,,cv,,https://naukri.com/job-2,",
      "2026-01-03,Gamma,health,Intern,full-time,online,rejected,,30,,cv,,https://boards.greenhouse.io/g/job-3,",
      "",
    ].join("\n"));
    const r = run("patterns", "--format", "json");
    expect(r.status).toBe(0);
    const report = JSON.parse(r.stdout);
    expect(report.submitted).toBe(3);
    expect(report.advanced).toBe(1);
    expect(report.byGate).toBeNull();
    expect(report.byPortal.find((g: { group: string }) => g.group === "naukri.com")).toMatchObject({ n: 2, advanced: 1, rate: 0.5 });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("patterns: per-gate verdicts join by exact URL from seen_jobs.json", () => {
  const { dir, run } = workspace();
  try {
    writeFileSync(join(dir, "workspace/job_search_tracker.csv"), [
      HEADER,
      "2026-01-01,Acme,fintech,Intern,full-time,portal,interview,,80,,cv,,https://www.naukri.com/job-1,",
      "",
    ].join("\n"));
    writeFileSync(join(dir, "workspace/seen_jobs.json"), JSON.stringify({
      seen: {
        "https://www.naukri.com/job-1": {
          url: "https://www.naukri.com/job-1",
          explanation: { gates: [{ gate: "location", verdict: "PASS" }, { gate: "compensation", verdict: "FLAG" }] },
        },
      },
    }));
    const r = run("patterns", "--format", "json");
    expect(r.status).toBe(0);
    const report = JSON.parse(r.stdout);
    expect(report.gateJoin).toEqual({ joined: 1, trackedWithSource: 1 });
    expect(report.byGate.find((g: { gate: string }) => g.gate === "location").pass).toEqual({ n: 1, advanced: 1 });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("questions merges stranded memory from the alternate workspace location (manual-test finding)", () => {
  const { dir, run } = workspace();
  try {
    // No tracker file yet: apply records under .applyos/workspace/.
    const profile = {
      name: "Test Candidate", email: "t@example.com", skills: ["python"],
      experience: [{ role: "Intern", company: "Acme", period: "2025", bullets: [{ text: "Built python APIs", source: "s" }] }],
      education: [{ degree: "B.Tech", school: "U" }],
    };
    writeFileSync(join(dir, "profile.json"), JSON.stringify(profile));
    writeFileSync(join(dir, "answers.json"), JSON.stringify([
      { question: "Relevant experience?", suggestion: "I built python APIs.", evidenceQuote: "Built python APIs", source: "experience[0].bullets[0]" },
    ]));
    const applied = run("apply", "https://example.com/jobs/123", "--profile", "profile.json", "--description", "Python role.", "--answers", "answers.json", "--format", "json");
    expect(applied.status).toBe(0);
    // Tracker appears later at ./workspace — the resolver switches roots.
    writeFileSync(join(dir, "workspace/job_search_tracker.csv"), `${HEADER}\n`);
    const summary = run("questions", "--format", "json");
    expect(summary.status).toBe(0);
    const parsed = JSON.parse(summary.stdout);
    expect(parsed.entries).toBe(1);
    expect(parsed.alsoRead.length).toBeGreaterThan(0);
    // Pasted-posting wart: no Unknown company / URL-as-role recorded.
    const memLines = readFileSync(join(dir, ".applyos/workspace/question_memory.jsonl"), "utf8").trim().split("\n").map((l) => JSON.parse(l));
    expect(memLines[0].company).toBeUndefined();
    expect(memLines[0].role).toBeUndefined();
    // Write-side consolidation: the next apply folds stranded entries into
    // the primary (tracker-adjacent) file.
    const again = run("apply", "https://example.com/jobs/124", "--profile", "profile.json", "--description", "Python role.", "--answers", "answers.json", "--format", "json");
    expect(again.status).toBe(0);
    const primary = readFileSync(join(dir, "workspace/question_memory.jsonl"), "utf8").trim().split("\n").map((l) => JSON.parse(l));
    expect(primary.some((l: { question_normalised: string }) => l.question_normalised === "relevant experience")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("questions: empty memory is an honest zero; apply --answers records memory (Phase 1.1/1.2)", () => {
  const { dir, run } = workspace();
  try {
    writeFileSync(join(dir, "workspace/job_search_tracker.csv"), `${HEADER}\n`);
    const empty = run("questions", "--format", "json");
    expect(empty.status).toBe(0);
    expect(JSON.parse(empty.stdout).entries).toBe(0);

    const profile = {
      name: "Test Candidate", email: "t@example.com", skills: ["python", "backend"],
      experience: [{ role: "Backend Intern", company: "Acme", period: "2025", bullets: [{ text: "Built python APIs", source: "s" }] }],
      education: [{ degree: "B.Tech", school: "U" }],
    };
    writeFileSync(join(dir, "profile.json"), JSON.stringify(profile));
    writeFileSync(join(dir, "answers.json"), JSON.stringify([
      { question: "Relevant experience?", suggestion: "I built python APIs.", evidenceQuote: "Built python APIs", source: "experience[0].bullets[0]" },
      { question: "What is your gender?", suggestion: "x", evidenceQuote: "t@example.com", source: "profile.email" },
    ]));
    const applied = run("apply", "https://example.com/jobs/123", "--profile", "profile.json", "--description", "Python backend intern role.", "--answers", "answers.json", "--format", "json");
    expect(applied.status).toBe(0);
    const memPath = join(dir, "workspace/question_memory.jsonl");
    expect(existsSync(memPath)).toBe(true);
    const lines = readFileSync(memPath, "utf8").trim().split("\n").map((l) => JSON.parse(l));
    expect(lines).toHaveLength(2);
    expect(lines.find((l: { question_normalised: string }) => l.question_normalised === "relevant experience")?.answered).toBe(true);
    expect(lines.find((l: { question_normalised: string }) => l.question_normalised === "what is your gender")?.answered).toBe(false);

    const summary = run("questions", "--format", "json");
    const parsed = JSON.parse(summary.stdout);
    expect(parsed.entries).toBe(2);
    expect(parsed.questions.find((q: { question_normalised: string }) => q.question_normalised === "what is your gender")?.never_answered).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
