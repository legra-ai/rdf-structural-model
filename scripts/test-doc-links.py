"""Regression tests for generated documentation link checks."""

import importlib.util
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("build_docs", Path(__file__).with_name("build-docs.py"))
build_docs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(build_docs)


class DocumentationLinks(unittest.TestCase):
    def test_missing_page_and_anchor_fail(self):
        for link in ("missing/", "#missing"):
            with self.subTest(link=link), tempfile.TemporaryDirectory() as directory:
                site = Path(directory).resolve()
                (site / "index.html").write_text(f'<a href="{link}">broken</a>')
                with self.assertRaisesRegex(RuntimeError, "Broken documentation links"):
                    build_docs.validate_site(site)

    def test_rustdoc_encoded_ids_and_source_ranges(self):
        with tempfile.TemporaryDirectory() as directory:
            site = Path(directory).resolve()
            source = site / "api/src/example.rs.html"
            source.parent.mkdir(parents=True)
            source.write_text('<a id=12></a><a id=16></a>')
            (site / "index.html").write_text(
                '<a id="impl-Clone%3CT%3E"></a>'
                '<a href="#impl-Clone%3CT%3E">implementation</a>'
                '<a href="api/src/example.rs.html#12-16">source</a>'
            )
            build_docs.validate_site(site)
            source.write_text('<a id=12></a>')
            with self.assertRaisesRegex(RuntimeError, "missing anchor"):
                build_docs.validate_site(site)

    def test_absolute_site_links_are_checked(self):
        with tempfile.TemporaryDirectory() as directory:
            site = Path(directory).resolve()
            (site / "index.html").write_text(
                f'<a href="{build_docs.SITE_URL}api/missing.html">API</a>'
            )
            with self.assertRaisesRegex(RuntimeError, "missing"):
                build_docs.validate_site(site)


if __name__ == "__main__":
    unittest.main()
