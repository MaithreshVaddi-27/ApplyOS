#!/usr/bin/env python3
"""State helper for /rank: select candidates and write results back.

/rank reads the whole of seen_jobs.json into the model's context to filter it
by eye (Step 1), then re-emits the whole file to record scores (Step 4). That
cost is paid on every run regardless of how many jobs are actually scored, and
it grows for the life of the workspace, since seen_jobs.json is append-only by
design and most stored entries are `skipped`.

This moves the state-file traffic into code. Three subcommands:

  candidates   select the eligible entries for this run and project only the
               fields a scoring agent needs
  sweep        rule 6's expiry pass over entries this run did not re-score -
               a stored-date comparison, no fetch, no agent
  apply        write scoring results back to seen_jobs.json and print the
               ranked/vetoed/expired rows Step 5's report is built from
  validate     check the store against framework/seen_store.schema.json - the
               one schema both this tool and the engine validate against

Selection and projection follow Step 1's existing rules exactly (status
filter, tracker exclusion, focus filter, `--limit`/`--all`); the write-back
follows Step 4's existing rules exactly (the `location` -> `location_verdict`
legacy migration, the deadline null-is-not-a-correction rule, verbatim
strengths/gaps persistence, idempotent skip of already-ranked entries); the
sweep follows rule 6 exactly (defensive date parsing, an absent deadline left
alone, `--all` making a retired entry revivable).

Nothing here fetches a posting or judges a fit. Scoring stays with the model;
this only removes the state file from the conversation.

Usage:
  python3 tools/rank_state.py candidates [--all] [--focus TEXT] [--limit N]
  python3 tools/rank_state.py sweep [--write] [--exclude KEY,KEY]
  python3 tools/rank_state.py apply --results results.json [--dry-run]
  python3 tools/rank_state.py validate

Both subcommands print JSON on stdout. Exit 0 on success, 1 on a usage or
state error, or on `apply` when any result could not be written.
"""

import argparse
import json
import math
import os
import re
import sys
import tempfile
from datetime import date, timedelta
from pathlib import Path

import seen_schema

ROOT = Path(__file__).resolve().parent.parent
STATE = ROOT / "workspace" / "seen_jobs.json"
TRACKER = ROOT / "workspace" / "job_search_tracker.csv"

# The canonical scoring tables live in framework/scoring.json and are read by
# the spec layer (as the reference), by this tool, and by the engine. They are
# data, not code, so that a change to the spec's weights or bands lands in one
# place instead of three that drift.
#
# This file is stdlib-only on purpose: the python-tests CI job installs no Bun
# and no third-party packages, so the table is read with `json` and nothing
# else.
SCORING_FILE = ROOT / "framework" / "scoring.json"


def load_scoring() -> dict:
    """The canonical tables, or a loud failure explaining what is missing."""
    try:
        return json.loads(SCORING_FILE.read_text(encoding="utf-8"))
    except FileNotFoundError:
        sys.exit(
            f"{SCORING_FILE} is missing - the canonical scoring tables live there, "
            "and the spec's weights and bands are defined by them."
        )
    except json.JSONDecodeError as exc:
        sys.exit(f"{SCORING_FILE} is not valid JSON: {exc}")


_SCORING = load_scoring()

# 04-job-evaluation.md
WEIGHTS = dict(_SCORING["stageWeights"]["experienced"])
# Per-stage weighting rows from /rank Step 1 (mirrors 04-job-evaluation.md).
# The default row is the experienced row, so omitting --stage preserves behavior.
STAGE_WEIGHTS = {stage: dict(values) for stage, values in _SCORING["stageWeights"].items()}
# Verdict bands, strongest first: (inclusive lower bound, name).
BANDS = tuple((band["min"], band["name"]) for band in _SCORING["bands"])
# The canonical gate definitions, for the parity gate and for the engine.
GATE_DEFINITIONS = tuple(_SCORING["gates"])
SCORING_VERSION = _SCORING["scoringVersion"]

DEFAULT_LIMIT = 10
URGENT_DAYS = 7
# The verdict vocabulary /rank persists. A value outside it is rejected rather
# than written: the veto below compares against the literal "FAIL", so an
# unvalidated spelling from an agent-authored results file ("fail", "maybe")
# would either slip past the veto or be stored as a value no reader expects.
LOCATION_VERDICTS = ("FAIL", "PASS", "FLAG")
LANGUAGE_VERDICTS = ("FAIL", "PASS")
GATE_VERDICTS = ("PASS", "FAIL", "FLAG")
# Dimension status vocabulary, shared with applyos/packages/core/src/state.ts
# and pinned by framework/seen_store.schema.json. `scored` means a score WITH a
# quote from the posting; `unattributed` means the score counted but no quote
# was supplied - the honest record, never a fabricated explanation.
STATUS_SCORED = "scored"
STATUS_UNATTRIBUTED = "unattributed"
ISO = re.compile(r"^\d{4}-\d{2}-\d{2}$")
_NORM_RE = re.compile(r"[^a-z0-9]")


def load_state(path: Path) -> tuple[dict, dict]:
    """Return (document, seen-map). The map is mutated in place by callers."""
    if not path.is_file():
        sys.exit(f"{path} not found - run /scrape first")
    try:
        doc = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        sys.exit(f"{path} is not valid JSON: {exc}")
    seen = doc.get("seen") if isinstance(doc, dict) and "seen" in doc else doc
    if not isinstance(seen, dict):
        sys.exit(f"{path}: expected an object of job entries")
    # Every consumer calls entry.get(...), so a non-dict value is a crash waiting
    # to happen on the next command. This state file is hand-editable and
    # merge-prone, so report the offending key instead of raising AttributeError
    # from three frames deeper.
    bad = [k for k, v in seen.items() if not isinstance(v, dict)]
    if bad:
        shown = ", ".join(repr(k) for k in bad[:5])
        more = f" (+{len(bad) - 5} more)" if len(bad) > 5 else ""
        sys.exit(
            f"{path}: {len(bad)} entr{'y' if len(bad) == 1 else 'ies'} under 'seen' "
            f"{'is' if len(bad) == 1 else 'are'} not an object: {shown}{more}. "
            "Each key must map to a job-entry object."
        )
    return doc, seen


def save_state(path: Path, doc: dict, strict_keys=None) -> None:
    """Validate, then atomically replace the store.

    Validation runs on the way OUT: the schema (framework/seen_store.schema.json)
    is the contract every reader was promised, and a document this tool emits
    has to match it. `strict_keys` narrows the report to the entries this run
    wrote, so legacy data elsewhere cannot block an unrelated save.

    The replace is atomic because a half-written seen_jobs.json loses the
    scrape history.
    """
    problems = seen_schema.validate_store(doc, only_keys=strict_keys)
    if problems:
        shown = "\n  ".join(problems[:5])
        more = f"\n  (+{len(problems) - 5} more)" if len(problems) > 5 else ""
        sys.exit(
            f"refusing to write {path}: {len(problems)} value(s) break "
            f"framework/seen_store.schema.json:\n  {shown}{more}"
        )
    fd, tmp = tempfile.mkstemp(dir=str(path.parent), prefix=".seen_jobs.", suffix=".tmp")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as fh:
            json.dump(doc, fh, indent=2, ensure_ascii=False)
            fh.write("\n")
        os.replace(tmp, path)
    except BaseException:
        Path(tmp).unlink(missing_ok=True)
        raise


def parse_iso(value) -> date | None:
    """Rule 6's defensive-parse rule: anything that is not YYYY-MM-DD is treated
    exactly like an absent value - never compared, never guessed at."""
    if not isinstance(value, str) or not ISO.match(value.strip()):
        return None
    try:
        return date.fromisoformat(value.strip())
    except ValueError:
        return None


def norm(text) -> str:
    return _NORM_RE.sub("", str(text or "").lower())


def tracker_pairs(path: Path) -> set[tuple[str, str]]:
    """company+role pairs already in the tracker - out of scope for ranking."""
    if not path.is_file():
        return set()
    import csv

    pairs = set()
    with path.open(encoding="utf-8", newline="") as fh:
        for row in csv.DictReader(fh):
            company, role = norm(row.get("company")), norm(row.get("role"))
            if company:
                pairs.add((company, role))
    return pairs


def entry_location_verdict(entry: dict) -> str | None:
    """location_verdict, falling back to a legacy verdict stored under `location`
    (Step 4: "an entry ranked before this rename may carry a legacy PASS/FAIL/
    FLAG string in `location`")."""
    verdict = entry.get("location_verdict")
    if verdict:
        return verdict
    legacy = entry.get("location")
    return legacy if legacy in ("PASS", "FAIL", "FLAG") else None


def cmd_candidates(args) -> int:
    _, seen = load_state(args.state)
    excluded = tracker_pairs(args.tracker)
    focus_lower = args.focus.lower() if args.focus else None

    selected, skipped_tracker = [], 0
    for key, entry in seen.items():
        status = entry.get("status")
        if args.all:
            if status == "skipped":
                continue
        elif status != "new":
            continue
        if (norm(entry.get("company")), norm(entry.get("title"))) in excluded:
            skipped_tracker += 1
            continue
        if focus_lower:
            haystack = " ".join(
                [str(entry.get("title") or ""), str(entry.get("company") or "")]
                + [str(b) for b in entry.get("strengths") or []]
                + [str(b) for b in entry.get("gaps") or []]
            ).lower()
            if focus_lower not in haystack:
                continue
        selected.append(
            {
                "key": key,
                "title": entry.get("title"),
                "company": entry.get("company"),
                "url": entry.get("url"),
                "portal": entry.get("portal"),
                "deadline": entry.get("deadline"),
                "posted_date": entry.get("posted_date"),
            }
        )

    eligible = len(selected)
    if args.limit > 0:
        selected = selected[: args.limit]
    print(
        json.dumps(
            {
                "eligible": eligible,
                "selected": selected,
                "deferred": max(0, eligible - len(selected)),
                "excluded_by_tracker": skipped_tracker,
                "total_entries": len(seen),
            },
            indent=2,
            ensure_ascii=False,
        )
    )
    return 0


def cmd_compact(args) -> int:
    """Drop entries that can never come back, so the store stops growing forever.

    The store is append-only by design and most entries are `skipped`, so it
    grows for the life of the workspace. Sweeping retires entries whose
    deadline has passed; it does nothing for a posting that had no deadline
    and was simply abandoned.

    The rule is deliberately conservative, because a dropped posting is one
    the candidate may see again:

      drop an entry only when ALL of these hold:
        - its status is `skipped` or `expired` (nothing scored, nothing to
          show a ranking for),
        - it has no deadline, or its deadline has passed,
        - it has a posted_date older than the cutoff, and
        - it is not in --exclude.

    An entry with no posted_date is never dropped: without a date there is no
    way to know whether the posting is still live.

    Dry-run is the default. A store is the candidate's own search history,
    and nothing in it is removed without an explicit --write.
    """
    doc, seen = load_state(args.state)
    today = args.today
    exclude = {k for k in (args.exclude or "").split(",") if k}
    cutoff = today - timedelta(days=args.older_than)

    dropped, kept = [], []
    for key, entry in seen.items():
        if key in exclude:
            kept.append(key)
            continue
        if entry.get("status") not in ("skipped", "expired"):
            kept.append(key)
            continue
        deadline = parse_iso(entry.get("deadline"))
        if deadline is not None and deadline >= today:
            kept.append(key)          # still open
            continue
        posted = parse_iso(entry.get("posted_date"))
        if posted is None:
            kept.append(key)          # no date: cannot judge
            continue
        if posted > cutoff:
            kept.append(key)          # too recent
            continue
        dropped.append({
            "key": key,
            "title": entry.get("title"),
            "company": entry.get("company"),
            "portal": entry.get("portal"),
            "posted_date": entry.get("posted_date"),
            "status": entry.get("status"),
        })

    result = {
        "dropped": dropped,
        "dropped_count": len(dropped),
        "kept_count": len(kept),
        "cutoff": cutoff.isoformat(),
        "written": False,
    }

    if args.write and dropped:
        for item in dropped:
            seen.pop(item["key"], None)
        # Nothing is rewritten, only removed, so no entry is in scope for the
        # schema report; a legacy field elsewhere must not block a compaction.
        save_state(args.state, doc, strict_keys=[])
        result["written"] = True

    print(json.dumps(result, indent=2, ensure_ascii=False))
    return 0


def cmd_sweep(args) -> int:
    doc, seen = load_state(args.state)
    today = args.today
    exclude = {k for k in (args.exclude or "").split(",") if k}

    expired, closing, unparseable, checked = [], [], [], 0
    for key, entry in seen.items():
        if entry.get("status") != "ranked" or key in exclude:
            continue
        checked += 1
        raw = entry.get("deadline")
        if raw in (None, ""):
            continue
        parsed = parse_iso(raw)
        if parsed is None:
            unparseable.append({"key": key, "portal": entry.get("portal"), "deadline": raw})
            continue
        row = {
            "key": key,
            "title": entry.get("title"),
            "company": entry.get("company"),
            "url": entry.get("url"),
            "deadline": raw,
        }
        if parsed < today:
            expired.append(row)
        elif (parsed - today).days <= URGENT_DAYS:
            closing.append(row)

    if args.write and expired:
        for row in expired:
            seen[row["key"]]["status"] = "expired"
        save_state(args.state, doc, strict_keys=[row["key"] for row in expired])

    print(
        json.dumps(
            {
                "swept": checked,
                "newly_expired": expired,
                "closing_soon": sorted(closing, key=lambda r: r["deadline"]),
                "unparseable_deadlines": unparseable,
                "written": bool(args.write and expired),
            },
            indent=2,
            ensure_ascii=False,
        )
    )
    return 0


def _evidence_map(value):
    """The agent's per-dimension quotes, or a reported input error.

    An unknown dimension name is an error, not a silent drop: a typo
    ("techncial") would otherwise lose the one piece of evidence that makes the
    score checkable.
    """
    if value is None:
        return {}, None
    if not isinstance(value, dict):
        return None, "evidence must be an object of dimension -> quoted posting text"
    out = {}
    for name, quote in value.items():
        if name not in _SCORING["dimensions"]:
            return None, (
                f"evidence[{name!r}] is not a scoring dimension "
                f"({'|'.join(_SCORING['dimensions'])})"
            )
        if not isinstance(quote, str):
            return None, f"evidence[{name!r}] must be a string quote (got {type(quote).__name__})"
        if quote.strip():
            out[name] = quote.strip()
    return out, None


def _gate_list(value):
    """The gates the agent ran, validated before they are persisted."""
    if value is None:
        return [], None
    if not isinstance(value, list):
        return None, "gates must be an array of {gate, verdict, note}"
    out = []
    for index, gate in enumerate(value):
        if not isinstance(gate, dict):
            return None, f"gates[{index}] must be an object"
        name = gate.get("gate")
        if not isinstance(name, str) or not name.strip():
            return None, f"gates[{index}].gate must be a non-empty string"
        verdict = gate.get("verdict")
        verdict = verdict.strip().upper() if isinstance(verdict, str) else ""
        if verdict not in GATE_VERDICTS:
            return None, (
                f"gates[{index}].verdict must be one of {'|'.join(GATE_VERDICTS)} "
                f"(got {gate.get('verdict')!r})"
            )
        note = gate.get("note") or ""
        if not isinstance(note, str):
            return None, f"gates[{index}].note must be a string"
        out.append({"gate": name.strip(), "verdict": verdict, "note": note})
    return out, None


def _note_list(value):
    if value is None:
        return [], None
    if not isinstance(value, list):
        return None, "notes must be an array of strings"
    out = []
    for index, note in enumerate(value):
        if not isinstance(note, str):
            return None, f"notes[{index}] must be a string"
        if note.strip():
            out.append(note.strip())
    return out, None


def build_explanation(scores: dict, weights: dict, stage: str, result: dict):
    """The persisted explanation for one scored entry.

    Every field here is derived from values the run actually produced: the
    dimension scores that were summed, the weights from framework/scoring.json,
    and the quotes the agent returned. A dimension with no quote is recorded as
    `unattributed` with `evidence: null` - the score is real, the explanation
    for it is simply absent, and the reader is told which. Nothing is invented.

    Returns (explanation, error).
    """
    evidence, problem = _evidence_map(result.get("evidence"))
    if problem:
        return None, problem
    gates, problem = _gate_list(result.get("gates"))
    if problem:
        return None, problem
    notes, problem = _note_list(result.get("notes"))
    if problem:
        return None, problem

    dimensions = []
    for name in _SCORING["dimensions"]:
        score = scores.get(name)
        weight = float(weights[name])
        quote = evidence.get(name)
        dimensions.append(
            {
                "name": name,
                "weight": round(weight, 6),
                "raw": round(float(score) / 100.0, 6),
                # Σ contribution × 100 is exactly the overall score, so the
                # stored number is reproducible from the stored rows.
                "contribution": round(float(score) * weight / 100.0, 6),
                "evidence": quote,
                "status": STATUS_SCORED if quote else STATUS_UNATTRIBUTED,
            }
        )

    explanation = {
        "modelVersion": SCORING_VERSION,
        "stage": stage,
        "dimensions": dimensions,
        "gates": gates,
    }
    if notes:
        explanation["notes"] = notes
    judgment_version = result.get("judgment_version")
    if isinstance(judgment_version, str) and judgment_version.strip():
        explanation["judgmentVersion"] = judgment_version.strip()
    return explanation, None


def overall_score(scores: dict, weights: dict | None = None) -> int:
    weights = weights or WEIGHTS
    total = 0.0
    for dim, weight in weights.items():
        value = scores.get(dim)
        if not isinstance(value, (int, float)):
            raise ValueError(f"missing or non-numeric score '{dim}'")
        total += float(value) * weight
    return int(math.floor(total + 0.5 + 1e-9))


def band(score: int) -> str:
    for floor, name in BANDS:
        if score >= floor:
            return name
    return "Poor Fit"


def normalise_verdict(value, allowed: tuple[str, ...], field: str):
    """Return (verdict, error) for a persisted PASS/FAIL/FLAG-style field.

    None means "not supplied", which is not a correction: the caller keeps the
    stored value. Anything supplied is upper-cased (so "fail" still vetoes) and
    must be a member of `allowed`; an unknown value is an input error, never a
    value written back for a later reader to misinterpret.
    """
    if value is None:
        return None, None
    if not isinstance(value, str):
        return None, f"{field} must be a string (got {type(value).__name__})"
    verdict = value.strip().upper()
    if verdict not in allowed:
        return None, f"{field} must be one of {'|'.join(allowed)} (got {value!r})"
    return verdict, None


def cmd_apply(args) -> int:
    doc, seen = load_state(args.state)
    today = args.today
    try:
        results = json.loads(Path(args.results).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        sys.exit(f"cannot read results file {args.results}: {exc}")
    if isinstance(results, dict):
        results = results.get("results", [])
    if not isinstance(results, list):
        sys.exit("results file must be a JSON array of scoring objects")

    rows, expired, errors = [], [], []
    written_keys = []
    for index, result in enumerate(results):
        if not isinstance(result, dict):
            # results.json is authored by the agent, so a malformed entry is an
            # expected input error, not a crash: report it like any other.
            errors.append({
                "key": f"results[{index}]",
                "error": f"scoring object must be an object, got {type(result).__name__}",
            })
            continue
        scores = result.get("scores") or {}
        if not isinstance(scores, dict):
            errors.append({
                "key": result.get("key"),
                "error": f"scores must be an object, got {type(scores).__name__}",
            })
            continue
        key = result.get("key")
        entry = seen.get(key)
        if entry is None:
            errors.append({"key": key, "error": "no such key in seen_jobs.json"})
            continue

        if result.get("status") == "expired":
            entry["status"] = "expired"
            written_keys.append(key)
            expired.append(
                {"key": key, "title": entry.get("title"), "company": entry.get("company"), "url": entry.get("url")}
            )
            continue

        location_verdict, verdict_error = normalise_verdict(
            result.get("location_verdict"), LOCATION_VERDICTS, "location_verdict"
        )
        language_gate, gate_error = normalise_verdict(
            result.get("language_gate"), LANGUAGE_VERDICTS, "language_gate"
        )
        problem = verdict_error or gate_error
        if problem:
            # Nothing is written for this entry: the score, status and veto
            # fields are all part of one update, and half of it would be worse
            # than none of it.
            errors.append({"key": key, "error": problem})
            continue

        try:
            score = overall_score(scores, STAGE_WEIGHTS[args.stage])
        except ValueError as exc:
            errors.append({"key": key, "error": str(exc)})
            continue

        # The explanation is built BEFORE any field is touched, for the same
        # reason the verdicts are validated first: a rejected result never
        # half-writes an entry.
        explanation, explanation_error = build_explanation(
            scores, STAGE_WEIGHTS[args.stage], args.stage, result
        )
        if explanation_error:
            errors.append({"key": key, "error": explanation_error})
            continue

        legacy = entry_location_verdict(entry)
        if entry.get("location") in ("PASS", "FAIL", "FLAG"):
            entry.pop("location", None)  # legacy verdict, never a place
        # Rank history: a re-score (--all) replaces the score, so keep the
        # previous one with its date rather than overwriting silently. Step 5
        # shows movement from it; ±5 pts is triage noise, band changes signal.
        prev_score = entry.get("rank_score")
        if isinstance(prev_score, (int, float)):
            hist = entry.get("rank_history")
            if not isinstance(hist, list):
                hist = []
            hist.append(
                {
                    "score": prev_score,
                    "verdict": entry.get("rank_verdict"),
                    "date": entry.get("rank_date"),
                }
            )
            entry["rank_history"] = hist[-5:]
        else:
            prev_score = None
        entry["status"] = "ranked"
        entry["rank_score"] = score
        entry["rank_verdict"] = band(score)
        entry["rank_date"] = today.isoformat()
        entry["location_verdict"] = location_verdict or legacy or "PASS"
        entry["explanation"] = explanation
        written_keys.append(key)
        # Absence is not a correction here either. This rule governs deadline,
        # strengths and gaps two lines down; defaulting a missing language_gate
        # to "PASS" used to flip a stored FAIL back to PASS *and* delete its
        # note, so a re-score that omitted the field silently cleared a real
        # language blocker (and disarmed the veto below). Only write it when the
        # result actually carries one.
        if language_gate:
            entry["language_gate"] = language_gate
            if language_gate == "PASS":
                entry.pop("language_note", None)
            else:
                note = result.get("language_note")
                if note:
                    entry["language_note"] = note
        # Absence is not a correction: a fetch that degraded to a listing page
        # returns no deadline, and blanking a stored one would erase a real
        # date and make the entry immortal to rule 6's sweep.
        if result.get("deadline"):
            entry["deadline"] = result["deadline"]
        for field in ("strengths", "gaps"):
            value = result.get(field)
            if isinstance(value, list):
                entry[field] = [str(b) for b in value][:3]

        parsed = parse_iso(entry.get("deadline"))
        rows.append(
            {
                "key": key,
                "title": entry.get("title"),
                "company": entry.get("company"),
                "location": entry.get("location"),
                "url": entry.get("url"),
                "score": score,
                "verdict": entry["rank_verdict"],
                "location_verdict": entry["location_verdict"],
                "language_gate": entry.get("language_gate", "PASS"),
                "language_note": entry.get("language_note"),
                "deadline": entry.get("deadline"),
                "posted_date": entry.get("posted_date"),
                "prev_score": prev_score,
                "urgent": bool(parsed and today <= parsed <= today + timedelta(days=URGENT_DAYS)),
                "strengths": entry.get("strengths", []),
                "gaps": entry.get("gaps", []),
            }
        )

    if not args.dry_run:
        save_state(args.state, doc, strict_keys=written_keys)

    rows.sort(key=lambda r: (r["score"], r["urgent"]), reverse=True)
    veto = lambda r: r["location_verdict"] == "FAIL" or r["language_gate"] == "FAIL"
    vetoed = [r for r in rows if veto(r)]
    ranked = [r for r in rows if not veto(r)]
    print(
        json.dumps(
            {
                "ranked": ranked,
                "vetoed": vetoed,
                "expired": expired,
                "errors": errors,
                "written": not args.dry_run,
            },
            indent=2,
            ensure_ascii=False,
        )
    )
    return 1 if errors else 0


def cmd_validate(args) -> int:
    """Read-only check against the one schema both runtimes validate with."""
    try:
        doc = json.loads(args.state.read_text(encoding="utf-8"))
    except OSError as exc:
        sys.exit(f"cannot read {args.state}: {exc}")
    except json.JSONDecodeError as exc:
        sys.exit(f"{args.state} is not valid JSON: {exc}")
    problems = seen_schema.validate(doc)
    print(json.dumps({"valid": not problems, "violations": problems}, indent=2, ensure_ascii=False))
    return 1 if problems else 0


def main() -> int:
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument("--state", type=Path, default=STATE)
    common.add_argument("--today", type=date.fromisoformat, default=date.today())

    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = ap.add_subparsers(dest="command", required=True)

    cand = sub.add_parser("candidates", parents=[common], help="select the entries to score")
    cand.add_argument("--tracker", type=Path, default=TRACKER)
    cand.add_argument("--all", action="store_true", help="include every non-skipped status")
    cand.add_argument("--focus", help="substring filter over title, company and stored fit notes")
    cand.add_argument("--limit", type=int, default=DEFAULT_LIMIT, help="0 for no cap")
    cand.set_defaults(func=cmd_candidates)

    sweep = sub.add_parser("sweep", parents=[common], help="rule 6's expiry pass, no fetch")
    sweep.add_argument("--write", action="store_true", help="persist the expiries")
    sweep.add_argument("--exclude", help="comma-separated keys re-scored this run")
    sweep.set_defaults(func=cmd_sweep)

    compact = sub.add_parser(
        "compact",
        parents=[common],
        help="drop entries that can never come back, so the store stops growing (dry-run by default)",
    )
    compact.add_argument(
        "--older-than",
        type=int,
        default=90,
        help="drop skipped/expired entries posted this many days ago (default: 90)",
    )
    compact.add_argument("--write", action="store_true", help="persist the removals")
    compact.add_argument("--exclude", help="comma-separated keys to keep")
    compact.set_defaults(func=cmd_compact)

    app = sub.add_parser("apply", parents=[common], help="write scoring results back and print the ranking")
    app.add_argument("--results", required=True, help="JSON array from the scoring agents")
    app.add_argument(
        "--stage",
        choices=sorted(STAGE_WEIGHTS),
        default="experienced",
        help="weighting row from /rank Step 1 (default: experienced, the historic weights)",
    )
    app.add_argument("--dry-run", action="store_true")
    app.set_defaults(func=cmd_apply)

    val = sub.add_parser(
        "validate",
        parents=[common],
        help="check the store against framework/seen_store.schema.json",
    )
    val.set_defaults(func=cmd_validate)

    args = ap.parse_args()
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
