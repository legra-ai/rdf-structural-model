"""Build GraphArch guides and matching rustdoc, then validate local links."""

import argparse
from html.parser import HTMLParser
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
from urllib.parse import unquote, urljoin, urlsplit


SITE_URL = "https://legra-ai.github.io/rdf-structural-model/"


class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.anchors = set()
        self.links = []

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if "id" in attrs:
            self.anchors.add(attrs["id"])
        if tag == "a" and "name" in attrs:
            self.anchors.add(attrs["name"])
        for attribute in ("href", "src"):
            if attrs.get(attribute):
                self.links.append(attrs[attribute])


def validate_site(site):
    pages = {}
    for path in site.rglob("*.html"):
        page = Links()
        page.feed(path.read_text(encoding="utf-8"))
        pages[path.resolve()] = page
    if (site / "index.html").resolve() not in pages:
        raise RuntimeError("Documentation has no index.html")
    failures = []
    count = 0
    for path, page in pages.items():
        page_url = urljoin(SITE_URL, path.relative_to(site).as_posix())
        for link in page.links:
            target_url = urljoin(page_url, link)
            if not target_url.startswith(SITE_URL):
                continue
            parsed = urlsplit(target_url)
            relative = unquote(parsed.path[len(urlsplit(SITE_URL).path):])
            target = (site / relative).resolve()
            if not target.is_relative_to(site):
                failures.append(f"{path}: link leaves the site: {link}")
                continue
            if target.is_dir():
                target /= "index.html"
            if not target.is_file():
                failures.append(f"{path.relative_to(site)}: missing {link}")
            elif parsed.fragment and target in pages:
                anchors = pages[target].anchors
                found = parsed.fragment in anchors or unquote(parsed.fragment) in anchors
                # Rustdoc implements source-line ranges in its source-view JS.
                line_range = re.fullmatch(r"(\d+)-(\d+)", parsed.fragment)
                if line_range and target.is_relative_to(site / "api/src"):
                    found = all(line in anchors for line in line_range.groups())
                if not found:
                    failures.append(f"{path.relative_to(site)}: missing anchor {link}")
            count += 1
    if failures:
        raise RuntimeError("Broken documentation links:\n" + "\n".join(failures))
    print(f"Validated {len(pages)} HTML pages and {count} local links")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--grapharch", default="grapharch", help="GraphArch executable")
    parser.add_argument("--validate-only", type=Path, help="Check an existing site")
    args = parser.parse_args()
    if args.validate_only:
        validate_site(args.validate_only.resolve(strict=True))
        return
    root = Path(__file__).resolve().parent.parent
    output = root / "target/documentation"
    site = output / "site"
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="grapharch-", dir=output) as directory:
        guides = Path(directory)
        subprocess.run([
            args.grapharch, "build", "--offline", "--strict", str(root),
            "--output", str(guides),
        ], cwd=root, check=True)
        # Isolate rustdoc output so no stale API pages can enter this publication.
        rustdoc_target = output / "rustdoc"
        if rustdoc_target.exists():
            shutil.rmtree(rustdoc_target)
        subprocess.run([
            "cargo", "doc", "--locked", "--no-deps", "--all-features",
            "--target-dir", str(rustdoc_target),
        ], cwd=root, check=True)
        # Keep the GraphArch-owned output separate from the assembled Pages tree.
        if site.exists():
            shutil.rmtree(site)
        shutil.copytree(guides / "site", site)
        shutil.copyfile(guides / "documentation.nq", output / "documentation.nq")
        shutil.copytree(rustdoc_target / "doc", site / "api")
    (site / "api/index.html").write_text(
        '<!doctype html><html lang="en"><meta charset="utf-8">'
        '<title>RDF structural model API</title>'
        '<meta http-equiv="refresh" content="0;url=rdf_structural_model/index.html">'
        '<a href="rdf_structural_model/index.html">RDF structural model API</a></html>'
    )
    (site / ".nojekyll").touch()
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()
    version = subprocess.check_output([args.grapharch, "--version"], text=True).strip()
    dirty = bool(subprocess.check_output(["git", "status", "--porcelain"], cwd=root, text=True))
    (site / "build.json").write_text(json.dumps({
        "repository": "legra-ai/rdf-structural-model", "revision": revision,
        "dirty": dirty, "grapharch": version, "rustdoc_features": "all",
    }, indent=2) + "\n")
    validate_site(site.resolve())
    print(site)


if __name__ == "__main__":
    main()
