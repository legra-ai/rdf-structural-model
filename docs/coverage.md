---
title: Standards coverage
permalink: /coverage/
nav_order: 5
---
# Standards coverage

The reference baseline is [RDF 1.2 Concepts, Candidate Recommendation Draft, 16 November 2026](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/). Representation of a concept does not establish complete syntax, semantics or implementation conformance.

The implementation target spans the shared RDF crates: every implementable contract needs an owning component and executable requirement-linked Rust tests; guidance and declarations remain visible separately. The table below remains the contribution of this structural crate only. External source inspection, a test being listed, or a documented precondition does not prove a requirement passed. The inventory includes conditional and informative contracts explicitly; it is not a W3C conformance certificate.

See [executed shared-crate requirement coverage](../specification-evidence/README.md) for the combined evidence across owning crates. The structural-only table below reports this crate’s contribution.

<!-- specification-breadth:start -->
## Specification breadth

This is this crate's contribution to the reviewed executable-contract inventory. Guidance and umbrella declarations remain visible separately. It is not source-code coverage or exhaustive W3C certification.

| Concepts revision | Implemented | Known limitations | Not implemented here | Owned elsewhere | Ecosystem gap | Contract total | Implemented share | Other visible entries | Inventory total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| RDF 1.1 | 27 | 0 | 59 | 56 | 3 | 86 | 31.4% | 12 | 98 |
| RDF 1.2 | 39 | 0 | 75 | 63 | 12 | 114 | 34.2% | 11 | 125 |

All 223 reviewed entries remain visible: 200 implementable contracts, 11 guidance items, 10 declarations and 2 external obligations. Each row records its category and rationale in the [inventory](../tests/fixtures/concepts-requirements.json).

Every contract not implemented here names either the legra-ai crate and component that implements it, checked against a pinned source revision, or an explicit ecosystem gap. Owned elsewhere is attribution, not a conformance result for that crate.

The denominator is curated and unweighted, not exhaustive of every sentence or transitive RFC/XSD obligation. Optional algorithms, conditional obligations, blocked or ambiguous contracts and unfinished implementations remain in the denominator. Refusal-only tests and documented provider preconditions do not establish an implemented positive algorithm. Clauses differ greatly in size. Each of the 39 compatible XSD datatypes has its own conditional interpretation entry in each revision. Separate guidance and declaration tracking does not assert that those statements are unimportant or satisfied.

[Why the remaining entries are not implemented here, existing crates, and gaps](specification-coverage.md).
<!-- specification-breadth:end -->

## Standard structural concepts

| Concept | Structural support | Boundary |
| --- | --- | --- |
| IRIs (§3.3) | Shared checked IRI type; exact text identity. | No normalization or dereferencing. |
| Literals (§3.4) | Exact UTF-8 lexical forms, datatype, checked language/direction pairing. | No lexical-to-value mapping, datatype evaluation or ill-typed-value detection. |
| Blank nodes (§3.5) | Application-scoped local identity. | No global IDs or automatic import scope allocation. |
| Triples (§3.1) | Position-typed subject, predicate and object. | One statement, not a graph container. |
| Triple terms (§3.6) | Recursive object-position triple terms; decoding depth cap. | No concrete RDF-star syntax parser. |
| Reification (§1.5) | Structural recognition/reconstruction using `rdf:reifies`. | No assertion of the reified triple. |
| Graph comparison (§3.7) | Term equality and a documented structural total order. | No graph isomorphism or entailment comparison. |
| Quads (§4.3) | Triple plus explicit default/IRI/blank-node graph position. | Does not declare graph existence independently of a triple. |
| Dataset items (§4) | `DatasetItem` and `Rdf11DatasetItem` can declare empty named graphs independently of quads. | No dataset container or enforcement of graph-name uniqueness across declarations. |
| Generalized RDF (§7.2) | Separate generalized values and checked conversion to standard positions. | Explicit nonstandard domain. |
| Symmetric RDF (§7.1) | Representable in generalized values. | No dedicated symmetric type; invalid standard subjects are rejected. |

The [representation audit](representation-audit.md) maps RDF 1.1 and RDF 1.2 sections to source and tests. This is an RDF 1.2 model, not an unrestricted RDF 1.1 mode: the reserved `rdf:dirLangString` facet rule and language-tag identity have explicit historical-profile differences. There is no strict RDF 1.1 or RDF 1.2-basic validator. IRI resolution remains an input-adapter obligation; decoding and generalized conversion impose the crate's nesting limit. This crate does not claim complete RDF semantics.

## Experimental contracts

| Contract | Availability | Status |
| --- | --- | --- |
| Caller-typed term/subject/graph extensions | Explicit extension type parameter. | Application-defined semantics; default `NoExtension` rejects them. |
| Metadata independent of payload | `LiteralMetadata` and `LiteralFacets`. | Standard or experimental validation is requested explicitly. |
| Arbitrary-byte literals | Optional `experimental-byte-literals` feature. | Portable experimental contract, not a W3C RDF version. |

There is no published RDF 1.3 claim here. Experimental extensions are named by capability rather than grouped under an invented standard-version feature.

## Outside this crate

Graph/dataset containers, parsers and writers for RDF syntaxes, version announcements, content negotiation, fragment-identifier interpretation, datatype value spaces, inference, SHACL validation, SPARQL evaluation, storage and payload resolution are outside the model.

## Evidence

The [requirement-to-test inventory](requirements.md) separates implemented model clauses, known boundaries and outside-model obligations. Every implemented row names a Rust unit test and links its exact specification clause; CI checks those links against executable test names.

Rust unit tests in [profile_tests.rs](../src/profile_tests.rs) cover the audit boundaries and RDF 1.1/basic/full examples. They use constructors, conversions and checked Serde directly; there is no runtime profile validator in the library. Run them with `cargo test --locked --lib` (also `--all-features`).

The [README specification table](https://github.com/legra-ai/rdf-structural-model#specification-coverage) maps dated sections to behavior. [Integration tests](https://github.com/legra-ai/rdf-structural-model/tree/main/tests) cover structural identity, metadata failures, depth limits, generalized conversion, JSON/Postcard roundtrips and optional byte values. CI also tests the extracted crate archive. Documentation examples are compiled in both default and experimental feature configurations by `scripts/test-doc-examples.py`.
