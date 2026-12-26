// Phase 10.3 — the TUI is pure and read-only.
import { expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { renderDetail, renderEmpty, renderPipeline, renderShortlist, safeText, type ShortlistRow } from "../src/render";
import { runTui } from "../src/index";
import { buildSnapshot, TRACKER_COLUMNS } from "@applyos/core";

const snapshot = buildSnapshot("no-such-tracker.csv");
const rows: ShortlistRow[] = [
  { id: "1", title: "Backend Engineer", company: "A", score: 82, band: "Strong Fit", gaps: ["kubernetes"] },
  { id: "2", title: "Frontend Engineer", company: "B", score: 50, band: "Moderate Fit", gaps: ["sql"] },
];

test("pipeline groups by status from the shared schema", () => {
  const out = renderPipeline(snapshot).join("\n");
  expect(out).toContain("PIPELINE");
  expect(out).toContain("0 row(s)");
});

test("shortlist filter by band and gap is read-only", () => {
  expect(renderShortlist(rows).join("\n")).toContain("2 of 2");
  expect(renderShortlist(rows, { band: "Strong Fit" }).join("\n")).toContain("1 of 2");
  expect(renderShortlist(rows, { gap: "kubernetes" }).join("\n")).toContain("Backend Engineer");
  expect(renderShortlist(rows, { gap: "kubernetes" }).join("\n")).not.toContain("Frontend Engineer");
});

test("detail shows dimensions, gates, quoted evidence and gaps", () => {
  const out = renderDetail(rows[0], {
    dimensions: [{ name: "technical", weight: 0.3, raw: 0.9, contribution: 0.27, evidence: "python", status: "scored" }],
    gates: [{ gate: "eligibility", verdict: "PASS", note: "" }],
    modelVersion: "1.0.0",
  }).join("\n");
  for (const token of ["DIMENSIONS", '"python"', "GATES", "eligibility", "model 1.0.0", "kubernetes"]) {
    expect(out).toContain(token);
  }
});

test("an empty tracker renders a setup hint, not a crash", () => {
  const out = renderEmpty().join("\n");
  expect(out).toContain("/setup");
  expect(out).toContain("read-only");
});

test("the snapshot is deterministic: no wall clock in its shape", () => {
  expect(snapshot.generatedAt).toBeNull();
  expect(JSON.stringify(buildSnapshot("no-such-tracker.csv"))).toBe(JSON.stringify(snapshot));
});

test("an unranked workspace explains why instead of rendering zero rows", () => {
  const dir = mkdtempSync(join(tmpdir(), "applyos-tui-"));
  try {
    const path = join(dir, "tracker.csv");
    writeFileSync(
      path,
      `${TRACKER_COLUMNS.join(",")}\n2026-11-20,Acme,tech,Engineer,full-time,portal,applied,c,8,n,cv,,,\n`,
    );
    const out = runTui({
      view: "shortlist",
      trackerPath: path,
      seenPath: join(dir, "absent.json"),
    }).join("\n");
    // An empty table would read as "no matches" when the truth is "nothing has
    // been scored yet".
    expect(out).toContain("No ranked postings");
    expect(out).toContain("applyos rank");
    expect(out).not.toContain("0 of 0");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

function rankedWorkspace(): { dir: string; seen: string } {
  const dir = mkdtempSync(join(tmpdir(), "applyos-tui-"));
  const seen = join(dir, "seen_jobs.json");
  writeFileSync(
    seen,
    JSON.stringify({
      seen: {
        a: {
          title: "Backend Engineer",
          company: "Acme",
          url: "https://example.com/a",
          status: "ranked",
          rank_score: 82,
          rank_verdict: "Strong Fit",
          gaps: ["kubernetes"],
        },
        b: { title: "Unscored Role", company: "Beta", status: "new" },
      },
    }),
  );
  return { dir, seen };
}

test("shortlist reads the ranked store, not the tracker", () => {
  // The tracker carries no scores, so the view must come from /rank's output.
  // A missing tracker must not hide a shortlist that exists.
  const { dir, seen } = rankedWorkspace();
  try {
    const out = runTui({
      view: "shortlist",
      trackerPath: join(dir, "no-tracker.csv"),
      seenPath: seen,
    }).join("\n");
    expect(out).toContain("Backend Engineer");
    expect(out).toContain("Strong Fit");
    expect(out).toContain("1 of 1");
    expect(out).not.toContain("Unscored Role");
    expect(out).not.toContain("No tracker found");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("detail addresses a ranked posting by its url", () => {
  const { dir, seen } = rankedWorkspace();
  try {
    const out = runTui({
      view: "detail",
      id: "https://example.com/a",
      trackerPath: join(dir, "no-tracker.csv"),
      seenPath: seen,
    }).join("\n");
    expect(out).toContain("Backend Engineer");
    expect(out).toContain("82 · Strong Fit");
    expect(out).toContain("kubernetes");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("an unreadable store is reported, not shown as an empty shortlist", () => {
  const dir = mkdtempSync(join(tmpdir(), "applyos-tui-"));
  try {
    const seen = join(dir, "seen_jobs.json");
    writeFileSync(seen, "{not json");
    const out = runTui({ view: "shortlist", trackerPath: join(dir, "t.csv"), seenPath: seen }).join("\n");
    expect(out).toContain("Cannot read");
    expect(out).toContain("not valid JSON");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("importing the module does not execute the CLI", async () => {
  // Before the `import.meta.main` guard, importing runTui() also parsed argv
  // and printed a view (or exited) in the importer's process.
  const mod = await import("../src/index");
  expect(typeof mod.runTui).toBe("function");
});

test("the TUI source has no write path", () => {
  const text = readFileSync(new URL("../src/index.ts", import.meta.url), "utf8");
  for (const banned of ["writeFile", "appendFile", "mkdir", "unlink", "tracker set"]) {
    expect(text).not.toContain(banned);
  }
});

/** A store entry that /rank would write: scores, quotes, a gate verdict. */
function explainedWorkspace(): { dir: string; seen: string } {
  const dir = mkdtempSync(join(tmpdir(), "applyos-tui-x-"));
  const seen = join(dir, "seen_jobs.json");
  writeFileSync(
    seen,
    JSON.stringify({
      schemaVersion: 1,
      seen: {
        a: {
          // Untrusted posting text, including a terminal escape and a newline.
          title: "\u001b[2JBackend\u001b[0m\nEngineer",
          company: "Acme",
          url: "https://example.com/a",
          location: "Bengaluru, India",
          status: "ranked",
          rank_score: 72,
          rank_verdict: "Good Fit",
          location_verdict: "PASS",
          language_gate: "FAIL",
          language_note: "requires working language: \"fluent Telugu\"",
          gaps: ["dbt"],
          explanation: {
            modelVersion: "1.0.0",
            stage: "experienced",
            dimensions: [
              {
                name: "technical",
                weight: 0.3,
                raw: 0.8,
                contribution: 0.24,
                evidence: "\u001b[31mpython\u001b[0m\nand distributed systems",
                status: "scored",
              },
              { name: "career", weight: 0.3, raw: 0.7, contribution: 0.21, evidence: null, status: "unattributed" },
            ],
            gates: [{ gate: "language", verdict: "FAIL", note: "requires fluent Telugu" }],
            notes: ["posted 12d ago"],
          },
        },
      },
    }),
  );
  return { dir, seen };
}

test("detail renders the stored explanation, not an invented one", () => {
  const { dir, seen } = explainedWorkspace();
  try {
    const out = runTui({ view: "detail", id: "https://example.com/a", seenPath: seen }).join("\n");
    expect(out).toContain("DIMENSIONS");
    // The quote from the posting, with the escape sequence removed.
    expect(out).toContain('"python and distributed systems"');
    expect(out).toContain("GATES (1)");
    expect(out).toContain("language");
    expect(out).toContain("model 1.0.0");
    expect(out).toContain("stage experienced");
    expect(out).toContain("posted 12d ago");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a dimension with no quote says so instead of guessing", () => {
  const { dir, seen } = explainedWorkspace();
  try {
    const out = runTui({ view: "detail", id: "https://example.com/a", seenPath: seen }).join("\n");
    expect(out).toContain("(no quoted evidence recorded for this dimension)");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a vetoed entry shows its stored rejection reason", () => {
  const { dir, seen } = explainedWorkspace();
  try {
    const out = runTui({ view: "detail", id: "https://example.com/a", seenPath: seen }).join("\n");
    expect(out).toContain("REJECTED (1)");
    expect(out).toContain("language FAIL — requires fluent Telugu");
    // The gate row already covers the language veto, so the veto field must not
    // repeat it - one blocker is reported once.
    expect(out.split("\n").filter((line) => line.trim().startsWith("- language")).length).toBe(1);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("an entry without an explanation says so, and claims nothing", () => {
  const { dir, seen } = rankedWorkspace();
  try {
    const out = runTui({ view: "detail", id: "https://example.com/a", seenPath: seen }).join("\n");
    expect(out).toContain("(no explanation recorded for this posting)");
    expect(out).not.toContain("DIMENSIONS");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("stored text cannot inject terminal control sequences", () => {
  const { dir, seen } = explainedWorkspace();
  try {
    const out = runTui({ view: "detail", id: "https://example.com/a", seenPath: seen }).join("\n");
    expect(out).not.toContain("\u001b");
    expect(out).toContain("Backend Engineer");
    // The newline in the title became a space, so it cannot forge a row.
    expect(out.split("\n").some((line) => line.trim() === "Engineer")).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a malformed explanation block is dropped, not rendered", () => {
  const dir = mkdtempSync(join(tmpdir(), "applyos-tui-bad-"));
  try {
    const seen = join(dir, "seen_jobs.json");
    writeFileSync(
      seen,
      JSON.stringify({
        seen: {
          a: {
            title: "Role",
            url: "https://example.com/a",
            status: "ranked",
            rank_score: 60,
            rank_verdict: "Good Fit",
            explanation: { modelVersion: 1, dimensions: "nope", gates: ["nope"] },
          },
        },
      }),
    );
    const out = runTui({ view: "detail", id: "https://example.com/a", seenPath: seen }).join("\n");
    expect(out).toContain("(no explanation recorded for this posting)");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("safeText strips escapes, controls and collapses whitespace", () => {
  expect(safeText("\u001b[31mred\u001b[0m\ttitle\r\nnext")).toBe("red title next");
  expect(safeText(undefined)).toBe("");
  expect(safeText({})).toBe("");
  expect(safeText("x".repeat(40), 10)).toHaveLength(10);
});
