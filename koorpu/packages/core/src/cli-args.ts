// Origin: clean-room 2026-10-11, extracted verbatim from apps/cli + company-scraper (identical logic). Author: OpenCode agent.
import type { CandidateStage } from "./types";
import { parseNumArg } from "./fetch";
import { isKnownCode } from "./errors";

export const STAGES: CandidateStage[] = ["student", "fresher", "experienced", "remote-global"];
export const DOC_TYPES = ["jobs", "internships", "all"] as const;
export type DocType = (typeof DOC_TYPES)[number];

/** Raw argv lookup. A flag-like next token means the value was forgotten: fail loudly. */
export function cliArg(flag: string, short?: string): string | undefined {
  const i = process.argv.findIndex((a) => a === flag || (short && a === short));
  if (i < 0) return undefined;
  const value = process.argv[i + 1];
  if (value === undefined || /^--?[a-z]/i.test(value)) {
    cliFail("missing-arg", `${process.argv[i]} requires a value`);
  }
  return value;
}

/** Via core clamp: negatives → 1, NaN → fallback, 0 keeps its "no cap" meaning. */
export function cliNumArg(flag: string, short: string | undefined, fallback: number, max: number): number {
  return parseNumArg(cliArg(flag, short), fallback, max);
}

/**
 * A validated numeric flag for a gate floor or threshold.
 *
 * Absent stays absent, but a value that is not a finite number fails loudly.
 * Coercing it silently (`Number("thirty")` → NaN) made a typo disable the very
 * gate it was meant to configure, with no signal that a gate had not run.
 */
export function cliNumValue(flag: string): number | undefined {
  const raw = cliArg(flag);
  if (raw === undefined) return undefined;
  const n = Number(raw);
  if (!Number.isFinite(n)) cliFail("bad-number", `${flag} must be a number (got ${raw})`);
  return n;
}

/** Loud failure envelope: stderr {error, code} + exit 1, stdout stays empty. */
export function cliFail(code: string, error: string): never {
  // An unregistered code is a bug, not a runtime condition: it would ship to
  // consumers with no documented meaning. Say so loudly.
  if (!isKnownCode(code)) {
    process.stderr.write(
      JSON.stringify({ error, code: `unregistered-code:${code}` }) + "\n",
    );
    process.exit(1);
  }
  process.stderr.write(JSON.stringify({ error, code }) + "\n");
  process.exit(1);
}

/** Validated --format (defaults to "table", case-insensitive); anything else fails loudly. */
export function cliFormat(): "json" | "table" | "plain" {
  const raw = cliArg("--format") ?? "table";
  const f = raw.toLowerCase();
  // A typo used to fall through to table: an agent that asked for JSON got
  // human text with exit 0 and parsed nonsense. Absent still means table.
  if (f === "json" || f === "table" || f === "plain") return f;
  return cliFail("bad-format", `--format must be json|table|plain (got ${raw})`);
}

/** Validated --stage (undefined when absent); anything else fails loudly. */
export function cliStage(v: string | undefined): CandidateStage | undefined {
  if (v && !(STAGES as string[]).includes(v)) {
    cliFail("bad-stage", `--stage must be ${STAGES.join("|")} (got ${v})`);
  }
  return v as CandidateStage | undefined;
}

/** Validated --type (defaults to "all"); anything else fails loudly. */
export function cliType(v: string | undefined): DocType {
  const t = v ?? "all";
  if (!(DOC_TYPES as readonly string[]).includes(t)) {
    cliFail("bad-type", `--type must be ${(DOC_TYPES as readonly string[]).join("|")} (got ${v})`);
  }
  return t as DocType;
}
