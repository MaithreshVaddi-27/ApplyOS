// Origin: clean-room 2026-12-06, standalone ApplyOS lifecycle commands:
// `applyos init`, `applyos setup`, and `applyos report`.
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import {
  detectLatexEngines,
  loadTrackerFile,
  resolvePaths,
  TRACKER_COLUMNS,
  writeFileAtomic,
  type InstallScope,
  type LatexEngineName,
  type ResolvedPaths,
  type SupportedRuntime,
} from "@applyos/core";
import { loadProfileFile, PROFILE_SCHEMA_VERSION, validateProfile, type Profile } from "@applyos/docgen";
import { installSkillsAndAgents, type InstallOutcome } from "./skills.js";

export interface ApplyosConfig {
  schemaVersion: number;
  scope: "global" | "project";
  createdAt: string;
  updatedAt: string;
  latex: {
    engine: LatexEngineName | null;
    customCommand?: string | null;
    templatePath?: string | null;
  };
}

export interface InitOptions {
  scope: "global" | "project";
  cwd?: string;
  home?: string;
  env?: Record<string, string | undefined>;
  platform?: NodeJS.Platform;
  installSkills?: boolean;
  runtimes?: SupportedRuntime[];
  dryRun?: boolean;
  repoRoot?: string;
}

export interface InitOutcome {
  paths: ResolvedPaths;
  configPath: string;
  profilePath: string;
  trackerPath: string;
  detectedLatex: string | null;
  skillsOutcome: InstallOutcome | null;
}

function starterProfile(paths: ResolvedPaths): Profile {
  return {
    schemaVersion: PROFILE_SCHEMA_VERSION,
    name: "Your Name",
    email: "you@example.com",
    location: "Bengaluru, India",
    stage: "fresher",
    skills: ["Python", "SQL", "TypeScript"],
    experience: [],
    education: [],
    summary: "Run `applyos setup` to populate your candidate profile.",
    source: { profile: join(paths.profileDir, "profile.json") },
  };
}

function readExistingConfig(configPath: string): ApplyosConfig | null {
  if (!existsSync(configPath)) return null;
  try {
    return JSON.parse(readFileSync(configPath, "utf8")) as ApplyosConfig;
  } catch {
    return null;
  }
}

/**
 * Initialize ApplyOS directories, starter config/tracker, and (by default)
 * bundled skills + agents either globally or inside the current project.
 */
export function runInit(options: InitOptions): InitOutcome {
  const paths = resolvePaths({
    scope: options.scope,
    cwd: options.cwd,
    home: options.home,
    env: options.env,
    platform: options.platform,
    moduleDir: import.meta.dir,
  });

  const discovery = detectLatexEngines({ env: options.env, platform: options.platform, home: options.home });
  const profilePath = join(paths.profileDir, "profile.json");

  if (!options.dryRun) {
    for (const d of [paths.configDir, paths.dataDir, paths.cacheDir, paths.workspaceDir, paths.inputDir, paths.outputDir, paths.profileDir]) {
      mkdirSync(d, { recursive: true });
    }
    const existing = readExistingConfig(paths.configPath);
    const now = new Date().toISOString();
    const cfg: ApplyosConfig = {
      schemaVersion: 1,
      scope: paths.scope,
      createdAt: existing?.createdAt ?? now,
      updatedAt: now,
      latex: {
        engine: existing?.latex?.engine ?? discovery.selected?.name ?? null,
        customCommand: existing?.latex?.customCommand ?? discovery.customCommand,
        templatePath: existing?.latex?.templatePath ?? null,
      },
    };
    writeFileAtomic(paths.configPath, JSON.stringify(cfg, null, 2) + "\n");

    if (!existsSync(paths.trackerPath)) {
      writeFileAtomic(paths.trackerPath, TRACKER_COLUMNS.join(",") + "\n");
    }
    if (!existsSync(paths.seenPath)) {
      writeFileAtomic(paths.seenPath, JSON.stringify({ version: 1, seen: {} }, null, 2) + "\n");
    }
    if (!existsSync(profilePath)) {
      writeFileAtomic(profilePath, JSON.stringify(starterProfile(paths), null, 2) + "\n");
    }
  }

  let skillsOutcome: InstallOutcome | null = null;
  if (options.installSkills !== false) {
    try {
      skillsOutcome = installSkillsAndAgents({
        scope: options.scope,
        cwd: options.cwd,
        home: options.home,
        env: options.env,
        platform: options.platform,
        runtimes: options.runtimes,
        dryRun: options.dryRun,
        repoRoot: options.repoRoot,
      });
    } catch {
      skillsOutcome = null;
    }
  }

  return {
    paths,
    configPath: paths.configPath,
    profilePath,
    trackerPath: paths.trackerPath,
    detectedLatex: discovery.selected ? `${discovery.selected.name} (${discovery.selected.distribution})` : null,
    skillsOutcome,
  };
}

export interface SetupOptions {
  scope?: InstallScope;
  name?: string;
  email?: string;
  phone?: string;
  location?: string;
  summary?: string;
  stage?: Profile["stage"];
  skills?: string[];
  gradYear?: number;
  stipendFloor?: number;
  ctcFloor?: number;
  latexEngine?: LatexEngineName;
  latexTemplate?: string;
  cwd?: string;
  home?: string;
  env?: Record<string, string | undefined>;
  platform?: NodeJS.Platform;
}

/**
 * Agent-free standalone setup: updates `profile.json` and `config.json` in
 * either global or project scope without needing any AI coding assistant.
 */
export function runSetup(options: SetupOptions): {
  profilePath: string;
  configPath: string;
  profile: Profile;
  warnings: string[];
} {
  const effectiveScope: "global" | "project" = options.scope === "global" ? "global" : "project";
  const initOut = runInit({
    scope: effectiveScope,
    cwd: options.cwd,
    home: options.home,
    env: options.env,
    platform: options.platform,
    installSkills: false,
  });

  const existing = existsSync(initOut.profilePath)
    ? loadProfileFile(initOut.profilePath).profile
    : starterProfile(initOut.paths);

  const merged: Profile = {
    ...existing,
    schemaVersion: PROFILE_SCHEMA_VERSION,
    name: options.name?.trim() || existing.name,
    email: options.email?.trim() || existing.email,
    phone: options.phone?.trim() ?? existing.phone,
    location: options.location?.trim() ?? existing.location,
    summary: options.summary?.trim() ?? existing.summary,
    stage: options.stage ?? existing.stage,
    skills: options.skills?.length ? options.skills : existing.skills,
    gradYear: options.gradYear ?? existing.gradYear,
    stipendFloor: options.stipendFloor ?? existing.stipendFloor,
    ctcFloor: options.ctcFloor ?? existing.ctcFloor,
    source: { profile: initOut.profilePath, generated: new Date().toISOString().slice(0, 10) },
  };
  if (merged.stipendFloor !== undefined || merged.ctcFloor !== undefined) {
    merged.salary = {
      stipendFloor: merged.stipendFloor,
      ctcFloor: merged.ctcFloor,
    };
  }

  const validated = validateProfile(merged, false);
  writeFileAtomic(initOut.profilePath, JSON.stringify(validated.profile, null, 2) + "\n");

  const existingCfg = readExistingConfig(initOut.configPath);
  if (existingCfg) {
    existingCfg.updatedAt = new Date().toISOString();
    if (options.latexEngine) existingCfg.latex.engine = options.latexEngine;
    if (options.latexTemplate) existingCfg.latex.templatePath = options.latexTemplate;
    writeFileAtomic(initOut.configPath, JSON.stringify(existingCfg, null, 2) + "\n");
  }

  return {
    profilePath: initOut.profilePath,
    configPath: initOut.configPath,
    profile: validated.profile,
    warnings: validated.warnings,
  };
}

function escapeHtml(text: string): string {
  return String(text)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

/** Generate a self-contained offline HTML application report from tracker + seen data. */
export function runReport(options: {
  scope?: InstallScope;
  outPath?: string;
  cwd?: string;
  home?: string;
  env?: Record<string, string | undefined>;
  platform?: NodeJS.Platform;
} = {}): { outPath: string; totalApplications: number; totalSeen: number } {
  const paths = resolvePaths({
    scope: options.scope ?? "auto",
    cwd: options.cwd,
    home: options.home,
    env: options.env,
    platform: options.platform,
    moduleDir: import.meta.dir,
  });

  const rows = existsSync(paths.trackerPath) ? loadTrackerFile(paths.trackerPath).rows : [];
  let totalSeen = 0;
  if (existsSync(paths.seenPath)) {
    try {
      const seenDoc = JSON.parse(readFileSync(paths.seenPath, "utf8")) as { seen?: Record<string, unknown> };
      totalSeen = Object.keys(seenDoc.seen ?? {}).length;
    } catch {
      totalSeen = 0;
    }
  }

  const counts = new Map<string, number>();
  for (const r of rows) counts.set(r.status, (counts.get(r.status) ?? 0) + 1);
  const summaryCards = [...counts.entries()]
    .map(([status, n]) => `<div class="card"><strong>${escapeHtml(status)}</strong><span>${n}</span></div>`)
    .join("");

  const tableRows = rows
    .map(
      (r) =>
        `<tr><td>${escapeHtml(r.fields.date ?? "")}</td><td>${escapeHtml(r.fields.company ?? "")}</td><td>${escapeHtml(r.fields.role ?? "")}</td><td>${escapeHtml(r.status)}</td><td>${escapeHtml(r.fields.notes ?? "")}</td></tr>`,
    )
    .join("\n");

  const html = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline';">
<title>ApplyOS Pipeline Report</title>
<style>
  body { font-family: system-ui, -apple-system, sans-serif; max-width: 980px; margin: 2rem auto; padding: 0 1rem; color: #111827; }
  h1 { margin-bottom: .25rem; }
  .meta { color: #4b5563; margin-bottom: 1.5rem; }
  .cards { display: flex; flex-wrap: wrap; gap: .75rem; margin-bottom: 1.5rem; }
  .card { border: 1px solid #e5e7eb; border-radius: 8px; padding: .75rem 1rem; min-width: 120px; display: flex; flex-direction: column; }
  table { width: 100%; border-collapse: collapse; font-size: .92rem; }
  th, td { border-bottom: 1px solid #e5e7eb; text-align: left; padding: .5rem .6rem; }
  th { background: #f9fafb; }
</style>
</head>
<body>
<h1>ApplyOS Pipeline Report</h1>
<p class="meta">Scope: ${escapeHtml(paths.scope)} (${escapeHtml(paths.os)}) · Tracked: ${rows.length} · Seen postings: ${totalSeen}</p>
<div class="cards">${summaryCards || '<div class="card"><strong>Empty</strong><span>0</span></div>'}</div>
<table>
  <thead><tr><th>Date</th><th>Company</th><th>Role</th><th>Status</th><th>Notes</th></tr></thead>
  <tbody>${tableRows || '<tr><td colspan="5">No applications tracked yet.</td></tr>'}</tbody>
</table>
</body>
</html>
`;

  const outPath = resolve(options.outPath ?? join(paths.outputDir, "report.html"));
  mkdirSync(dirname(outPath), { recursive: true });
  writeFileAtomic(outPath, html);
  return { outPath, totalApplications: rows.length, totalSeen };
}
