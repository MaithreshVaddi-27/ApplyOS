"""Hybrid packet H1-01 parity fixtures (Python side).

Asserts the shared fixtures in tests/fixtures/parity/ against the Python
canonical readers: tools/rank_state.py's STAGE_WEIGHTS must equal
framework/scoring.json (via the generated scoring_weights.json snapshot),
the tracker fixture must parse as real CSV (quoted comma + multiline note),
and the RemoteOK pointer fixture must resolve to parseable arrays with the
recorded counts. Dedupe key/collapse behaviour itself is asserted in the TS
and Rust suites (Python has no canonical dedupeKey; rank_state.norm is a
tracker-pair normaliser with different semantics, pinned by its own tests).
"""
import csv
import json
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
FIX = REPO / "tests" / "fixtures" / "parity"
sys.path.insert(0, str(REPO / "tools"))


def load_json(name):
    return json.loads((FIX / name).read_text(encoding="utf-8"))


class TestScoringWeightsParity(unittest.TestCase):
    def test_fixture_matches_framework_file(self):
        framework = json.loads((REPO / "framework" / "scoring.json").read_text(encoding="utf-8"))
        fixture = load_json("scoring_weights.json")
        self.assertEqual(fixture["stageWeights"], framework["stageWeights"])
        self.assertEqual(fixture["bands"], framework["bands"])
        self.assertEqual(fixture["dimensions"], framework["dimensions"])

    def test_rank_state_weights_match_fixture(self):
        import rank_state

        fixture = load_json("scoring_weights.json")
        self.assertEqual(
            {stage: dict(values) for stage, values in rank_state.STAGE_WEIGHTS.items()},
            fixture["stageWeights"],
        )


class TestTrackerFixture(unittest.TestCase):
    def test_quoted_comma_and_multiline_note_parse(self):
        with (FIX / "tracker_rows.csv").open(encoding="utf-8", newline="") as fh:
            rows = list(csv.DictReader(fh))
        self.assertEqual(len(rows), 3)
        self.assertEqual(rows[0]["company"], "Acme, Inc.")
        self.assertIn("follow-up", rows[1]["notes"])
        self.assertIn("\n", rows[1]["notes"])


class TestRemoteOkPointer(unittest.TestCase):
    def test_pointer_resolves_with_recorded_counts(self):
        pointer = load_json("remoteok_payload.json")
        feed = json.loads((REPO / pointer["feed_fixture"]).read_text(encoding="utf-8"))
        expected = json.loads((REPO / pointer["expected_fixture"]).read_text(encoding="utf-8"))
        self.assertEqual(len(feed), pointer["feed_entries"])
        self.assertEqual(len(expected), pointer["expected_entries"])


class TestDedupeFixtureSchema(unittest.TestCase):
    def test_cases_present_with_expected_values(self):
        cases = load_json("dedupe_cases.json")
        self.assertEqual(len(cases["key_cases"]), 7)  # +1 Phase A: scheme-variant-same-key
        self.assertTrue(all("expected" in c for c in cases["key_cases"]))
        self.assertEqual(len(cases["collapse_cases"]), 4)
        self.assertTrue(all("expected_locations" in c for c in cases["collapse_cases"]))


if __name__ == "__main__":
    unittest.main()
