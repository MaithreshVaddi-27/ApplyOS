// Origin: clean-room 2026-12-06, tests for standalone init, setup, report,
// skill installation (global & per-project), and existing-LaTeX document generation.
import { describe, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { buildPack, type Profile } from "@applyos/docgen";
import { scorePosting, runGates, type Candidate } from "@applyos/matching";
import type { JobPosting } from "@applyos/core";
import { runInit, runReport, runSetup } from "../src/init";
import {
  discoverBundledAgents,
  discoverBundledSkills,
  installSkillsAndAgents,
  uninstallSkillsAndAgents,
} from "../src/skills";
import { findRepoRoot } from "@applyos/core";
import { buildResumeDocument, escapeLatex, renderResumeLatex } from "../src/latex";

describe("standalone lifecycle (init / setup / report / skills)", () => {
  test("init --project and init --global isolate workspaces and install skills/agents", () => {
    const tmp = mkdtempSync(join(tmpdir(), "applyos-lifecycle-"));
    const home = join(tmp, "home");
    const project = join(tmp, "my-job-search");
    mkdirSync(home, { recursive: true });
    mkdirSync(project, { recursive: true });

    try {
      const globalInit = runInit({
        scope: "global",
        cwd: project,
        home,
        platform: "linux",
        env: { XDG_CONFIG_HOME: join(home, ".config"), XDG_DATA_HOME: join(home, ".local/share") },
      });
      expect(globalInit.paths.scope).toBe("global");
      expect(existsSync(globalInit.configPath)).toBe(true);
      expect(existsSync(globalInit.trackerPath)).toBe(true);
      expect(existsSync(globalInit.profilePath)).toBe(true);
      expect(globalInit.skillsOutcome?.skillsCount).toBeGreaterThanOrEqual(10);
      expect(existsSync(join(home, ".claude", "skills", "job-application-assistant", "SKILL.md"))).toBe(true);
      expect(existsSync(join(home, ".gemini", "antigravity-cli", "skills", "job-application-assistant", "SKILL.md"))).toBe(true);
      expect(existsSync(join(home, ".config", "opencode", "skills", "job-application-assistant", "SKILL.md"))).toBe(true);

      const projInit = runInit({
        scope: "project",
        cwd: project,
        home,
        platform: "darwin",
        env: {},
      });
      expect(projInit.paths.scope).toBe("project");
      expect(projInit.paths.root).toBe(join(project, ".applyos"));
      expect(existsSync(join(project, ".claude", "skills", "job-application-assistant", "SKILL.md"))).toBe(true);
      expect(existsSync(join(project, ".agents", "skills", "job-application-assistant", "SKILL.md"))).toBe(true);

      // Uninstall only removes ApplyOS manifest entries, keeping unrelated user skills intact.
      const customSkill = join(home, ".claude", "skills", "my-custom-skill");
      mkdirSync(customSkill, { recursive: true });
      writeFileSync(join(customSkill, "SKILL.md"), "# custom\n", "utf8");

      const removed = uninstallSkillsAndAgents({
        scope: "global",
        cwd: project,
        home,
        platform: "linux",
        env: { XDG_CONFIG_HOME: join(home, ".config"), XDG_DATA_HOME: join(home, ".local/share") },
      });
      expect(removed.removed.length).toBeGreaterThan(0);
      expect(existsSync(join(customSkill, "SKILL.md"))).toBe(true);
      expect(existsSync(join(home, ".claude", "skills", "job-application-assistant"))).toBe(false);
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  });

  test("setup creates valid profile and report escapes HTML safely", () => {
    const tmp = mkdtempSync(join(tmpdir(), "applyos-setup-"));
    try {
      const setupRes = runSetup({
        scope: "project",
        cwd: tmp,
        home: tmp,
        name: "Asha Rao",
        email: "asha@example.com",
        location: "Bengaluru, India",
        skills: ["Python", "SQL", "TypeScript"],
        stage: "fresher",
        gradYear: 2026,
      });
      expect(setupRes.profile.name).toBe("Asha Rao");
      expect(existsSync(setupRes.profilePath)).toBe(true);

      // Dry-run skill install writes nothing inside dry project.
      const dry = installSkillsAndAgents({
        scope: "project",
        cwd: join(tmp, "dry-target"),
        home: tmp,
        dryRun: true,
      });
      expect(dry.dryRun).toBe(true);
      expect(existsSync(join(tmp, "dry-target", ".claude"))).toBe(false);

      const rep = runReport({ scope: "project", cwd: tmp, home: tmp });
      expect(existsSync(rep.outPath)).toBe(true);
      const html = readFileSync(rep.outPath, "utf8");
      expect(html).toContain("Content-Security-Policy");
      expect(html).toContain("ApplyOS Pipeline Report");
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  });

  test("LaTeX generator escapes special chars, supports standalone & custom templates", () => {
    const posting: JobPosting = {
      id: "42",
      title: "Backend Engineer",
      company: "Acme_Tech & Co",
      location: "Bengaluru",
      postedDate: "2026-12-01",
      url: "https://example.com/jobs/42",
      portal: "mock",
      source: "adapter",
    };
    const profile: Profile = {
      schemaVersion: 1,
      name: "Asha Rao",
      email: "asha@example.com",
      phone: "+91 98765 43210",
      location: "Bengaluru, India",
      skills: ["Python", "C#", "100% SQL"],
      experience: [
        {
          role: "Intern",
          company: "Startup_X",
          period: "2025",
          bullets: [{ text: "Built Python ETL reducing latency by 40% & saved $5k", source: "exp[0].bullets[0]" }],
        },
      ],
      education: [{ degree: "B.Tech CS", school: "IIIT", year: "2026" }],
    };
    const candidate: Candidate = { stage: "fresher", skills: profile.skills, locations: ["Bengaluru"], gradYear: 2026 };
    const gated = runGates(posting, "Need Python & SQL", candidate, 90);
    const scored = scorePosting(gated, candidate);
    const pack = buildPack(posting, "Need Python & SQL", scored, profile);

    expect(escapeLatex("100% C# & A_B")).toBe("100\\% C\\# \\& A\\_B");

    const standalone = renderResumeLatex(pack, profile, { useModerncv: false });
    expect(standalone.templateKind).toBe("standalone");
    expect(standalone.tex).toContain("\\documentclass[11pt,a4paper]{article}");
    expect(standalone.tex).toContain("40\\% \\& saved \\$5k");

    const tmp = mkdtempSync(join(tmpdir(), "applyos-ltxdoc-"));
    try {
      const tpl = join(tmp, "custom.tex");
      writeFileSync(tpl, "\\documentclass{article}\\begin{document}{{NAME}} - {{TARGET_ROLE}}\\end{document}", "utf8");
      const out = buildResumeDocument({ pack, profile, outDir: tmp, compile: false, templatePath: tpl });
      expect(out.templateKind).toBe("custom");
      const texBody = readFileSync(out.texPath, "utf8");
      expect(texBody).toContain("Asha Rao - Backend Engineer");
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  });

  test("bundles workflow skills and read-only agents", () => {
    const repo = findRepoRoot(import.meta.dir);
    expect(repo).not.toBeNull();
    const skills = discoverBundledSkills(repo!).map((s) => s.name);
    for (const required of [
      "job-application-assistant",
      "job-scraper",
      "upskill",
      "echo-traps",
      "posting-guard",
      "latex-toolchain",
      "ghost-job-vetter",
      "cover-letter-grounded",
      "application-followup",
      "career-switcher-map",
      "non-swe-cv-check",
    ]) {
      expect(skills).toContain(required);
    }
    const agents = discoverBundledAgents(repo!);
    for (const rt of ["claude", "opencode", "codex"] as const) {
      const names = agents.filter((a) => a.runtime === rt).map((a) => a.name);
      expect(names.length).toBe(3);
    }

    // Verify pre-existing user-owned skills are preserved cleanly on collision.
    const tmp = mkdtempSync(join(tmpdir(), "applyos-collision-"));
    try {
      const preExisting = join(tmp, ".claude", "skills", "job-scraper");
      mkdirSync(preExisting, { recursive: true });
      writeFileSync(join(preExisting, "SKILL.md"), "# User custom job-scraper\n", "utf8");
      const res = installSkillsAndAgents({ scope: "project", cwd: tmp, home: tmp });
      const skillAction = res.actions.find((a) => a.runtime === "claude" && a.name === "job-scraper");
      expect(skillAction?.status).toBe("skipped-user-owned");
      expect(readFileSync(join(preExisting, "SKILL.md"), "utf8")).toBe("# User custom job-scraper\n");
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  });
});
