"""Compile authored guide examples as Rust doctests in both feature modes."""

import json
from pathlib import Path
import subprocess
import tempfile
import tomllib


def main():
    root = Path(__file__).resolve().parent.parent
    manifest = tomllib.loads((root / "Cargo.toml").read_text())
    target = root / "target/documentation-examples"
    target.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=target) as directory:
        example = Path(directory)
        (example / "src").mkdir()
        (example / "Cargo.toml").write_text(f'''
[package]
name = "rdf-model-guide-examples"
version = "0.0.0"
edition = "2024"
[workspace]
[features]
experimental-byte-literals = ["rdf-structural-model/experimental-byte-literals"]
[dependencies]
rdf-structural-model = {{ path = {json.dumps(str(root))} }}
iri-rfc3987 = {json.dumps(manifest["dependencies"]["iri-rfc3987"])}
serde_json = "1"
postcard = {{ version = "1.1.3", default-features = false, features = ["alloc"] }}
''')
        modules = []
        for page in sorted((root / "docs").glob("*.md")):
            if "```rust" not in page.read_text():
                continue
            if page.stem == "extensions":
                modules.append('#[cfg(feature = "experimental-byte-literals")]')
            modules.append(f"#[doc = include_str!({json.dumps(str(page))})]")
            modules.append(f"pub mod {page.stem.replace('-', '_')} {{}}")
        if not modules:
            raise RuntimeError("No executable documentation examples found")
        (example / "src/lib.rs").write_text("\n".join(modules) + "\n")
        for features in ([], ["--all-features"]):
            subprocess.run([
                "cargo", "test", "--doc", "--manifest-path", str(example / "Cargo.toml"),
                "--target-dir", str(target / "build"), *features,
            ], cwd=root, check=True)


if __name__ == "__main__":
    main()
