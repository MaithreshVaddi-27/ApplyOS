// Origin: Phase 1.1 (2026-12-10), answer pack (Q-B: human pastes/submits).
//
// The trust boundary is mechanical, not prompt prose: a suggestion is
// "filled" only when its evidence quote appears verbatim in the profile
// corpus the caller supplies. A fabricated quote fails closed to "failed"
// and the suggestion is dropped. Refusal categories (D-A12 defaults) are
// classified from the question text BEFORE any suggestion is considered —
// EEO self-identification, work-authorisation/sponsorship, salary facts,
// and policy acknowledgements are always "yours", never drafted.
//
// This module performs no I/O and no network calls. It cannot submit,
// send, or fetch anything: it returns data for the human to paste.

import type { Profile } from "./profile.js";

export type AnswerVerdict = "filled" | "yours" | "failed";
export type RefusalCategory = "eeo-self-id" | "work-authorisation" | "salary" | "policy-acknowledgement" | "government-id";

export interface AnswerCandidate {
  question: string;
  suggestion?: string;
  /** Verbatim quote claimed to support the suggestion. Grep-checked. */
  evidenceQuote?: string;
  /** Where the quote lives, e.g. "experience[0].bullets[2]" or "profile.email". */
  source?: string;
}

export interface AnswerEntry {
  question: string;
  verdict: AnswerVerdict;
  suggestion?: string;
  evidenceQuote?: string;
  source?: string;
  /** Why this verdict: refusal category, or the verifier's failure reason. */
  reason: string;
}

export interface AnswerPack {
  version: 1;
  entries: AnswerEntry[];
  counts: { filled: number; yours: number; failed: number };
  refusals: string[];
}

// D-A12 refusal patterns, matched on the normalised question. Order matters
// only for the reported category. Keep these narrow and literal: a false
// "yours" costs the human a paste; a false "filled" costs an integrity claim.
const REFUSALS: { category: RefusalCategory; re: RegExp }[] = [
  { category: "government-id", re: /\b(ssn|social security|national id|aadhaar|passport number|tax id|date of birth|dob)\b/ },
  { category: "work-authorisation", re: /\b(authori[sz]ed to work|work authori[sz]ation|visa sponsorship|sponsorship|right to work|will you now or in the future require)\b/ },
  { category: "salary", re: /\b(expected salary|salary expectation|current salary|compensation expectation|desired salary|pay expectation)\b/ },
  {
    category: "eeo-self-id",
    re: /\b(gender|race|ethnicity|veteran|disability|disabled|sexual orientation|religion|religious|hispanic|latino|black or african|asian|native american|pacific islander|self-identif)/,
  },
  { category: "policy-acknowledgement", re: /\b(agree to the|acknowledge (the|that)|read and agree|accept the (terms|policy|privacy)|nondiscrimination statement|equal opportunity statement)\b/ },
];

export function refusalCategory(question: string): RefusalCategory | null {
  const q = question.toLowerCase();
  for (const r of REFUSALS) if (r.re.test(q)) return r.category;
  return null;
}

/** Flatten a profile into the grep corpus suggestions are verified against. */
export function profileCorpus(profile: Profile): string {
  const parts: string[] = [
    profile.name,
    profile.email,
    profile.phone ?? "",
    profile.location ?? "",
    profile.summary ?? "",
    profile.skills.join("\n"),
    ...(profile.links ?? []),
  ];
  for (const e of profile.experience) {
    parts.push(`${e.role} at ${e.company} (${e.period})`);
    for (const b of e.bullets) parts.push(b.text);
  }
  for (const e of profile.education) parts.push(`${e.degree}, ${e.school}${e.year ? ` (${e.year})` : ""}`);
  return parts.filter((p) => p.trim()).join("\n");
}

function normaliseForGrep(text: string): string {
  return text.replace(/\s+/g, " ").trim().toLowerCase();
}

/**
 * Verify candidates against `corpus` (profile text — see profileCorpus).
 * Refusals are decided first, pre-model: a refused question becomes "yours"
 * even if a candidate carries a perfectly quoted suggestion.
 */
export function buildAnswerPack(candidates: AnswerCandidate[], corpus: string): AnswerPack {
  const haystack = normaliseForGrep(corpus);
  const entries: AnswerEntry[] = [];
  const refusals: string[] = [];
  for (const c of candidates) {
    const question = c.question?.trim() ?? "";
    if (!question) {
      entries.push({ question, verdict: "failed", reason: "empty question" });
      continue;
    }
    const refused = refusalCategory(question);
    if (refused) {
      entries.push({ question, verdict: "yours", reason: `refusal (${refused}): answer this yourself` });
      refusals.push(`${refused}: ${question}`);
      continue;
    }
    const suggestion = c.suggestion?.trim() ?? "";
    const quote = c.evidenceQuote?.trim() ?? "";
    const source = c.source?.trim() ?? "";
    if (!suggestion) {
      entries.push({ question, verdict: "yours", reason: "no suggestion supplied: yours to answer" });
      continue;
    }
    if (!quote || !haystack.includes(normaliseForGrep(quote))) {
      entries.push({ question, verdict: "failed", source: source || undefined, reason: "evidence quote not found verbatim in profile corpus; suggestion dropped" });
      continue;
    }
    if (!source) {
      entries.push({ question, verdict: "failed", reason: "evidence quote verified but source label missing; suggestion dropped" });
      continue;
    }
    entries.push({ question, verdict: "filled", suggestion, evidenceQuote: quote, source, reason: "quote verified verbatim in profile corpus" });
  }
  return {
    version: 1,
    entries,
    counts: {
      filled: entries.filter((e) => e.verdict === "filled").length,
      yours: entries.filter((e) => e.verdict === "yours").length,
      failed: entries.filter((e) => e.verdict === "failed").length,
    },
    refusals,
  };
}

/** Human-paste markdown. Deliberately inert: text only, nothing to submit to. */
export function renderAnswerPackMarkdown(pack: AnswerPack, company: string, role: string): string {
  const lines = [
    `# Answer pack — ${role} @ ${company}`,
    "",
    "> Draft suggestions only. You paste and submit; nothing here sends or submits anything.",
    `> Filled ${pack.counts.filled} · Yours ${pack.counts.yours} · Failed verification ${pack.counts.failed}`,
    "",
  ];
  for (const e of pack.entries) {
    lines.push(`## ${e.question}`, "", `Verdict: **${e.verdict}** — ${e.reason}`, "");
    if (e.verdict === "filled" && e.suggestion) {
      lines.push("Suggested answer (paste after checking):", "", e.suggestion, "", `Evidence (${e.source}): “${e.evidenceQuote}”`, "");
    } else if (e.verdict === "yours") {
      lines.push("Yours to answer — no draft supplied.", "");
    } else {
      lines.push("No usable draft — the supplied evidence did not verify.", "");
    }
  }
  return lines.join("\n");
}

/** Validate an untrusted answers file (`--answers`). Fails loudly, names the entry. */
export function parseAnswerCandidates(raw: unknown): AnswerCandidate[] {
  if (!Array.isArray(raw)) throw new Error("answers: expected a JSON array of {question, suggestion?, evidenceQuote?, source?}");
  return raw.map((v, i) => {
    if (!v || typeof v !== "object" || Array.isArray(v)) throw new Error(`answers[${i}]: expected an object`);
    const o = v as Record<string, unknown>;
    if (typeof o.question !== "string" || !o.question.trim()) throw new Error(`answers[${i}].question must be a non-empty string`);
    for (const k of ["suggestion", "evidenceQuote", "source"] as const) {
      if (o[k] !== undefined && typeof o[k] !== "string") throw new Error(`answers[${i}].${k} must be a string`);
    }
    return {
      question: o.question,
      suggestion: o.suggestion as string | undefined,
      evidenceQuote: o.evidenceQuote as string | undefined,
      source: o.source as string | undefined,
    };
  });
}
