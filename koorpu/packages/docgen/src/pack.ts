// Origin: clean-room 2026-10-07, own pack design. Author: OpenCode agent.
import { scanPostingIntegrity, type IntegrityFinding, type JobPosting } from "@applyos/core";
import type { ScoredPosting } from "@applyos/matching";
import type { Profile } from "./profile.js";
import { buildManifest } from "./manifest.js";
import {
  buildAnswerPack,
  profileCorpus,
  renderAnswerPackMarkdown,
  type AnswerCandidate,
  type AnswerPack,
} from "./answer-pack.js";

export type { Profile } from "./profile.js";

export interface ClaimTrace {
  claim: string;
  /** Where in the profile this came from, e.g. "experience[0].bullets[2]". */
  source: string;
}

export interface ApplicationPack {
  posting: JobPosting;
  score: number;
  verdict: ScoredPosting["verdict"];
  /** Tailored resume in Markdown (PDF step renders from this in Phase 5). */
  resumeMarkdown: string;
  /** Short portal free-text pitch (≤600 chars). */
  pitch: string;
  /** Follow-up draft (never auto-sent). */
  followUp: string;
  /** Every resume bullet traced to its profile source. */
  traces: ClaimTrace[];
  /** Posting keywords the profile does not cover — visible gaps, never stuffed. */
  gaps: string[];
  /** Machine-checkable claim manifest, cross-checked against the compiled PDF. */
  manifest: import("./manifest.js").DocumentManifest;
  /** Phase 1.1 answer pack — present only when form questions were supplied. */
  answerPack?: AnswerPack;
  /** Paste-ready rendering of the answer pack. Present iff answerPack is. */
  answerPackMarkdown?: string;
  /**
   * Optional cover letter (Q-C mode, default OFF — the caller must opt in).
   * Present only when requested AND at least one claim traces to the
   * profile; a cover letter built on untraced bullets is never emitted.
   */
  coverLetterMarkdown?: string;
  /** Manifest for the cover letter (documentType "cover", 1-page budget). */
  coverManifest?: import("./manifest.js").DocumentManifest;
  /**
   * Deterministic posting-integrity findings (2026-12-11 re-audit). Present
   * only when the posting text carries hidden/instruction-shaped content;
   * surface to the user, never act on the flagged text as instructions.
   */
  integrityFindings?: IntegrityFinding[];
}

function words(text: string): string[] {
  return text.toLowerCase().replace(/[^a-z0-9+#. ]/g, " ").split(/\s+/).filter((w) => w.length > 3);
}

/** Posting keywords (title-weighted) the profile covers or misses. */
export function keywordGaps(title: string, description: string, skills: string[]): { covered: string[]; missing: string[] } {
  // Function words that are never real gaps — kept out of the missing list.
  const noise = new Set([
    "with", "will", "from", "have", "this", "that", "team", "work", "role",
    "your", "their", "join", "help", "strong", "passion", "driven", "ideal",
    "looking", "hiring", "dynamic", "growing", "every", "their", "about",
    "into", "across", "through", "more", "than", "also", "such",
    // Compensation/legal boilerplate is never a skill gap (manual-probe repro:
    // "Monthly stipend... Service bond applies" reported all five as gaps).
    "salary", "compensation", "stipend", "bond", "monthly", "month", "months",
    "apply", "applies", "indemnity", "notice", "period",
  ]);
  const freq = new Map<string, number>();
  for (const w of words(`${title} ${title}`)) freq.set(w, (freq.get(w) ?? 0) + 2);
  for (const w of words(description)) freq.set(w, (freq.get(w) ?? 0) + 1);
  const prof = new Set(skills.map((s) => s.toLowerCase()));
  const covered: string[] = [];
  const missing: string[] = [];
  for (const [w] of [...freq.entries()].sort((a, b) => b[1] - a[1]).slice(0, 12)) {
    const hit = [...prof].some((s) => s.includes(w) || w.includes(s));
    (hit ? covered : missing).push(w);
  }
  return { covered, missing: missing.filter((m) => !noise.has(m)).slice(0, 5) };
}

/** Order profile bullets by posting-keyword hits and return the top `take`; keep source refs. */
export function selectBullets(
  bullets: { text: string; source?: string }[],
  keywords: string[],
  take: number,
): { text: string; source: string }[] {
  const scored = bullets.map((b) => ({
    b,
    hits: keywords.filter((k) => b.text.toLowerCase().includes(k)).length,
  }));
  scored.sort((a, b) => b.hits - a.hits);
  // buildPack always assigns a positional source before calling this; an
  // absent one elsewhere becomes an empty trace rather than an invented ref.
  return scored.slice(0, take).map((s) => ({ text: s.b.text, source: s.b.source ?? "" }));
}

/** Build the full pack. Selection and ordering only — every line traces to the profile. */
export function buildPack(
  posting: JobPosting,
  description: string,
  scored: ScoredPosting,
  profile: Profile,
  answerCandidates?: AnswerCandidate[],
  cover = false,
): ApplicationPack {
  const { covered, missing } = keywordGaps(posting.title, description, profile.skills);
  const orderedSkills = [...profile.skills].sort((a, b) => {
    const ah = covered.includes(a.toLowerCase()) ? 0 : 1;
    const bh = covered.includes(b.toLowerCase()) ? 0 : 1;
    return ah - bh;
  });

  const traces: ClaimTrace[] = [];
  const expSections = profile.experience.map((e, ei) => {
    const picked = selectBullets(
      e.bullets.map((b, bi) => ({ ...b, source: `experience[${ei}].bullets[${bi}]` })),
      covered,
      4,
    );
    for (const p of picked) traces.push({ claim: p.text, source: p.source });
    return `### ${e.role} — ${e.company} (${e.period})\n${picked.map((p) => `- ${p.text}`).join("\n")}`;
  }).join("\n\n");

  const resumeMarkdown = [
    `# ${profile.name}`,
    [profile.email, profile.phone, profile.location].filter(Boolean).join(" · "),
    "",
    profile.summary ? `${profile.summary}\n` : "",
    "## Skills",
    orderedSkills.join(", "),
    "",
    "## Experience",
    expSections,
    "",
    "## Education",
    ...profile.education.map((e) => `- ${e.degree}, ${e.school}${e.year ? ` (${e.year})` : ""}`),
    ...(profile.links?.length ? ["", "## Links", ...profile.links.map((l) => `- ${l}`)] : []),
  ].filter((l) => l !== undefined).join("\n");

  const pitch =
    `Applying for ${posting.title} at ${posting.company}: ` +
    (covered.length
      ? `my strongest matches are ${covered.slice(0, 3).join(", ")}.`
      : `my background is a growth fit for this role.`) +
    ` ${profile.summary ?? ""}`;

  const followUp =
    `Hi — I applied for ${posting.title} at ${posting.company} a week ago and wanted to briefly follow up. ` +
    `The role matches my work in ${(covered.slice(0, 2).join(" and ") || "this area")}. Happy to share anything useful. Thanks!`;

  const pack = {
    posting, score: scored.score, verdict: scored.verdict, resumeMarkdown,
    pitch: pitch.slice(0, 600), followUp, traces, gaps: missing,
  };
  // Built last: the manifest describes the finished document, not the inputs.
  const out: ApplicationPack = { ...pack, manifest: buildManifest(pack) };
  const integrity = scanPostingIntegrity(description);
  if (integrity.length) out.integrityFindings = integrity;
  if (answerCandidates?.length) {
    out.answerPack = buildAnswerPack(answerCandidates, profileCorpus(profile));
    out.answerPackMarkdown = renderAnswerPackMarkdown(out.answerPack, posting.company ?? "", posting.title);
  }
  if (cover && traces.length) {
    const contact = [profile.email, profile.phone, profile.location].filter(Boolean).join(" · ");
    out.coverLetterMarkdown = [
      `# ${profile.name}`,
      contact,
      "",
      `Dear ${posting.company ?? "Hiring"} team,`,
      "",
      `I am applying for the ${posting.title} role at ${posting.company ?? ""}. My work most relevant to this posting includes:`,
      "",
      ...traces.slice(0, 3).map((t) => `- ${t.claim}`),
      "",
      "I would welcome the opportunity to discuss how this background fits your team. Thank you for your consideration.",
      "",
      profile.name,
    ].join("\n");
    out.coverManifest = buildManifest(
      { posting, traces, gaps: missing, resumeMarkdown: out.coverLetterMarkdown },
      { documentType: "cover", pageBudget: { document: "cover", pages: 1, required: 1 } },
    );
  }
  return out;
}
