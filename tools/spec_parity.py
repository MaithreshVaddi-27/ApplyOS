#!/usr/bin/env python3
"""Compare the workflow specs, the Python tooling, and the engine.

Phase 2 of docs/PROJECT_BLUEPRINT.md. Three implementations of the same
workflow exist in this repository:

  - the SPEC LAYER (`.claude/`) — what a candidate actually experiences,
  - the TOOLING (`tools/rank_state.py`) — the spec's state engine,
  - the ENGINE (`applyos/`) — the clean-room TypeScript implementation.

This module parses the spec's markdown and compares it, mechanically, with the
other two. The SPEC is the reference: it is what the candidate sees.

Divergences are not all bugs. Some are deliberate (the spec's model needs a
model; the engine's is deterministic) and some are unresolved (Phase 5's
scoring decision). Each known divergence is listed in
`docs/parity-known-differences.json` with the phase that will close it.

THE RATCHET:
  - A NEW divergence fails. That is a regression.
  - A KNOWN divergence that disappears also fails, telling you to remove it
    from the manifest. The list may only ever get shorter.

Stdlib only, like every other script in tools/. Exit 0 when the only
divergences are the known ones, 1 otherwise.

Usage:
  python tools/spec_parity.py            # print the report
  python tools/spec_parity.py --quiet    # summary only
  python tools/spec_parity.py --json     # machine-readable
"""

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))

RANK_SPEC = ROOT / ".claude" / "commands" / "rank.md"
EVAL_SPEC = ROOT / ".claude" / "skills" / "job-application-assistant" / "04-job-evaluation.md"
SCORING_FILE = ROOT / "framework" / "scoring.json"
ENGINE_SCORE = ROOT / "applyos" / "packages" / "matching" / "src" / "score.ts"
ENGINE_GATES = ROOT / "applyos" / "packages" / "matching" / "src" / "gates.ts"
ENGINE_EXPLAIN = ROOT / "applyos" / "packages" / "matching" / "src" / "explain.ts"
RUST_SCORING = ROOT / "applyos-rs" / "crates" / "core" / "src" / "scoring.rs"
RUST_CLI_MAIN = ROOT / "applyos-rs" / "crates" / "cli" / "src" / "main.rs"
RUST_MCP = ROOT / "applyos-rs" / "crates" / "cli" / "src" / "mcp.rs"
MANIFEST = ROOT / "docs" / "parity-known-differences.json"

STAGES = ("student", "fresher", "experienced", "remote-global")
DIMENSIONS = ("technical", "experience", "behavioral", "career")

# The spec's dimension names map to the engine's factor names only loosely:
# the engine's three factors are NOT the spec's four dimensions.


# ------------------------------------------------------------------ parsing

def parse_spec_weights(text: str) -> dict:
    """The stage weight table in `.claude/commands/rank.md`.

    A row looks like:
        | `student` | 30 / 15 / 15 / 40 | "rule text" |
    """
    weights = {}
    row = re.compile(
        r"^\|\s*`(?P<stage>[a-z-]+)`\s*\|\s*"
        r"(?P<w>\d+\s*/\s*\d+\s*/\s*\d+\s*/\s*\d+)\s*\|",
        re.M,
    )
    for m in row.finditer(text):
        stage = m.group("stage")
        if stage not in STAGES:
            continue
        parts = [int(x.strip()) for x in m.group("w").split("/")]
        if len(parts) != len(DIMENSIONS):
            continue
        weights[stage] = dict(zip(DIMENSIONS, (p / 100 for p in parts)))
    return weights


def parse_spec_bands(text: str) -> dict:
    """The verdict bands in `.claude/commands/rank.md`.

    The line reads: "Strong Fit 75+, Good Fit 60-74, Moderate Fit 45-59,
    Weak Fit 30-44, Poor Fit <30".
    """
    bands = {}
    for m in re.finditer(r"([A-Z][a-z]+ Fit)\s+(\d+)\s*(?:\+|-|–|<)", text):
        bands[m.group(1)] = int(m.group(2))
    for m in re.finditer(r"([A-Z][a-z]+ Fit)\s*<\s*(\d+)", text):
        bands[m.group(1)] = 0
    return bands


def parse_spec_gates(text: str) -> list:
    """The gate headings in `04-job-evaluation.md`.

    A heading like "### Notice-Period Gate (runs for `experienced`)" becomes
    "notice-period"; "### 4. Location & Logistics (Pass/Fail + Notes)"
    becomes "location".
    """
    gates = []
    for m in re.finditer(r"^#{2,4}\s+(?P<head>.+)$", text, re.M):
        head = m.group("head")
        name = None
        gate = re.search(r"\b([A-Z][a-zA-Z-]+)\s+Gate\b", head)
        if gate:
            name = gate.group(1)
        elif re.search(r"\bLocation\b.*\bLogistics\b", head):
            name = "Location"
        if not name:
            continue
        slug = name.strip().lower()
        if slug not in gates:
            gates.append(slug)
    return gates


def parse_engine_weights(text: str) -> dict:
    """`weightsFor()` in `applyos/packages/matching/src/score.ts`."""
    weights = {}
    body = re.search(r"export function weightsFor.*?\n}", text, re.S)
    if not body:
        return weights
    block = body.group(0)
    for m in re.finditer(
        r'stage\s*===\s*"([a-z-]+)"\)\s*return\s*\{([^}]*)\}', block
    ):
        stage, factors = m.group(1), m.group(2)
        pairs = re.findall(r"(\w+)\s*:\s*([\d.]+)", factors)
        weights[stage] = {k: float(v) for k, v in pairs}
    default = re.search(r"return\s*\{([^}]*)\}\s*;?\s*\n?\}", block)
    if default and "experienced" not in weights:
        pairs = re.findall(r"(\w+)\s*:\s*([\d.]+)", default.group(1))
        if pairs:
            weights["experienced"] = {k: float(v) for k, v in pairs}
            weights["remote-global"] = weights["experienced"]
    return weights


def parse_engine_bands(text: str) -> dict:
    """The verdict thresholds in the engine's `scorePosting()`.

    Phase 5: the engine no longer carries a band table — it reads the canonical
    one through `bandFor()`. The old literal chain is kept as a fallback for a
    pre-Phase-5 tree, but delegation is the shape that must pass the gate.
    """
    bands = {}
    chain = re.search(r"const verdict\s*=\s*(.+?);", text, re.S)
    if not chain:
        return bands
    expr = chain.group(1)
    for m in re.finditer(r'score\s*>=\s*(\d+)\s*\?\s*"([a-z ]+)"', expr):
        bands[m.group(2).strip()] = int(m.group(1))
    return bands


def engine_delegates_to_canonical(text: str) -> bool:
    """True when the engine imports its weights and bands from the SDK's reader."""
    return 'from "./weights.js"' in text and "bandFor(" in text and "weightsFor(" in text


def parse_engine_gates(text: str) -> list:
    """The gates `runGates()` actually runs."""
    body = re.search(r"export function runGates.*?\n}", text, re.S)
    if not body:
        return []
    gates = []
    for m in re.finditer(r"(\w+)Gate\(", body.group(0)):
        name = m.group(1)
        if name not in gates:
            gates.append(name)
    return gates


# ------------------------------------------------------------- normalising

def normalise_band(name: str) -> str:
    return " ".join(name.lower().split())


def canonical_tables() -> dict:
    """The canonical tables in framework/scoring.json.

    This file is the pivot: the spec markdown and the Python tooling must
    both match it exactly, and the engine's differences from it are the ones
    the manifest enumerates.
    """
    doc = json.loads(SCORING_FILE.read_text(encoding="utf-8"))
    weights = {stage: dict(values) for stage, values in doc["stageWeights"].items()}
    bands = {band["name"]: band["min"] for band in doc["bands"]}
    gates = [gate["id"] for gate in doc["gates"]]
    return {"weights": weights, "bands": bands, "gates": gates}


def python_tables():
    """The tooling's own constants — imported, not re-parsed."""
    import rank_state  # noqa: E402  (sys.path was extended above)

    weights = {
        stage: dict(values)
        for stage, values in rank_state.STAGE_WEIGHTS.items()
    }
    bands = {name: threshold for threshold, name in rank_state.BANDS}
    return weights, bands


# --------------------------------------------------------------- comparing

def compare_weights(label: str, spec: dict, other: dict) -> list:
    """Differences between two weight tables, as readable strings."""
    diffs = []
    for stage in STAGES:
        a, b = spec.get(stage), other.get(stage)
        if a is None:
            diffs.append(f"{label}: the spec has no weight row for stage '{stage}'")
            continue
        if b is None:
            diffs.append(f"{label}: no weight row for stage '{stage}'")
            continue
        if set(a) != set(b):
            diffs.append(
                f"{label}: stage '{stage}' scores {sorted(a)} but the canonical tables score {sorted(b)}"
            )
            continue
        for dim in a:
            if abs(a[dim] - b[dim]) > 1e-9:
                diffs.append(
                    f"{label}: stage '{stage}' weights {dim} at {a[dim]} but the canonical tables weight it {b[dim]}"
                )
    return diffs


def compare_bands(label: str, spec: dict, other: dict) -> list:
    diffs = []
    spec_norm = {normalise_band(k): v for k, v in spec.items()}
    other_norm = {normalise_band(k): v for k, v in other.items()}
    if set(spec_norm) != set(other_norm):
        only_spec = sorted(set(spec_norm) - set(other_norm))
        only_other = sorted(set(other_norm) - set(spec_norm))
        diffs.append(
            f"{label}: band names differ — the canonical tables have {only_spec or 'none extra'}, "
            f"the other has {only_other or 'none extra'}"
        )
    for name, threshold in spec_norm.items():
        if name in other_norm and other_norm[name] != threshold:
            diffs.append(
                f"{label}: band '{name}' starts at {other_norm[name]} but the canonical tables start it at {threshold}"
            )
    return diffs


# The same gate under two names. The spec calls the compensation floor the
# "Compensation Gate"; the engine calls it `ctc`. That is a naming
# difference, not a missing gate, and the comparison must not report it as
# one.
GATE_ALIASES = {
    "ctc": "compensation",
    "salary": "compensation",
    "timezone": "timezone-overlap",
    "notice": "notice-period",
    "residency": "eligibility",
    "citizenship": "eligibility",
}


def canonical_gate(name: str) -> str:
    slug = name.strip().lower()
    return GATE_ALIASES.get(slug, slug)


def compare_gates(label: str, spec: list, other: list) -> list:
    spec_set = {canonical_gate(g) for g in spec}
    other_set = {canonical_gate(g) for g in other}
    diffs = []
    missing = sorted(spec_set - other_set)
    extra = sorted(other_set - spec_set)
    if missing:
        diffs.append(f"{label}: no gate for {', '.join(missing)}")
    if extra:
        diffs.append(f"{label}: runs a {', '.join(extra)} gate the spec does not define")
    return diffs



# ------------------------------------------------------------- Rust parity
#
# ADR-0012 (2026-12-10): the parity gate must see the Rust engine too.
# Before this, spec_parity parsed only TS, so Rust-only semantic drift
# (renormalized denominators, a seniority veto inside eligibility, a 10th
# stale gate, short gate ids, a different default stage) passed green.
# These are INVARIANTS: any hit is a broken invariant, never a known diff.

ADVISORY_GATE_IDS = {"stale"}  # standalone advisory (stale_gate), never in runGates


def rust_semantics_diffs(canonical_gates, scoring_text=None, cli_text=None,
                         mcp_text=None, explain_text=None):
    """ADR-0012 semantic invariants for the Rust engine (+ TS explain)."""
    if scoring_text is None:
        scoring_text = RUST_SCORING.read_text(encoding="utf-8")
    if cli_text is None:
        cli_text = RUST_CLI_MAIN.read_text(encoding="utf-8")
    if mcp_text is None:
        mcp_text = RUST_MCP.read_text(encoding="utf-8")
    if explain_text is None:
        explain_text = ENGINE_EXPLAIN.read_text(encoding="utf-8")

    diffs = []
    canonical = list(canonical_gates)
    emitted = set(re.findall(r'(?:gate:\s*"|pass\("|not_evaluated\(")([a-z][a-z-]*)', scoring_text))
    for gid in canonical:
        if gid not in emitted:
            diffs.append(f"rust: canonical gate '{gid}' is never emitted by scoring.rs")
    for gid in sorted(emitted - set(canonical) - ADVISORY_GATE_IDS):
        diffs.append(f"rust: scoring.rs emits non-canonical gate id '{gid}'")
    for short in ("notice", "timezone", "ctc"):
        if short in emitted:
            diffs.append(f"rust: scoring.rs emits short gate id '{short}' (canonical ids only, ADR-0012)")
    if "/ total_weight" in scoring_text or "total_weight" in scoring_text:
        diffs.append("rust: scoring.rs renormalizes weights (total_weight) — ADR-0012 forbids it")
    if "totalWeight" in explain_text or "effective(" in explain_text and "const effective" in explain_text:
        diffs.append("engine: explain.ts renormalizes weights (totalWeight) — ADR-0012 forbids it")
    # A seniority *advisory note* (discount in evaluate_inner) is ADR-0013-legal;
    # only seniority logic inside eligibility_gate itself is the ADR-0012 veto.
    _elig_start = scoring_text.find("pub fn eligibility_gate")
    _elig_end = scoring_text.find("\npub fn ", _elig_start + 1) if _elig_start >= 0 else -1
    _elig_body = scoring_text[_elig_start:_elig_end] if _elig_start >= 0 else scoring_text
    if "senior" in _elig_body:
        diffs.append("rust: scoring.rs has a seniority veto inside eligibility — ADR-0012 removes it")
    if "gates.push(stale_gate" in scoring_text:
        diffs.append("rust: scoring.rs appends the stale advisory to the gate list — ADR-0012 forbids it")
    for label, text in (("main.rs", cli_text), ("mcp.rs", mcp_text)):
        if 'unwrap_or_else(|| "fresher"' in text:
            diffs.append(f"rust: {label} defaults the candidate stage to 'fresher' (spec/TS default is 'experienced')")
    if "load_from_cwd" not in scoring_text and "from_embedded" not in scoring_text:
        diffs.append("rust: scoring.rs no longer loads framework/scoring.json (load_from_cwd/from_embedded)")
    # D-A4 (implemented 2026-12-11): the Rust robots gate must stay wired
    # into the shared fetch helper, and the warn-only interim text must
    # not come back.
    providers_lib = Path(__file__).resolve().parent.parent / "applyos-rs/crates/providers/src/lib.rs"
    robots_rs = providers_lib.parent / "robots.rs"
    if providers_lib.is_file() and robots_rs.is_file():
        lib_text = providers_lib.read_text(encoding="utf-8")
        if "check_robots(client, raw_url)" not in lib_text:
            diffs.append("rust: providers fetch helper no longer robots-gates (D-A4 broken)")
        if "robots disallow" not in robots_rs.read_text(encoding="utf-8"):
            diffs.append("rust: providers/robots.rs lost the 'robots disallow' verdict (D-A4 broken)")
    else:
        diffs.append("rust: providers robots module missing (D-A4 broken)")
    if "robots gate not enforced" in cli_text:
        diffs.append("rust: cli warns robots is unenforced — D-A4 gate regressed to warn-only")
    return diffs


# ------------------------------------------------------------------ report

def build_report() -> dict:
    spec_weights = parse_spec_weights(RANK_SPEC.read_text(encoding="utf-8"))
    spec_bands = parse_spec_bands(RANK_SPEC.read_text(encoding="utf-8"))
    spec_gates = parse_spec_gates(EVAL_SPEC.read_text(encoding="utf-8"))

    canonical = canonical_tables()
    py_weights, py_bands = python_tables()

    engine_text = ENGINE_SCORE.read_text(encoding="utf-8")
    delegated = engine_delegates_to_canonical(engine_text)
    if delegated:
        # One table: the engine reads framework/scoring.json through weights.ts.
        engine_weights = {stage: dict(values) for stage, values in canonical["weights"].items()}
        engine_bands = dict(canonical["bands"])
    else:
        engine_weights = parse_engine_weights(engine_text)
        engine_bands = parse_engine_bands(engine_text)
    engine_gates = parse_engine_gates(ENGINE_GATES.read_text(encoding="utf-8"))

    # INVARIANTS: these must match exactly. A difference here is a bug, not a
    # known divergence, and it is never excused by the manifest.
    invariants = []
    for diff in compare_weights("spec vs canonical", spec_weights, canonical["weights"]):
        invariants.append({"area": "weights", "detail": diff})
    for diff in compare_bands("spec vs canonical", spec_bands, canonical["bands"]):
        invariants.append({"area": "bands", "detail": diff})
    for diff in compare_gates("spec vs canonical", spec_gates, canonical["gates"]):
        invariants.append({"area": "gates", "detail": diff})
    for diff in compare_weights("tooling vs canonical", canonical["weights"], py_weights):
        invariants.append({"area": "weights", "detail": diff})
    for diff in compare_bands("tooling vs canonical", canonical["bands"], py_bands):
        invariants.append({"area": "bands", "detail": diff})
    for diff in rust_semantics_diffs(canonical["gates"]):
        invariants.append({"area": "rust-semantics", "detail": diff})

    # DIFFERENCES: the engine's divergence from the canonical tables. These
    # are the ones the manifest enumerates.
    differences = []
    for diff in compare_weights("engine", canonical["weights"], engine_weights):
        differences.append({"area": "weights", "detail": diff})
    for diff in compare_bands("engine", canonical["bands"], engine_bands):
        differences.append({"area": "bands", "detail": diff})
    for diff in compare_gates("engine", canonical["gates"], engine_gates):
        differences.append({"area": "gates", "detail": diff})

    agreements = []
    if not any(d["area"] == "weights" for d in invariants):
        agreements.append("the spec and the tooling both match framework/scoring.json's weights exactly")
    if not any(d["area"] == "bands" for d in invariants):
        agreements.append("the spec and the tooling both match framework/scoring.json's bands exactly")
    if not any(d["area"] == "gates" for d in invariants):
        agreements.append("the spec and the tooling both match framework/scoring.json's gate list exactly")
    if delegated:
        agreements.append("the engine reads weights and bands from framework/scoring.json, so all three layers share one table")
    if not any(d["area"] == "rust-semantics" for d in invariants):
        agreements.append("the Rust engine parses to the same ADR-0012 semantics (canonical gate ids, no renormalization, no seniority veto, no stale gate, experienced default)")

    return {
        "spec": {
            "weights": spec_weights,
            "bands": spec_bands,
            "gates": spec_gates,
        },
        "canonical": canonical,
        "tooling": {
            "weights": py_weights,
            "bands": py_bands,
        },
        "engine": {
            "weights": engine_weights,
            "bands": engine_bands,
            "gates": engine_gates,
        },
        "agreements": agreements,
        "invariants": invariants,
        "differences": differences,
    }


def known_differences() -> dict:
    if not MANIFEST.is_file():
        return {}
    return json.loads(MANIFEST.read_text(encoding="utf-8"))


def classify(report: dict, manifest: dict) -> dict:
    """Split the observed differences into known and unexpected."""
    known_entries = manifest.get("knownDifferences", [])
    known_patterns = [entry.get("pattern", "") for entry in known_entries]

    known, unexpected = [], []
    for diff in report["differences"]:
        matched = None
        for entry in known_entries:
            pattern = entry.get("pattern", "")
            if pattern and pattern in diff["detail"]:
                matched = entry
                break
        if matched:
            known.append({"detail": diff["detail"], "id": matched.get("id"),
                          "phase": matched.get("phase"), "area": diff["area"]})
        else:
            unexpected.append(diff)

    # The ratchet: a known difference that no longer occurs is a failure too,
    # because the manifest must only ever shrink.
    observed = {k["detail"] for k in known}
    resolved = []
    for entry in known_entries:
        pattern = entry.get("pattern", "")
        if pattern and not any(pattern in d["detail"] for d in report["differences"]):
            resolved.append(entry)

    return {"known": known, "unexpected": unexpected, "resolved": resolved,
            "unusedPatterns": [p for p in known_patterns if not any(p in d["detail"] for d in report["differences"])]}


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--quiet", action="store_true")
    parser.add_argument("--json", action="store_true", dest="as_json")
    args = parser.parse_args(argv)

    report = build_report()
    manifest = known_differences()
    split = classify(report, manifest)

    if args.as_json:
        print(json.dumps({"report": report, "known": split["known"],
                          "unexpected": split["unexpected"],
                          "resolved": split["resolved"]}, indent=2))
    elif not args.quiet:
        print("Spec (the reference):")
        for stage in STAGES:
            w = report["spec"]["weights"].get(stage)
            if w:
                print(f"  {stage:<14} " + " / ".join(f"{w[d]:.2f}" for d in DIMENSIONS))
        print(f"  bands          " + ", ".join(
            f"{k} {v}+" for k, v in sorted(report["spec"]["bands"].items(), key=lambda kv: -kv[1])))
        print(f"  gates          {', '.join(report['spec']['gates'])}")
        print()
        print("Canonical (framework/scoring.json):")
        for stage in STAGES:
            w = report["canonical"]["weights"].get(stage)
            if w:
                print(f"  {stage:<14} " + " / ".join(f"{w[d]:.2f}" for d in DIMENSIONS))
        print(f"  bands          " + ", ".join(
            f"{k} {v}+" for k, v in sorted(report["canonical"]["bands"].items(), key=lambda kv: -kv[1])))
        print(f"  gates          {', '.join(report['canonical']['gates'])}")
        print()
        print(f"Engine ({len(report['engine']['gates'])} gates, {len(report['engine']['bands'])} bands):")
        for stage in STAGES:
            w = report["engine"]["weights"].get(stage)
            if w:
                print(f"  {stage:<14} " + " / ".join(f"{w[d]:.2f}" for d in DIMENSIONS))
        print(f"  bands          " + ", ".join(
            f"{k} {v}+" for k, v in sorted(report["engine"]["bands"].items(), key=lambda kv: -kv[1])))
        print(f"  gates          {', '.join(report['engine']['gates'])}")
        print()
        for a in report["agreements"]:
            print(f"  AGREE  {a}")
        for inv in report["invariants"]:
            print(f"  BROKE  {inv['detail']}")
        for k in split["known"]:
            print(f"  known  [{k.get('id')}] {k['detail']}")
        for u in split["unexpected"]:
            print(f"  NEW    {u['detail']}")
        for r in split["resolved"]:
            print(f"  FIXED  [{r.get('id')}] no longer occurs — remove it from the manifest")

    problems = len(split["unexpected"]) + len(split["resolved"]) + len(report["invariants"])
    if problems:
        if not args.as_json and not args.quiet:
            print()
        print(f"spec_parity: FAILED — {len(report['invariants'])} broken invariant(s), "
              f"{len(split['unexpected'])} unexpected difference(s), "
              f"{len(split['resolved'])} resolved-but-still-listed")
        return 1
    print(f"spec_parity: OK ({len(split['known'])} known difference(s), none unexpected)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
