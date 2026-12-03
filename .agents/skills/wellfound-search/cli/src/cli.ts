#!/usr/bin/env bun
// Self-contained CLI for searching startup jobs on Wellfound (formerly AngelList Talent) across India and globally.
// No authentication required. Zero runtime dependencies.
//
// Personal use only: keep volume low.

import { runSearch, type SearchOpts } from "./commands/search.js"
import { runDetail, type DetailOpts } from "./commands/detail.js"
import { writeError } from "./helpers.js"
import { parseRawArgs, type ParsedArgs } from "../../../cli-shared/src/flags.js"

type Flags = ParsedArgs

const WELLFOUND_ALIASES = {
  q: "query",
  l: "location",
  n: "limit",
  e: "experience",
  s: "salary",
}

function parseFlags(argv: string[]): Flags {
  return parseRawArgs(argv, WELLFOUND_ALIASES, "int-only")
}

const HELP = `wellfound-cli — search startup and tech jobs across India and globally

USAGE
  bun run src/cli.ts search [flags]
  bun run src/cli.ts detail <id|url> [--format json|plain]

SEARCH FLAGS
  --query, -q <text>      Keywords or role (e.g. "software engineer", "frontend", "data scientist").
  --location, -l <text>   Location filter (e.g. "Bangalore", "Pune", "Mumbai", "India", "United States").
  --experience <years>    Minimum years of experience (e.g. 0, 1, 2, 3, 5).
  --salary <usd>          Minimum salary in USD (e.g. 80000, 120000).
  --page <n>              1-indexed page. Default 1.
  --limit <n>             Cap results emitted. Default all.
  --format <fmt>          json (default) | table | plain.

EXAMPLES
  bun run src/cli.ts search -q "software engineer" --format table
  bun run src/cli.ts search -q "frontend" -l "Bangalore" --limit 5 --format table
  bun run src/cli.ts search -q "data scientist" -l "India" --format table
  bun run src/cli.ts search -q "software engineer" -l "India" --experience 3 --salary 100000 --format table
  bun run src/cli.ts detail 4662968-software-engineer --format plain
  bun run src/cli.ts detail https://wellfound.com/jobs/4662968-software-engineer

Personal use only — uses Wellfound public listings. Keep volume low.
`

const KNOWN_FLAGS: Record<string, Set<string>> = {
  search: new Set([
    "query",
    "location",
    "experience",
    "salary",
    "page",
    "limit",
    "format",
    "help",
    "h",
  ]),
  detail: new Set(["format", "help", "h"]),
}

async function main(): Promise<number> {
  const argv = process.argv.slice(2)
  const flags = parseFlags(argv)
  const cmd = (flags._ as string[])[0]

  if (!cmd || flags.help || flags.h) {
    process.stdout.write(HELP)
    return flags.help || flags.h ? 0 : 1
  }

  const knownFlags = KNOWN_FLAGS[cmd]
  if (knownFlags) {
    for (const key of Object.keys(flags)) {
      if (key === "_" || knownFlags.has(key)) continue
      writeError(
        `unknown flag --${key} for '${cmd}' - flags are never silently ignored; see --help for the supported flags`,
        "UNKNOWN_FLAG",
      )
      return 1
    }
  }

  // P-M1: a known value-flag passed without a value parses as `true` and its
  // filter would silently drop — reject loudly instead.
  const valueFlags =
    cmd === "search"
      ? ["query", "location", "experience", "salary", "page", "limit", "format"]
      : ["format"]
  for (const name of valueFlags) {
    if (flags[name] === true) {
      writeError(`--${name} requires a value`, "INVALID_ARG")
      return 1
    }
  }

  if (cmd === "search") {
    const pageNum = flags.page !== undefined ? parseInt(String(flags.page), 10) : 1
    if (isNaN(pageNum) || pageNum < 1) {
      writeError("--page must be a positive integer", "INVALID_PAGE")
      return 1
    }

    let limitNum: number | undefined
    if (flags.limit !== undefined) {
      limitNum = parseInt(String(flags.limit), 10)
      if (isNaN(limitNum) || limitNum < 0) {
        writeError("--limit must be a non-negative integer", "INVALID_LIMIT")
        return 1
      }
    }

    // P-M3: never silently default an invalid --format to "json".
    if (
      flags.format !== undefined &&
      flags.format !== "json" &&
      flags.format !== "table" &&
      flags.format !== "plain"
    ) {
      writeError(`--format must be json, table, or plain, got "${flags.format}"`, "INVALID_FORMAT")
      return 1
    }
    const formatVal = flags.format === "table" || flags.format === "plain" ? flags.format : "json"

    let experienceVal: number | undefined
    if (flags.experience !== undefined) {
      const s = String(flags.experience).trim()
      if (!/^\d+$/.test(s)) {
        writeError(`--experience must be a non-negative whole number, got "${flags.experience}"`, "INVALID_ARG")
        return 1
      }
      experienceVal = Number(s)
    }

    let salaryVal: number | undefined
    if (flags.salary !== undefined) {
      const s = String(flags.salary).trim()
      if (!/^\d+$/.test(s)) {
        writeError(`--salary must be a non-negative whole number, got "${flags.salary}"`, "INVALID_ARG")
        return 1
      }
      salaryVal = Number(s)
    }

    const opts: SearchOpts = {
      query: typeof flags.query === "string" ? flags.query : undefined,
      location: typeof flags.location === "string" ? flags.location : undefined,
      experience: experienceVal,
      salary: salaryVal,
      page: pageNum,
      limit: limitNum,
      format: formatVal,
    }

    return runSearch(opts)
  }

  if (cmd === "detail") {
    const id = (flags._ as string[])[1]
    if (!id) {
      writeError("missing required argument <id|url> for detail", "MISSING_ARG")
      return 1
    }
    // P-M3: never silently default an invalid detail --format to "json".
    if (flags.format !== undefined && flags.format !== "json" && flags.format !== "plain") {
      writeError(`--format must be json or plain, got "${flags.format}"`, "INVALID_FORMAT")
      return 1
    }
    const formatVal = flags.format === "plain" ? "plain" : "json"
    const opts: DetailOpts = {
      id,
      format: formatVal,
    }
    return runDetail(opts)
  }

  writeError(`unknown command '${cmd}' — expected 'search' or 'detail'`, "UNKNOWN_COMMAND")
  return 1
}

main().then(
  (code) => process.exit(code),
  (err) => {
    writeError(err instanceof Error ? err.message : String(err), "FATAL")
    process.exit(1)
  },
)
