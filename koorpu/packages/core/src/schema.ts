// Origin: clean-room 2026-11-29, Phase 14 of docs/PROJECT_BLUEPRINT.md. Author: OpenCode agent.
//
// The seen-store schema, validated from ONE description.
//
// Three boundaries read `workspace/seen_jobs.json`: the Python tooling that
// writes it (tools/rank_state.py), the engine (this package), and the TUI that
// renders it. Each used to carry its own implicit idea of the shape, and an
// entry with `strengths` as a string was accepted by the engine and crashed the
// renderer three frames later.
//
// The shape now lives in `framework/seen_store.schema.json`, beside the scoring
// tables and for the same reason: it is framework data, it is read by both
// runtimes, and there is no second copy to drift. The Python port is
// `tools/seen_schema.py`, and `tests/fixtures/seen_store_cases.json` pins the
// two implementations to the same verdicts and the same violation paths.
//
// Deliberately NOT a JSON Schema implementation: the repo is zero-runtime-
// dependency by design, and the subset actually needed here is six primitive
// types, `|null` unions, enums, and object/array recursion. Interpreting that
// subset is smaller than the adapter a schema library would need, and it keeps
// the Python side (stdlib only) able to read the same file.
import { readFileSync } from "node:fs";
import { findFrameworkFile } from "./scoring.js";

/** One field of a declared type. */
export interface SchemaField {
  /** A primitive, a `|` union (for example `string|null`), or another type name. */
  type: string;
  required?: boolean;
  /** Closed vocabulary for a string field. */
  enum?: string[];
  /** Element type for an object (its values) or an array (its items). */
  of?: string;
}

export type SchemaType = Record<string, SchemaField>;

export interface SeenStoreSchema {
  schemaVersion?: number;
  root: string;
  types: Record<string, SchemaType>;
}

export interface SchemaViolation {
  /** Dotted/bracketed path to the offending value, e.g. `seen["a"].strengths[0]`. */
  path: string;
  message: string;
}

let cached: SeenStoreSchema | undefined;

/** The canonical schema document. Loaded once, like the scoring tables. */
export function seenStoreSchema(): SeenStoreSchema {
  if (cached) return cached;
  const path = findFrameworkFile("seen_store.schema.json");
  let parsed: unknown;
  try {
    parsed = JSON.parse(readFileSync(path, "utf8"));
  } catch (e) {
    throw new Error(
      `framework/seen_store.schema.json is not readable JSON: ${e instanceof Error ? e.message : String(e)}`,
    );
  }
  const doc = parsed as Partial<SeenStoreSchema>;
  if (!doc.types || !doc.root || !doc.types[doc.root]) {
    throw new Error("framework/seen_store.schema.json must declare `root` and that type under `types`");
  }
  cached = doc as SeenStoreSchema;
  return cached;
}

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function matchesPrimitive(kind: string, value: unknown): boolean {
  switch (kind) {
    case "string":
      return typeof value === "string";
    case "number":
      return typeof value === "number" && Number.isFinite(value);
    case "integer":
      return typeof value === "number" && Number.isInteger(value);
    case "boolean":
      return typeof value === "boolean";
    case "object":
      return isObject(value);
    case "array":
      return Array.isArray(value);
    case "null":
      return value === null;
    default:
      return false;
  }
}

function describe(value: unknown): string {
  if (value === null) return "null";
  if (Array.isArray(value)) return "array";
  if (typeof value === "number" && !Number.isFinite(value)) return "non-finite number";
  return typeof value;
}

/** `field` at the root, `.field` below it: the same rule the Python port uses. */
function join(parent: string, field: string): string {
  return parent ? `${parent}.${field}` : field;
}

function atIndex(path: string, index: number): string {
  return `${path}[${index}]`;
}

/** A map key, quoted exactly as the Python port quotes it. */
function atKey(path: string, key: string): string {
  return `${path}[${JSON.stringify(key)}]`;
}

function validateType(
  typeName: string,
  value: unknown,
  path: string,
  schema: SeenStoreSchema,
  out: SchemaViolation[],
): void {
  for (const part of typeName.split("|").map((p) => p.trim())) {
    const defined = schema.types[part];
    if (defined) {
      // A declared type is always an object shape; anything else falls through
      // to the mismatch report rather than being coerced.
      if (isObject(value)) {
        validateFields(defined, value, path, schema, out);
        return;
      }
      continue;
    }
    if (matchesPrimitive(part, value)) return;
  }
  out.push({ path: path || "<root>", message: `expected ${typeName}, got ${describe(value)}` });
}

function validateFields(
  definition: SchemaType,
  value: Record<string, unknown>,
  path: string,
  schema: SeenStoreSchema,
  out: SchemaViolation[],
): void {
  for (const [field, spec] of Object.entries(definition)) {
    const present = Object.prototype.hasOwnProperty.call(value, field);
    const child = join(path, field);
    if (!present) {
      if (spec.required) out.push({ path: child, message: "required" });
      continue;
    }
    const item = value[field];
    const before = out.length;
    validateType(spec.type, item, child, schema, out);
    // A wrong type is the finding; an enum or element error on top of it would
    // report the same value twice under the same path.
    if (out.length > before) continue;
    if (spec.enum && !spec.enum.includes(item as string)) {
      out.push({ path: child, message: `expected one of ${spec.enum.join("|")}, got ${JSON.stringify(item)}` });
    }
    if (spec.of) {
      if (Array.isArray(item)) {
        item.forEach((entry, i) => validateType(spec.of!, entry, atIndex(child, i), schema, out));
      } else if (isObject(item)) {
        for (const [key, entry] of Object.entries(item)) {
          validateType(spec.of!, entry, atKey(child, key), schema, out);
        }
      }
    }
  }
}

/** Validate an arbitrary document against the canonical schema. */
export function validateAgainstSeenSchema(
  document: unknown,
  schema: SeenStoreSchema = seenStoreSchema(),
): SchemaViolation[] {
  const out: SchemaViolation[] = [];
  validateType(schema.root, document, "", schema, out);
  return out;
}

/**
 * Validate a seen store.
 *
 * `onlyKeys` narrows the report to the entries an invocation is about to write.
 * A hand-edited store can carry a legacy field shape somewhere the current run
 * never touches; refusing to save the whole file over it would block a write
 * that did not cause the problem.
 */
export function validateSeenStore(
  document: unknown,
  onlyKeys?: Iterable<string>,
): SchemaViolation[] {
  const violations = validateAgainstSeenSchema(document);
  if (!onlyKeys) return violations;
  const keys = new Set(onlyKeys);
  const KEY_PATH = /^seen\[("(?:[^"\\]|\\.)*")\]/;
  return violations.filter((v) => {
    const match = KEY_PATH.exec(v.path);
    if (!match) return true; // a root-level problem concerns every entry
    try {
      return keys.has(JSON.parse(match[1]) as string);
    } catch {
      return true;
    }
  });
}
