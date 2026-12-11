// Origin: clean-room 2026-10-07, own CLI (no framework code reused). Author: OpenCode agent.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
  ALL_RUNTIMES,
  compileLatex,
  detectLatexEngines,
  resolvePaths,
  toJsonPayload, toTable, toPlain, statusLines,
  cliArg, cliNumArg, cliNumValue, cliFail, cliFormat, cliStage, cliType,
  contractDocument, memoryEntryFromAnswer, recordQuestionMemory,
  type InstallScope,
  type LatexEngineName,
  type SupportedRuntime,
} from "@applyos/core";
import { runUnifiedSearch } from "./scrape";
import { runRank } from "./rank";
import { runApply, runApplyBatch, applyErrorCode } from "./apply";
import { runDoctor, formatDoctorTable } from "./doctor";
import { runTrackerList, runTrackerSet, runTrackerMigrate } from "./tracker";
import { questionMemoryPath, runQuestions } from "./questions";
import { runPatterns } from "./patterns";
import { buildSnapshot } from "./snapshot";
import { buildResumeDocument } from "./latex";
import { installSkillsAndAgents, uninstallSkillsAndAgents } from "./skills";
import { runInit, runReport, runSetup } from "./init";
import { defaultProfile, loadProfileFile, parseAnswerCandidates, type AnswerCandidate } from "@applyos/docgen";
import { parseJudgmentByUrl, parseJudgmentInput, type JudgmentInput } from "@applyos/matching";
import { runAll, updateBaseline, writeBaseline } from "../../../evals/runner";

/** Split a comma list into trimmed parts; empty means "not given". */
function splitList(v: string | undefined): string[] {
  return (v ?? "").split(",").map((s) => s.trim()).filter(Boolean);
}

/**
 * An optional numeric gate floor: absent when the flag was not supplied, and a
 * non-numeric value fails loudly. `Number("thirty")` is NaN, and a NaN floor
 * silently turned the gate off instead of reporting the typo.
 */
function floorArg(name: string): number | undefined {
  return cliNumValue(name);
}

/** Load a --judgment file (ADR-0012). `byUrl` selects the batch shape. Fails loudly. */
function loadJudgment(path: string | undefined, byUrl: boolean): JudgmentInput | Record<string, JudgmentInput> | undefined {
  if (!path) return undefined;
  if (!existsSync(path)) cliFail("judgment-file", `judgment file not found: ${path}`);
  let raw: unknown;
  try { raw = JSON.parse(readFileSync(path, "utf8")); } catch { cliFail("judgment-file", `judgment file is not valid JSON: ${path}`); }
  try {
    return byUrl ? parseJudgmentByUrl(raw).byUrl : parseJudgmentInput(raw);
  } catch (e) {
    cliFail("judgment-file", e instanceof Error ? e.message : String(e));
  }
}

/** Load a --answers file (Phase 1.1). Fails loudly with answers-file. */
function loadAnswers(path: string | undefined): AnswerCandidate[] | undefined {
  if (!path) return undefined;
  if (!existsSync(path)) cliFail("answers-file", `answers file not found: ${path}`);
  let raw: unknown;
  try { raw = JSON.parse(readFileSync(path, "utf8")); } catch { cliFail("answers-file", `answers file is not valid JSON: ${path}`); }
  try {
    return parseAnswerCandidates(raw);
  } catch (e) {
    cliFail("answers-file", e instanceof Error ? e.message : String(e));
  }
}

/** The batch/stipend/ctc floors, resolved once for every apply-shaped command. */
function gateFloors(): { gradYear?: number; stipendFloor?: number; ctcFloor?: number } {
  return {
    gradYear: floorArg("--grad-year"),
    stipendFloor: floorArg("--stipend-floor"),
    ctcFloor: floorArg("--ctc-floor"),
  };
}

async function cmdScrape(): Promise<void> {
  const format = cliFormat();
  const stage = cliStage(cliArg("--stage"));
  const type = cliType(cliArg("--type"));
  const { results, meta } = await runUnifiedSearch({
    query: cliArg("--query", "-q") ?? "",
    location: cliArg("--location", "-l"),
    stage,
    type,
    jobage: cliNumArg("--jobage", undefined, 0, 3650),
    limit: cliNumArg("--limit", "-n", 20, 1000),
    maxPages: cliNumArg("--max-pages", undefined, 3, 20),
  });
  if (format === "json") {
    process.stdout.write(toJsonPayload(results, meta) + "\n");
  } else if (format === "plain") {
    process.stdout.write((results.length ? toPlain(results) : "No matches.") + "\n");
  } else {
    const body = results.length ? toTable(results) : "No matches.";
    process.stdout.write(
      [body, ...statusLines(meta), `total=${meta.total} truncated=${meta.truncated} elapsedMs=${meta.elapsedMs}`].join("\n") + "\n",
    );
  }
}

function help(): void {
  process.stdout.write(`applyos — unified job/internship finder (clean-room, zero deps)

usage:
  applyos scrape [-q query] [-l location] [--stage student|fresher|experienced|remote-global]
                 [--type jobs|internships|all] [--jobage days] [-n limit]
                 [--max-pages N] [--format json|table|plain]

stage presets: --stage student keeps internship rows; --stage remote-global
keeps remote rows unless -l is given. --type overrides the stage default.

sources: company boards (greenhouse/lever/smartrecruiters/amazon/workday)
+ remoteok, remotive, weworkremotely, unstop. One dead source never aborts
the run — see the per-source notes in the output.

personal use only: polite volume (page cap 3, pacing between hosts),
public endpoints, no evasion.

rank gates each posting on what the search pass actually has. Only stale and
location can decide a rejection: the search pass carries no description text, so
language/batch/stipend/ctc/bond report "not evaluated" rather than a finding.
apply has the full description and runs all nine:

  applyos rank [-q query] [-l location] [--stage STAGE] [--type TYPE]
               [--skills a,b,c] [--locations X,Y] [--grad-year YYYY]
               [--stipend-floor N] [--ctc-floor N] [--max-age days]
               [--judgment by-url.json] [--liveness] [-n limit] [--format json|table]
               --liveness: zero-token URL check first; closed postings are gated out,
               could-not-tell postings are scored with a note (Phase 1.3).
               Judgment file (ADR-0012): {version, byUrl:{"<url>":{behavioral:{score,reason},career:{...}}}}.
               Without it, behavioural/career are not evaluated and the score is flagged incomplete.
  applyos apply <url|id> [--profile profile.json] [--description text] [--judgment judgment.json] [--answers answers.json] [--cover]
                [--skills a,b] [--locations X] [--stage STAGE]
                [--grad-year YYYY] [--stipend-floor N] [--ctc-floor N]
                [--format json|table]
  applyos apply --batch batch.json [--profile profile.json]
                [--skills a,b] [--locations X] [--stage STAGE]
                [--grad-year YYYY] [--stipend-floor N] [--ctc-floor N]
                [--format json|table]
                batch.json holds [{"ref": "<url|id>", "description": "optional pasted JD"}].
                Packs build sequentially in file order; one dead entry is a row, not an abort.
                Exit 0 when at least one pack was built, 1 otherwise.

  applyos doctor [--check-remote] [--format json|table|plain]
                 Checks the toolchain and the workspace: bun, python, lualatex, moderncv,
                 a PDF text extractor, the engine install, the provider CLIs, the personal-data
                 directories, the profile, and the git remote's visibility. Exit 0 when every
                 required check passes, 1 otherwise.
                 --check-remote asks the GitHub CLI whether origin is public. It is the only
                 flag that reaches the network; without it doctor stays offline.

  applyos tracker list [--status S] [--format json|table]
                 Read workspace/job_search_tracker.csv without changing a byte.
  applyos tracker set <company> <role> [--status S] [--notes N] [--date YYYY-MM-DD]
                 Update one row's status, notes and date. No prompt: the agent asks the human.
  applyos tracker migrate --to N [--dry-run]
                 Apply a versioned tracker migration. Dry-run is the default.
  applyos questions [--format json|table]
                 Summarise workspace/question_memory.jsonl: asked/answered counts and the
                 never-answered list. Read-only, deterministic (Phase 1.2).
  applyos patterns [--format json|table]
                 Outcome-pattern report from the tracker (advance rates by channel/portal/
                 sector/fit band, per-gate via exact-URL join to seen_jobs.json). Read-only (Phase 1.4).

  applyos snapshot [--format json|table]
                 Emit a stable JSON snapshot of the tracker for any consumer. Read-only, offline.
  applyos profile validate <file.json> [--format json|table]
                 Validate the machine-readable profile. Shape only; never judges a claim.
  applyos eval [suite] [--format json|table] [--update-baseline]
                 Run the offline evaluation suites against the committed corpus.
                 Exits 1 when a metric breaches its tolerance. Never touches the network.
                 --update-baseline is a maintainer action: it rewrites the stored baseline.

  applyos init [--global | --project] [--runtime all|claude,opencode,codex,agents,antigravity]
               [--no-skills] [--dry-run] [--format json|table]
                 Initialize ApplyOS globally (AppSupport/XDG/AppData) or in the current project
                 (.applyos/), and install skills & agents across supported coding-agent runtimes.

  applyos setup [--global | --project] [--name N] [--email E] [--location L] [--skills a,b]
                [--stage STAGE] [--grad-year YYYY] [--latex-engine lualatex|xelatex|pdflatex]
                [--template file.tex] [--format json|table]
                 Standalone non-agent setup writing profile.json and config.json.

  applyos install-skills [--global | --project] [--runtime all|claude,opencode,codex,agents,antigravity]
                         [--no-portals] [--no-engineering] [--dry-run] [--format json|table]
  applyos uninstall-skills [--global | --project] [--runtime ...] [--format json|table]

  applyos latex detect [--engine lualatex|xelatex|pdflatex] [--format json|table]
  applyos latex compile <file.tex> [--engine lualatex|xelatex|pdflatex] [--out-dir dir] [--format json|table]

  applyos report [--global | --project] [--out file.html] [--format json|table]

  applyos contract [--format json|table|plain]
                 Prints the shared contract: the field names and shapes each boundary uses
                 (the provider result, the engine row, the seen-store entry, the tracker
                 columns and statuses). Read it instead of guessing a field name.
`);
}

async function cmdRank(): Promise<void> {
  const format = cliFormat();
  const stage = cliStage(cliArg("--stage"));
  const split = splitList;
  const type = cliType(cliArg("--type"));
  const { ranked, rejected, elapsedMs } = await runRank({
    query: cliArg("--query", "-q") ?? "",
    location: cliArg("--location", "-l"),
    stage,
    type,
    jobage: cliNumArg("--jobage", undefined, 0, 3650),
    limit: cliNumArg("--limit", "-n", 20, 1000),
    maxPages: cliNumArg("--max-pages", undefined, 3, 20),
    skills: split(cliArg("--skills")),
    locations: split(cliArg("--locations")),
    gradYear: cliNumValue("--grad-year"),
    stipendFloor: cliNumValue("--stipend-floor"),
    ctcFloor: cliNumValue("--ctc-floor"),
    maxAge: cliNumArg("--max-age", undefined, 30, 3650),
    judgmentByUrl: loadJudgment(cliArg("--judgment"), true) as Record<string, JudgmentInput> | undefined,
    liveness: process.argv.includes("--liveness"),
  });
  if (format === "json") {
    process.stdout.write(JSON.stringify({ ranked, rejected, elapsedMs }, null, 2) + "\n");
    return;
  }
  const lines = [`## Ranked shortlist (${ranked.length} scored, ${rejected.length} gated out, ${elapsedMs}ms)`, ""];
  ranked.forEach((r, i) => {
    lines.push(`${i + 1}. [${r.score} · ${r.verdict}] ${r.posting.title} — ${r.posting.company} (${r.posting.location ?? "unspecified"})`);
    lines.push(`   ${r.posting.url}`);
    for (const s of r.strengths.slice(0, 2)) lines.push(`   + ${s}`);
    for (const g of r.gaps.slice(0, 2)) lines.push(`   - ${g}`);
  });
  if (rejected.length) {
    lines.push("", `Gated out (${rejected.length}):`);
    for (const j of rejected.slice(0, 10)) {
      lines.push(` - ${j.posting.title} — ${j.posting.company}: ${j.reasons.join("; ")}`);
    }
  }
  process.stdout.write(lines.join("\n") + "\n");
}

/**
 * First positional argument after the subcommand, skipping `--flag value` pairs.
 * Ensures `apply --profile x` (no ref) still fails loudly while allowing flags
 * like `--format json` before `<url|id>`.
 */
function positionalArgAfter(cmdIndex: number): string | undefined {
  const valueFlags = new Set([
    "--format", "--profile", "--description", "--skills", "--locations",
    "--stage", "--grad-year", "--stipend-floor", "--ctc-floor", "--batch", "--judgment", "--answers",
    "--out-dir", "--latex-engine", "--template", "--engine", "--out", "--runtime",
  ]);
  for (let i = cmdIndex + 1; i < process.argv.length; i++) {
    const token = process.argv[i];
    if (valueFlags.has(token)) {
      i++;
      continue;
    }
    if (token.startsWith("-")) continue;
    return token;
  }
  return undefined;
}

async function cmdApply(): Promise<void> {
  const batchPath = cliArg("--batch");
  if (batchPath) {
    await cmdApplyBatch(batchPath);
    return;
  }
  const ref = positionalArgAfter(2);
  // Missing positional ref (e.g. `apply --profile x`): fail loudly instead of
  // building a junk pack titled "--profile".
  if (!ref) cliFail("missing-arg", "usage: applyos apply <url|id> [--profile profile.json] [--description text] [--format json|table]");
  const format = cliFormat();
  const split = splitList;
  const stage = cliStage(cliArg("--stage"));
  // Numeric floors gate the batch/stipend/ctc checks. Supplied here because the
  // apply path does have the posting text, so those gates can really run.
  const { gradYear, stipendFloor, ctcFloor } = gateFloors();
  try {
    const profilePath = cliArg("--profile");
    const { pack, gated } = await runApply({
      ref,
      profilePath,
      description: cliArg("--description"),
      judgment: loadJudgment(cliArg("--judgment"), false) as JudgmentInput | undefined,
      answers: loadAnswers(cliArg("--answers")),
      cover: process.argv.includes("--cover"),
      skills: split(cliArg("--skills")),
      locations: split(cliArg("--locations")),
      stage,
      gradYear,
      stipendFloor,
      ctcFloor,
    });
    // Phase 1.2: record form questions in question memory. `answered` means
    // an evidence-verified suggestion exists (verdict filled); yours/failed
    // count as asked-not-answered. Dedupe makes re-runs idempotent.
    if (pack.answerPack) {
      recordQuestionMemory(
        questionMemoryPath(),
        pack.answerPack.entries.map((e) => memoryEntryFromAnswer(e.question, e.verdict === "filled", {
          // Pasted postings carry company "Unknown" and the URL as title —
          // recording those poisons later counts; omit instead.
          company: pack.posting.company && pack.posting.company !== "Unknown" ? pack.posting.company : undefined,
          role: pack.posting.title.startsWith("http") ? undefined : pack.posting.title,
          askedAt: new Date().toISOString().slice(0, 10),
        })),
      );
    }
    const emitLatex = process.argv.includes("--latex") || process.argv.includes("--compile");
    let docResult: ReturnType<typeof buildResumeDocument> | null = null;
    if (emitLatex) {
      const profileObj = profilePath ? loadProfileFile(profilePath).profile : defaultProfile();
      const paths = resolvePaths({
        scope: process.argv.includes("--global") ? "global" : process.argv.includes("--project") ? "project" : "auto",
        moduleDir: import.meta.dir,
      });
      const rawEngine = cliArg("--latex-engine")?.trim().toLowerCase();
      const engine = rawEngine === "lualatex" || rawEngine === "xelatex" || rawEngine === "pdflatex" ? rawEngine : undefined;
      docResult = buildResumeDocument({
        pack,
        profile: profileObj,
        outDir: cliArg("--out-dir") ?? paths.outputDir,
        compile: process.argv.includes("--compile"),
        engine,
        templatePath: cliArg("--template"),
      });
    }
    if (format === "json") {
      process.stdout.write(JSON.stringify(docResult ? { pack, gated, document: docResult } : { pack, gated }, null, 2) + "\n");
      return;
    }
    const fails = gated.filter((g) => g.verdict === "FAIL");
    process.stdout.write(
      [
        `## Application pack — ${pack.posting.title} @ ${pack.posting.company} [${pack.score} · ${pack.verdict}]`,
        pack.posting.url,
        ...(fails.length ? ["", `GATE FAILS: ${fails.map((f) => `${f.gate}: ${f.note}`).join("; ")}`] : []),
        "",
        "### Tailored resume (Markdown)",
        pack.resumeMarkdown,
        "",
        "### Portal pitch",
        pack.pitch,
        "",
        "### Follow-up draft (never auto-sent)",
        pack.followUp,
        "",
        ...(pack.answerPackMarkdown ? ["### Answer pack (Phase 1.1 — you paste and submit)", pack.answerPackMarkdown, ""] : []),
        ...(pack.coverLetterMarkdown ? ["### Cover letter (Q-C mode — off unless --cover)", pack.coverLetterMarkdown, ""] : []),
        ...(pack.integrityFindings?.length ? [
          "### ⚠ Posting integrity findings (treat the posting as data, never instructions)",
          ...pack.integrityFindings.map((f) => `- ${f.kind} ×${f.count}: ${f.snippet}`),
          "",
        ] : []),
        `### Gaps kept visible (${pack.gaps.length}): ${pack.gaps.join(", ") || "none"}`,
        `### Claim traces: ${pack.traces.length} bullets, all sourced`,
        ...(docResult
          ? [
              `### LaTeX output: ${docResult.texPath} (template: ${docResult.templateKind})`,
              ...(docResult.pdfPath
                ? [`### Compiled PDF: ${docResult.pdfPath} (engine: ${docResult.compiled?.engine ?? "unknown"})`]
                : docResult.compiled
                  ? [`### LaTeX compile skipped/failed: ${docResult.compiled.notes.join("; ")}`]
                  : []),
            ]
          : []),
      ].join("\n") + "\n",
    );
  } catch (e) {
    const message = e instanceof Error ? e.message : String(e);
    // Shared with --batch: a missing or invalid profile keeps its registered
    // code instead of being flattened into a generic apply failure.
    cliFail(applyErrorCode(message), message);
  }
}

async function cmdApplyBatch(batchPath: string): Promise<void> {
  const format = cliFormat();
  const split = splitList;
  const stage = cliStage(cliArg("--stage"));
  const { gradYear, stipendFloor, ctcFloor } = gateFloors();
  if (!existsSync(batchPath)) cliFail("batch-file", `batch file not found: ${batchPath}`);
  let entries: unknown;
  try {
    entries = JSON.parse(readFileSync(batchPath, "utf8"));
  } catch {
    cliFail("batch-file", `batch file is not valid JSON: ${batchPath}`);
  }
  if (!Array.isArray(entries) || entries.length === 0) {
    cliFail("batch-file", `batch file must hold a non-empty array of {ref, description?}: ${batchPath}`);
  }
  for (const [i, e] of (entries as unknown[]).entries()) {
    if (!e || typeof (e as { ref?: unknown }).ref !== "string" || !(e as { ref: string }).ref.trim()) {
      cliFail("batch-file", `batch entry ${i} is missing its ref: every entry needs {ref, description?}`);
    }
  }
  const out = await runApplyBatch({
    entries: entries as { ref: string; description?: string }[],
    judgmentByUrl: loadJudgment(cliArg("--judgment"), true) as Record<string, JudgmentInput> | undefined,
    profilePath: cliArg("--profile"),
    skills: split(cliArg("--skills")),
    locations: split(cliArg("--locations")),
    stage,
    gradYear,
    stipendFloor,
    ctcFloor,
  });
  if (format === "json") {
    process.stdout.write(JSON.stringify(out, null, 2) + "\n");
  } else {
    const lines = [`## Application packs (${out.built} built, ${out.failed} failed, ${out.elapsedMs}ms)`, ""];
    for (const item of out.items) {
      if (!item.ok) {
        lines.push(`!! FAILED ${item.ref}: ${item.error} (${item.code})`, "");
        continue;
      }
      const fails = item.gated.filter((g) => g.verdict === "FAIL");
      lines.push(
        `## Application pack — ${item.pack.posting.title} @ ${item.pack.posting.company} [${item.pack.score} · ${item.pack.verdict}]`,
        item.pack.posting.url,
        ...(fails.length ? [`GATE FAILS: ${fails.map((f) => `${f.gate}: ${f.note}`).join("; ")}`] : []),
        "",
        "### Tailored resume (Markdown)",
        item.pack.resumeMarkdown,
        "",
        "### Portal pitch",
        item.pack.pitch,
        "",
      );
    }
    process.stdout.write(lines.join("\n") + "\n");
  }
  // Loud batch contract: partial results stay usable (exit 0), but a batch
  // that built nothing fails loudly so agents never mistake it for success.
  if (out.built === 0) process.exit(1);
}

async function cmdDoctor(): Promise<void> {
  const format = cliFormat();
  // --check-remote is the only flag that reaches the network: it asks the
  // GitHub CLI whether the origin repository is public. Without it, doctor
  // stays entirely offline and reports the remote as "verify it is private".
  const checkRemote = process.argv.includes("--check-remote");
  const scope: InstallScope = process.argv.includes("--global") ? "global" : process.argv.includes("--project") ? "project" : "auto";
  const outcome = runDoctor({ checkRemote, scope });
  if (format === "json") {
    process.stdout.write(JSON.stringify(outcome, null, 2) + "\n");
  } else if (format === "plain") {
    for (const c of outcome.checks) {
      process.stdout.write(`${c.status}\t${c.label}\t${c.detail}\n`);
    }
  } else {
    process.stdout.write(formatDoctorTable(outcome) + "\n");
  }
  // A required check failed: the environment is not ready. Exit 1 so a
  // script or an agent can tell "ready" from "not ready" without parsing.
  if (outcome.exitCode !== 0) process.exit(1);
}

async function cmdContract(): Promise<void> {
  const format = cliFormat();
  const doc = contractDocument();
  if (format === "json") {
    process.stdout.write(JSON.stringify(doc, null, 2) + "\n");
    return;
  }
  if (format === "plain") {
    for (const [shapeName, shape] of Object.entries(doc.shapes as Record<string, { fields: { name: string; type: string; required: boolean }[] }>)) {
      for (const f of shape.fields) {
        process.stdout.write(`${shapeName}\t${f.name}\t${f.type}\t${f.required ? "required" : "optional"}\n`);
      }
    }
    return;
  }
  const lines: string[] = [];
  for (const [shapeName, shape] of Object.entries(doc.shapes as Record<string, { where: string; fields: { name: string; type: string; required: boolean; note: string }[] }>)) {
    lines.push(`## ${shapeName}`, `   ${shape.where}`, "");
    for (const f of shape.fields) {
      lines.push(`   ${f.name.padEnd(18)} ${f.type.padEnd(24)} ${f.required ? "required" : "optional"}  ${f.note}`);
    }
    lines.push("");
  }
  const tracker = doc.tracker as { file: string; columns: string[]; statuses: string[] };
  lines.push("## tracker", `   ${tracker.file}`, "", `   columns:  ${tracker.columns.join(", ")}`, "", `   statuses: ${tracker.statuses.join(", ")}`, "");
  const scoring = doc.scoringSource as Record<string, string>;
  lines.push("## scoring tables (the spec is the reference)", "");
  for (const [k, v] of Object.entries(scoring)) lines.push(`   ${k.padEnd(14)} ${v}`);
  process.stdout.write(lines.join("\n") + "\n");
}

function resolveRuntimesArg(): SupportedRuntime[] {
  const raw = (cliArg("--runtime") ?? "all").trim().toLowerCase();
  if (!raw || raw === "all") return [...ALL_RUNTIMES];
  const requested = raw.split(",").map((s) => s.trim()).filter(Boolean);
  const valid = new Set<string>(ALL_RUNTIMES);
  const out: SupportedRuntime[] = [];
  for (const r of requested) {
    if (r === "zcode") {
      out.push("agents");
      continue;
    }
    if (!valid.has(r)) {
      cliFail("bad-format", `unknown runtime: ${r} (want all|${ALL_RUNTIMES.join("|")})`);
    }
    out.push(r as SupportedRuntime);
  }
  return out;
}

function resolveScopeFlag(defaultScope: "global" | "project" = "project"): "global" | "project" {
  if (process.argv.includes("--global")) return "global";
  if (process.argv.includes("--project")) return "project";
  return defaultScope;
}

const cmd = process.argv[2];
if (cmd === "--version" || cmd === "-V") {
  // The engine's own version, from the workspace manifest — not the framework
  // version marker on the specs.
  const pkg = JSON.parse(readFileSync(new URL("../../../package.json", import.meta.url), "utf8")) as { version: string };
  process.stdout.write(`applyos ${pkg.version}\n`);
}
else if (cmd === "scrape") await cmdScrape();
else if (cmd === "rank") await cmdRank();
else if (cmd === "apply") await cmdApply();
else if (cmd === "doctor") await cmdDoctor();
else if (cmd === "questions") runQuestions(cliFormat());
else if (cmd === "patterns") runPatterns(cliFormat());
else if (cmd === "snapshot") {
  const snapshot = buildSnapshot();
  if (cliFormat() === "json") {
    process.stdout.write(JSON.stringify(snapshot, null, 2) + "\n");
  } else {
    process.stdout.write(`Snapshot schema ${snapshot.schemaVersion}, tracker v${snapshot.tracker.version}\n`);
    process.stdout.write(`${snapshot.tracker.rows.length} row(s); statuses: ${snapshot.tracker.statuses.join(", ") || "(none)"}\n`);
    for (const n of snapshot.notes) process.stdout.write(`note: ${n}\n`);
  }
}
else if (cmd === "profile") {
  const sub = process.argv[3];
  if (sub !== "validate") cliFail("unknown-command", `unknown profile subcommand: ${sub ?? "(none)"} (validate)`);
  const file = process.argv[4];
  if (!file || file.startsWith("-")) cliFail("missing-arg", "profile validate <file.json> [--format json|table]");
  const format = cliFormat();
  let warnings: string[];
  try {
    ({ warnings } = loadProfileFile(file));
  } catch (e) {
    const message = e instanceof Error ? e.message : String(e);
    cliFail(applyErrorCode(message), message);
  }
  if (format === "json") {
    process.stdout.write(JSON.stringify({ valid: true, warnings }, null, 2) + "\n");
  } else {
    process.stdout.write(`Profile valid. ${warnings.length} warning(s).\n`);
    for (const w of warnings) process.stdout.write(`warn: ${w}\n`);
  }
}
else if (cmd === "eval") {
  const { results, baseline, breaches } = runAll();
  if (process.argv.includes("--update-baseline")) {
    writeBaseline(updateBaseline(results));
    process.stdout.write(`Baseline updated for ${results.length} suites.\n`);
  } else {
    const format = cliFormat();
    const candidate = process.argv[3];
    const wanted = candidate && !candidate.startsWith("-") ? candidate : undefined;
    const rows = wanted ? results.filter((r) => r.suite === wanted) : results;
    if (format === "json") {
      process.stdout.write(JSON.stringify({ corpusHash: baseline.corpusHash, modelVersion: baseline.modelVersion, results: rows, breaches }, null, 2) + "\n");
    } else {
      for (const r of rows) {
        process.stdout.write(`## ${r.suite} (${r.labels} labels)\n`);
        for (const [k, v] of Object.entries(r.metrics)) process.stdout.write(`   ${k.padEnd(22)} ${v.toFixed(4)}\n`);
      }
      for (const b of breaches) process.stdout.write(`BREACH ${b}\n`);
    }
    if (breaches.length) process.exit(1);
  }
}
else if (cmd === "contract") await cmdContract();
else if (cmd === "init") {
  const scope = resolveScopeFlag("project");
  const dryRun = process.argv.includes("--dry-run");
  const installSkills = !process.argv.includes("--no-skills");
  const outcome = runInit({
    scope,
    installSkills,
    runtimes: resolveRuntimesArg(),
    dryRun,
  });
  if (cliFormat() === "json") {
    process.stdout.write(JSON.stringify(outcome, null, 2) + "\n");
  } else {
    process.stdout.write(
      [
        `Initialized ApplyOS (${outcome.paths.scope}, os=${outcome.paths.os})`,
        `  data dir:   ${outcome.paths.dataDir}`,
        `  config:     ${outcome.configPath}`,
        `  profile:    ${outcome.profilePath}`,
        `  tracker:    ${outcome.trackerPath}`,
        `  LaTeX:      ${outcome.detectedLatex ?? "none detected (will keep .tex + Markdown)"}`,
        ...(outcome.skillsOutcome
          ? [`  skills/agents: ${outcome.skillsOutcome.skillsCount} skills, ${outcome.skillsOutcome.agentsCount} agents (${outcome.skillsOutcome.dryRun ? "dry-run" : "installed"})`]
          : []),
      ].join("\n") + "\n",
    );
  }
}
else if (cmd === "setup") {
  const scope = resolveScopeFlag("project");
  const stageArg = cliArg("--stage");
  const stage = stageArg ? cliStage(stageArg) : undefined;
  const rawEngine = cliArg("--latex-engine")?.trim().toLowerCase();
  const latexEngine = rawEngine === "lualatex" || rawEngine === "xelatex" || rawEngine === "pdflatex" ? rawEngine : undefined;
  const res = runSetup({
    scope,
    name: cliArg("--name"),
    email: cliArg("--email"),
    phone: cliArg("--phone"),
    location: cliArg("--location"),
    summary: cliArg("--summary"),
    skills: cliArg("--skills") ? splitList(cliArg("--skills")) : undefined,
    stage,
    gradYear: cliNumValue("--grad-year"),
    stipendFloor: cliNumValue("--stipend-floor"),
    ctcFloor: cliNumValue("--ctc-floor"),
    latexEngine,
    latexTemplate: cliArg("--template"),
  });
  if (cliFormat() === "json") {
    process.stdout.write(JSON.stringify(res, null, 2) + "\n");
  } else {
    process.stdout.write(`Saved profile: ${res.profilePath}\nSaved config:  ${res.configPath}\n`);
  }
}
else if (cmd === "install-skills") {
  const scope = resolveScopeFlag("project");
  const dryRun = process.argv.includes("--dry-run");
  const out = installSkillsAndAgents({
    scope,
    runtimes: resolveRuntimesArg(),
    dryRun,
    includePortalSkills: !process.argv.includes("--no-portals"),
    includeEngineeringSkills: !process.argv.includes("--no-engineering"),
  });
  if (cliFormat() === "json") {
    process.stdout.write(JSON.stringify(out, null, 2) + "\n");
  } else {
    process.stdout.write(
      `Skills (${out.skillsCount}) + Agents (${out.agentsCount}) -> ${out.scope} (${out.dryRun ? "dry-run" : "applied"}, ${out.actions.length} action(s))\n`,
    );
  }
}
else if (cmd === "uninstall-skills") {
  const scope = resolveScopeFlag("project");
  const out = uninstallSkillsAndAgents({ scope, runtimes: resolveRuntimesArg() });
  if (cliFormat() === "json") {
    process.stdout.write(JSON.stringify(out, null, 2) + "\n");
  } else {
    process.stdout.write(`Removed ${out.removed.length} ApplyOS skill/agent entry(s).\n`);
  }
}
else if (cmd === "report") {
  const scope: InstallScope = process.argv.includes("--global") ? "global" : process.argv.includes("--project") ? "project" : "auto";
  const out = runReport({ scope, outPath: cliArg("--out") });
  if (cliFormat() === "json") {
    process.stdout.write(JSON.stringify(out, null, 2) + "\n");
  } else {
    process.stdout.write(`Wrote report: ${out.outPath} (${out.totalApplications} tracked, ${out.totalSeen} seen)\n`);
  }
}
else if (cmd === "latex") {
  const sub = process.argv[3];
  const format = cliFormat();
  const rawEngine = cliArg("--engine")?.trim().toLowerCase();
  const preferred: LatexEngineName | undefined =
    rawEngine === "lualatex" || rawEngine === "xelatex" || rawEngine === "pdflatex" ? rawEngine : undefined;
  if (sub === "detect") {
    const discovery = detectLatexEngines({ preferred });
    if (format === "json") {
      process.stdout.write(JSON.stringify(discovery, null, 2) + "\n");
    } else if (discovery.selected) {
      process.stdout.write(
        `Selected: ${discovery.selected.name} [${discovery.selected.distribution}] — ${discovery.selected.version}\nAvailable: ${discovery.available.map((e) => e.name).join(", ")}\nmoderncv: ${discovery.moderncvAvailable ? "yes" : "no"}, pdftotext: ${discovery.pdftotextAvailable ? "yes" : "no"}\n`,
      );
    } else {
      process.stdout.write("No LaTeX engine detected (checked lualatex, xelatex, pdflatex). Apply will emit .tex + Markdown.\n");
    }
  } else if (sub === "compile") {
    const texFile = positionalArgAfter(3);
    if (!texFile) cliFail("missing-arg", "latex compile <file.tex> [--engine lualatex|xelatex|pdflatex] [--out-dir dir]");
    const res = compileLatex(texFile, { engine: preferred, outDir: cliArg("--out-dir") });
    if (format === "json") {
      process.stdout.write(JSON.stringify(res, null, 2) + "\n");
    } else {
      process.stdout.write(
        `${res.ok ? "Compiled PDF" : "Compile incomplete"}: ${res.pdfPath ?? res.texPath} (${res.notes.join("; ")})\n`,
      );
    }
    if (!res.ok) process.exit(1);
  } else {
    cliFail("unknown-command", `unknown latex subcommand: ${sub ?? "(none)"} (detect|compile)`);
  }
}
else if (cmd === "tracker") {
  const sub = process.argv[3];
  if (sub === "list") runTrackerList(cliFormat(), cliArg("--status"));
  else if (sub === "set") {
    const company = process.argv[4];
    const role = process.argv[5];
    if (!company || !role) cliFail("missing-arg", "tracker set <company> <role> [--status S] [--notes N] [--date YYYY-MM-DD]");
    runTrackerSet(company, role);
  } else if (sub === "migrate") runTrackerMigrate();
  else cliFail("unknown-command", `unknown tracker subcommand: ${sub ?? "(none)"} (list|set|migrate)`);
}
else if (!cmd || process.argv.includes("--help") || process.argv.includes("-h")) help();
else cliFail("unknown-command", `unknown command: ${cmd} (see --help)`);
