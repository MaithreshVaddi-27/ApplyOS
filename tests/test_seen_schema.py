#!/usr/bin/env python3
"""The Python half of the seen-store schema pin.

`framework/seen_store.schema.json` is read by `tools/seen_schema.py` (this
side) and `applyos/packages/core/src/schema.ts`. One corpus,
`tests/fixtures/seen_store_cases.json`, states the expected verdict for each
document; both halves assert the same paths, so a validator that starts
accepting something the other rejects fails here rather than in a workspace.
"""

import json
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO / "tools"))

import seen_schema  # noqa: E402

CORPUS = REPO / "tests" / "fixtures" / "seen_store_cases.json"


def expected_paths(case):
    return sorted(case["expected_paths"])


class SharedSchemaCorpus(unittest.TestCase):
    def test_the_corpus_is_not_a_stub(self):
        cases = json.loads(CORPUS.read_text(encoding="utf-8"))["cases"]
        self.assertGreater(len(cases), 15)
        self.assertTrue(all(c["why"] for c in cases), "every case explains itself")

    def test_every_case_matches_its_expected_paths(self):
        cases = json.loads(CORPUS.read_text(encoding="utf-8"))["cases"]
        for case in cases:
            with self.subTest(why=case["why"]):
                got = sorted(v.split(": ")[0] for v in seen_schema.validate(case["doc"]))
                self.assertEqual(got, expected_paths(case), case["why"])


class ValidatorContract(unittest.TestCase):
    """The rules the two implementations must share, stated directly."""

    def test_unknown_fields_are_additive(self):
        self.assertEqual(seen_schema.validate({"seen": {"a": {"first_seen": "x", "custom": [1]}}}), [])

    def test_the_schema_is_loaded_from_the_repository_root(self):
        schema = seen_schema.load_schema()
        self.assertEqual(schema["root"], "store")
        self.assertIn("entry", schema["types"])
        self.assertIn("explanation", schema["types"])

    def test_a_missing_required_field_names_it(self):
        findings = seen_schema.validate(
            {"seen": {"a": {"explanation": {"dimensions": [], "gates": []}}}}
        )
        self.assertEqual(findings, [
            'seen["a"].explanation.modelVersion: required',
        ])

    def test_a_number_field_rejects_a_numeric_string(self):
        findings = seen_schema.validate({"seen": {"a": {"rank_score": "72"}}})
        self.assertEqual(len(findings), 1)
        self.assertIn('seen["a"].rank_score', findings[0])

    def test_integer_accepts_a_whole_float_like_the_typescript_port(self):
        # JSON has one number type; `1.0` is an integer on both sides.
        self.assertEqual(seen_schema.validate({"schemaVersion": 1.0, "seen": {}}), [])

    def test_only_keys_narrows_the_report(self):
        doc = {"seen": {"good": {"title": "A"}, "legacy": {"rank_score": "nope"}}}
        self.assertTrue(seen_schema.validate_store(doc))
        self.assertEqual(seen_schema.validate_store(doc, only_keys=["good"]), [])

    def test_a_root_level_problem_is_never_filtered_away(self):
        self.assertEqual(len(seen_schema.validate_store({"seen": []}, only_keys=["good"])), 1)

    def test_violations_are_structured_for_json_output(self):
        rows = seen_schema.violations({"seen": {"a": {"strengths": "not an array"}}})
        self.assertEqual(rows[0]["path"], 'seen["a"].strengths')
        self.assertIn("array", rows[0]["message"])


if __name__ == "__main__":
    unittest.main()
