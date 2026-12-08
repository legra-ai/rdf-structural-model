"""Run pinned, exact Rust unit tests as evidence for every claimed RDF requirement.

Usage: --catalog inventory.json --manifest evidence.json --owner name=/checkout
The manifest has owners {name: {revision: 40-hex commit}} and requirements with
id, source, status (implemented/gap/context), and tests [{name, path}]. Implemented
rows also name their owner. Other rows require a reason and an empty tests list.
Every catalog ID must occur exactly once and remains visible. Reviewed executable
contracts form the denominator; guidance and declarations are tracked separately.
This is test orchestration, not an RDF runtime validator or conformance proof.
"""
import argparse
import collections
import json
from pathlib import Path
import re
import subprocess


DATED_SOURCES = (
    "https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/",
    "https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/",
)
CATEGORIES = ("IMPLEMENTABLE-CONTRACT", "GUIDANCE", "DECLARATION", "EXTERNAL-OBLIGATION")
INPUTS = ["src", "tests", "Cargo.toml", "Cargo.lock", "build.rs",
          "rust-toolchain", "rust-toolchain.toml", ".cargo"]
ROOT_RUST = ":(top,glob)*.rs"


def command(root, args):
    return subprocess.check_output(args, cwd=root, text=True, stderr=subprocess.STDOUT)


def validate_manifest(manifest, catalog):
    rows = manifest["requirements"]
    catalog_ids = [row["id"] for row in catalog]
    claim_ids = [row["id"] for row in rows]
    if (len(set(catalog_ids)) != len(catalog_ids)
            or len(set(claim_ids)) != len(claim_ids)
            or set(catalog_ids) != set(claim_ids)):
        raise ValueError("Evidence must match the complete inventory exactly, without duplicate IDs")
    for row in catalog:
        if row.get("category") not in CATEGORIES or not row.get("category_reason"):
            raise ValueError("Every inventory row needs a reviewed category and rationale")
    indexed = {row["id"]: row for row in catalog}
    sources = {row["id"]: row["source"] for row in catalog}
    for name, owner in manifest["owners"].items():
        if not re.fullmatch(r"[A-Za-z0-9_-]+", name):
            raise ValueError("Invalid owner name")
        if not re.fullmatch(r"[0-9a-f]{40}", owner["revision"]):
            raise ValueError("Owner revision must be an immutable full Git commit")
    for row in rows:
        if indexed[row["id"]]["category"] != "IMPLEMENTABLE-CONTRACT" and row["status"] == "implemented":
            raise ValueError("Guidance, declarations and external facts cannot claim implementation")
        source = row["source"]
        if (source != sources[row["id"]] or not any(
                source.startswith(base + "#") and len(source) > len(base) + 1
                for base in DATED_SOURCES)):
            raise ValueError("Requirement needs its exact dated inventory source and anchor")
        if row["status"] in ("gap", "context"):
            if row["tests"] or not row.get("reason"):
                raise ValueError("Gap/context rows need a reason and cannot claim passing tests")
            continue
        if row["status"] != "implemented" or not row["tests"]:
            raise ValueError("Implemented requirements need executable Rust unit tests")
        if row.get("owner") not in manifest["owners"]:
            raise ValueError("Requirement names an unknown owner")
        for test in row["tests"]:
            if not re.fullmatch(r"[A-Za-z_][A-Za-z_0-9]*(::[A-Za-z_][A-Za-z_0-9]*)*", test["name"]):
                raise ValueError("Test name must be one exact Rust unit-test name")
            path = Path(test["path"])
            if path.is_absolute() or ".." in path.parts or not path.parts or path.parts[0] != "src" or path.suffix != ".rs":
                raise ValueError("Unit-test source must be a Rust file inside the owner's src tree")


def verify_owner(root, revision):
    root = root.resolve(strict=True)
    repository = command(root, ["git", "rev-parse", "--show-toplevel"]).strip()
    if Path(repository).resolve() != root:
        raise ValueError("Owner checkout must be the Git repository root")
    resolved = command(root, ["git", "rev-parse", "--verify", revision + "^{commit}"]).strip()
    if resolved != revision:
        raise ValueError("Owner revision does not resolve to the declared commit")
    changed = command(root, ["git", "diff", "--name-only", revision, "--", *INPUTS, ROOT_RUST])
    if changed.strip():
        raise ValueError("Owner execution inputs differ from pinned revision: " + changed.strip())
    untracked = command(root, ["git", "ls-files", "--others", "--", *INPUTS, ROOT_RUST])
    if untracked.strip():
        raise ValueError("Owner has untracked execution inputs: " + untracked.strip())


def validate_reference(root, row, test):
    try:
        path = (root / test["path"]).resolve(strict=True)
    except OSError as error:
        raise ValueError("Missing Rust unit-test source") from error
    if not path.is_relative_to(root.resolve()):
        raise ValueError("Rust unit-test source escapes owner checkout")
    text = path.read_text()
    leaf = test["name"].split("::")[-1]
    functions = re.findall(r"\bfn\s+" + re.escape(leaf) + r"\s*\(", text)
    if len(functions) != 1:
        raise ValueError("Missing or ambiguous Rust test function: " + test["name"])
    blocks = re.findall(
        r"((?:^///[^\n]*\n)+)(?:#\[[^\n]+\]\n)*#\[test\]\nfn (\w+)\(",
        text, re.MULTILINE,
    )
    docs = {name: " ".join(line.removeprefix("///").strip() for line in comment.splitlines())
            for comment, name in blocks}
    marker = f"Requirement {row['id']}: <{row['source']}>"
    if marker not in docs.get(leaf, ""):
        raise ValueError("Exact requirement reference must be attached to the named #[test]")


def passed_exactly_one(output):
    summaries = re.findall(
        r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; "
        r"(\d+) measured; (\d+) filtered out;", output, re.MULTILINE,
    )
    if len(summaries) != 1 or summaries[0][:4] != ("1", "0", "0", "0"):
        raise ValueError("Evidence must execute exactly one passing test, with none ignored")


def run_evidence(manifest, catalog, checkouts):
    validate_manifest(manifest, catalog)
    rows = manifest["requirements"]
    needed = {row["owner"] for row in rows if row["status"] == "implemented"}
    missing = needed - checkouts.keys()
    if missing:
        raise ValueError("Missing owner checkout: " + ", ".join(sorted(missing)))
    evidence = []
    for name in sorted(needed):
        root = checkouts[name]
        revision = manifest["owners"][name]["revision"]
        verify_owner(root, revision)
        selected = [row for row in rows if row.get("owner") == name and row["status"] == "implemented"]
        listing = command(root, ["cargo", "test", "--locked", "--lib", "--", "--list"])
        executable = {line.removesuffix(": test") for line in listing.splitlines() if line.endswith(": test")}
        executed = set()
        for row in selected:
            for test in row["tests"]:
                validate_reference(root, row, test)
                if test["name"] not in executable:
                    raise ValueError("Missing executable Rust unit test: " + test["name"])
                if test["name"] not in executed:
                    output = command(root, ["cargo", "test", "--locked", "--lib", test["name"], "--", "--exact"])
                    passed_exactly_one(output)
                    executed.add(test["name"])
            evidence.append({"id": row["id"], "owner": name, "revision": revision,
                             "tests": [test["name"] for test in row["tests"]]})
        # Compilation or tests must not silently modify their own checked inputs.
        verify_owner(root, revision)
    indexed = {row["id"]: row for row in catalog}
    visible = [{**row, "category": indexed[row["id"]]["category"],
                "category_reason": indexed[row["id"]]["category_reason"]} for row in rows]
    contracts = [row for row in visible if row["category"] == "IMPLEMENTABLE-CONTRACT"]
    counts = collections.Counter(row["status"] for row in contracts)
    categories = collections.Counter(row["category"] for row in visible)
    return {"verified": len(evidence), "total": len(contracts), "gap": counts["gap"],
            "context": counts["context"],
            "percent": 100 * len(evidence) / len(contracts) if contracts else None,
            "inventory": {"total": len(rows), "visible_rows": len(visible)},
            "categories": {name: categories[name] for name in CATEGORIES},
            "rows": visible, "evidence": evidence,
            "scope": "Reviewed-inventory implementation coverage only; not exhaustive W3C certification. "
                     "Optional, blocked and ambiguous executable contracts remain in the denominator. "
                     "Passing selected tests does not prove semantic completeness."}


def checkout_arguments(values):
    checkouts = {}
    for value in values:
        name, separator, raw = value.partition("=")
        path = Path(raw)
        if not separator or not name or name in checkouts or not path.is_absolute() or not path.is_dir():
            raise ValueError("Each --owner must uniquely name an existing absolute checkout: name=/path")
        checkouts[name] = path
    return checkouts



def validate_output(output, catalog, manifest, checkouts):
    if output.resolve() in (catalog.resolve(), manifest.resolve()):
        raise ValueError("Evidence output must not overwrite a catalog or manifest")
    directories = {"src", "tests", ".cargo"}
    # Check spelling and target: both a symlink into source and source containing
    # a symlink out must stay protected before stale-report invalidation.
    for root in checkouts.values():
        for resolve in (False, True):
            candidate = output.resolve() if resolve else output.absolute()
            owner = root.resolve() if resolve else root.absolute()
            if candidate.parent == owner and candidate.suffix == ".rs":
                raise ValueError("Evidence output must not modify owner execution inputs")
            root_rust_files = [path.name for path in root.glob("*.rs")]
            for name in [*INPUTS, *root_rust_files]:
                protected = owner / name
                if resolve:
                    protected = protected.resolve()
                if candidate == protected or (name in directories and candidate.is_relative_to(protected)):
                    raise ValueError("Evidence output must not modify owner execution inputs")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--catalog", required=True, type=Path)
    parser.add_argument("--manifest", required=True, type=Path)
    parser.add_argument("--owner", action="append", default=[])
    parser.add_argument("--output", type=Path, help="Replace report; remove stale evidence before a run")
    args = parser.parse_args()
    try:
        checkouts = checkout_arguments(args.owner)
        if args.output:
            validate_output(args.output, args.catalog, args.manifest, checkouts)
            args.output.unlink(missing_ok=True)
        result = run_evidence(json.loads(args.manifest.read_text()), json.loads(args.catalog.read_text()),
                              checkouts)
        if args.output:
            validate_output(args.output, args.catalog, args.manifest, checkouts)
    except (KeyError, TypeError, OSError, ValueError, subprocess.CalledProcessError) as error:
        if isinstance(error, subprocess.CalledProcessError):
            parser.exit(1, f"Rust/Git evidence command failed:\n{error.output}\n")
        parser.exit(1, f"Invalid requirement evidence: {error}\n")
    output = json.dumps(result, indent=2) + "\n"
    if args.output:
        args.output.write_text(output)
    print(output, end="")


if __name__ == "__main__":
    main()
