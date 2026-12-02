#!/usr/bin/env python3
"""Validate workspace/seen_jobs.json against the ONE canonical schema.

The shape lives in ``framework/seen_store.schema.json``. Both runtimes read it:

  * the engine  - ``applyos/packages/core/src/schema.ts``
  * the tooling - this module, used by ``tools/rank_state.py`` before a write

Neither keeps a second copy of the field names, so a new field cannot be added
to the writer and forgotten by the reader. ``tests/fixtures/seen_store_cases.json``
pins the two implementations to the same verdicts and the same violation paths;
the TypeScript half of that pin is
``applyos/packages/core/tests/schema.test.ts``.

This is deliberately not a JSON Schema implementation. The subset the contract
needs is six primitive types, ``|null`` unions, closed string vocabularies, and
object/array recursion - and the python-tests CI job installs no third-party
packages at all, so the file has to be interpreted with the stdlib.

Two rules that keep it usable on a real store:

  * unknown fields are ALLOWED. The store is hand-editable and merge-prone, and
    the scraper writes fields /rank does not own.
  * ``only_keys`` narrows a report to the entries this invocation is writing,
    so legacy data somewhere else in the file cannot block an unrelated save.
"""

import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCHEMA_FILE = ROOT / "framework" / "seen_store.schema.json"

_PRIMITIVES = ("string", "number", "integer", "boolean", "object", "array", "null")


def load_schema(path: Path = SCHEMA_FILE) -> dict:
    """The canonical schema, or a loud failure explaining what is missing."""
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise RuntimeError(
            f"{path} is missing - it is the one description of the seen-store "
            "contract, and both the engine and this tooling validate against it."
        )
    except json.JSONDecodeError as exc:
        raise RuntimeError(f"{path} is not valid JSON: {exc}")


def _matches(kind: str, value) -> bool:
    if kind == "string":
        return isinstance(value, str)
    if kind == "number":
        return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)
    if kind == "integer":
        # JSON has one number type: `1.0` is an integer on both sides of the pin.
        return isinstance(value, int) and not isinstance(value, bool) or (
            isinstance(value, float) and value.is_integer()
        )
    if kind == "boolean":
        return isinstance(value, bool)
    if kind == "object":
        return isinstance(value, dict)
    if kind == "array":
        return isinstance(value, list)
    if kind == "null":
        return value is None
    return False


def _describe(value) -> str:
    if value is None:
        return "null"
    if isinstance(value, bool):
        return "boolean"
    if isinstance(value, float) and not math.isfinite(value):
        return "non-finite number"
    if isinstance(value, (int, float)):
        return "number"
    if isinstance(value, list):
        return "array"
    if isinstance(value, dict):
        return "object"
    if isinstance(value, str):
        return "string"
    return type(value).__name__


def _join(parent: str, field: str) -> str:
    """`field` at the root, `.field` below it - the same rule as the TS port."""
    return field if not parent else f"{parent}.{field}"


def _at_index(path: str, index: int) -> str:
    return f"{path}[{index}]"


def _at_key(path: str, key: str) -> str:
    return f"{path}[{json.dumps(key, ensure_ascii=False)}]"


def _validate_type(type_name: str, value, path: str, schema: dict, out: list) -> None:
    types = schema.get("types", {})
    for part in (p.strip() for p in type_name.split("|")):
        defined = types.get(part)
        if defined is not None:
            if isinstance(value, dict):
                _validate_fields(defined, value, path, schema, out)
                return
            continue
        if _matches(part, value):
            return
    out.append(f"{path or '<root>'}: expected {type_name}, got {_describe(value)}")


def _validate_fields(definition: dict, value: dict, path: str, schema: dict, out: list) -> None:
    for field, spec in definition.items():
        child = _join(path, field)
        if field not in value:
            if spec.get("required"):
                out.append(f"{child}: required")
            continue
        item = value[field]
        before = len(out)
        _validate_type(spec.get("type", "string"), item, child, schema, out)
        # A wrong type is the finding; an enum or element error on top of it
        # would report the same value twice under the same path.
        if len(out) > before:
            continue
        allowed = spec.get("enum")
        if allowed is not None and item not in allowed:
            out.append(
                f"{child}: expected one of {'|'.join(allowed)}, got "
                f"{json.dumps(item, ensure_ascii=False)}"
            )
        element = spec.get("of")
        if element:
            if isinstance(item, list):
                for index, entry in enumerate(item):
                    _validate_type(element, entry, _at_index(child, index), schema, out)
            elif isinstance(item, dict):
                for key, entry in item.items():
                    _validate_type(element, entry, _at_key(child, key), schema, out)


def validate(document, schema: dict | None = None) -> list[str]:
    """Every violation in `document`, as readable `path: message` strings."""
    schema = schema or load_schema()
    out: list[str] = []
    _validate_type(schema.get("root", "store"), document, "", schema, out)
    return out


def violations(document, schema: dict | None = None) -> list[dict]:
    """The same findings as structured {path, message} rows, for `--format json`."""
    rows = []
    for finding in validate(document, schema):
        path, _, message = finding.partition(": ")
        rows.append({"path": path, "message": message})
    return rows


def _path_key(path: str) -> str | None:
    """The entry key a violation sits under, or None for a root-level problem."""
    if not path.startswith('seen["'):
        return None
    end = path.find('"]', 6)
    if end < 0:
        return None
    try:
        return json.loads(path[5 : end + 1])
    except json.JSONDecodeError:
        return None


def validate_store(document, only_keys=None) -> list[str]:
    """Validate a store, optionally narrowed to the entries being written."""
    findings = validate(document)
    if only_keys is None:
        return findings
    keys = set(only_keys)
    kept = []
    for finding in findings:
        key = _path_key(finding)
        if key is None or key in keys:
            kept.append(finding)
    return kept
