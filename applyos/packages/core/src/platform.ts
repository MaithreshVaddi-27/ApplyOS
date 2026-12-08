// Origin: clean-room 2026-12-06, cross-platform paths, multi-runtime targets,
// and existing-LaTeX detection. Zero runtime dependencies.
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { basename, dirname, extname, isAbsolute, join, posix, resolve, win32 } from "node:path";

export type PlatformOS = "darwin" | "linux" | "win32";
export type InstallScope = "auto" | "global" | "project";
export type SupportedRuntime = "claude" | "opencode" | "codex" | "agents" | "antigravity";
export type LatexEngineName = "lualatex" | "xelatex" | "pdflatex";
export type LatexDistribution = "mactex" | "texlive" | "tinytex" | "miktex" | "unknown";

export const ALL_RUNTIMES: readonly SupportedRuntime[] = [
  "claude",
  "opencode",
  "codex",
  "agents",
  "antigravity",
] as const;

export const LATEX_PREFERENCE: readonly LatexEngineName[] = [
  "lualatex",
  "xelatex",
  "pdflatex",
] as const;

export interface PathResolveOptions {
  scope?: InstallScope;
  cwd?: string;
  home?: string;
  env?: Record<string, string | undefined>;
  platform?: NodeJS.Platform;
  /** Optional CLI source dir to locate repo checkout when running from source. */
  moduleDir?: string;
}

export interface ResolvedPaths {
  scope: "global" | "project";
  os: PlatformOS;
  root: string;
  configDir: string;
  dataDir: string;
  cacheDir: string;
  workspaceDir: string;
  inputDir: string;
  outputDir: string;
  profileDir: string;
  trackerPath: string;
  seenPath: string;
  configPath: string;
  templateDir: string;
  repoRoot: string | null;
}

export interface RuntimeTarget {
  runtime: SupportedRuntime;
  skillsDir: string;
  agentsDir: string | null;
}

export interface LatexEngineInfo {
  name: LatexEngineName;
  command: string;
  version: string;
  distribution: LatexDistribution;
}

export interface LatexDiscovery {
  selected: LatexEngineInfo | null;
  available: LatexEngineInfo[];
  moderncvAvailable: boolean;
  pdftotextAvailable: boolean;
  customCommand: string | null;
}

export interface LatexCompileOptions {
  outDir?: string;
  engine?: LatexEngineName;
  preferred?: string;
  customCommand?: string;
  passes?: number;
  timeoutMs?: number;
  env?: Record<string, string | undefined>;
  platform?: NodeJS.Platform;
  home?: string;
}

export interface LatexCompileResult {
  ok: boolean;
  engine: LatexEngineName | "custom" | null;
  distribution: LatexDistribution | null;
  command: string | null;
  texPath: string;
  pdfPath: string | null;
  logPath: string | null;
  adapted: boolean;
  notes: string[];
  reason?: string;
}

export function normalizeOS(platform: NodeJS.Platform = process.platform): PlatformOS {
  if (platform === "darwin" || platform === "win32") return platform;
  return "linux";
}

/** Path operations for the *target* OS, not the host running this process. */
function pathForOs(os: PlatformOS) {
  return os === "win32" ? win32 : posix;
}

/**
 * Flavor picker: inputs that look like Windows paths (drive letter or
 * backslashes — e.g. real temp dirs on a Windows host) get win32 semantics
 * even when a POSIX platform is being simulated; everything else follows
 * the target OS. Keeps simulated-path tests and real-host paths both sane.
 */
function pathFlavor(os: PlatformOS, samples: string[]) {
  for (const s of samples) {
    if (!s) continue;
    if (/^[a-zA-Z]:[\\/]/.test(s) || s.includes("\\")) return win32;
    if (s.startsWith("/")) return posix;
  }
  return pathForOs(os);
}

function isRepoRoot(dir: string): boolean {
  return (
    existsSync(join(dir, "AGENTS.md")) &&
    existsSync(join(dir, ".claude")) &&
    existsSync(join(dir, "templates"))
  );
}

/** Walk upward from `startDir` looking for an ApplyOS source checkout. */
export function findRepoRoot(startDir: string = import.meta.dir): string | null {
  let cur = resolve(startDir);
  while (true) {
    if (isRepoRoot(cur)) return cur;
    const parent = dirname(cur);
    if (parent === cur) return null;
    cur = parent;
  }
}

/** Walk upward from `cwd` looking for a `.applyos` project directory. */
export function findProjectApplyosDir(cwd: string = process.cwd()): string | null {
  let cur = resolve(cwd);
  while (true) {
    const marker = join(cur, ".applyos");
    if (existsSync(marker)) return marker;
    const parent = dirname(cur);
    if (parent === cur) return null;
    cur = parent;
  }
}

function osGlobalDirs(
  os: PlatformOS,
  home: string,
  env: Record<string, string | undefined>,
): { configDir: string; dataDir: string; cacheDir: string } {
  const p = pathFlavor(os, [
    home,
    env.APPLYOS_HOME ?? "",
    env.APPDATA ?? "",
    env.LOCALAPPDATA ?? "",
    env.XDG_CONFIG_HOME ?? "",
    env.XDG_DATA_HOME ?? "",
    env.XDG_CACHE_HOME ?? "",
  ]);
  if (env.APPLYOS_HOME && env.APPLYOS_HOME.trim()) {
    const root = p.resolve(env.APPLYOS_HOME.trim());
    return { configDir: root, dataDir: root, cacheDir: p.join(root, "cache") };
  }
  if (os === "darwin") {
    const base = p.join(home, "Library", "Application Support", "ApplyOS");
    const cache = p.join(home, "Library", "Caches", "ApplyOS");
    return { configDir: base, dataDir: base, cacheDir: cache };
  }
  if (os === "win32") {
    const appData = env.APPDATA || p.join(home, "AppData", "Roaming");
    const localAppData = env.LOCALAPPDATA || p.join(home, "AppData", "Local");
    return {
      configDir: p.join(appData, "ApplyOS"),
      dataDir: p.join(localAppData, "ApplyOS", "data"),
      cacheDir: p.join(localAppData, "ApplyOS", "cache"),
    };
  }
  const xdgConfig = env.XDG_CONFIG_HOME || p.join(home, ".config");
  const xdgData = env.XDG_DATA_HOME || p.join(home, ".local", "share");
  const xdgCache = env.XDG_CACHE_HOME || p.join(home, ".cache");
  return {
    configDir: p.join(xdgConfig, "applyos"),
    dataDir: p.join(xdgData, "applyos"),
    cacheDir: p.join(xdgCache, "applyos"),
  };
}

/**
 * Resolve workspace, config, and data paths consistently across macOS, Linux,
 * and Windows in both per-project (`.applyos/` or repo checkout) and global mode.
 */
export function resolvePaths(options: PathResolveOptions = {}): ResolvedPaths {
  const os = normalizeOS(options.platform);
  const env = options.env ?? process.env;
  const home = options.home ?? (os === "win32" ? env.USERPROFILE || homedir() : env.HOME || homedir());
  const p = pathFlavor(os, [options.cwd ?? "", home]);
  const join = p.join;
  const cwd = p.resolve(options.cwd ?? process.cwd());
  const repoRoot = findRepoRoot(options.moduleDir ?? cwd) ?? findRepoRoot(import.meta.dir);

  const requestedScope = options.scope ?? (env.APPLYOS_SCOPE as InstallScope | undefined) ?? "auto";
  const existingProjectDir = findProjectApplyosDir(cwd);
  const cwdIsApplyosRepo = isRepoRoot(cwd) || (repoRoot !== null && cwd.startsWith(repoRoot) && !existingProjectDir);

  let effectiveScope: "global" | "project";
  if (requestedScope === "global") {
    effectiveScope = "global";
  } else if (requestedScope === "project") {
    effectiveScope = "project";
  } else if (existingProjectDir || cwdIsApplyosRepo) {
    effectiveScope = "project";
  } else {
    const globalDirs = osGlobalDirs(os, home, env);
    effectiveScope = existsSync(join(globalDirs.configDir, "config.json")) ? "global" : "project";
  }

  if (effectiveScope === "global") {
    const { configDir, dataDir, cacheDir } = osGlobalDirs(os, home, env);
    const workspaceDir = join(dataDir, "workspace");
    return {
      scope: "global",
      os,
      root: dataDir,
      configDir,
      dataDir,
      cacheDir,
      workspaceDir,
      inputDir: join(dataDir, "input"),
      outputDir: join(dataDir, "output"),
      profileDir: join(dataDir, "profile"),
      trackerPath: join(workspaceDir, "job_search_tracker.csv"),
      seenPath: join(workspaceDir, "seen_jobs.json"),
      configPath: join(configDir, "config.json"),
      templateDir: join(dataDir, "templates"),
      repoRoot,
    };
  }

  // Project scope: use repoRoot directly if inside a repo checkout without `.applyos`,
  // otherwise keep an isolated `.applyos/` workspace inside the user's project.
  const useRepoLayout = requestedScope !== "project" && cwdIsApplyosRepo && repoRoot !== null;
  if (useRepoLayout && repoRoot) {
    const workspaceDir = join(repoRoot, "workspace");
    return {
      scope: "project",
      os,
      root: repoRoot,
      configDir: join(repoRoot, ".applyos"),
      dataDir: repoRoot,
      cacheDir: join(repoRoot, ".applyos", "cache"),
      workspaceDir,
      inputDir: join(repoRoot, "input"),
      outputDir: join(repoRoot, "output"),
      profileDir: join(repoRoot, ".claude", "skills", "job-application-assistant"),
      trackerPath: join(workspaceDir, "job_search_tracker.csv"),
      seenPath: join(workspaceDir, "seen_jobs.json"),
      configPath: join(repoRoot, ".applyos", "config.json"),
      templateDir: join(repoRoot, "templates"),
      repoRoot,
    };
  }

  const root = existingProjectDir ?? join(cwd, ".applyos");
  const workspaceDir = join(root, "workspace");
  return {
    scope: "project",
    os,
    root,
    configDir: root,
    dataDir: root,
    cacheDir: join(root, "cache"),
    workspaceDir,
    inputDir: join(root, "input"),
    outputDir: join(root, "output"),
    profileDir: join(root, "profile"),
    trackerPath: join(workspaceDir, "job_search_tracker.csv"),
    seenPath: join(workspaceDir, "seen_jobs.json"),
    configPath: join(root, "config.json"),
    templateDir: repoRoot ? join(repoRoot, "templates") : join(root, "templates"),
    repoRoot,
  };
}

/**
 * Resolve agent & skill installation directories for all supported runtimes
 * across global (user home) or per-project scopes.
 */
export function resolveRuntimeTargets(options: {
  scope: "global" | "project";
  cwd?: string;
  home?: string;
  env?: Record<string, string | undefined>;
  platform?: NodeJS.Platform;
  runtimes?: readonly SupportedRuntime[];
}): RuntimeTarget[] {
  const os = normalizeOS(options.platform);
  const env = options.env ?? process.env;
  const home = options.home ?? (os === "win32" ? env.USERPROFILE || homedir() : env.HOME || homedir());
  const p = pathFlavor(os, [options.cwd ?? "", home, env.XDG_CONFIG_HOME ?? "", env.APPDATA ?? ""]);
  const join = p.join;
  const projectBase = p.resolve(options.cwd ?? process.cwd());
  const runtimes = options.runtimes ?? ALL_RUNTIMES;

  const targets: RuntimeTarget[] = [];
  for (const runtime of runtimes) {
    if (options.scope === "project") {
      if (runtime === "claude") {
        targets.push({ runtime, skillsDir: join(projectBase, ".claude", "skills"), agentsDir: join(projectBase, ".claude", "agents") });
      } else if (runtime === "opencode") {
        targets.push({ runtime, skillsDir: join(projectBase, ".opencode", "skills"), agentsDir: join(projectBase, ".opencode", "agent") });
      } else if (runtime === "codex") {
        targets.push({ runtime, skillsDir: join(projectBase, ".codex", "skills"), agentsDir: join(projectBase, ".codex", "agents") });
      } else {
        // Portable AgentSkills (`.agents/skills`) is shared by ZCode, Antigravity project discovery, and OpenCode.
        targets.push({ runtime, skillsDir: join(projectBase, ".agents", "skills"), agentsDir: null });
      }
      continue;
    }

    if (runtime === "claude") {
      targets.push({ runtime, skillsDir: join(home, ".claude", "skills"), agentsDir: join(home, ".claude", "agents") });
    } else if (runtime === "opencode") {
      const configRoot = env.XDG_CONFIG_HOME || (os === "win32" ? env.APPDATA || join(home, ".config") : join(home, ".config"));
      targets.push({ runtime, skillsDir: join(configRoot, "opencode", "skills"), agentsDir: join(configRoot, "opencode", "agent") });
    } else if (runtime === "codex") {
      targets.push({ runtime, skillsDir: join(home, ".codex", "skills"), agentsDir: join(home, ".codex", "agents") });
    } else if (runtime === "antigravity") {
      targets.push({ runtime, skillsDir: join(home, ".gemini", "antigravity-cli", "skills"), agentsDir: null });
    } else {
      targets.push({ runtime, skillsDir: join(home, ".agents", "skills"), agentsDir: null });
    }
  }
  return targets;
}

function classifyDistribution(commandPath: string, versionText: string): LatexDistribution {
  const hay = `${commandPath}\n${versionText}`.toLowerCase();
  if (hay.includes("miktex")) return "miktex";
  if (hay.includes("tinytex")) return "tinytex";
  if (hay.includes("mactex") || hay.includes("/library/tex/")) return "mactex";
  if (hay.includes("texlive") || hay.includes("tex live")) return "texlive";
  return "unknown";
}

function candidateTexDirs(os: PlatformOS, home: string, env: Record<string, string | undefined>): string[] {
  const dirs: string[] = [];
  if (env.APPLYOS_TEX_BIN) dirs.push(env.APPLYOS_TEX_BIN);

  const expandGlobFirstLevel = (base: string, tail: string): void => {
    if (!existsSync(base)) return;
    try {
      for (const entry of readdirSync(base, { withFileTypes: true })) {
        if (!entry.isDirectory()) continue;
        const p = tail ? join(base, entry.name, tail) : join(base, entry.name);
        if (existsSync(p)) dirs.push(p);
      }
    } catch {
      /* unreadable system dir is skipped cleanly */
    }
  };

  if (os === "darwin") {
    dirs.push("/Library/TeX/texbin", "/opt/homebrew/bin", "/usr/local/bin");
    expandGlobFirstLevel(join(home, "Library", "TinyTeX", "bin"), "");
    if (existsSync("/usr/local/texlive")) {
      try {
        for (const year of readdirSync("/usr/local/texlive", { withFileTypes: true })) {
          if (year.isDirectory()) expandGlobFirstLevel(join("/usr/local/texlive", year.name, "bin"), "");
        }
      } catch { /* ignore */ }
    }
  } else if (os === "win32") {
    const localAppData = env.LOCALAPPDATA || join(home, "AppData", "Local");
    const appData = env.APPDATA || join(home, "AppData", "Roaming");
    const pf = env.ProgramFiles || "C:\\Program Files";
    dirs.push(
      join(pf, "MiKTeX", "miktex", "bin", "x64"),
      join(localAppData, "Programs", "MiKTeX", "miktex", "bin", "x64"),
      join(appData, "TinyTeX", "bin", "windows"),
      join(home, ".TinyTeX", "bin", "windows"),
    );
    if (existsSync("C:\\texlive")) {
      try {
        for (const year of readdirSync("C:\\texlive", { withFileTypes: true })) {
          if (year.isDirectory()) {
            dirs.push(join("C:\\texlive", year.name, "bin", "windows"));
            dirs.push(join("C:\\texlive", year.name, "bin", "win32"));
          }
        }
      } catch { /* ignore */ }
    }
  } else {
    dirs.push("/usr/bin", "/usr/local/bin", join(home, ".TinyTeX", "bin", "x86_64-linux"), join(home, ".TinyTeX", "bin", "aarch64-linux"));
    expandGlobFirstLevel(join(home, ".TinyTeX", "bin"), "");
    if (existsSync("/usr/local/texlive")) {
      try {
        for (const year of readdirSync("/usr/local/texlive", { withFileTypes: true })) {
          if (year.isDirectory()) expandGlobFirstLevel(join("/usr/local/texlive", year.name, "bin"), "");
        }
      } catch { /* ignore */ }
    }
  }
  return dirs;
}

function findCommandCandidates(
  binaryName: string,
  os: PlatformOS,
  home: string,
  env: Record<string, string | undefined>,
): string[] {
  const candidates: string[] = [];
  const exe = os === "win32" ? `${binaryName}.exe` : binaryName;
  candidates.push(binaryName); // try PATH first via spawnSync
  for (const dir of candidateTexDirs(os, home, env)) {
    const full = join(dir, exe);
    if (existsSync(full) && !candidates.includes(full)) candidates.push(full);
  }
  return candidates;
}

function probeBinary(
  cmd: string,
  args: string[],
  env: Record<string, string | undefined>,
): { ok: boolean; out: string } {
  const cleanEnv = { ...process.env, ...env };
  const r = spawnSync(cmd, args, {
    encoding: "utf8",
    timeout: 5000,
    windowsHide: true,
    env: cleanEnv,
  });
  return { ok: r.status === 0, out: `${r.stdout ?? ""}\n${r.stderr ?? ""}`.trim() };
}

/**
 * Detect whatever LaTeX toolchain the user already has installed across macOS,
 * Linux, and Windows (`lualatex`, `xelatex`, `pdflatex` in MacTeX, TeX Live,
 * TinyTeX, or MiKTeX) without requiring any specific distribution.
 */
export function detectLatexEngines(options: {
  preferred?: string;
  customCommand?: string;
  env?: Record<string, string | undefined>;
  platform?: NodeJS.Platform;
  home?: string;
  probe?: (cmd: string, args: string[]) => { ok: boolean; out: string };
} = {}): LatexDiscovery {
  const os = normalizeOS(options.platform);
  const env = options.env ?? process.env;
  const home = options.home ?? (os === "win32" ? env.USERPROFILE || homedir() : env.HOME || homedir());
  const doProbe = options.probe ?? ((cmd: string, args: string[]) => probeBinary(cmd, args, env));

  const preferredRaw = (options.preferred ?? env.APPLYOS_LATEX_ENGINE ?? "").trim().toLowerCase();
  const order: LatexEngineName[] = [...LATEX_PREFERENCE];
  if (preferredRaw === "lualatex" || preferredRaw === "xelatex" || preferredRaw === "pdflatex") {
    order.sort((a, b) => (a === preferredRaw ? -1 : b === preferredRaw ? 1 : 0));
  }

  const available: LatexEngineInfo[] = [];
  for (const name of order) {
    const candidates = options.probe ? [name] : findCommandCandidates(name, os, home, env);
    for (const cmd of candidates) {
      const res = doProbe(cmd, ["--version"]);
      if (res.ok && res.out) {
        const firstLine = res.out.split(/\r?\n/)[0]?.trim() ?? res.out;
        available.push({
          name,
          command: cmd,
          version: firstLine,
          distribution: classifyDistribution(cmd, res.out),
        });
        break;
      }
    }
  }

  const customCommand = (options.customCommand ?? env.APPLYOS_LATEX_CMD ?? "").trim() || null;
  const moderncvAvailable = doProbe("kpsewhich", ["moderncv.cls"]).ok;
  const pdftotextAvailable = doProbe("pdftotext", ["-v"]).ok;

  return {
    selected: available[0] ?? null,
    available,
    moderncvAvailable,
    pdftotextAvailable,
    customCommand,
  };
}

/**
 * Adapt LuaLaTeX/XeLaTeX-oriented preamble lines cleanly when compiling with
 * `pdflatex`, preserving all CV content intact.
 */
export function adaptLatexSource(
  tex: string,
  engine: LatexEngineName,
): { tex: string; adapted: boolean; notes: string[] } {
  if (engine !== "pdflatex") {
    return { tex, adapted: false, notes: [] };
  }
  const notes: string[] = [];
  let out = tex;
  if (/\\usepackage(?:\[[^\]]*\])?\{fontspec\}/.test(out)) {
    out = out.replace(
      /\\usepackage(?:\[[^\]]*\])?\{fontspec\}/g,
      "% applyos-adapted for pdflatex:\n\\usepackage[T1]{fontenc}\n\\usepackage[utf8]{inputenc}",
    );
    out = out.replace(
      /^[ \t]*(\\(?:setmainfont|setsansfont|setmonofont|defaultfontfeatures)[^\n]*)$/gm,
      "% applyos-adapted (skipped on pdflatex): $1",
    );
    notes.push("Replaced fontspec with fontenc/inputenc for pdflatex compatibility");
  }
  if (/\\usepackage(?:\[[^\]]*\])?\{unicode-math\}/.test(out)) {
    out = out.replace(/\\usepackage(?:\[[^\]]*\])?\{unicode-math\}/g, "% applyos-adapted (skipped unicode-math on pdflatex)");
    notes.push("Skipped unicode-math for pdflatex compatibility");
  }
  return { tex: out, adapted: notes.length > 0, notes };
}

function parseCustomCommand(raw: string): { bin: string; baseArgs: string[] } | null {
  const trimmed = raw.trim();
  if (!trimmed || /[;&|`$<>]/.test(trimmed)) return null;
  const parts = trimmed.match(/(?:[^\s"]+|"[^"]*")+/g);
  if (!parts || parts.length === 0) return null;
  const unquote = (s: string) => (s.startsWith('"') && s.endsWith('"') ? s.slice(1, -1) : s);
  return { bin: unquote(parts[0]), baseArgs: parts.slice(1).map(unquote) };
}

/**
 * Compile a `.tex` document using whichever LaTeX engine the user already has
 * installed (`lualatex`, `xelatex`, `pdflatex`, or safe custom `APPLYOS_LATEX_CMD`).
 * Uses writable temp TEXMF cache dirs and disables `--shell-escape`.
 * If no LaTeX engine exists on the machine, returns `ok: false` gracefully
 * with `.tex` preserved rather than throwing.
 */
export function compileLatex(
  texPath: string,
  options: LatexCompileOptions = {},
): LatexCompileResult {
  const absTex = resolve(texPath);
  if (!existsSync(absTex)) {
    return {
      ok: false,
      engine: null,
      distribution: null,
      command: null,
      texPath: absTex,
      pdfPath: null,
      logPath: null,
      adapted: false,
      notes: [`TeX source not found: ${absTex}`],
      reason: "tex-not-found",
    };
  }

  const discovery = detectLatexEngines({
    preferred: options.engine ?? options.preferred,
    customCommand: options.customCommand,
    env: options.env,
    platform: options.platform,
    home: options.home,
  });

  const outDir = resolve(options.outDir ?? dirname(absTex));
  mkdirSync(outDir, { recursive: true });
  const stem = basename(absTex, extname(absTex));
  const pdfPath = join(outDir, `${stem}.pdf`);
  const logPath = join(outDir, `${stem}.log`);

  const env: Record<string, string | undefined> = { ...process.env, ...(options.env ?? {}) };
  // Provide writable cache dirs so MacTeX/TeX Live LuaTeX font cache works even under sandboxed HOME.
  const texmfCacheRoot = join(tmpdir(), "applyos-texmf");
  const texmfVar = env.TEXMFVAR || join(texmfCacheRoot, "var");
  const texmfConfig = env.TEXMFCONFIG || join(texmfCacheRoot, "config");
  const texmfCache = env.TEXMFCACHE || join(texmfCacheRoot, "cache");
  for (const d of [texmfVar, texmfConfig, texmfCache]) mkdirSync(d, { recursive: true });
  const execEnv: Record<string, string | undefined> = { ...env, TEXMFVAR: texmfVar, TEXMFCONFIG: texmfConfig, TEXMFCACHE: texmfCache };

  if (discovery.customCommand) {
    const parsed = parseCustomCommand(discovery.customCommand);
    if (!parsed) {
      return {
        ok: false,
        engine: "custom",
        distribution: null,
        command: discovery.customCommand,
        texPath: absTex,
        pdfPath: null,
        logPath: null,
        adapted: false,
        notes: ["Custom LaTeX command contains unsupported shell metacharacters"],
        reason: "invalid-custom-command",
      };
    }
    const args = parsed.baseArgs.some((a) => a.includes("{tex}"))
      ? parsed.baseArgs.map((a) => a.replace(/\{tex\}/g, absTex).replace(/\{outdir\}/g, outDir))
      : [...parsed.baseArgs, "-interaction=nonstopmode", "-halt-on-error", "-no-shell-escape", `-output-directory=${outDir}`, absTex];
    const r = spawnSync(parsed.bin, args, {
      cwd: dirname(absTex),
      encoding: "utf8",
      timeout: options.timeoutMs ?? 60_000,
      windowsHide: true,
      env: execEnv,
    });
    const ok = r.status === 0 && existsSync(pdfPath);
    return {
      ok,
      engine: "custom",
      distribution: null,
      command: `${parsed.bin} ${args.join(" ")}`,
      texPath: absTex,
      pdfPath: ok ? pdfPath : null,
      logPath: existsSync(logPath) ? logPath : null,
      adapted: false,
      notes: ok ? ["Compiled with custom LaTeX command"] : [`Custom command exited ${r.status}`],
      reason: ok ? undefined : "compile-failed",
    };
  }

  const candidates = options.engine
    ? discovery.available.filter((e) => e.name === options.engine)
    : discovery.available;

  if (candidates.length === 0) {
    return {
      ok: false,
      engine: null,
      distribution: null,
      command: null,
      texPath: absTex,
      pdfPath: null,
      logPath: null,
      adapted: false,
      notes: [
        options.engine
          ? `Requested LaTeX engine "${options.engine}" was not found (detected: ${discovery.available.map((e) => e.name).join(", ") || "none"}).`
          : "No LaTeX engine found (checked lualatex, xelatex, pdflatex). Kept .tex and Markdown outputs; install MacTeX/TeX Live/TinyTeX/MiKTeX or compile manually.",
      ],
      reason: "no-latex-installed",
    };
  }

  const rawTex = readFileSync(absTex, "utf8");
  const passes = Math.max(1, Math.min(options.passes ?? 2, 3));
  const collectedNotes: string[] = [];
  let lastAttempt: LatexCompileResult | null = null;

  for (const chosen of candidates) {
    const adaptation = adaptLatexSource(rawTex, chosen.name);
    let compileTarget = absTex;
    if (adaptation.adapted) {
      const adaptedDir = join(outDir, ".applyos-tex");
      mkdirSync(adaptedDir, { recursive: true });
      compileTarget = join(adaptedDir, basename(absTex));
      writeFileSync(compileTarget, adaptation.tex, "utf8");
      for (const entry of readdirSync(dirname(absTex))) {
        if (/\.(cls|sty|bib)$/i.test(entry)) {
          copyFileSync(join(dirname(absTex), entry), join(adaptedDir, entry));
        }
      }
    }

    const args = [
      "-interaction=nonstopmode",
      "-halt-on-error",
      "-no-shell-escape",
      `-output-directory=${outDir}`,
      compileTarget,
    ];

    const attemptEnv: Record<string, string | undefined> = { ...execEnv };
    if (isAbsolute(chosen.command)) {
      const sep = normalizeOS(options.platform) === "win32" ? ";" : ":";
      attemptEnv.PATH = `${dirname(chosen.command)}${sep}${attemptEnv.PATH ?? ""}`;
    }

    let lastStatus: number | null = 0;
    for (let pass = 0; pass < passes; pass++) {
      const r = spawnSync(chosen.command, args, {
        cwd: dirname(absTex),
        encoding: "utf8",
        timeout: options.timeoutMs ?? 60_000,
        windowsHide: true,
        env: attemptEnv,
      });
      lastStatus = r.status;
      const outText = `${r.stdout ?? ""}\n${r.stderr ?? ""}`;
      if (lastStatus !== 0) break;
      if (!/Rerun to get/i.test(outText)) break;
    }

    const ok = lastStatus === 0 && existsSync(pdfPath);
    const notes = [...collectedNotes, ...adaptation.notes];
    if (ok) {
      notes.push(`Compiled with ${chosen.name} (${chosen.distribution})`);
      return {
        ok: true,
        engine: chosen.name,
        distribution: chosen.distribution,
        command: `${chosen.command} ${args.join(" ")}`,
        texPath: absTex,
        pdfPath,
        logPath: existsSync(logPath) ? logPath : null,
        adapted: adaptation.adapted,
        notes,
      };
    }

    collectedNotes.push(`${chosen.name} exited with status ${String(lastStatus)}`);
    lastAttempt = {
      ok: false,
      engine: chosen.name,
      distribution: chosen.distribution,
      command: `${chosen.command} ${args.join(" ")}`,
      texPath: absTex,
      pdfPath: null,
      logPath: existsSync(logPath) ? logPath : null,
      adapted: adaptation.adapted,
      notes: [...collectedNotes],
      reason: "compile-failed",
    };
  }

  return lastAttempt!;
}
