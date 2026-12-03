// Phase 7.1–7.3 — the one tracker schema, byte-preserving writer and migration.
import { expect, test } from "bun:test";
import { mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  FINAL_STATUSES,
  isFinalStatus,
  LEGACY_STATUS_ALIASES,
  migrateTracker,
  normalizeStatus,
  readTracker,
  splitCsvLine,
  splitCsvRecords,
  TRACKER_SCHEMA_VERSION,
  writeTracker,
  writeTrackerFile,
} from "../src/tracker";
import { TRACKER_COLUMNS, TRACKER_STATUSES } from "../src/contract";

const HEADER = TRACKER_COLUMNS.join(",");
const ROW = "2026-11-20,Acme,tech,Engineer,full-time,portal,applied,contact@example,8,\"has, comma\",cv.pdf,,https://x,2026-12-01";
const CSV = `${HEADER}\n${ROW}\n`;

test("the 14 columns and their order are frozen", () => {
  expect(TRACKER_COLUMNS).toHaveLength(14);
  expect(TRACKER_COLUMNS[11]).toBe("cover_letter_file");
  expect(TRACKER_COLUMNS[13]).toBe("deadline");
  expect(TRACKER_STATUSES).toHaveLength(9);
  for (const s of Object.values(LEGACY_STATUS_ALIASES)) expect(TRACKER_STATUSES).toContain(s);
  expect(TRACKER_STATUSES).not.toContain("interview_only");
  expect(FINAL_STATUSES).toHaveLength(5);
  expect(isFinalStatus("no response")).toBe(true);
  expect(isFinalStatus("drafted")).toBe(false);
});

test("legacy spellings normalise on read and are never written", () => {
  expect(normalizeStatus(" no response ")).toBe("no_response");
  expect(normalizeStatus("Offer Declined")).toBe("offer_declined");
  expect(normalizeStatus("applied")).toBe("applied");
  const doc = readTracker(`${HEADER}\n2026-11-20,Acme,t,r,f,p,no response,c,8,n,cv,,,`);
  expect(doc.rows[0].status).toBe("no_response");
  expect(doc.lines[1]).toContain("no response");
});

test("the writer touches only the named columns, byte for byte", () => {
  const doc = readTracker(CSV);
  const out = writeTracker(doc, { company: "Acme", role: "Engineer", status: "interview" });
  // Compare with a CSV-aware split: a naive split breaks inside quoted commas.
  const beforeFields = splitCsvLine(ROW);
  const afterFields = splitCsvLine(out.split("\n")[1]);
  for (let i = 0; i < beforeFields.length; i++) {
    if (i !== 6) expect(afterFields[i]).toBe(beforeFields[i]);
  }
  expect(afterFields[10]).toBe("cv.pdf");
  expect(afterFields[11]).toBe("");
  expect(afterFields[9]).toBe("has, comma");
  // The raw encoding of the untouched quoted field survives exactly.
  expect(out.split("\n")[1]).toContain('"has, comma"');
  // A deliberately odd field that a re-encode would normalise stays verbatim.
  const odd = `${HEADER}\n2026-11-20,Acme,t,r,f,p,applied,c,8,  padded  ,cv,,,`;
  const oddOut = writeTracker(readTracker(odd), { company: "Acme", role: "r", status: "offer" });
  expect(oddOut.split("\n")[1]).toContain(",  padded  ,");
});

// A quoted line break is legal CSV (RFC 4180 §2.6). Before the record-aware
// reader, this row was read as two rows: `notes` was cut at the line break and
// cv_file/source/deadline moved onto a phantom row with no company or role.
const MULTILINE_ROW = `${HEADER}\n2026-11-20,Acme,tech,Engineer,full-time,portal,applied,c@example,8,"first line\nsecond line",cv.pdf,,https://x,2026-12-01\n`;

test("a quoted line break stays inside one row", () => {
  const doc = readTracker(MULTILINE_ROW);
  expect(doc.rows).toHaveLength(1);
  const row = doc.rows[0];
  expect(row.fields.company).toBe("Acme");
  expect(row.fields.role).toBe("Engineer");
  expect(row.fields.notes).toBe("first line\nsecond line");
  expect(row.fields.cv_file).toBe("cv.pdf");
  expect(row.fields.deadline).toBe("2026-12-01");
  expect(row.line).toBe(1);
  expect(row.endLine).toBe(2);
  // The single-line rows every other test uses still occupy one line.
  expect(readTracker(CSV).rows[0].endLine).toBe(1);
});

test("records are split on quote parity, not on every newline", () => {
  const lines = ["a,b", "1,\"two", "lines\"", "3,4", "", "5,\"six\""];
  expect(splitCsvRecords(lines)).toEqual([
    { start: 0, end: 0 },
    { start: 1, end: 2 },
    { start: 3, end: 3 },
    { start: 5, end: 5 },
  ]);
  // An escaped quote does not close the field.
  expect(splitCsvRecords(["1,\"a\"\"b\""])).toEqual([{ start: 0, end: 0 }]);
  // An unterminated quote at EOF keeps its lines instead of dropping them.
  expect(splitCsvRecords(["1,\"open"])).toEqual([{ start: 0, end: 0 }]);
});

test("a multi-line row survives an update and never grows a phantom row", () => {
  const out = writeTracker(readTracker(MULTILINE_ROW), {
    company: "Acme",
    role: "Engineer",
    status: "interview",
  });
  expect(out).toBe(MULTILINE_ROW.replace(",applied,", ",interview,"));
  const reread = readTracker(out);
  expect(reread.rows).toHaveLength(1);
  expect(reread.rows[0].fields.notes).toBe("first line\nsecond line");
  expect(reread.rows[0].fields.deadline).toBe("2026-12-01");
});

test("a note written into a CRLF tracker adopts CRLF", () => {
  const crlf = `${HEADER}\r\n2026-11-20,Acme,tech,Engineer,full-time,portal,applied,c@example,8,"a\r\nb",cv.pdf,,https://x,2026-12-01\r\n`;
  expect(readTracker(crlf).rows[0].fields.notes).toBe("a\r\nb");
  const out = writeTracker(readTracker(crlf), {
    company: "Acme",
    role: "Engineer",
    notes: "x\ny",
  });
  expect(out).not.toMatch(/[^\r]\n/);
  const reread = readTracker(out);
  expect(reread.rows).toHaveLength(1);
  expect(reread.rows[0].fields.notes).toBe("x\r\ny");
  expect(migrateTracker(1, 2, crlf)).toBe(crlf);
});

test("updates are idempotent", () => {
  const once = writeTracker(readTracker(CSV), { company: "Acme", role: "Engineer", status: "offer" });
  const twice = writeTracker(readTracker(once), { company: "Acme", role: "Engineer", status: "offer" });
  expect(twice).toBe(once);
});

test("an unknown status and an absent row fail loudly", () => {
  expect(() => writeTracker(readTracker(CSV), { company: "Acme", role: "Engineer", status: "maybe" })).toThrow(/not one of/);
  expect(() => writeTracker(readTracker(CSV), { company: "Other", role: "Engineer", status: "offer" })).toThrow(/no row for/);
  expect(() => readTracker("a,b,c\n1,2,3")).toThrow(/14 canonical columns/);
});

test("migrations are pure, explicit and refuse to lose information", () => {
  expect(migrateTracker(1, 1, CSV)).toBe(CSV);
  expect(migrateTracker(1, 2, CSV)).toBe(CSV);
  expect(migrateTracker(1, 2, CSV)).toBe(migrateTracker(1, 2, CSV));
  expect(() => migrateTracker(2, 1, CSV)).toThrow(/cannot migrate/);
  expect(() => migrateTracker(1, 3, CSV)).toThrow(/no migration/);
  const unknown = `${HEADER}\n2026-11-20,Acme,t,r,f,p,possibly,c,8,n,cv,,,`;
  expect(() => migrateTracker(1, 2, unknown)).toThrow(/unknown status/);
});

test("a CRLF tracker keeps CRLF through an update and a migration", () => {
  const crlf = `${HEADER}\r\n${ROW}\r\n`;
  const out = writeTracker(readTracker(crlf), { company: "Acme", role: "Engineer", status: "interview" });
  expect(out).toBe(crlf.replace(",applied,", ",interview,"));
  expect(out).not.toMatch(/[^\r]\n/);
  // The no-op migration must return the bytes untouched.
  expect(migrateTracker(1, 2, crlf)).toBe(crlf);
});

test("the tracker is written atomically and leaves no temp file", () => {
  const dir = mkdtempSync(join(tmpdir(), "applyos-tracker-"));
  try {
    const path = join(dir, "tracker.csv");
    writeTrackerFile(path, CSV);
    expect(readFileSync(path, "utf8")).toBe(CSV);
    expect(readdirSync(dir)).toEqual(["tracker.csv"]);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
