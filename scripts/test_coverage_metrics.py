"""Regression tests for the reviewed-inventory documentation metric."""
import importlib.util
import collections
import json
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    "coverage_docs", Path(__file__).with_name("test-requirement-coverage.py")
)
docs = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(docs)


class CoverageMetricTests(unittest.TestCase):
    def test_coverage_summary_distinguishes_dataset_items_from_containers(self):
        row = next(line for line in docs.COVERAGE_DOCUMENT.read_text().splitlines()
                   if line.startswith("| Dataset items"))
        self.assertIn("`DatasetItem`", row)
        self.assertIn("empty named graphs", row)
        self.assertIn("No dataset container", row)

    def test_guidance_is_visible_without_lowering_implementation_share(self):
        rows = [
            {"revision": revision, "status": status, "category": category}
            for revision in docs.REVISIONS
            for status, category in [("unit", "IMPLEMENTABLE-CONTRACT"),
                                     ("outside", "GUIDANCE")]
        ]
        result = docs.breadth_summary(rows, {})
        self.assertIn("| RDF 1.1 | 1 | 0 | 0 | 0 | 0 | 1 | 100.0% | 1 | 2 |", result)
        self.assertIn("reviewed", result.lower())
        self.assertIn("not exhaustive", result.lower())

    def test_blocked_optional_contract_stays_in_denominator(self):
        rows = [{"id": revision, "revision": revision, "status": "outside",
                 "category": "IMPLEMENTABLE-CONTRACT"} for revision in docs.REVISIONS]
        ownership = {"RDF 1.1": {"crate": "x", "component": "y"},
                     "RDF 1.2": {"ecosystem_gap": "none"}}
        result = docs.breadth_summary(rows, ownership)
        self.assertIn("| RDF 1.1 | 0 | 0 | 1 | 1 | 0 | 1 | 0.0% | 0 | 1 |", result)
        self.assertIn("| RDF 1.2 | 0 | 0 | 1 | 0 | 1 | 1 | 0.0% | 0 | 1 |", result)

    def test_not_implemented_contract_without_owner_or_gap_fails(self):
        row = {"id": "X", "status": "outside", "category": "IMPLEMENTABLE-CONTRACT"}
        reviewed = {"reviewed_sources": [{"repository": "xsd-datatypes"}]}
        with self.assertRaisesRegex(ValueError, "names no owner or ecosystem gap"):
            docs.validate_ownership([row], {**reviewed, "ownership": {}})
        for bad in ({"crate": "unreviewed", "component": "T"}, {"crate": "xsd-datatypes"},
                    {"ecosystem_gap": " "}, {"crate": "xsd-datatypes", "component": " "}):
            with self.assertRaises(ValueError):
                docs.validate_ownership([row], {**reviewed, "ownership": {"X": bad}})
        docs.validate_ownership([row], {**reviewed, "ownership": {"X": {"ecosystem_gap": "None"}}})
        docs.validate_ownership(
            [row], {**reviewed, "ownership": {"X": {"crate": "xsd-datatypes", "component": "T"}}})

    def test_ownership_is_not_assigned_to_entries_implemented_here(self):
        row = {"id": "X", "status": "unit", "category": "IMPLEMENTABLE-CONTRACT"}
        with self.assertRaisesRegex(ValueError, "implemented here"):
            docs.validate_ownership([row], {"reviewed_sources": [],
                                            "ownership": {"X": {"ecosystem_gap": "g"}}})

    def test_every_published_not_implemented_contract_is_owned_or_a_gap(self):
        rows = json.loads(docs.CATALOG.read_text())
        docs.validate_ownership(rows, json.loads(docs.RESPONSIBILITIES.read_text()))

    def test_width_inventory_keeps_all_two_hundred_contracts(self):
        rows = json.loads(docs.CATALOG.read_text())
        counts = collections.Counter(row["category"] for row in rows)
        self.assertEqual(len(rows), 223)
        self.assertEqual(counts, {"IMPLEMENTABLE-CONTRACT": 200, "GUIDANCE": 11,
                                  "DECLARATION": 10, "EXTERNAL-OBLIGATION": 2})

    def test_context_responsibility_is_explicit_and_not_missing_code(self):
        row = {"id": "CONTEXT", "status": "outside", "category": "DECLARATION"}
        group = {"id": "meaning", "title": "Referents", "owner": "Publisher",
                 "why": "External meaning", "limits": "No oracle", "requirements": ["CONTEXT"],
                 "evidence": ["Dated Concepts"], "availability": "context"}
        docs.validate_responsibilities([row], {"groups": [group]})
        row["category"] = "IMPLEMENTABLE-CONTRACT"
        with self.assertRaisesRegex(ValueError, "context"):
            docs.validate_responsibilities([row], {"groups": [group]})

    def test_inventory_displays_non_executable_category(self):
        row = {"id": "RDF11-CONTEXT", "revision": "RDF 1.1", "section": "1.3",
               "source": docs.REVISIONS["RDF 1.1"] + "#referents", "status": "outside",
               "category": "GUIDANCE", "clause": "Publisher advice", "reason": "No interaction model",
               "tests": []}
        self.assertIn("| GUIDANCE |", docs.document([row]))


if __name__ == "__main__":
    unittest.main()
