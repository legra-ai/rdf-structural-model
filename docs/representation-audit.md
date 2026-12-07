---
title: Representation audit
permalink: /representation-audit/
nav_order: 6
---
# Representation audit

Audit date: 29 November 2026. Reviewed package: `rdf-structural-model` 0.7.2; repository base: [c5c9692](https://github.com/legra-ai/rdf-structural-model/tree/c5c96921fb29b5a6fc6687cca6f5caa4edee6625). This audit covers public value types, constructors, identity, standard/generalized conversions and Serde boundaries. It does not certify a parser, store or reasoner.

## Reference revisions

- [RDF 1.1 Concepts and Abstract Syntax, Recommendation, 25 February 2014](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/).
- [RDF 1.2 Concepts and Abstract Data Model, Candidate Recommendation Draft, 16 November 2026](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/).

The current RDF 1.2 publication URL resolved to that same November draft when checked. The fixed revision makes this review reproducible; RDF 1.2 remains work in progress. Both Concepts specifications describe a model used by other specifications, rather than a standalone software conformance target.

## Finding

The crate supplies the standard RDF 1.2 term and statement forms within its documented decoding/conversion depth limit. No additional term-kind or statement-position type was found necessary for that scope. This conclusion is based on inspection and the linked crate tests, not exhaustive proof or a W3C implementation report.

The earlier statement that all RDF 1.1 structural values are representable was too broad. The crate applies RDF 1.2 datatype/facet restrictions. Its lowercase language-tag identity supports the selected normalization permitted by RDF 1.1 as well as RDF 1.2 case-insensitive identity. It has no strict RDF 1.1 or RDF 1.2-basic profile validator. The concrete representation boundaries below remain visible.

## Types and test evidence

The [requirement-to-test inventory](requirements.md) gives each model clause a named Rust unit test with the exact dated specification reference. Known differences and requirements outside the value library are separate from implemented coverage.

Section columns point into the reference revisions above. Test files are executable crate-local evidence; source modules identify where the behavior is implemented.

| Subject | RDF 1.1 | RDF 1.2 | Implementation and evidence |
| --- | --- | --- | --- |
| Statement positions and distinct term kinds | §3.1 | §§3.1–3.2 | [`term.rs`](../src/term.rs), [`statement.rs`](../src/statement.rs); `standard_subjects_reject_literal_and_triple_term_positions` in [serde_contract.rs](../tests/serde_contract.rs). Predicates are typed IRIs. |
| IRI identity | §3.2 | §3.3 | Shared `Iri`; `rdf_iri_identity_does_not_apply_uri_normalization` in [contract_audit.rs](../src/requirement_tests/contract_audit.rs). Resolution is a separate input requirement, discussed below. |
| Exact lexical forms and datatype IRIs | §3.3 | §3.4 | [`literal.rs`](../src/literal.rs); `literal_identity_preserves_lexical_form` in [identity.rs](../src/requirement_tests/identity.rs). |
| Language structure and facets | §3.3 | §3.4 | [`language/parse.rs`](../src/language/parse.rs), `LiteralMetadata::validate_standard`; [language_tag_errors.rs](../src/requirement_tests/language_tag_errors.rs), [metadata_validation.rs](../src/requirement_tests/metadata_validation.rs) and [serde_rejection.rs](../src/requirement_tests/serde_rejection.rs). |
| Language identity and direction | See differences below | §3.4 | `language_identity_is_case_insensitive_and_direction_sensitive` in [identity.rs](../src/requirement_tests/identity.rs); `base_direction_is_lowercase_only` in [reification.rs](../tests/reification.rs). |
| Unicode payloads | §3.3 | §§2.2, 3.4 | Rust UTF-8 text plus `unicode_boundary_payloads_survive_owned_and_borrowed_serde_without_datatype_evaluation` in [literal_payload_boundaries.rs](../src/requirement_tests/literal_payload_boundaries.rs). |
| Blank-node identity | §3.4 | §3.5 | [`blank_node.rs`](../src/blank_node.rs); `blank_node_labels_are_scoped` in [identity.rs](../src/requirement_tests/identity.rs), nested scope preservation in [contract_audit.rs](../src/requirement_tests/contract_audit.rs). |
| Recursive triple terms | Not a standard term kind | §§3.1–3.2, 3.6 | Owned boxes and recursive checked decoding; [nesting_depth.rs](../src/requirement_tests/nesting_depth.rs) checks the limit, one level over it, and hostile inputs in JSON/Postcard. |
| Reifying statements | Ordinary vocabulary triples; no RDF 1.2 helper semantics | §1.5 | [`reification.rs`](../src/reification.rs); [reification.rs tests](../tests/reification.rs) check reconstruction and both rejection cases. Neither construction nor recognition asserts another statement. |
| Graph positions and shared blank-node scope | §4 | §§4, 4.3 | `GraphName` and `Quad`; `nested_triples_and_every_standard_graph_position_round_trip` in [serde_contract.rs](../tests/serde_contract.rs). Scope can be reused across graph positions. |
| Symmetric/generalized statements | §7 | §§7.1–7.2 | [`generalized/conversion.rs`](../src/generalized/conversion.rs); [generalized.rs](../src/requirement_tests/generalized.rs) checks nonstandard positions, recursive projection failures and borrowed roundtrips. |
| Owned/borrowed representation | Crate contract | Crate contract | [borrowed.rs](../src/borrowed.rs), [serde_contract.rs](../tests/serde_contract.rs), [property_round_trip.rs](../tests/property_round_trip.rs), [golden.rs](../tests/golden.rs). Serde is not an RDF concrete syntax. |
| Total order | Crate contract | Crate contract | [term_order.rs](../tests/term_order.rs); structural order agrees with equality/hashing and does not implement graph isomorphism or SPARQL ordering. |

## RDF 1.1 differences

### A datatype name newly reserved by RDF 1.2

Under the RDF 1.1 literal structure, a facet-free literal may use an unrecognized datatype IRI. This model instead reserves `rdf:dirLangString` for its RDF 1.2 directional form. The broad compatibility claim was first tested with an expectation that the following construction succeeded; that test failed. The retained example records the actual boundary:

The Rust unit test `rdf11_datatype_name_reserved_by_rdf12_is_rejected_without_facets` in [profile_tests.rs](../src/profile_tests.rs) checks `InconsistentLiteralFacets` at construction and rejection through owned/borrowed JSON and Postcard decoding. It runs with `cargo test --locked --lib`, including from the extracted crate package.

This is a concrete representation limitation for an unrestricted RDF 1.1 input, not missing RDF 1.2 directional support. Metadata can carry that pairing separately, but cannot turn it into a standard `Literal`. A caller-selected extension is an explicit extension, not a standard-profile workaround or a complete RDF 1.1 mode.

### Language spelling and equality

[RDF 1.1 §3.3](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal) permits lowercasing lexical representations of language tags and defines their value space in lowercase. This crate selects `N(tag) = ASCII lowercase(tag)` for language identity. Character comparison after this normalization gives the same identity key for `EN-us`, `en-US` and `en-us`.

`LanguageTag::as_str()` and JSON/Postcard serialization retain source spelling as representation metadata; that spelling does not introduce a distinct abstract language tag. Composed owned and borrowed `Literal` equality, hashing and ordering use the normalized tag while preserving exact lexical payloads and distinct datatype/direction metadata. No raw-case identity mode or version-selection API is required for this selected policy.

The three requirement-linked Rust tests in [language_normalization.rs](../src/requirement_tests/language_normalization.rs) compare composed literals and terms, retain source spelling through owned and borrowed JSON/Postcard decoding, and distinguish other languages, lexical forms, datatype IRIs and RDF 1.2 base directions. These tests support reclassifying `RDF11-LANG-CASE` as implemented under the selected normalization; they do not remove the other representation boundaries.

### Restricting input to an older profile

Selecting the default empty feature set does not prohibit directional literals or triple terms. Likewise, there is no built-in classifier for RDF 1.2-basic. This library supplies structural values; application-level profile admission is separate. The crate tests its own boundaries with Rust unit and integration tests rather than exporting a runtime validator.

## RDF 1.2 admission boundaries

### Absolute-IRI constructor invariant

The absolute-IRI dependency no longer offers invalid empty defaults. `iri-rfc3987` 0.3.15 retains valid empty `IriRef` defaults while rejecting `Iri::default()` at compile time. The model adopts that checked dependency; owned and borrowed term controls and checked JSON/Postcard tests verify composition. The two absolute-IRI admission entries therefore count as implemented. See [the constructor correction](https://github.com/legra-ai/iri-rfc3987/pull/90) and [model adoption](https://github.com/legra-ai/rdf-structural-model/pull/109).

### Resolved IRIs

`Iri::parse` checks IRI syntax; it does not resolve a reference against a base or establish scheme-specific suitability as a global reference. The parser/adapter must supply already resolved IRIs. The model never rewrites text during comparison.

The raw `a/../b` fixtures in `requirement_tests/contract_audit.rs` demonstrate the exact comparison contract; they are not proof that unresolved input meets RDF 1.2 admission requirements. The §3.3.1 reference-IRI guidance also does not become an HTTP/DID scheme validator merely because an `Iri` can be constructed.

### Depth and construction

The abstract model has no fixed nesting number. This crate rejects triple terms deeper than 32 enclosing triple terms during standard/generalized decoding and generalized-to-standard conversion. The boundary itself and one additional level are tested. Direct constructors can assemble deeper owned trees; constructing or serializing one does not guarantee it can be decoded under this limit. Caller extensions have their own semantics and resource budgets.

### Datatypes are payload metadata

All datatype IRIs can be carried subject to the reserved language-facet combinations. A dedicated constant is not required to represent a datatype. Known and application-defined datatype names remain usable without evaluating their payloads. The first fixture is ill-typed as an integer:

The Rust unit test `datatype_payloads_remain_opaque_in_each_standard_graph_position` in [profile_tests.rs](../src/profile_tests.rs) covers integer, HTML, XMLLiteral, JSON and application-defined datatype IRIs. It preserves lexical bytes through owned JSON/Postcard and borrowed Postcard, including invalid integer/JSON payloads and a NUL-bearing unknown datatype, across all three standard graph positions.

This does not implement lexical/value spaces, canonicalization, HTML/XML/JSON interpretation or semantic consistency checking. `String`/`str` exclude surrogate code points, while NUL and noncharacters remain structural payloads. Payload acceptance must not be mistaken for datatype value validity.

## Unimplemented areas and current scope boundaries

| Area | Referenced sections | What remains outside this crate |
| --- | --- | --- |
| Graphs and datasets | RDF 1.1 §§3–4; RDF 1.2 §§3–4 | Containers, set membership, duplicate elimination and dataset graph-name uniqueness. DatasetItem declarations represent empty graph existence independently of quads. |
| Graph/dataset comparison | RDF 1.1 §§3.6, 4.1; RDF 1.2 §§3.7, 4.1 | Blank-node isomorphism mappings, canonicalization and semantic equivalence. Structural `Eq` is not one of those algorithms. |
| Parsing and publication | RDF 1.1 §1.8; RDF 1.2 §§1.9–1.10, 2.1, Appendix C | Concrete syntaxes, prefix expansion, base resolution, version directives and HTTP negotiation. |
| Datatype semantics | RDF 1.1 §5; RDF 1.2 §5, Appendix A | Recognition sets, lexical-to-value mappings, datatype evaluation and entailment. |
| Skolemization | RDF 1.1 §3.5; RDF 1.2 Appendix B | Skolemizer implements explicit stateless replacement under a checked recognizable namespace. Authority ownership and global freshness remain caller preconditions; see the [guide](skolemization.md). |
| Fragment interpretation | §6 in both revisions | Dereferencing and media-type-specific fragment meaning. |
| Groundness and graph properties | RDF 1.2 §3.2 | Term and Triple implement borrowed walk, contains and is_ground. Graph-wide queries still need the caller-owned graph relation. See the [responsibility map](specification-coverage.md). |
| Privacy/security/internationalization guidance | RDF 1.2 Appendices D–F | Operational policy and application behavior. The model supplies structural identity, bounded decoding and Unicode text rather than a security or display policy. |

## Experimental extensions

Caller-selected typed extensions and optional `experimental-byte-literals` remain separate from both standards. [Byte-literal tests](../tests/byte_literals.rs) check arbitrary-byte identity, carrier-state exclusion, metadata pairing, borrowing, nested JSON/Postcard and standard-only decoder rejection. They do not establish a W3C RDF 1.3 feature or datatype semantics.

Private storage IDs, addresses, placement, encryption and payload resolution are not part of the shared value contract. No new dependency, model API, dialect feature, graph container or evaluator was added by this audit.

## Verification and follow-up

Run `cargo test --locked`, `cargo test --locked --all-features`, the packaged-crate checks, and the documentation workflow. The workflow compiles all Rust examples in these guides in default and experimental configurations and checks generated pages/links. The crate tests are not an official W3C conformance suite.

The unrestricted RDF 1.1 claim is corrected by the explicit boundaries above. The audit cases now live in `#[cfg(test)]` Rust unit tests, alongside the existing integration suites; the RDF 1.1 string baseline, RDF 1.2-basic directional forms and RDF 1.2 full nested objects have direct assertions. They do not implement a profile-scanning algorithm or add a public API. No demonstrated constructor/decoder defect against the crate's existing RDF 1.2 contract was established by this review.
