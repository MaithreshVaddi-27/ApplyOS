// Origin: clean-room 2026-12-06, cross-platform installer for ApplyOS skills and agents
// across per-project and global scopes and all supported coding-agent runtimes.
import {
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { basename, join, resolve } from "node:path";
import {
  ALL_RUNTIMES,
  findRepoRoot,
  resolveRuntimeTargets,
  type RuntimeTarget,
  type SupportedRuntime,
  writeFileAtomic,
} from "@applyos/core";

export interface SkillBundleSource {
  name: string;
  category: "career" | "portal" | "engineering";
  sourceDir: string;
}

export interface AgentBundleSource {
  name: string;
  runtime: "claude" | "opencode" | "codex";
  sourceFile: string;
}

export interface InstallOptions {
  scope: "global" | "project";
  cwd?: string;
  home?: string;
  env?: Record<string, string | undefined>;
  platform?: NodeJS.Platform;
  runtimes?: SupportedRuntime[];
  dryRun?: boolean;
  force?: boolean;
  includePortalSkills?: boolean;
  includeEngineeringSkills?: boolean;
  repoRoot?: string;
}

export interface PlannedAction {
  kind: "skill" | "agent";
  runtime: SupportedRuntime;
  name: string;
  source: string;
  destination: string;
  status: "installed" | "updated" | "planned" | "skipped-same-path" | "skipped-user-owned";
}

export interface InstallOutcome {
  scope: "global" | "project";
  dryRun: boolean;
  skillsCount: number;
  agentsCount: number;
  targets: RuntimeTarget[];
  actions: PlannedAction[];
  manifestPaths: string[];
}

export interface InstallManifest {
  schemaVersion: number;
  installedAt: string;
  scope: "global" | "project";
  skills: string[];
  agents: string[];
}

const MANIFEST_FILE = ".applyos-manifest.json";

function discoverRepoRoot(explicit?: string): string {
  const found = explicit ?? findRepoRoot(import.meta.dir);
  if (!found) {
    throw new Error("cannot locate ApplyOS skills source root (AGENTS.md not found)");
  }
  return found;
}

/** Enumerate all skills bundled inside ApplyOS (career, portal CLIs, engineering). */
export function discoverBundledSkills(
  repoRoot: string,
  options: { includePortalSkills?: boolean; includeEngineeringSkills?: boolean } = {},
): SkillBundleSource[] {
  const out: SkillBundleSource[] = [];
  const seen = new Set<string>();

  const claudeSkills = join(repoRoot, ".claude", "skills");
  if (existsSync(claudeSkills)) {
    for (const entry of readdirSync(claudeSkills, { withFileTypes: true })) {
      if (!entry.isDirectory()) continue;
      const dir = join(claudeSkills, entry.name);
      if (!existsSync(join(dir, "SKILL.md"))) continue;
      out.push({ name: entry.name, category: "career", sourceDir: dir });
      seen.add(entry.name);
    }
  }

  if (options.includeEngineeringSkills !== false) {
    const bundledEng = join(repoRoot, "applyos", "skills");
    if (existsSync(bundledEng)) {
      for (const entry of readdirSync(bundledEng, { withFileTypes: true })) {
        if (!entry.isDirectory() || seen.has(entry.name)) continue;
        const dir = join(bundledEng, entry.name);
        if (!existsSync(join(dir, "SKILL.md"))) continue;
        out.push({ name: entry.name, category: "engineering", sourceDir: dir });
        seen.add(entry.name);
      }
    }
  }

  if (options.includePortalSkills !== false) {
    const portalRoot = join(repoRoot, ".agents", "skills");
    if (existsSync(portalRoot)) {
      for (const entry of readdirSync(portalRoot, { withFileTypes: true })) {
        if (!entry.isDirectory() || seen.has(entry.name)) continue;
        if (!entry.name.endsWith("-search")) continue;
        const dir = join(portalRoot, entry.name);
        if (!existsSync(join(dir, "SKILL.md"))) continue;
        out.push({ name: entry.name, category: "portal", sourceDir: dir });
        seen.add(entry.name);
      }
    }
  }

  return out.sort((a, b) => a.name.localeCompare(b.name));
}

/** Enumerate all read-only subagent definitions bundled inside ApplyOS. */
export function discoverBundledAgents(repoRoot: string): AgentBundleSource[] {
  const out: AgentBundleSource[] = [];
  const specs: Array<{ runtime: "claude" | "opencode" | "codex"; dir: string; ext: string }> = [
    { runtime: "claude", dir: join(repoRoot, ".claude", "agents"), ext: ".md" },
    { runtime: "opencode", dir: join(repoRoot, ".opencode", "agent"), ext: ".md" },
    { runtime: "codex", dir: join(repoRoot, ".codex", "agents"), ext: ".toml" },
  ];
  for (const s of specs) {
    if (!existsSync(s.dir)) continue;
    for (const entry of readdirSync(s.dir, { withFileTypes: true })) {
      if (!entry.isFile() || !entry.name.endsWith(s.ext)) continue;
      out.push({
        name: entry.name,
        runtime: s.runtime,
        sourceFile: join(s.dir, entry.name),
      });
    }
  }
  return out;
}

function copySkillDirectory(src: string, dest: string): void {
  cpSync(src, dest, {
    recursive: true,
    force: true,
    filter: (sourcePath) => basename(sourcePath) !== "node_modules",
  });
}

function readManifest(dir: string): InstallManifest | null {
  const path = join(dir, MANIFEST_FILE);
  if (!existsSync(path)) return null;
  try {
    return JSON.parse(readFileSync(path, "utf8")) as InstallManifest;
  } catch {
    return null;
  }
}

function writeManifest(dir: string, manifest: InstallManifest): string {
  const path = join(dir, MANIFEST_FILE);
  writeFileAtomic(path, JSON.stringify(manifest, null, 2) + "\n");
  return path;
}

/**
 * Install ApplyOS skills and agents globally or into a target project
 * across all requested coding-agent runtimes.
 */
export function installSkillsAndAgents(options: InstallOptions): InstallOutcome {
  const repoRoot = discoverRepoRoot(options.repoRoot);
  const runtimes = options.runtimes?.length ? options.runtimes : [...ALL_RUNTIMES];
  const targets = resolveRuntimeTargets({
    scope: options.scope,
    cwd: options.cwd,
    home: options.home,
    env: options.env,
    platform: options.platform,
    runtimes,
  });

  const skills = discoverBundledSkills(repoRoot, {
    includePortalSkills: options.includePortalSkills,
    includeEngineeringSkills: options.includeEngineeringSkills,
  });
  const agents = discoverBundledAgents(repoRoot);

  const actions: PlannedAction[] = [];
  const manifestPaths: string[] = [];
  const visitedSkillDirs = new Set<string>();
  const visitedAgentDirs = new Set<string>();

  for (const target of targets) {
    const absSkillsDir = resolve(target.skillsDir);
    if (!visitedSkillDirs.has(absSkillsDir)) {
      visitedSkillDirs.add(absSkillsDir);
      const prevManifest = readManifest(absSkillsDir);
      const ownedSkills = new Set(prevManifest?.skills ?? []);
      if (!options.dryRun) mkdirSync(absSkillsDir, { recursive: true });
      const installedNames: string[] = [];

      for (const skill of skills) {
        const dest = join(absSkillsDir, skill.name);
        if (resolve(skill.sourceDir) === resolve(dest)) {
          actions.push({
            kind: "skill",
            runtime: target.runtime,
            name: skill.name,
            source: skill.sourceDir,
            destination: dest,
            status: "skipped-same-path",
          });
          continue;
        }
        const existed = existsSync(dest);
        if (existed && !ownedSkills.has(skill.name) && !options.force) {
          actions.push({
            kind: "skill",
            runtime: target.runtime,
            name: skill.name,
            source: skill.sourceDir,
            destination: dest,
            status: "skipped-user-owned",
          });
          continue;
        }
        if (!options.dryRun) copySkillDirectory(skill.sourceDir, dest);
        installedNames.push(skill.name);
        actions.push({
          kind: "skill",
          runtime: target.runtime,
          name: skill.name,
          source: skill.sourceDir,
          destination: dest,
          status: options.dryRun ? "planned" : existed ? "updated" : "installed",
        });
      }

      const finalSkills = [
        ...new Set([
          ...[...ownedSkills.values()].filter((s) => existsSync(join(absSkillsDir, s))),
          ...installedNames,
        ]),
      ];
      if (!options.dryRun && finalSkills.length > 0) {
        manifestPaths.push(
          writeManifest(absSkillsDir, {
            schemaVersion: 1,
            installedAt: new Date().toISOString(),
            scope: options.scope,
            skills: finalSkills,
            agents: [],
          }),
        );
      }
    }

    if (target.agentsDir) {
      const absAgentsDir = resolve(target.agentsDir);
      if (!visitedAgentDirs.has(absAgentsDir)) {
        visitedAgentDirs.add(absAgentsDir);
        const matchingAgents = agents.filter((a) => a.runtime === target.runtime);
        if (matchingAgents.length > 0) {
          const prevAgentManifest = readManifest(absAgentsDir);
          const ownedAgents = new Set(prevAgentManifest?.agents ?? []);
          if (!options.dryRun) mkdirSync(absAgentsDir, { recursive: true });
          const installedAgentNames: string[] = [];
          for (const agent of matchingAgents) {
            const dest = join(absAgentsDir, agent.name);
            if (resolve(agent.sourceFile) === resolve(dest)) {
              actions.push({
                kind: "agent",
                runtime: target.runtime,
                name: agent.name,
                source: agent.sourceFile,
                destination: dest,
                status: "skipped-same-path",
              });
              continue;
            }
            const existed = existsSync(dest);
            if (existed && !ownedAgents.has(agent.name) && !options.force) {
              actions.push({
                kind: "agent",
                runtime: target.runtime,
                name: agent.name,
                source: agent.sourceFile,
                destination: dest,
                status: "skipped-user-owned",
              });
              continue;
            }
            if (!options.dryRun) cpSync(agent.sourceFile, dest, { force: true });
            installedAgentNames.push(agent.name);
            actions.push({
              kind: "agent",
              runtime: target.runtime,
              name: agent.name,
              source: agent.sourceFile,
              destination: dest,
              status: options.dryRun ? "planned" : existed ? "updated" : "installed",
            });
          }
          const finalAgents = [
            ...new Set([
              ...[...ownedAgents.values()].filter((a) => existsSync(join(absAgentsDir, a))),
              ...installedAgentNames,
            ]),
          ];
          if (!options.dryRun && finalAgents.length > 0) {
            manifestPaths.push(
              writeManifest(absAgentsDir, {
                schemaVersion: 1,
                installedAt: new Date().toISOString(),
                scope: options.scope,
                skills: [],
                agents: finalAgents,
              }),
            );
          }
        }
      }
    }
  }

  return {
    scope: options.scope,
    dryRun: Boolean(options.dryRun),
    skillsCount: skills.length,
    agentsCount: agents.length,
    targets,
    actions,
    manifestPaths,
  };
}

/**
 * Cleanly remove only the skills and agents recorded by ApplyOS's manifest,
 * leaving all user-owned third-party skills untouched.
 */
export function uninstallSkillsAndAgents(options: {
  scope: "global" | "project";
  cwd?: string;
  home?: string;
  env?: Record<string, string | undefined>;
  platform?: NodeJS.Platform;
  runtimes?: SupportedRuntime[];
}): { removed: string[] } {
  const runtimes = options.runtimes?.length ? options.runtimes : [...ALL_RUNTIMES];
  const targets = resolveRuntimeTargets({
    scope: options.scope,
    cwd: options.cwd,
    home: options.home,
    env: options.env,
    platform: options.platform,
    runtimes,
  });

  const removed: string[] = [];
  const seenDirs = new Set<string>();
  const cleanDir = (dir: string | null) => {
    if (!dir) return;
    const abs = resolve(dir);
    if (seenDirs.has(abs)) return;
    seenDirs.add(abs);
    const manifestPath = join(abs, MANIFEST_FILE);
    if (!existsSync(manifestPath)) return;
    try {
      const m = JSON.parse(readFileSync(manifestPath, "utf8")) as InstallManifest;
      for (const s of m.skills ?? []) {
        const p = join(abs, s);
        if (existsSync(p)) {
          rmSync(p, { recursive: true, force: true });
          removed.push(p);
        }
      }
      for (const a of m.agents ?? []) {
        const p = join(abs, a);
        if (existsSync(p)) {
          rmSync(p, { force: true });
          removed.push(p);
        }
      }
      rmSync(manifestPath, { force: true });
    } catch {
      /* malformed manifest is ignored rather than deleting unknown user dirs */
    }
  };

  for (const t of targets) {
    cleanDir(t.skillsDir);
    cleanDir(t.agentsDir);
  }
  return { removed };
}
