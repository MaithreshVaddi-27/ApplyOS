// Origin: clean-room 2026-10-07, own scoring design. Author: OpenCode agent.
//
// Phase 5: one scoring model, one weight table, one band set.
//
// The four dimensions come from framework/scoring.json. The core computes the
// deterministic ones (technical from skill overlap, experience from the title)
// and combines a versioned judgment input for behavioral and career. The core
// never re-derives judgment. A dimension with no quoted evidence is reported
// as "not evaluated", contributes 0 at its canonical weight, and flags the
// score incomplete (ADR-0012 — no renormalization).
import { ageInDays } from "@applyos/core";
import type { JobPosting } from "@applyos/core";
import type { Candidate, GatedPosting } from "./gates";
import { notEvaluated as unevaluatedDimension, explainDimensions, type ScoreExplanation } from "./explain.js";
import { bandFor, modelVersion, weightsFor } from "./weights.js";

export { weightsFor, bandFor, modelVersion } from "./weights.js";
export type { ScoringBand } from "./weights.js";

/** Judgment the agent supplies. The core combines it; it never judges. */
export interface JudgmentInput {
  /** Dimension → 0..1 score with a quoted reason. */
  readonly dimensions: Record<string, { score: number; reason: string }>;
  /** Version of the judging rubric, echoed in the explanation. */
  readonly version: string;
}

/**
 * Parse + validate a judgment file (ADR-0012). Fails loudly on malformed
 * input — a typo'd dimension name must never silently lose its quote.
 * Single form: `{version, dimensions:{behavioral:{score,reason}, career:{...}}}`.
 */
export function parseJudgmentInput(raw: unknown): JudgmentInput {
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) throw new Error("judgment: expected a JSON object {version, dimensions}");
  const obj = raw as Record<string, unknown>;
  if (typeof obj.version !== "string" || !obj.version.trim()) throw new Error("judgment: version must be a non-empty string");
  const dims = obj.dimensions;
  if (!dims || typeof dims !== "object" || Array.isArray(dims)) throw new Error("judgment: dimensions must be an object");
  const dimensions: Record<string, { score: number; reason: string }> = {};
  for (const [name, value] of Object.entries(dims as Record<string, unknown>)) {
    if (name !== "behavioral" && name !== "career") throw new Error(`judgment: unknown dimension "${name}" (only behavioral, career)`);
    if (!value || typeof value !== "object") throw new Error(`judgment: dimensions.${name} must be {score, reason}`);
    const d = value as Record<string, unknown>;
    if (typeof d.score !== "number" || !Number.isFinite(d.score) || d.score < 0 || d.score > 1) {
      throw new Error(`judgment: dimensions.${name}.score must be a number 0..1`);
    }
    if (typeof d.reason !== "string" || !d.reason.trim()) throw new Error(`judgment: dimensions.${name}.reason must be a non-empty quoted reason`);
    dimensions[name] = { score: d.score, reason: d.reason };
  }
  if (!Object.keys(dimensions).length) throw new Error("judgment: dimensions must supply behavioral and/or career");
  return { version: obj.version, dimensions };
}

/**
 * Parse a batch judgment file: `{version, byUrl:{"<posting url>":{behavioral, career}}}`.
 * Each entry is validated by the same rules as a single judgment.
 */
export function parseJudgmentByUrl(raw: unknown): { version: string; byUrl: Record<string, JudgmentInput> } {
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) throw new Error("judgment: expected {version, byUrl}");
  const obj = raw as Record<string, unknown>;
  if (typeof obj.version !== "string" || !obj.version.trim()) throw new Error("judgment: version must be a non-empty string");
  const byUrlRaw = obj.byUrl;
  if (!byUrlRaw || typeof byUrlRaw !== "object" || Array.isArray(byUrlRaw)) throw new Error("judgment: byUrl must be an object keyed by posting URL");
  const byUrl: Record<string, JudgmentInput> = {};
  for (const [url, dims] of Object.entries(byUrlRaw as Record<string, unknown>)) {
    byUrl[url] = parseJudgmentInput({ version: obj.version, dimensions: dims });
  }
  return { version: obj.version, byUrl };
}

export type Verdict = "Strong Fit" | "Good Fit" | "Moderate Fit" | "Weak Fit" | "Poor Fit";

export interface ScoredPosting {
  posting: JobPosting;
  score: number;
  verdict: Verdict;
  strengths: string[];
  gaps: string[];
  /** Always present: a score without its derivation is not interpretable. */
  explanation: ScoreExplanation;
  /** Which weights and bands produced this score. */
  modelVersion: string;
}

function words(text: string): Set<string> {
  return new Set(text.toLowerCase().replace(/[^a-z0-9+#. ]/g, " ").split(/\s+/).filter((w) => w.length > 2));
}

function containsWordAscii(haystackLower: string, wordLower: string): boolean {
  if (!wordLower || haystackLower.length < wordLower.length) return false;
  const isAlnum = (code: number) =>
    (code >= 48 && code <= 57) || (code >= 65 && code <= 90) || (code >= 97 && code <= 122);
  let start = 0;
  while (start <= haystackLower.length - wordLower.length) {
    const pos = haystackLower.indexOf(wordLower, start);
    if (pos === -1) return false;
    const beforeOk = pos === 0 || !isAlnum(haystackLower.charCodeAt(pos - 1));
    const after = pos + wordLower.length;
    const afterOk = after === haystackLower.length || !isAlnum(haystackLower.charCodeAt(after));
    if (beforeOk && afterOk) return true;
    start = pos + 1;
  }
  return false;
}

/** Fraction of candidate skills appearing in the posting text (word-boundary matched). */
export function skillOverlap(skills: string[], text: string): { hit: string[]; miss: string[] } {
  const hay = text.toLowerCase();
  const hit: string[] = [];
  const miss: string[] = [];
  for (const s of skills) {
    const l = s.trim().toLowerCase();
    (l && containsWordAscii(hay, l) ? hit : miss).push(s);
  }
  return { hit, miss };
}

/** Title match: does the posting title echo the candidate's target words. */
export function titleMatch(title: string, skills: string[]): number {
  const titleLower = title.toLowerCase();
  const t = words(title);
  const hits = skills.filter((s) => {
    const l = s.toLowerCase();
    return t.has(l) || containsWordAscii(titleLower, l);
  });
  if (!skills.length) return 0.5;
  return Math.min(1, hits.length / Math.min(skills.length, 3));
}

/**
 * ADR-0013: a description-level seniority floor ("Minimum 5+ years …
 * required") is experience-dimension evidence. Returns the offending
 * sentence (original casing) when a sentence states a REQUIRED floor of
 * 3+ years; negations ("no … requirement"), soft preferences ("preferred"),
 * ranges starting below 3, and incidental mentions ("50+ years combined",
 * founding history) never count. Sentence-local by design — cross-sentence
 * negation can false-positive, bounded to a score discount, never a veto.
 */
export function requiredYearsFloor(description: string): string | null {
  let best: { floor: number; sentence: string } | null = null;
  for (const raw of description.split(/[.!?\n]+/)) {
    const sentence = raw.trim();
    if (!sentence) continue;
    const s = sentence.toLowerCase();
    const range = s.match(/(\d+)\s*-\s*(\d+)\s*years?\b/);
    const single = s.match(/(\d+)(?:\s*\+|\s+or more)?\s*years?\b/);
    const floor = range ? Number(range[1]) : single ? Number(single[1]) : null;
    if (floor === null) continue;
    if (!/\b(required|requires|requirement|minimum|at least|mandatory|must)\b/.test(s)) continue;
    if (/\bpreferred\b/.test(s)) continue;
    if (/\b(no|not|never)\b[^.!?\n]*\brequire/.test(s)) continue;
    if (/\b(combined|founded|years ago|team has|across the team)\b/.test(s)) continue;
    if (/\bfreshers?\b[^.!?\n]*\b(welcome|encouraged)\b/.test(s) && !/\b(minimum|at least|mandatory)\b/.test(s)) continue;
    if (best === null || floor > best.floor) best = { floor, sentence };
  }
  return best !== null && best.floor >= 3 ? best.sentence : null;
}

/** The posting's own spelling of a skill, quoted from the text it came from. */
function quoteSkill(skill: string, text: string): string {
  const needle = skill.toLowerCase();
  const at = text.toLowerCase().indexOf(needle);
  return at < 0 ? "" : text.slice(at, at + skill.length);
}

/** Advisory only: freshness is not one of the four scored dimensions. */
export function freshnessNote(postedDate: string | null): string | null {
  const age = ageInDays(postedDate);
  if (age === null) return "no posting date; freshness unknown";
  if (age > 30) return `posted ${age}d ago (freshness advisory)`;
  return null;
}

/** Score one gate-surviving posting. Every dimension's evidence is quoted. */
export function scorePosting(g: GatedPosting, candidate: Candidate, judgment?: JudgmentInput): ScoredPosting {
  const text = `${g.posting.title}\n${g.description}`;
  const w = weightsFor(candidate.stage);
  const { hit, miss } = skillOverlap(candidate.skills, text);

  // Technical: the posting's own words for the skills it names.
  const technicalQuotes = hit.map((s) => quoteSkill(s, text)).filter(Boolean);
  const technicalRaw = candidate.skills.length ? hit.length / candidate.skills.length : 0;

  // Experience: the posting title echoing the target words (word-boundary matched).
  const titleLower = g.posting.title.toLowerCase();
  const titleHits = candidate.skills.filter((s) => containsWordAscii(titleLower, s.toLowerCase()));
  // Phase E (eval r-011): a senior-level title is level-misaligned evidence
  // for student/fresher frames (spec §2: function/level alignment). The
  // engine discounts — never vetoes (ADR-0012) — the experience raw score.
  // ADR-0013: a description-level required-years floor discounts the same
  // dimension once (×0.25 total, never compounded with the title discount);
  // its sentence becomes the evidence quote when it is the discount source.
  const SENIOR_TITLE = /\b(senior|principal|staff|lead|manager|architect|director|sr)\b/i;
  const frameDiscountable = candidate.stage === "student" || candidate.stage === "fresher";
  const seniorTitle = frameDiscountable && SENIOR_TITLE.test(g.posting.title);
  const floorSentence = frameDiscountable && !seniorTitle ? requiredYearsFloor(g.description) : null;
  let experienceRaw = titleMatch(g.posting.title, candidate.skills);
  if (seniorTitle || floorSentence !== null) {
    experienceRaw *= 0.25;
  }
  const experienceQuote = titleHits.length ? (floorSentence ?? g.posting.title) : "";

  // Behavioral and career arrive from the agent; the core does not re-derive them.
  const judgmentDimension = (name: string): { raw: number; evidence: string } => {
    const supplied = judgment?.dimensions?.[name];
    if (!supplied || !supplied.reason?.trim()) return { raw: 0, evidence: "" };
    const raw = Number.isFinite(supplied.score) ? Math.max(0, Math.min(1, supplied.score)) : 0;
    return { raw, evidence: supplied.reason.trim() };
  };
  const behavioral = judgmentDimension("behavioral");
  const career = judgmentDimension("career");

  const dimensions = explainDimensions([
    { name: "technical", canonicalWeight: w.technical ?? 0, raw: technicalRaw, evidence: technicalQuotes[0] ?? "" },
    { name: "experience", canonicalWeight: w.experience ?? 0, raw: experienceRaw, evidence: experienceQuote },
    { name: "behavioral", canonicalWeight: w.behavioral ?? 0, raw: behavioral.raw, evidence: behavioral.evidence, source: "judgment" },
    { name: "career", canonicalWeight: w.career ?? 0, raw: career.raw, evidence: career.evidence, source: "judgment" },
  ]);

  const explanation: ScoreExplanation = {
    dimensions,
    band: bandFor(0),
    gates: g.gates,
    modelVersion: modelVersion(),
    ...(judgment ? { judgmentVersion: judgment.version } : {}),
    notes: [],
  };
  const score = Math.round(100 * dimensions.reduce((sum, d) => sum + d.contribution, 0));
  explanation.band = bandFor(score);

  const unevaluated = dimensions.filter((d) => d.status !== "scored").map((d) => d.name);
  if (unevaluated.length) {
    explanation.notes.push(
      `incomplete score: ${unevaluated.join(", ")} not evaluated (no judgment input or no quoted evidence); canonical weights applied, missing dimensions contribute 0`,
    );
  }
  const note = freshnessNote(g.posting.postedDate);
  if (note) explanation.notes.push(note);

  const scored = dimensions.filter((d) => d.status === "scored");
  const strengths = scored.map((d) => `${d.name}: "${d.evidence}"`);
  const gaps = miss.slice(0, 3).map((s) => `no mention of "${s}" in posting text`);
  for (const d of dimensions.filter((x) => x.status !== "scored")) {
    gaps.push(`${d.name}: ${unevaluatedDimension(d.name, d.canonicalWeight).evidence}`);
  }
  for (const gate of g.gates.filter((x) => x.verdict === "FLAG" && x.note)) {
    gaps.push(`${gate.gate}: ${gate.note}`);
  }
  if (note) gaps.push(note);

  return {
    posting: g.posting,
    score,
    verdict: explanation.band.name as Verdict,
    strengths,
    gaps: gaps.slice(0, 6),
    explanation,
    modelVersion: explanation.modelVersion,
  };
}
