---
title: Build and contribute
permalink: /contributing/
nav_order: 6
---
# Build and contribute

The model requires Rust 1.99.1. The repository separately pins its nightly formatter. Read the repository's `AGENTS.md` when contributing with an agent.

## Model validation

```sh
cargo test --locked --lib
python3 scripts/test-requirement-coverage.py
cargo test --locked
cargo test --locked --all-features
cargo test --locked --doc --all-features
```

Local commit hooks run the pinned formatter and Clippy for staged Rust changes. Main CI is the sole crate-release publisher. Documentation publication does not create a second crate publisher or change the version.

## Build the documentation

Install the pinned documentation generator:

```sh
uv tool install grapharch==0.2.41
python3 scripts/test-doc-examples.py
python3 scripts/build-docs.py
python3 -m http.server 8770 --directory target/documentation/site
```

Open `http://localhost:8770/`. The build creates GraphArch guides, retains `target/documentation/documentation.nq`, and places all-feature rustdoc under `site/api/`. It validates generated local links and fragments. Generated files remain ignored; authored Markdown lives in `docs/`. The repository-aware `grapharch build --offline --strict .` command selects the shared repository layout and its Releases, Packages, Licensing and Contributing navigation.

## Publication

The Documentation workflow builds the exact checked-out revision on pull requests, pushes to `main`, and manual runs. A PR retains a reviewable website artifact. Only `main` push/manual runs deploy the artifact to GitHub Pages, using the `github-pages` environment and GitHub Actions as the Pages source.

The workflow calls the shared GraphArch action at `@latest`. The action installs the latest published stable GraphArch release. The deployed `build.json` records the source revision and generator version; the API reference comes from that same source. No private repository or sibling checkout is a documentation input.
