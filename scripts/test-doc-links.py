"""Regression tests for generated documentation link checks."""

import importlib.util
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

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


class BuildIsolation(unittest.TestCase):
    def test_cached_unowned_grapharch_output_is_not_reused_or_deleted(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            cached = root / "target/documentation/repository/site"
            cached.mkdir(parents=True)
            sentinel = cached / "unowned.txt"
            sentinel.write_text("cached without GraphArch ownership metadata")

            def run(command, **_kwargs):
                if command[0] == "grapharch":
                    output = Path(command[command.index("--output") + 1])
                    if (output / "site").exists():
                        raise RuntimeError("refusing to replace an unowned output directory")
                    (output / "site").mkdir(parents=True)
                    (output / "site/index.html").write_text("<h1>Guides</h1>")
                    (output / "documentation.nq").write_text("graph")
                else:
                    self.assertEqual(command[:2], ["cargo", "doc"])
                    target = Path(command[command.index("--target-dir") + 1])
                    api = target / "doc/rdf_structural_model"
                    api.mkdir(parents=True)
                    (api / "index.html").write_text("<h1>API</h1>")

            def check_output(command, **_kwargs):
                if command[:2] == ["git", "status"]:
                    return ""
                return "revision" if command[0] == "git" else "grapharch 0.2.41"

            with patch.object(build_docs, "__file__", str(root / "scripts/build-docs.py")), \
                    patch.object(build_docs.subprocess, "run", side_effect=run), \
                    patch.object(build_docs.subprocess, "check_output", side_effect=check_output), \
                    patch("sys.argv", ["build-docs.py"]):
                build_docs.main()
            self.assertEqual(sentinel.read_text(), "cached without GraphArch ownership metadata")
            self.assertTrue((root / "target/documentation/site/api/index.html").is_file())


if __name__ == "__main__":
    unittest.main()
