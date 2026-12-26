// Origin: clean-room 2026-12-06, standalone LaTeX resume generator using whatever
// LaTeX installation the user already has (lualatex, xelatex, pdflatex, or custom).
import { mkdirSync, readFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import {
  compileLatex,
  detectLatexEngines,
  writeFileAtomic,
  type LatexCompileResult,
  type LatexEngineName,
} from "@applyos/core";
import type { ApplicationPack, Profile } from "@applyos/docgen";

export interface BuildResumeDocumentOptions {
  pack: ApplicationPack;
  profile: Profile;
  outDir: string;
  compile?: boolean;
  engine?: LatexEngineName;
  templatePath?: string;
  customCommand?: string;
}

export interface BuildResumeDocumentResult {
  slug: string;
  markdownPath: string;
  texPath: string;
  pdfPath: string | null;
  compiled: LatexCompileResult | null;
  templateKind: "moderncv" | "standalone" | "custom";
}

/** Escape arbitrary candidate/job text so it cannot break LaTeX parsing or inject commands. */
export function escapeLatex(raw: string): string {
  return String(raw)
    .replace(/\\/g, "\\textbackslash{}")
    .replace(/([#$%&_{}])/g, "\\$1")
    .replace(/~/g, "\\textasciitilde{}")
    .replace(/\^/g, "\\textasciicircum{}");
}

function safeSlug(company: string, title: string, id: string): string {
  const clean = `${company}-${title}-${id}`
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 72);
  return clean || "application";
}

function splitName(fullName: string): { first: string; last: string } {
  const parts = fullName.trim().split(/\s+/).filter(Boolean);
  if (parts.length <= 1) return { first: parts[0] || "Candidate", last: "" };
  return { first: parts.slice(0, -1).join(" "), last: parts[parts.length - 1] };
}

function renderCustomTemplate(templateTex: string, pack: ApplicationPack, profile: Profile): string {
  const { first, last } = splitName(profile.name);
  const bullets = pack.traces.map((t) => `\\item ${escapeLatex(t.claim)}`).join("\n");
  const skills = (profile.skills ?? []).map(escapeLatex).join(", ");
  return templateTex
    .replace(/\{\{NAME\}\}/g, escapeLatex(profile.name))
    .replace(/\{\{FIRST_NAME\}\}/g, escapeLatex(first))
    .replace(/\{\{LAST_NAME\}\}/g, escapeLatex(last))
    .replace(/\{\{EMAIL\}\}/g, escapeLatex(profile.email))
    .replace(/\{\{PHONE\}\}/g, escapeLatex(profile.phone ?? ""))
    .replace(/\{\{LOCATION\}\}/g, escapeLatex(profile.location ?? ""))
    .replace(/\{\{TARGET_ROLE\}\}/g, escapeLatex(pack.posting.title))
    .replace(/\{\{TARGET_COMPANY\}\}/g, escapeLatex(pack.posting.company))
    .replace(/\{\{SUMMARY\}\}/g, escapeLatex(profile.summary ?? ""))
    .replace(/\{\{SKILLS\}\}/g, skills)
    .replace(/\{\{BULLETS\}\}/g, bullets);
}

/**
 * Render a clean LaTeX CV grounded exclusively in `pack` and `profile`.
 * Uses `moderncv` when installed on the user's TeX distribution, or falls
 * back cleanly to standard `article` class (minimal TeX Live / TinyTeX / MiKTeX).
 */
export function renderResumeLatex(
  pack: ApplicationPack,
  profile: Profile,
  options: { useModerncv?: boolean; customTemplate?: string } = {},
): { tex: string; templateKind: "moderncv" | "standalone" | "custom" } {
  if (options.customTemplate) {
    return {
      tex: renderCustomTemplate(options.customTemplate, pack, profile),
      templateKind: "custom",
    };
  }

  const { first, last } = splitName(profile.name);
  const email = escapeLatex(profile.email);
  const phone = profile.phone ? escapeLatex(profile.phone) : "";
  const location = profile.location ? escapeLatex(profile.location) : "";
  const summary = profile.summary ? escapeLatex(profile.summary) : "";
  const skillsLine = profile.skills.length > 0 ? profile.skills.map(escapeLatex).join(", ") : "";

  const bulletItems = pack.traces.length > 0
    ? pack.traces.map((t) => `  \\item ${escapeLatex(t.claim)}`).join("\n")
    : "  \\item No matching experience bullets provided in profile.";

  const expBlocks = profile.experience
    .map((exp) => {
      const items = exp.bullets
        .map((b) => `  \\item ${escapeLatex(b.text)}`)
        .join("\n");
      return `\\textbf{${escapeLatex(exp.role)}} --- ${escapeLatex(exp.company)} (${escapeLatex(exp.period)})\n\\begin{itemize}\n${items || "  \\item \\relax"}\n\\end{itemize}`;
    })
    .join("\n\n");

  const eduBlocks = profile.education
    .map((edu) => {
      const yr = edu.year ? ` (${escapeLatex(edu.year)})` : "";
      return `\\item \\textbf{${escapeLatex(edu.degree)}} --- ${escapeLatex(edu.school)}${yr}`;
    })
    .join("\n");

  if (options.useModerncv) {
    const tex = `\\documentclass[11pt,a4paper,sans]{moderncv}
\\moderncvstyle{banking}
\\moderncvcolor{blue}
\\usepackage[utf8]{inputenc}
\\usepackage[scale=0.80]{geometry}
\\name{${escapeLatex(first)}}{${escapeLatex(last || first)}}
${location ? `\\address{${location}}{}{}` : ""}
${phone ? `\\phone[mobile]{${phone}}` : ""}
\\email{${email}}

\\begin{document}
\\makecvtitle

${summary ? `\\section{Profile Summary}\n${summary}\n` : ""}
${skillsLine ? `\\section{Core Skills}\n${skillsLine}\n` : ""}
\\section{Relevant Highlights}
\\begin{itemize}
${bulletItems}
\\end{itemize}

${expBlocks ? `\\section{Experience}\n${expBlocks}\n` : ""}
${eduBlocks ? `\\section{Education}\n\\begin{itemize}\n${eduBlocks}\n\\end{itemize}\n` : ""}
\\end{document}
`;
    return { tex, templateKind: "moderncv" };
  }

  // Minimal zero-extra-package fallback compatible with BasicTeX, TinyTeX, MiKTeX, and full TeX Live.
  const contactParts = [email, phone, location].filter(Boolean).join(" \\quad|\\quad ");
  const tex = `\\documentclass[11pt,a4paper]{article}
\\usepackage[T1]{fontenc}
\\usepackage[utf8]{inputenc}
\\usepackage[margin=0.7in]{geometry}
\\pagestyle{empty}
\\setlength{\\parindent}{0pt}

\\begin{document}
{\\LARGE \\textbf{${escapeLatex(profile.name)}}}\\\\[2pt]
${contactParts}

\\vspace{8pt}
${summary ? `\\section*{Profile Summary}\n${summary}\n` : ""}
${skillsLine ? `\\section*{Core Skills}\n${skillsLine}\n` : ""}
\\section*{Relevant Highlights}
\\begin{itemize}
${bulletItems}
\\end{itemize}

${expBlocks ? `\\section*{Experience}\n${expBlocks}\n` : ""}
${eduBlocks ? `\\section*{Education}\n\\begin{itemize}\n${eduBlocks}\n\\end{itemize}\n` : ""}
\\end{document}
`;
  return { tex, templateKind: "standalone" };
}

/**
 * Write `.md` and `.tex` resume outputs atomically and optionally compile `.tex`
 * to PDF using whichever LaTeX application the user already has installed.
 */
export function buildResumeDocument(options: BuildResumeDocumentOptions): BuildResumeDocumentResult {
  const outDir = resolve(options.outDir);
  mkdirSync(outDir, { recursive: true });
  const slug = safeSlug(options.pack.posting.company, options.pack.posting.title, options.pack.posting.id);

  const markdownPath = join(outDir, `${slug}-resume.md`);
  const texPath = join(outDir, `${slug}-cv.tex`);
  writeFileAtomic(markdownPath, options.pack.resumeMarkdown + "\n");

  let customTemplate: string | undefined;
  if (options.templatePath) {
    const absTpl = resolve(options.templatePath);
    customTemplate = readFileSync(absTpl, "utf8");
  }

  const discovery = detectLatexEngines({
    preferred: options.engine,
    customCommand: options.customCommand,
  });
  const { tex, templateKind } = renderResumeLatex(options.pack, options.profile, {
    useModerncv: discovery.moderncvAvailable && !customTemplate,
    customTemplate,
  });
  writeFileAtomic(texPath, tex);

  let compiled: LatexCompileResult | null = null;
  if (options.compile) {
    compiled = compileLatex(texPath, {
      outDir: dirname(texPath),
      engine: options.engine,
      customCommand: options.customCommand,
    });
  }

  return {
    slug,
    markdownPath,
    texPath,
    pdfPath: compiled?.pdfPath ?? null,
    compiled,
    templateKind,
  };
}
