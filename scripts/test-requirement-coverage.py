"""Check precise Concepts requirement references against executable Rust unit tests."""

import argparse
import collections
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parent.parent
CATALOG = ROOT / "tests/fixtures/concepts-requirements.json"
DOCUMENT = ROOT / "docs/requirements.md"
REVISIONS = {
    "RDF 1.1": "https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/",
    "RDF 1.2": "https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/",
}


def source_for(test):
    parts = test.split("::")
    if len(parts) == 2 and parts[0] == "profile_tests":
        return ROOT / "src/profile_tests.rs"
    if len(parts) == 3 and parts[0] == "requirement_tests":
        return ROOT / "src/requirement_tests" / (parts[1] + ".rs")
    raise ValueError(f"Not a requirement unit-test module: {test}")


def validate(rows, executable):
    ids = set()
    for row in rows:
        identifier = row["id"]
        if identifier in ids:
            raise ValueError(f"Duplicate requirement: {identifier}")
        ids.add(identifier)
        base = REVISIONS[row["revision"]]
        if not row["source"].startswith(base + "#") or not row["source"].split("#")[1]:
            raise ValueError(f"Requirement needs an exact dated section anchor: {identifier}")
        if not row["section"] or not row["clause"]:
            raise ValueError(f"Requirement needs a specific clause: {identifier}")
        if row["status"] == "outside":
            if row["tests"] or not row["reason"]:
                raise ValueError(f"Outside-model requirement needs a reason, not fake coverage: {identifier}")
            continue
        if row["status"] not in ("unit", "boundary") or not row["tests"]:
            raise ValueError(f"Applicable requirement has no Rust unit test: {identifier}")
        if row["status"] == "boundary" and not row["reason"]:
            raise ValueError(f"Known limitation needs its explanation: {identifier}")
        for test in row["tests"]:
            if test not in executable:
                raise ValueError(f"Requirement points to a missing executable unit test: {identifier}: {test}")
            path = source_for(test)
            # Require the exact reference on the named #[test], not elsewhere in its file.
            blocks = re.findall(r"((?:^///[^\n]*\n)+)#\[test\]\nfn (\w+)\(", path.read_text(), re.MULTILINE)
            docs = {name: " ".join(line.removeprefix("///").strip() for line in comment.splitlines())
                    for comment, name in blocks}
            marker = f"Requirement {identifier}: <{row['source']}>"
            if marker not in docs.get(test.split("::")[-1], ""):
                raise ValueError(f"Unit test lacks its precise requirement reference: {identifier}: {test}")


def document(rows):
    lines = [
        "---", "title: Requirement-to-test inventory", "permalink: /requirements/", "nav_order: 7", "---",
        "# Requirement-to-test inventory", "",
        "This inventory reviews the normative definitions and obligations in RDF 1.1 Concepts (2014 Recommendation) and RDF 1.2 Concepts (16 November 2026 CR Draft). IDs below are local audit identifiers, not W3C requirement numbers. Each reference identifies the dated section and a specific clause. Shared clauses have separate entries for both revisions.", "",
        "Every model requirement has at least one executable Rust `#[test]` with the same ID and exact specification URL in its doc comment. `scripts/test-requirement-coverage.py` checks the references against `cargo test --locked --lib -- --list`. It also keeps this page synchronized with the [machine-readable inventory](../tests/fixtures/concepts-requirements.json).", "",
        "A passing test is evidence for the stated assertion, not an exhaustive proof or W3C conformance claim. Known historical-profile differences are labelled **boundary**, not counted as implemented requirements. Graph relations, datatype evaluators and document/HTTP behavior are explicitly **outside** this individual-value library; their rows deliberately have no pretend passing tests. Non-normative sections are guidance, not normative requirements. Requirements inherited from RFC/Unicode/XSD are referenced through the Concepts clauses; this is not a separate exhaustive audit of those specifications.", "",
        "Run `cargo test --locked --lib` and `cargo test --locked --lib --all-features`. No runtime profile validator is introduced. Tests also run from the extracted published crate. See the [representation audit](representation-audit.md) for scope and the [coverage overview](coverage.md).", "",
    ]
    groups = [("unit", "Model requirements with Rust unit tests"), ("boundary", "Known representation boundaries"), ("outside", "Requirements outside this value library")]
    for status, title in groups:
        selected = [row for row in rows if row["status"] == status]
        lines += [f"## {title} ({len(selected)})", "", "| ID and clause reference | Assertion / obligation | Test or scope boundary |", "| --- | --- | --- |"]
        for row in selected:
            reference = f"[{row['id']}]({row['source']}) ({row['revision']} §{row['section']})"
            links = []
            for test in row["tests"]:
                path = source_for(test).relative_to(ROOT).as_posix()
                links.append(f"[`{test}`](../{path})")
            evidence = "; ".join(links)
            if row["reason"]:
                evidence += (" — " if evidence else "") + row["reason"]
            lines.append(f"| {reference} | {row['clause']} | {evidence} |")
        lines.append("")
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="Regenerate the inventory page")
    parser.add_argument("--catalog", type=Path, default=CATALOG)
    args = parser.parse_args()
    listing = subprocess.check_output(["cargo", "test", "--locked", "--lib", "--", "--list"], cwd=ROOT, text=True)
    executable = {line.removesuffix(": test") for line in listing.splitlines() if line.endswith(": test")}
    rows = json.loads(args.catalog.read_text())
    validate(rows, executable)
    expected = document(rows)
    if args.write:
        DOCUMENT.write_text(expected)
    elif DOCUMENT.read_text() != expected:
        raise ValueError("Requirement page differs from the catalog; run with --write")
    print(f"Requirement inventory verified: {dict(collections.Counter(row['status'] for row in rows))}; {len(executable)} executable Rust unit tests")


if __name__ == "__main__":
    main()
