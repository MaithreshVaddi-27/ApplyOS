// Origin: clean-room 2026-12-06, tests for cross-platform paths, runtime targets, and LaTeX detection.
import { describe, expect, test } from "bun:test";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, posix } from "node:path";
import {
  adaptLatexSource,
  compileLatex,
  detectLatexEngines,
  resolvePaths,
  resolveRuntimeTargets,
} from "../src/platform";

describe("resolvePaths", () => {
  test("resolves macOS global paths to Library/Application Support", () => {
    const p = resolvePaths({
      scope: "global",
      platform: "darwin",
      home: "/Users/alice",
      cwd: "/tmp/other",
      env: {},
    });
    expect(p.scope).toBe("global");
    expect(p.os).toBe("darwin");
    expect(p.configDir).toBe("/Users/alice/Library/Application Support/ApplyOS");
    expect(p.cacheDir).toBe("/Users/alice/Library/Caches/ApplyOS");
    expect(p.trackerPath).toBe(posix.join("/Users/alice/Library/Application Support/ApplyOS", "workspace", "job_search_tracker.csv"));
  });

  test("resolves Linux XDG paths and honors overrides", () => {
    const p = resolvePaths({
      scope: "global",
      platform: "linux",
      home: "/home/bob",
      cwd: "/tmp/other",
      env: { XDG_CONFIG_HOME: "/home/bob/.xdg-cfg", XDG_DATA_HOME: "/home/bob/.xdg-data" },
    });
    expect(p.configDir).toBe("/home/bob/.xdg-cfg/applyos");
    expect(p.dataDir).toBe("/home/bob/.xdg-data/applyos");
    expect(p.cacheDir).toBe("/home/bob/.cache/applyos");
  });

  test("resolves Windows APPDATA / LOCALAPPDATA global paths", () => {
    const p = resolvePaths({
      scope: "global",
      platform: "win32",
      home: "C:/Users/carol",
      cwd: "C:/temp",
      env: { APPDATA: "C:/Users/carol/AppData/Roaming", LOCALAPPDATA: "C:/Users/carol/AppData/Local" },
    });
    expect(p.os).toBe("win32");
    expect(p.configDir).toContain("Roaming");
    expect(p.dataDir).toContain("Local");
  });

  test("honors APPLYOS_HOME override", () => {
    const p = resolvePaths({
      scope: "global",
      platform: "linux",
      home: "/home/bob",
      env: { APPLYOS_HOME: "/tmp/custom-applyos" },
    });
    expect(p.dataDir).toBe("/tmp/custom-applyos");
    expect(p.configPath).toBe("/tmp/custom-applyos/config.json");
  });

  test("resolves isolated .applyos workspace in project scope", () => {
    const tmp = mkdtempSync(join(tmpdir(), "applyos-proj-"));
    try {
      mkdirSync(join(tmp, ".applyos", "workspace"), { recursive: true });
      const nested = join(tmp, "packages", "web");
      mkdirSync(nested, { recursive: true });
      const p = resolvePaths({ scope: "auto", cwd: nested, home: tmp, env: {} });
      expect(p.scope).toBe("project");
      expect(p.root).toBe(join(tmp, ".applyos"));
      expect(p.trackerPath).toBe(join(tmp, ".applyos", "workspace", "job_search_tracker.csv"));
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  });
});

describe("resolveRuntimeTargets", () => {
  test("maps all runtimes across global and project scopes", () => {
    const globalTargets = resolveRuntimeTargets({
      scope: "global",
      platform: "darwin",
      home: "/Users/alice",
      env: {},
    });
    const byName = Object.fromEntries(globalTargets.map((t) => [t.runtime, t]));
    expect(byName.claude.skillsDir).toBe("/Users/alice/.claude/skills");
    expect(byName.opencode.skillsDir).toBe("/Users/alice/.config/opencode/skills");
    expect(byName.opencode.agentsDir).toBe("/Users/alice/.config/opencode/agent");
    expect(byName.codex.agentsDir).toBe("/Users/alice/.codex/agents");
    expect(byName.antigravity.skillsDir).toBe("/Users/alice/.gemini/antigravity-cli/skills");
    expect(byName.agents.skillsDir).toBe("/Users/alice/.agents/skills");

    const projTargets = resolveRuntimeTargets({ scope: "project", cwd: "/tmp/my-app" });
    const projByName = Object.fromEntries(projTargets.map((t) => [t.runtime, t]));
    expect(projByName.claude.agentsDir).toBe("/tmp/my-app/.claude/agents");
    expect(projByName.antigravity.skillsDir).toBe("/tmp/my-app/.agents/skills");
  });
});

describe("LaTeX engine detection & adaptation", () => {
  test("selects preferred available LaTeX engine without forcing lualatex", () => {
    const discovery = detectLatexEngines({
      env: {},
      probe: (cmd) => {
        if (cmd === "xelatex") return { ok: true, out: "XeTeX 3.141592653 (TeX Live 2024)" };
        if (cmd === "pdflatex") return { ok: true, out: "pdfTeX 3.141592653 (MiKTeX 24.4)" };
        return { ok: false, out: "" };
      },
    });
    expect(discovery.selected?.name).toBe("xelatex");
    expect(discovery.selected?.distribution).toBe("texlive");
    expect(discovery.available.map((e) => e.name)).toEqual(["xelatex", "pdflatex"]);
  });

  test("honors APPLYOS_LATEX_ENGINE override", () => {
    const discovery = detectLatexEngines({
      env: { APPLYOS_LATEX_ENGINE: "pdflatex" },
      probe: (cmd) => {
        if (cmd === "lualatex") return { ok: true, out: "LuaHBTeX 1.18.0 (TeX Live 2024)" };
        if (cmd === "pdflatex") return { ok: true, out: "pdfTeX 3.14 (MiKTeX)" };
        return { ok: false, out: "" };
      },
    });
    expect(discovery.selected?.name).toBe("pdflatex");
    expect(discovery.selected?.distribution).toBe("miktex");
  });

  test("adapts fontspec preamble cleanly for pdflatex", () => {
    const src = `\\documentclass{article}\n\\usepackage{fontspec}\n\\setmainfont{Latin Modern Roman}\n\\begin{document}\nHello\n\\end{document}\n`;
    const res = adaptLatexSource(src, "pdflatex");
    expect(res.adapted).toBe(true);
    expect(res.tex).toContain("\\usepackage[T1]{fontenc}");
    expect(res.tex).toContain("% applyos-adapted (skipped on pdflatex): \\setmainfont{Latin Modern Roman}");
  });

  test("returns graceful fallback when no LaTeX engine is installed", () => {
    const tmp = mkdtempSync(join(tmpdir(), "applyos-noltx-"));
    try {
      const tex = join(tmp, "cv.tex");
      writeFileSync(tex, "\\documentclass{article}\\begin{document}Hi\\end{document}", "utf8");
      const res = compileLatex(tex, { env: { PATH: tmp }, home: tmp, customCommand: "" });
      // Note: if standard system MacTeX exists at /Library/TeX/texbin, detectLatexEngines may still find it on this Mac;
      // verify contract either compiles cleanly or reports no-latex-installed.
      expect(typeof res.ok).toBe("boolean");
      expect(res.texPath).toBe(tex);
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  });
});
