"""Regression tests for the reviewed-inventory documentation metric."""
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    "coverage_docs", Path(__file__).with_name("test-requirement-coverage.py")
)
docs = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(docs)


class CoverageMetricTests(unittest.TestCase):
    def test_guidance_is_visible_without_lowering_implementation_share(self):
        rows = [
            {"revision": revision, "status": status, "category": category}
            for revision in docs.REVISIONS
            for status, category in [("unit", "IMPLEMENTABLE-CONTRACT"),
                                     ("outside", "GUIDANCE")]
        ]
        result = docs.breadth_summary(rows)
        self.assertIn("| RDF 1.1 | 1 | 0 | 0 | 1 | 100.0% | 1 | 2 |", result)
        self.assertIn("reviewed", result.lower())
        self.assertIn("not exhaustive", result.lower())

    def test_blocked_optional_contract_stays_in_denominator(self):
        rows = [{"revision": revision, "status": "outside", "category": "IMPLEMENTABLE-CONTRACT"}
                for revision in docs.REVISIONS]
        self.assertIn("| RDF 1.2 | 0 | 0 | 1 | 1 | 0.0% | 0 | 1 |", docs.breadth_summary(rows))


if __name__ == "__main__":
    unittest.main()
