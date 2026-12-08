"""Check the repository layout selected for the GraphArch publication."""

from pathlib import Path
import unittest

SITE = Path(__file__).resolve().parent.parent / "target/documentation/site"


class RepositoryPublication(unittest.TestCase):
    def test_repository_navigation_and_canonical_topics(self):
        home = (SITE / "index.html").read_text(encoding="utf-8")
        self.assertIn('href="repository/"', home)
        repository = (SITE / "repository/index.html").read_text(encoding="utf-8")
        for topic in ("releases", "packages", "licensing", "contributing"):
            with self.subTest(topic=topic):
                self.assertIn(f'href="../repository/{topic}/"', repository)
                self.assertTrue((SITE / "repository" / topic / "index.html").is_file())

    def test_guides_and_experimental_api_remain_published(self):
        for route in ("getting-started", "standard-values", "serialization", "extensions", "coverage", "contributing"):
            with self.subTest(route=route):
                self.assertTrue((SITE / route / "index.html").is_file())
        self.assertTrue((SITE / "api/rdf_structural_model/struct.ByteLiteral.html").is_file())


if __name__ == "__main__":
    unittest.main()
