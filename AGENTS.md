# Agent instructions

- Read the README and preserve the RDF 1.2 position and identity contracts.
- Use Rust 1.99.1 with the separately pinned nightly formatter (`scripts/fmt.sh`).
- Test fixes first. Use `cargo test`; never use `cargo check`.
- Shared semantic types support Serde in JSON and non-self-describing formats.
- Preserve exact lexical forms, scoped blank-node identity and typed extensions.
- No JSON-specific model types, untagged Serde enums or whole-graph containers.
- No filesystem I/O or global mutable state in this model crate.
- Commit focused validated changes promptly; never bypass hooks.
- Use scoped Conventional Commits. Keep Cargo.lock tracked.
- Release only through the shared main CI pipeline; never push directly to main.

## Alpha: patch-only releases

This repository is in alpha. Every release is a patch release, features and
breaking changes included: release planning and preparation both use
`release-bump: patch`, which caps each releasable change at a patch, so
releases publish automatically without a release-approval review. Keep
breaking-change markers accurate. A minor or major release happens only when
the owner explicitly calls for one; never request one. Do not add
migrations or compatibility paths for hypothetical consumers.

Every minor and major version increase requires explicit user approval of that
level, version and release scope; patch releases are fully automatic. General
implementation, merge, or release approval does not suffice. Never approve a
release-approval environment with owner credentials without that specific
authorization.
