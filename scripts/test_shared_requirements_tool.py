"""Regression tests for the shared Rust requirement evidence runner."""
import importlib.util
import subprocess
import sys
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location(
    "shared_requirements", Path(__file__).with_name("test-shared-requirements.py")
)
runner = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(runner)

SOURCE = "https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-triples"
REVISION = "a" * 40


def catalog():
    return [{"id": "RDF11-SUBJECT", "source": SOURCE,
             "category": "IMPLEMENTABLE-CONTRACT", "category_reason": "Executable term admission"}]


def manifest():
    return {
        "owners": {"model": {"revision": REVISION}},
        "requirements": [{
            "id": "RDF11-SUBJECT", "source": SOURCE,
            "status": "implemented", "owner": "model",
            "tests": [{"name": "checks::subject", "path": "src/checks.rs"}],
        }],
    }


class ManifestTests(unittest.TestCase):
    def test_exact_catalog_is_required(self):
        runner.validate_manifest(manifest(), catalog())

    def test_missing_catalog_entry_cannot_claim_full_coverage(self):
        rows = catalog() + [{"id": "RDF11-OBJECT", "source": SOURCE}]
        with self.assertRaisesRegex(ValueError, "inventory"):
            runner.validate_manifest(manifest(), rows)

    def test_extra_and_duplicate_claims_are_rejected(self):
        for rows in [[], catalog() + catalog()]:
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                runner.validate_manifest(manifest(), rows)
        data = manifest()
        data["requirements"] *= 2
        with self.assertRaises(ValueError):
            runner.validate_manifest(data, catalog())

    def test_status_cannot_hide_untested_implementation(self):
        data = manifest()
        data["requirements"][0]["tests"] = []
        with self.assertRaisesRegex(ValueError, "test"):
            runner.validate_manifest(data, catalog())

    def test_context_and_gap_cannot_carry_implementation_claims(self):
        for status in ["context", "gap"]:
            data = manifest()
            data["requirements"][0]["status"] = status
            with self.subTest(status=status), self.assertRaises(ValueError):
                runner.validate_manifest(data, catalog())

    def test_reference_must_match_exact_dated_catalog_url(self):
        for source in [SOURCE.replace("2014/REC-rdf11-concepts-20140225/", "rdf11-concepts/"),
                       SOURCE.split("#")[0], SOURCE + "-other"]:
            data = manifest()
            data["requirements"][0]["source"] = source
            with self.subTest(source=source), self.assertRaises(ValueError):
                runner.validate_manifest(data, catalog())

    def test_mutable_revision_and_unknown_owner_are_rejected(self):
        data = manifest()
        data["owners"]["model"]["revision"] = "main"
        with self.assertRaisesRegex(ValueError, "revision"):
            runner.validate_manifest(data, catalog())
        data = manifest()
        data["requirements"][0]["owner"] = "missing"
        with self.assertRaises(ValueError):
            runner.validate_manifest(data, catalog())

    def test_test_name_is_exact_and_source_path_cannot_escape(self):
        for field, value in [("name", "subject --ignored"), ("path", "../other.rs"),
                             ("path", "/tmp/other.rs"), ("path", "docs/test.md")]:
            data = manifest()
            data["requirements"][0]["tests"][0][field] = value
            with self.subTest(field=field, value=value), self.assertRaises(ValueError):
                runner.validate_manifest(data, catalog())


class ExecutionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        (self.root / "src").mkdir()
        self.source = self.root / "src/checks.rs"
        self.source.write_text(
            f"/// Requirement RDF11-SUBJECT: <{SOURCE}>\n"
            "#[test]\nfn subject() { assert!(true); }\n"
        )

    def execute(self, output="test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s\n"):
        with patch.object(runner, "verify_owner"), patch.object(
            runner, "command", side_effect=["checks::subject: test\n", output]
        ) as command:
            result = runner.run_evidence(manifest(), catalog(), {"model": self.root})
        return result, command.call_args_list

    def test_actual_exact_test_execution_is_required(self):
        result, calls = self.execute()
        self.assertEqual(result["verified"], 1)
        self.assertEqual(result["total"], 1)
        self.assertEqual(result["percent"], 100.0)
        self.assertEqual(calls[1].args[1], [
            "cargo", "test", "--locked", "--lib", "checks::subject", "--", "--exact"
        ])

    def test_successful_zero_ignored_and_multiple_tests_are_not_evidence(self):
        for output in ["", "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n",
                       "test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n",
                       "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n"]:
            with self.subTest(output=output), self.assertRaisesRegex(ValueError, "exactly one"):
                self.execute(output)

    def test_missing_executable_test_is_rejected(self):
        with patch.object(runner, "verify_owner"), patch.object(
            runner, "command", return_value="checks::other: test\n"
        ), self.assertRaisesRegex(ValueError, "executable"):
            runner.run_evidence(manifest(), catalog(), {"model": self.root})

    def test_reference_elsewhere_in_file_is_not_evidence(self):
        self.source.write_text(
            f"/// Requirement RDF11-SUBJECT: <{SOURCE}>\n#[test]\nfn other() {{}}\n"
            "#[test]\nfn subject() {}\n"
        )
        with self.assertRaisesRegex(ValueError, "attached"):
            self.execute()

    def test_duplicate_leaf_functions_are_ambiguous(self):
        self.source.write_text(self.source.read_text() * 2)
        with self.assertRaisesRegex(ValueError, "ambiguous"):
            self.execute()

    def test_symlink_source_cannot_escape_owner_checkout(self):
        external = self.root / "outside.rs"
        external.write_text(self.source.read_text())
        self.source.unlink()
        self.source.symlink_to(external.parent.parent / "missing.rs")
        with self.assertRaises(ValueError):
            self.execute()

    def test_failed_run_does_not_leave_stale_success_report(self):
        output = self.root / "result.json"
        output.write_text('{"verified": 100, "percent": 100}')
        with patch.object(sys, "argv", ["runner", "--catalog", str(self.root / "missing.json"),
                "--manifest", str(self.root / "missing-manifest.json"), "--output", str(output)]), \
             self.assertRaises(SystemExit):
            runner.main()
        self.assertFalse(output.exists())

    def test_output_cannot_destroy_evidence_inputs(self):
        source = self.root / "catalog.json"
        source.write_text("[]")
        with patch.object(sys, "argv", ["runner", "--catalog", str(source),
                "--manifest", str(self.root / "missing-manifest.json"), "--output", str(source)]), \
             self.assertRaises(SystemExit):
            runner.main()
        self.assertEqual(source.read_text(), "[]")

    def test_output_cannot_delete_or_overwrite_owner_execution_inputs(self):
        inputs = [self.root / "src/lib.rs", self.root / "Cargo.lock"]
        for source in inputs:
            source.write_text("retained execution input")
            with self.subTest(source=source), patch.object(sys, "argv", [
                    "runner", "--catalog", str(self.root / "missing.json"),
                    "--manifest", str(self.root / "missing-manifest.json"),
                    "--owner", "model=" + str(self.root), "--output", str(source)]), \
                 self.assertRaises(SystemExit):
                runner.main()
            self.assertTrue(source.exists())
            self.assertEqual(source.read_text(), "retained execution input")

    def test_output_symlink_to_owner_input_is_rejected_without_deletion(self):
        source = self.root / "src/lib.rs"
        source.write_text("retained input")
        link = self.root / "result.json"
        link.symlink_to(source)
        with patch.object(sys, "argv", ["runner", "--catalog", str(self.root / "missing.json"),
                "--manifest", str(self.root / "missing-manifest.json"),
                "--owner", "model=" + str(self.root), "--output", str(link)]), \
             self.assertRaises(SystemExit):
            runner.main()
        self.assertTrue(link.is_symlink())
        self.assertEqual(source.read_text(), "retained input")

    def test_report_directory_outside_execution_inputs_is_allowed(self):
        runner.validate_output(self.root / "specification-evidence/result.json",
            self.root / "catalog.json", self.root / "manifest.json", {"model": self.root})

    def test_symlinked_owner_input_directories_are_protected(self):
        owner = self.root / "owner"
        owner.mkdir()
        target = self.root / "external-source"
        target.mkdir()
        (owner / "src").symlink_to(target, target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "execution inputs"):
            runner.validate_output(target / "result.json", self.root / "catalog.json",
                self.root / "manifest.json", {"model": owner})

    def test_output_target_is_rechecked_after_tests_execute(self):
        source = self.root / "src/lib.rs"
        source.write_text("retained input")
        output = self.root / "result.json"
        (self.root / "catalog.json").write_text("[]")
        (self.root / "manifest.json").write_text("{}")
        def redirect(*_):
            output.symlink_to(source)
            return {"verified": 1}
        with patch.object(sys, "argv", ["runner", "--catalog", str(self.root / "catalog.json"),
                "--manifest", str(self.root / "manifest.json"), "--owner", "model=" + str(self.root),
                "--output", str(output)]), patch.object(runner, "run_evidence", side_effect=redirect), \
             self.assertRaises(SystemExit):
            runner.main()
        self.assertEqual(source.read_text(), "retained input")

    def test_missing_checkout_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "checkout"):
            runner.run_evidence(manifest(), catalog(), {})

    def test_gaps_and_context_remain_in_denominator(self):
        data = manifest()
        data["requirements"][0].update(status="context", tests=[], reason="Composition claim")
        result = runner.run_evidence(data, catalog(), {})
        self.assertEqual(result["verified"], 0)
        self.assertEqual(result["total"], 1)
        self.assertEqual(result["context"], 1)
        self.assertEqual(result["percent"], 0.0)

    def test_guidance_visible_outside_implementation_denominator(self):
        rows = catalog()
        rows[0].update(category="GUIDANCE", category_reason="Producer advice")
        data = manifest()
        data["requirements"][0].update(status="context", tests=[], reason="Producer advice")
        result = runner.run_evidence(data, rows, {})
        self.assertEqual(result["inventory"]["total"], 1)
        self.assertEqual(result["total"], 0)
        self.assertIsNone(result["percent"])
        self.assertEqual(result["categories"]["GUIDANCE"], 1)
        self.assertEqual(result["rows"][0]["category"], "GUIDANCE")

    def test_classification_cannot_hide_hard_context_contract(self):
        data = manifest()
        data["requirements"][0].update(status="context", tests=[], reason="Blocked algorithm")
        result = runner.run_evidence(data, catalog(), {})
        self.assertEqual(result["total"], 1)
        self.assertEqual(result["percent"], 0.0)
        self.assertEqual(result["inventory"]["total"], 1)

    def test_missing_or_unknown_classification_fails(self):
        for category in [None, "OUTSIDE"]:
            rows = catalog()
            rows[0]["category"] = category
            with self.subTest(category=category), self.assertRaisesRegex(ValueError, "category"):
                runner.validate_manifest(manifest(), rows)

    def test_advice_cannot_claim_implemented_status(self):
        rows = catalog()
        rows[0]["category"] = "GUIDANCE"
        with self.assertRaisesRegex(ValueError, "implementation"):
            runner.validate_manifest(manifest(), rows)

    def test_owner_mapping_must_be_repository_root(self):
        with patch.object(runner, "command", return_value=str(self.root.parent)), \
             self.assertRaisesRegex(ValueError, "repository root"):
            runner.verify_owner(self.root, REVISION)

    def test_owner_execution_inputs_are_checked_before_testing(self):
        with patch.object(runner, "command", side_effect=[str(self.root), REVISION, "src/test.rs\n"]), \
             self.assertRaisesRegex(ValueError, "differ"):
            runner.verify_owner(self.root, REVISION)

    def test_ignored_execution_inputs_are_also_checked(self):
        with patch.object(runner, "command", side_effect=[str(self.root), REVISION, "", ""]) as command:
            runner.verify_owner(self.root, REVISION)
        self.assertNotIn("--exclude-standard", command.call_args_list[-1].args[1])

    def test_failing_rust_test_never_returns_coverage(self):
        failure = subprocess.CalledProcessError(101, ["cargo"], "test failed")
        with patch.object(runner, "verify_owner"), patch.object(
            runner, "command", side_effect=["checks::subject: test\n", failure]
        ), self.assertRaises(subprocess.CalledProcessError):
            runner.run_evidence(manifest(), catalog(), {"model": self.root})

    def test_test_mutation_of_pinned_source_refuses_evidence(self):
        with patch.object(runner, "verify_owner", side_effect=[None, ValueError("changed after run")]), patch.object(
            runner, "command", side_effect=["checks::subject: test\n",
                "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n"]
        ), self.assertRaisesRegex(ValueError, "changed after run"):
            runner.run_evidence(manifest(), catalog(), {"model": self.root})

    def test_untracked_execution_inputs_are_rejected(self):
        with patch.object(runner, "command", side_effect=[str(self.root), REVISION, "", "src/hidden.rs\n"]), \
             self.assertRaisesRegex(ValueError, "untracked"):
            runner.verify_owner(self.root, REVISION)


class RootRustInputsTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.git("init", "--quiet")
        self.git("config", "user.name", "Evidence fixture")
        self.git("config", "user.email", "fixture@example.invalid")
        self.git("config", "commit.gpgsign", "false")
        (self.root / "build.rs").write_text("mod build_support; fn main() {}\n")
        (self.root / "build_support.rs").write_text("pub const VALUE: u8 = 1;\n")
        (self.root / ".gitignore").write_text("/generated.rs\n")
        self.git("add", ".")
        self.git("commit", "--quiet", "-m", "test(evidence): initialize pinned Rust input fixture")
        self.revision = self.git("rev-parse", "HEAD").strip()

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.root, text=True)

    def test_changed_root_rust_build_helper_is_rejected(self):
        (self.root / "build_support.rs").write_text("pub const VALUE: u8 = 2;\n")
        with self.assertRaisesRegex(ValueError, "differ.*build_support.rs"):
            runner.verify_owner(self.root, self.revision)

    def test_untracked_ignored_root_rust_input_is_rejected(self):
        (self.root / "generated.rs").write_text("pub const VALUE: u8 = 3;\n")
        with self.assertRaisesRegex(ValueError, "untracked.*generated.rs"):
            runner.verify_owner(self.root, self.revision)

    def test_output_cannot_replace_root_rust_input(self):
        with self.assertRaisesRegex(ValueError, "execution inputs"):
            runner.validate_output(self.root / "build_support.rs", self.root / "catalog.json",
                self.root / "manifest.json", {"model": self.root})


if __name__ == "__main__":
    unittest.main()
