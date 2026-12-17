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
RESPONSIBILITIES = ROOT / "tests/fixtures/concepts-responsibilities.json"
BREADTH_DOCUMENT = ROOT / "docs/specification-coverage.md"
COVERAGE_DOCUMENT = ROOT / "docs/coverage.md"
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
        "This inventory reviews executable contracts and visible guidance, declarations and external premises in RDF 1.1 Concepts (2014 Recommendation) and RDF 1.2 Concepts (16 November 2026 CR Draft). IDs below are local audit identifiers, not W3C requirement numbers. Each reference identifies the dated section and a specific clause. Shared clauses have separate entries for both revisions.", "",
        "Every model requirement has at least one executable Rust `#[test]` with the same ID and exact specification URL in its doc comment. `scripts/test-requirement-coverage.py` checks the references against `cargo test --locked --lib -- --list`. It also keeps this page synchronized with the [machine-readable inventory](../tests/fixtures/concepts-requirements.json).", "",
        "A passing test is evidence for the stated assertion, not an exhaustive proof or W3C conformance claim. Known historical-profile differences are labelled **boundary**, not counted as implemented requirements. Graph relations, datatype evaluators and document/HTTP behavior are explicitly **outside** this individual-value library; their rows deliberately have no pretend passing tests. Non-normative sections are guidance, not normative requirements. Requirements inherited from RFC/Unicode/XSD are referenced through the Concepts clauses; this is not a separate exhaustive audit of those specifications.", "",
        "Run `cargo test --locked --lib` and `cargo test --locked --lib --all-features`. No runtime profile validator is introduced. Tests also run from the extracted published crate. See the [representation audit](representation-audit.md) for scope and the [coverage overview](coverage.md).", "",
        "For the percentage denominators, why a requirement is not implemented here, and which other crates or gaps own it, see [specification breadth and responsibility](specification-coverage.md). Each contract not implemented here names its owning crate or an explicit ecosystem gap; naming an owner is not a conformance claim for that crate.", "",
    ]
    groups = [("unit", "Model requirements with Rust unit tests"), ("boundary", "Known representation boundaries"), ("outside", "Contracts and context outside this value library")]
    for status, title in groups:
        selected = [row for row in rows if row["status"] == status]
        lines += [f"## {title} ({len(selected)})", "", "| ID and clause reference | Category | Assertion / obligation | Test or scope boundary |", "| --- | --- | --- | --- |"]
        for row in selected:
            reference = f"[{row['id']}]({row['source']}) ({row['revision']} §{row['section']})"
            links = []
            for test in row["tests"]:
                path = source_for(test).relative_to(ROOT).as_posix()
                links.append(f"[`{test}`](../{path})")
            evidence = "; ".join(links)
            if row["reason"]:
                evidence += (" — " if evidence else "") + row["reason"]
            lines.append(f"| {reference} | {row['category']} | {row['clause']} | {evidence} |")
        lines.append("")
    return "\n".join(lines)


def validate_responsibilities(rows, responsibilities):
    outside = {row["id"] for row in rows if row["status"] == "outside"}
    indexed = {row["id"]: row for row in rows}
    assigned = []
    groups = set()
    for group in responsibilities["groups"]:
        if group["id"] in groups:
            raise ValueError("Duplicate responsibility group: " + group["id"])
        groups.add(group["id"])
        for field in ("title", "owner", "why", "limits", "requirements", "evidence"):
            if not group[field]:
                raise ValueError(f"Responsibility group lacks {field}: {group['id']}")
        if group["availability"] not in {"available", "partial", "consumer", "gap", "candidate", "utility", "composition", "context"}:
            raise ValueError("Responsibility group needs an explicit implementation status")
        if group["availability"] == "context" and any(
                indexed[identifier]["category"] == "IMPLEMENTABLE-CONTRACT"
                for identifier in group["requirements"]):
            raise ValueError("Executable contracts cannot be hidden in a context responsibility group")
        assigned.extend(group["requirements"])
    if len(assigned) != len(set(assigned)) or set(assigned) != outside:
        raise ValueError("Every outside-model requirement needs exactly one responsibility assignment")


def is_unowned_contract(row):
    return row["status"] == "outside" and row["category"] == "IMPLEMENTABLE-CONTRACT"


def validate_ownership(rows, responsibilities):
    """Every contract not implemented here names its owning crate or an explicit ecosystem gap."""
    ownership = responsibilities.get("ownership", {})
    reviewed = {source["repository"] for source in responsibilities["reviewed_sources"]}
    required = {row["id"] for row in rows if is_unowned_contract(row)}
    for identifier in sorted(required):
        entry = ownership.get(identifier)
        if entry is None:
            raise ValueError(f"Not-implemented-here contract names no owner or ecosystem gap: {identifier}")
        if set(entry) == {"crate", "component"}:
            if entry["crate"] not in reviewed:
                raise ValueError(f"Owner crate lacks a reviewed source revision: {identifier}: {entry['crate']}")
            if not entry["component"].strip():
                raise ValueError(f"Owner needs its implementing component: {identifier}")
        elif set(entry) == {"ecosystem_gap"}:
            if not entry["ecosystem_gap"].strip():
                raise ValueError(f"Ecosystem gap needs its explanation: {identifier}")
        else:
            raise ValueError(f"Ownership needs exactly crate+component or ecosystem_gap: {identifier}")
    extra = set(ownership) - required
    if extra:
        raise ValueError("Ownership assigned to entries implemented here or not contracts: " + ", ".join(sorted(extra)))


def ownership_label(entry):
    if "ecosystem_gap" in entry:
        return "**ecosystem gap**: " + entry["ecosystem_gap"]
    return f"`{entry['crate']}`: {entry['component']}"


def breadth_summary(rows, ownership):
    lines = [
        "## Specification breadth", "",
        "This is this crate's contribution to the reviewed executable-contract inventory. Guidance and umbrella declarations remain visible separately. It is not source-code coverage or exhaustive W3C certification.", "",
        "| Concepts revision | Implemented | Known limitations | Not implemented here | Owned elsewhere | Ecosystem gap | Contract total | Implemented share | Other visible entries | Inventory total |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for revision in REVISIONS:
        visible = [row for row in rows if row["revision"] == revision]
        contracts = [row for row in visible if row["category"] == "IMPLEMENTABLE-CONTRACT"]
        counts = collections.Counter(row["status"] for row in contracts)
        total = len(contracts)
        percentage = f"{100 * counts['unit'] / total:.1f}%" if total else "N/A"
        outside = [ownership[row["id"]] for row in contracts if row["status"] == "outside"]
        gaps = sum(1 for entry in outside if "ecosystem_gap" in entry)
        lines.append(f"| {revision} | {counts['unit']} | {counts['boundary']} | {counts['outside']} | {len(outside) - gaps} | {gaps} | {total} | {percentage} | {len(visible) - total} | {len(visible)} |")
    categories = collections.Counter(row["category"] for row in rows)
    lines += ["", f"All {len(rows)} reviewed entries remain visible: {categories['IMPLEMENTABLE-CONTRACT']} implementable contracts, {categories['GUIDANCE']} guidance items, {categories['DECLARATION']} declarations and {categories['EXTERNAL-OBLIGATION']} external obligations. Each row records its category and rationale in the [inventory](../tests/fixtures/concepts-requirements.json).", "",
              "Every contract not implemented here names either the legra-ai crate and component that implements it, checked against a pinned source revision, or an explicit ecosystem gap. Owned elsewhere is attribution, not a conformance result for that crate.", "",
              "The denominator is curated and unweighted, not exhaustive of every sentence or transitive RFC/XSD obligation. Optional algorithms, conditional obligations, blocked or ambiguous contracts and unfinished implementations remain in the denominator. Refusal-only tests and documented provider preconditions do not establish an implemented positive algorithm. Clauses differ greatly in size. Each of the 39 compatible XSD datatypes has its own conditional interpretation entry in each revision. Separate guidance and declaration tracking does not assert that those statements are unimportant or satisfied.", ""]
    return "\n".join(lines)


def group_anchor(group):
    return re.sub(r"-+", "-", re.sub(r"[^a-z0-9 -]", "", group["title"].lower()).replace(" ", "-"))


def breadth_document(rows, responsibilities):
    lines = [
        "---", "title: Specification breadth and responsibility", "permalink: /specification-coverage/", "nav_order: 8", "---",
        "# Specification breadth and responsibility", "",
        breadth_summary(rows, responsibilities["ownership"]),
        "## What outside this crate means", "",
        "It means **not implemented by rdf-structural-model**, not unimportant, impossible to share, or automatically implemented elsewhere. The current crate represents individual values. Graph membership needs a collection/backend; datatype interpretation has value semantics distinct from term identity; document and HTTP behavior need input/output context. Combining crates still requires adapters, matching identity contracts and end-to-end tests.", "",
        "Value-level traversal, groundness, empty-graph declarations and explicit Skolem replacement are implemented here. Graph-wide queries and collection invariants still require the caller-owned relation. Skolem namespace ownership and global freshness remain external preconditions, distinct from the checked mapping.", "",
        "## Existing crates, partial support and gaps", "",
        f"Review date: {responsibilities['reviewed_on']}. {responsibilities['evidence_level']}", "",
        "`rdflib-turbo` is a Python distribution with native Rust components; its `rdflib-turbo-native` component is marked `publish = false`. Naming that repository is not claiming there is a standalone published Rust dependency for this model to adopt. The vendored RDFC implementation and its documented identity choices must be reviewed separately from upstream crates with similar names.", "",
        "| Responsibility | Entries | Logical owner / existing component | Evidence status |",
        "| --- | ---: | --- | --- |",
    ]
    for group in responsibilities["groups"]:
        lines.append(f"| [{group['title']}](#{group_anchor(group)}) | {len(group['requirements'])} | {group['owner']} | {group['availability']} |")
    ownership = responsibilities["ownership"]
    per_crate = collections.Counter(entry["crate"] for entry in ownership.values() if "crate" in entry)
    gaps = sorted(identifier for identifier, entry in ownership.items() if "ecosystem_gap" in entry)
    lines += ["", "## Owners of contracts not implemented here", "", "| Owning crate | Contracts |", "| --- | ---: |"]
    lines += [f"| `{crate}` | {count} |" for crate, count in sorted(per_crate.items())]
    lines += [f"| Ecosystem gap | {len(gaps)} |", ""]
    by_id = {row["id"]: row for row in rows}
    for group in responsibilities["groups"]:
        lines += ["", f"## {group['title']}", "", f"Status: **{group['availability']}**.", "", f"Owner/component: {group['owner']}", "", f"Why separate today: {group['why']}", "", f"Current support and gaps: {group['limits']}", "", "Inventory entries:", ""] + [f"- [{identifier}]({by_id[identifier]['source']})" + (f" — {ownership_label(ownership[identifier])}" if identifier in ownership else "") for identifier in group["requirements"]] + ["", "Evidence: " + "; ".join(f"[{entry['label']}]({entry['url']})" for entry in group["evidence"]) + "."]
    lines += ["", "## Reviewed source revisions", ""]
    for source in responsibilities["reviewed_sources"]:
        lines.append(f"- [{source['repository']} at `{source['revision'][:12]}`]({source['url']})")
    outside_counts = collections.Counter(row["revision"] for row in rows if row["status"] == "outside")
    outside_summary = " and ".join(f"{outside_counts[revision]} {revision}" for revision in REVISIONS)
    lines += ["", f"No joint ecosystem percentage is inferred from these references. The source/test inspection identifies components and gaps; it does not rerun their complete conformance suites or verify every release artifact. Every one of the {outside_summary} outside entries is assigned exactly once in the [responsibility data](../tests/fixtures/concepts-responsibilities.json); CI checks that assignment against the [requirement inventory](requirements.md).", ""]
    return "\n".join(lines)


def coverage_with_summary(rows, responsibilities):
    text = COVERAGE_DOCUMENT.read_text()
    start = "<!-- specification-breadth:start -->"
    end = "<!-- specification-breadth:end -->"
    replacement = start + "\n" + breadth_summary(rows, responsibilities["ownership"]) + "\n[Why the remaining entries are not implemented here, existing crates, and gaps](specification-coverage.md).\n" + end
    if start not in text or end not in text:
        raise ValueError("Coverage overview needs its specification-breadth markers")
    before, remainder = text.split(start, 1)
    _, after = remainder.split(end, 1)
    return before + replacement + after


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="Regenerate the inventory page")
    parser.add_argument("--catalog", type=Path, default=CATALOG)
    args = parser.parse_args()
    listing = subprocess.check_output(["cargo", "test", "--locked", "--lib", "--", "--list"], cwd=ROOT, text=True)
    executable = {line.removesuffix(": test") for line in listing.splitlines() if line.endswith(": test")}
    rows = json.loads(args.catalog.read_text())
    validate(rows, executable)
    responsibilities = json.loads(RESPONSIBILITIES.read_text())
    validate_responsibilities(rows, responsibilities)
    validate_ownership(rows, responsibilities)
    expected = {DOCUMENT: document(rows), BREADTH_DOCUMENT: breadth_document(rows, responsibilities), COVERAGE_DOCUMENT: coverage_with_summary(rows, responsibilities)}
    for path, content in expected.items():
        if args.write:
            path.write_text(content)
        elif path.read_text() != content:
            raise ValueError(f"{path.name} differs from the inventory; run with --write")
    print(f"Requirement inventory verified: {dict(collections.Counter(row['status'] for row in rows))}; {len(executable)} executable Rust unit tests")


if __name__ == "__main__":
    main()
