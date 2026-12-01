---
title: Overview
nav_order: 0
permalink: /overview/
---
# RDF structural model

Owned and borrowed RDF values for Rust, with explicit extension types and checked Serde decoding.

Use this crate when a parser, evaluator, adapter or application needs to exchange individual RDF terms and statements. It preserves lexical identity and blank-node scope; it does not parse RDF syntax, store a graph or execute reasoning.

- [Get started](getting-started.md): construct terms, triples and quads.
- [Standard RDF values](standard-values.md): positions, identity, language and reification.
- [Term queries and empty graphs](term-queries.md): recursive borrowed traversal and graph declarations.
- [Skolemization](skolemization.md): explicit blank-node replacement under a caller-reserved namespace.
- [Ownership and serialization](serialization.md): borrowed values, checked decoding and limits.
- [Experimental extensions](extensions.md): typed payloads and optional byte literals.
- [Standards coverage](coverage.md): represented concepts and deliberate boundaries.
- [Specification breadth and responsibility](specification-coverage.md): percentages, why capabilities live elsewhere, existing crates and gaps.
- [Requirement-to-test inventory](requirements.md): exact clauses, executable unit tests and explicit scope exclusions.
- [Representation audit](representation-audit.md): source/test evidence and explicit RDF 1.1 compatibility limits.
- [Rust API reference](https://legra-ai.github.io/rdf-structural-model/api/rdf_structural_model/index.html): generated from the same checkout, with all features enabled.
- [Build and contribute](contributing.md): reproduce and validate this publication.

The current baseline is the dated RDF 1.2 Concepts draft of 16 November 2026. This is a structural representation contract, not a claim of complete RDF conformance. Experimental capabilities do not define an RDF 1.3 standard.

Source and issue tracking: [GitHub](https://github.com/legra-ai/rdf-structural-model). Package: [crates.io](https://crates.io/crates/rdf-structural-model). License: MIT OR Apache-2.0.
