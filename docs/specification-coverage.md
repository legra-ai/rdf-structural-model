---
title: Specification breadth and responsibility
permalink: /specification-coverage/
nav_order: 8
---
# Specification breadth and responsibility

## Specification breadth

This is this crate's contribution to the reviewed executable-contract inventory. Guidance and umbrella declarations remain visible separately. It is not source-code coverage or exhaustive W3C certification.

| Concepts revision | Implemented | Known limitations | Not implemented here | Contract total | Implemented share | Other visible entries | Inventory total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| RDF 1.1 | 27 | 0 | 59 | 86 | 31.4% | 12 | 98 |
| RDF 1.2 | 39 | 0 | 75 | 114 | 34.2% | 11 | 125 |

All 223 reviewed entries remain visible: 200 implementable contracts, 11 guidance items, 10 declarations and 2 external obligations. Each row records its category and rationale in the [inventory](../tests/fixtures/concepts-requirements.json).

The denominator is curated and unweighted, not exhaustive of every sentence or transitive RFC/XSD obligation. Optional algorithms, conditional obligations, blocked or ambiguous contracts and unfinished implementations remain in the denominator. Refusal-only tests and documented provider preconditions do not establish an implemented positive algorithm. Clauses differ greatly in size. Each of the 39 compatible XSD datatypes has its own conditional interpretation entry in each revision. Separate guidance and declaration tracking does not assert that those statements are unimportant or satisfied.

## What outside this crate means

It means **not implemented by rdf-structural-model**, not unimportant, impossible to share, or automatically implemented elsewhere. The current crate represents individual values. Graph membership needs a collection/backend; datatype interpretation has value semantics distinct from term identity; document and HTTP behavior need input/output context. Combining crates still requires adapters, matching identity contracts and end-to-end tests.

Value-level traversal, groundness, empty-graph declarations and explicit Skolem replacement are implemented here. Graph-wide queries and collection invariants still require the caller-owned relation. Skolem namespace ownership and global freshness remain external preconditions, distinct from the checked mapping.

## Existing crates, partial support and gaps

Review date: 2026-11-30. Pinned public source, documentation and test inspection; no downstream conformance suites rerun. This is not a joint ecosystem coverage score.

`rdflib-turbo` is a Python distribution with native Rust components; its `rdflib-turbo-native` component is marked `publish = false`. Naming that repository is not claiming there is a standalone published Rust dependency for this model to adopt. The vendored RDFC implementation and its documented identity choices must be reviewed separately from upstream crates with similar names.

| Responsibility | Entries | Logical owner / existing component | Evidence status |
| --- | ---: | --- | --- |
| [Overall conformance claims](#overall-conformance-claims) | 4 | An implementation plus its selected syntax/semantics test harness. No single Concepts-conformance crate. | composition |
| [Graphs, datasets and empty graphs](#graphs-datasets-and-empty-graphs) | 10 | Graph/dataset runtime; existing example: rdflib-turbo, using its native Rust component rdflib-turbo-native. | partial |
| [Graph and dataset isomorphism](#graph-and-dataset-isomorphism) | 11 | An algorithm over a graph/dataset interface; existing example: rdflib-turbo canonicalization/compare, backed by its vendored oxrdf RDFC-1.0 component. | partial |
| [Datatype recognition, values and numeric rounding](#datatype-recognition-values-and-numeric-rounding) | 87 | Shared semantics layer: rdf-reasoning primitives; execution/graph policy: inference-engine or another consumer. | partial |
| [Optional datatype warnings](#optional-datatype-warnings) | 2 | The consuming application or executor; rdf-reasoning can supply typed semantic diagnostics. | consumer |
| [HTML and historical XMLLiteral value semantics](#html-and-historical-xmlliteral-value-semantics) | 4 | Shared datatype-semantics layer; RDF 1.1 XML and RDF 1.1/1.2 HTML mappings remain gaps. | gap |
| [RDF 1.2 XMLLiteral value semantics](#rdf-12-xmlliteral-value-semantics) | 1 | rdf-reasoning 2.17.14, RdfXmlLiteralValue. | available |
| [JSON datatype values and numeric rounding](#json-datatype-values-and-numeric-rounding) | 2 | rdf-reasoning 2.17.11, RdfJsonValue. | available |
| [Skolem namespace ownership and global freshness](#skolem-namespace-ownership-and-global-freshness) | 3 | Caller controlling a reserved namespace; rdf-structural-model supplies checked stateless Skolemizer replacement. | consumer |
| [Unicode NFC producer guidance](#unicode-nfc-producer-guidance) | 1 | Input/output producer policy; unicode-normalization supplies an existing NFC utility. | utility |
| [Version labels and announcement order](#version-labels-and-announcement-order) | 6 | Format-specific parser/serializer and HTTP adapter. rdf-winnow supplies lexical primitives, not complete document/version handling. | gap |
| [IRI reference resolution](#iri-reference-resolution) | 4 | iri-rfc3987: IriRef::resolve_against, called by an input adapter before constructing model values. | available |
| [Scheme-specific IRI rules](#scheme-specific-iri-rules) | 1 | Scheme-aware input adapters; no single all-scheme validator was verified. | consumer |
| [Graph-wide occurrence and groundness](#graph-wide-occurrence-and-groundness) | 2 | Graph/analysis layer over caller-owned triples. | consumer |
| [Optional generalized and symmetric RDF](#optional-generalized-and-symmetric-rdf) | 3 | Explicit optional graph/API contracts in shared crates and their consumers. | gap |
| [IRI referent context](#iri-referent-context) | 10 | IRI publishers, namespace authorities and referencing specifications | context |
| [Fragment referent context](#fragment-referent-context) | 6 | Representation publishers and the selected media-type specifications | context |

## Overall conformance claims

Status: **composition**.

Owner/component: An implementation plus its selected syntax/semantics test harness. No single Concepts-conformance crate.

Why separate today: Concepts defines the vocabulary for other specifications; a value library cannot certify a complete parser, store or evaluator.

Current support and gaps: The percentages describe this curated Concepts inventory only. They are not scores for the whole RDF document family, and composition is not automatically conformant.

Inventory entries: [RDF11-CONFORMANCE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#conformance), [RDF12-CONFORMANCE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#conformance), [RDF12-CONFORMANCE-FULL](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#conformance), [RDF12-CONFORMANCE-BASIC](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#conformance).

Evidence: [RDF 1.1 conformance scope](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#conformance); [RDF 1.2 conformance scope](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#conformance).

## Graphs, datasets and empty graphs

Status: **partial**.

Owner/component: Graph/dataset runtime; existing example: rdflib-turbo, using its native Rust component rdflib-turbo-native.

Why separate today: Set membership, graph registries and collection-level uniqueness require a collection or backend contract. DatasetItem now represents empty graph existence independently of quads.

Current support and gaps: DatasetItem declarations preserve empty graphs but do not enforce collection-level uniqueness or allocate a dataset. The reviewed runtime is Python-facing; its native component is not a separately published general-purpose Rust crate. Full RDF 1.2 runtime admission still needs independent checks.

Inventory entries: [RDF11-GRAPH-SET](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-rdf-graph), [RDF11-DATASET-DEFAULT](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset), [RDF11-DATASET-UNIQUE-NAMES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset), [RDF12-GRAPH-SET](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-rdf-graph), [RDF12-DATASET-DEFAULT](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset), [RDF12-DATASET-UNIQUE-NAMES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset), [RDF11-GRAPH-NODES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-triples), [RDF11-DATASET-GRAPH-FALLBACK](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset-conneg), [RDF12-GRAPH-NODES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-triples), [RDF12-DATASET-GRAPH-FALLBACK](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset-conneg).

Evidence: [Graph/dataset API and limits](https://github.com/legra-ai/rdflib-turbo/blob/c4c9e0442fc6042dcbd67d3a78e9ece1789fb26f/README.md); [Graph creation and empty registration cases](https://github.com/legra-ai/rdflib-turbo/blob/c4c9e0442fc6042dcbd67d3a78e9ece1789fb26f/tests/test_dataset_graph_creation.py); [Native Rust component and publish=false](https://github.com/legra-ai/rdflib-turbo/blob/c4c9e0442fc6042dcbd67d3a78e9ece1789fb26f/Cargo.toml).

## Graph and dataset isomorphism

Status: **partial**.

Owner/component: An algorithm over a graph/dataset interface; existing example: rdflib-turbo canonicalization/compare, backed by its vendored oxrdf RDFC-1.0 component.

Why separate today: Finding a consistent blank-node mapping needs the graph relation, not just equality of one value. The model must not replace term identity with graph equivalence.

Current support and gaps: Native canonicalization and compare APIs exist with work budgets. The facade isomorphism mode deliberately uses RDFLib term identity, including simple-string versus explicit xsd:string distinctions; it is not a blanket implementation of this model's standard identity. Full RDF 1.2 recursive triple-term and empty-named-graph comparison is not established by the reviewed evidence. The vendored implementation is not a new standalone dependency being proposed here.

Inventory entries: [RDF11-ISOMORPHISM-BIJECTIVE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#graph-isomorphism), [RDF11-ISOMORPHISM-BLANKS](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#graph-isomorphism), [RDF11-ISOMORPHISM-FIXED-TERMS](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#graph-isomorphism), [RDF11-ISOMORPHISM-GRAPH-EQUIVALENCE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#graph-isomorphism), [RDF11-DATASET-ISOMORPHISM](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset-isomorphism), [RDF12-ISOMORPHISM-BIJECTIVE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#graph-isomorphism), [RDF12-ISOMORPHISM-BLANKS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#graph-isomorphism), [RDF12-ISOMORPHISM-FIXED-TERMS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#graph-isomorphism), [RDF12-ISOMORPHISM-GRAPH-EQUIVALENCE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#graph-isomorphism), [RDF12-DATASET-ISOMORPHISM](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset-isomorphism), [RDF12-ISOMORPHISM-TRIPLE-TERMS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#graph-isomorphism).

Evidence: [Canonicalization algorithm, identity modes and limits](https://github.com/legra-ai/rdflib-turbo/blob/c4c9e0442fc6042dcbd67d3a78e9ece1789fb26f/docs/adr/0080-native-rdfc-canonicalization.md); [Graph/dataset comparison cases](https://github.com/legra-ai/rdflib-turbo/blob/c4c9e0442fc6042dcbd67d3a78e9ece1789fb26f/tests/test_compare.py).

## Datatype recognition, values and numeric rounding

Status: **partial**.

Owner/component: Shared semantics layer: rdf-reasoning primitives; execution/graph policy: inference-engine or another consumer.

Why separate today: Datatype value equality and lexical-to-value conversion are different from exact RDF term identity. Rejecting ill-typed lexical payloads in Literal would discard structurally valid terms. Shared semantic primitives already have a separate home.

Current support and gaps: rdf-reasoning provides default RDF 1.2 datatype recognition/lexical validity and selected numeric interpretation, membership and float/double rounding. This is not every XSD datatype, every facet or complete datatype entailment. inference-engine executes selected contracts and explicitly limits its alpha admission; linking the two does not prove full RDF conformance.

Inventory entries: [RDF11-DATATYPE-DEFINITION](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Datatypes), [RDF11-XSD-IRI-MEANING](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#datatype-iris), [RDF11-LITERAL-VALUE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal), [RDF12-DATATYPE-DEFINITION](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Datatypes), [RDF12-XSD-IRI-MEANING](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#datatype-iris), [RDF12-LITERAL-VALUE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#literal-value), [RDF12-DOUBLE-ROUNDING](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF11-XSD-string](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-boolean](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-decimal](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-integer](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-double](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-float](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-date](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-time](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-dateTime](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-dateTimeStamp](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-gYear](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-gMonth](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-gDay](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-gYearMonth](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-gMonthDay](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-duration](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-yearMonthDuration](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-dayTimeDuration](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-byte](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-short](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-int](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-long](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-unsignedByte](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-unsignedShort](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-unsignedInt](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-unsignedLong](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-positiveInteger](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-nonNegativeInteger](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-negativeInteger](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-nonPositiveInteger](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-hexBinary](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-base64Binary](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-anyURI](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-language](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-normalizedString](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-token](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-NMTOKEN](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-Name](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-NCName](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF12-XSD-string](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-boolean](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-decimal](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-integer](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-double](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-float](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-date](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-time](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-dateTime](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-dateTimeStamp](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-gYear](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-gMonth](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-gDay](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-gYearMonth](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-gMonthDay](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-duration](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-yearMonthDuration](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-dayTimeDuration](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-byte](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-short](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-int](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-long](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-unsignedByte](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-unsignedShort](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-unsignedInt](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-unsignedLong](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-positiveInteger](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-nonNegativeInteger](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-negativeInteger](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-nonPositiveInteger](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-hexBinary](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-base64Binary](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-anyURI](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-language](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-normalizedString](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-token](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-NMTOKEN](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-Name](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-NCName](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF11-XSD-UNSUITABLE-TYPES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF12-XSD-UNSUITABLE-TYPES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes).

Evidence: [Default datatype boundary](https://github.com/legra-ai/rdf-reasoning/blob/fffe711d070e25bcafa8146c5887ea5e0046ca98/docs/decisions/0016-rdf12-default-datatypes.md); [Integer/decimal and floating lexical support](https://github.com/legra-ai/rdf-reasoning/blob/fffe711d070e25bcafa8146c5887ea5e0046ca98/README.md#integer-and-decimal-literal-interpretation); [Executor scope](https://github.com/legra-ai/inference-engine/blob/20d91522a20657acba8113af2caa953ecf232c28/docs/alpha-scope.md).

## Optional datatype warnings

Status: **consumer**.

Owner/component: The consuming application or executor; rdf-reasoning can supply typed semantic diagnostics.

Why separate today: Whether to warn, where to attach a source location and how to report it depend on the consumer. A shared value constructor has no input document or reporting sink.

Current support and gaps: Typed primitives/diagnostics are available, but optional application warnings are not a capability that this crate can certify for every consumer.

Inventory entries: [RDF11-DATATYPE-WARNINGS](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal), [RDF12-DATATYPE-WARNINGS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#literal-value).

Evidence: [Typed lexical errors and adapter responsibilities](https://github.com/legra-ai/rdf-reasoning/blob/fffe711d070e25bcafa8146c5887ea5e0046ca98/README.md#integer-and-decimal-literal-interpretation); [Execution and conformance limits](https://github.com/legra-ai/inference-engine/blob/20d91522a20657acba8113af2caa953ecf232c28/docs/conformance.md).

## HTML and historical XMLLiteral value semantics

Status: **gap**.

Owner/component: Shared datatype-semantics layer; RDF 1.1 XML and RDF 1.1/1.2 HTML mappings remain gaps.

Why separate today: DOM fragment interpretation, normalization and node equality are semantic operations beyond retaining literal lexical bytes. They must remain distinct from term identity.

Current support and gaps: Released rdf-reasoning 2.17.14 supplies the separate RDF 1.2 XML 1.1 mapping. It does not establish the historical RDF 1.1 XML 1.0/DOM4 mapping or HTML no-context fragment parsing. A parser alone does not establish DOM equality, normalization and the selected specification contract.

Inventory entries: [RDF11-HTML-VALUES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-html), [RDF11-XML-VALUES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-XMLLiteral), [RDF12-HTML-VALUES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-html), [RDF11-XML-CANONICAL-MAPPING](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-XMLLiteral).

Evidence: [Reviewed shared semantic release](https://github.com/legra-ai/rdf-reasoning/blob/38d6aa6ec6b72659063d3ab106f297763e44fec7/README.md); [RDF 1.2 additional datatype definitions](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-additional-datatypes).

## RDF 1.2 XMLLiteral value semantics

Status: **available**.

Owner/component: rdf-reasoning 2.17.14, RdfXmlLiteralValue.

Why separate today: DOM fragment interpretation, normalization and node equality are semantic operations beyond retaining literal lexical bytes. They must remain distinct from term identity.

Current support and gaps: The released mapping checks self-contained XML 1.1 content and namespace constraints, normalizes exclusive Text nodes and compares DOM node structure. It retains namespace declarations, element prefixes and CDATA boundaries; attribute order and attribute prefixes do not affect equality. Checked lexical-string Serde reinterprets values on decode. Limits are 1 MiB, 64 child edges and 65,536 retained nodes/attributes; resource refusal is distinct from invalid lexical input. This explicit interpreter does not add a default datatype map, preset or engine capability, and does not claim historical RDF 1.1 XML semantics.

Inventory entries: [RDF12-XML-VALUES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-XMLLiteral).

Evidence: [Published semantic implementation](https://github.com/legra-ai/rdf-reasoning/blob/ed2b46f0a86220e2c6c91ebb0ac89fc03b2208d8/src/rdf_xml/mod.rs); [Requirement-linked Rust unit tests](https://github.com/legra-ai/rdf-reasoning/blob/ed2b46f0a86220e2c6c91ebb0ac89fc03b2208d8/src/rdf_xml/tests.rs); [Exact interpretation contract](https://github.com/legra-ai/rdf-reasoning/blob/ed2b46f0a86220e2c6c91ebb0ac89fc03b2208d8/docs/decisions/0026-rdf12-xml-literal-values.md); [Published registry release](https://crates.io/crates/rdf-reasoning/2.17.14).

## JSON datatype values and numeric rounding

Status: **available**.

Owner/component: rdf-reasoning 2.17.11, RdfJsonValue.

Why separate today: JSON lexical-to-value interpretation has semantic equality distinct from exact RDF literal term identity. This structural crate retains lexical bytes; the semantic crate interprets them explicitly.

Current support and gaps: The released mapping checks RFC8259/I-JSON, rejects decoded duplicate names and forbidden characters, compares unordered object maps and ordered lists, and converts numbers directly to binary64 with signed zero, rounding and overflow to infinity. Checked JSON/Postcard transport retains original lexical spelling. Explicit per-literal limits are 1 MiB, 32 child edges and 65,536 values; resource refusal is not ill-typedness. This does not expand a default datatype map, preset or engine capability, and no combined RDF conformance score is claimed.

Inventory entries: [RDF12-JSON-VALUES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-json), [RDF12-JSON-NUMBER-ROUNDING](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-json).

Evidence: [Published semantic implementation](https://github.com/legra-ai/rdf-reasoning/blob/38d6aa6ec6b72659063d3ab106f297763e44fec7/src/rdf_json.rs); [Requirement-linked Rust unit tests](https://github.com/legra-ai/rdf-reasoning/blob/38d6aa6ec6b72659063d3ab106f297763e44fec7/src/rdf_json_tests.rs); [Exact interpretation contract](https://github.com/legra-ai/rdf-reasoning/blob/38d6aa6ec6b72659063d3ab106f297763e44fec7/docs/decisions/0025-rdf-json-values.md); [Published registry release](https://crates.io/crates/rdf-reasoning/2.17.11).

## Skolem namespace ownership and global freshness

Status: **consumer**.

Owner/component: Caller controlling a reserved namespace; rdf-structural-model supplies checked stateless Skolemizer replacement.

Why separate today: The model implements recognizable IRI construction and consistent recursive replacement. Authority control and freshness against other producers and existing IRIs are external facts.

Current support and gaps: A namespace constructor validates syntax, not ownership or global uniqueness. Hex(scope)/hex(label) is injective within that namespace and deliberately exposes reversible identity bytes. Consumers reserve the namespace, preserve intended scope sharing and decide when to apply this optional transformation.

Inventory entries: [RDF11-SKOLEM-FRESH](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-skolemization), [RDF12-SKOLEM-FRESH](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-skolemization), [RDF12-SKOLEM-ENTAILMENT](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-skolemization).

Evidence: [Limited graph-ID policy evidence](https://github.com/legra-ai/rdflib-turbo/blob/c4c9e0442fc6042dcbd67d3a78e9ece1789fb26f/tests/test_dataset_graph_creation.py).

## Unicode NFC producer guidance

Status: **utility**.

Owner/component: Input/output producer policy; unicode-normalization supplies an existing NFC utility.

Why separate today: Choosing normalized output is a producer decision. Normalizing an existing Literal during comparison or storage would change its exact lexical identity.

Current support and gaps: The NFC utility exists; it is not an RDF implementation and does not mean callers apply the recommendation. No dependency is added to this model.

Inventory entries: [RDF11-NFC-GUIDANCE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal).

Evidence: [Unicode normalization utility and nfc example](https://github.com/unicode-rs/unicode-normalization#readme).

## Version labels and announcement order

Status: **gap**.

Owner/component: Format-specific parser/serializer and HTTP adapter. rdf-winnow supplies lexical primitives, not complete document/version handling.

Why separate today: A term does not know whether it arrived in Turtle, N-Triples or an HTTP response. Version directives and headers must be interpreted at the document/transport boundary.

Current support and gaps: No complete standalone public RDF version-negotiation implementation was verified. Do not confuse JSON-LD parser version options with RDF 1.1/1.2 version labels.

Inventory entries: [RDF12-VERSION-LABELS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#defined-version-labels), [RDF12-VERSION-SUBSET](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#defined-version-labels), [RDF12-VERSION-SEMANTICS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#defined-version-labels), [RDF12-VERSION-EARLY](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#defined-version-labels), [RDF12-HTTP-VERSION-SERVER](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#sec-version-conneg), [RDF12-HTTP-VERSION-CLIENT](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#sec-version-conneg).

Evidence: [Lexical-only parser scope](https://github.com/legra-ai/rdf-winnow/blob/7388f1ac7fdcbcfce82bc9e7f00ebfae89a95b49/README.md).

## IRI reference resolution

Status: **available**.

Owner/component: iri-rfc3987: IriRef::resolve_against, called by an input adapter before constructing model values.

Why separate today: The model preserves supplied IRI text and has no base IRI context. Resolution must precede identity comparison, not occur as a hidden normalization in Eq/Hash.

Current support and gaps: The generic resolution primitive is available. Correct adapter use and scheme-specific validity remain separate requirements.

Inventory entries: [RDF12-IRI-RESOLUTION](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs), [RDF11-IRI-TO-URI](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs), [RDF12-IRI-TO-URI](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs), [RDF11-IRI-RESOLUTION](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs).

Evidence: [Reference resolution API](https://github.com/legra-ai/iri-rfc3987/blob/f912a102e5658f5ed8d2ea59dcf650fd08885e18/README.md#resolving-references).

## Scheme-specific IRI rules

Status: **consumer**.

Owner/component: Scheme-aware input adapters; no single all-scheme validator was verified.

Why separate today: Generic RFC syntax and resolution are reusable. Rules for HTTP, DID and arbitrary other schemes have different authorities and policies.

Current support and gaps: iri-rfc3987 does not claim to enforce every scheme specification. A parsed Iri alone is not proof of those additional requirements.

Inventory entries: [RDF12-IRI-SCHEMES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs).

Evidence: [Generic parsing and resolution scope](https://github.com/legra-ai/iri-rfc3987/blob/f912a102e5658f5ed8d2ea59dcf650fd08885e18/README.md).

## Graph-wide occurrence and groundness

Status: **consumer**.

Owner/component: Graph/analysis layer over caller-owned triples.

Why separate today: Term and Triple provide walk, contains and is_ground. Graph-wide answers additionally require the consumer-owned assertion relation.

Current support and gaps: The model does not store a graph or scan a backend. Opaque extension groundness fails explicitly rather than assuming application semantics.

Inventory entries: [RDF12-GRAPH-TERM-OCCURRENCE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-terms), [RDF12-GRAPH-GROUNDNESS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-terms).

Evidence: [Workflow-specific nested-term traversal](https://github.com/legra-ai/inference-engine/blob/20d91522a20657acba8113af2caa953ecf232c28/src/reasoning/target/grounding.rs).

## Optional generalized and symmetric RDF

Status: **gap**.

Owner/component: Explicit optional graph/API contracts in shared crates and their consumers.

Why separate today: These informative extensions are separate from standard RDF statement positions.

Current support and gaps: Representing generalized terms does not establish graph membership or a complete selected extension contract.

Inventory entries: [RDF11-GENERALIZED-GRAPHS](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-generalized-rdf), [RDF12-GENERALIZED-GRAPHS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-generalized-rdf), [RDF12-SYMMETRIC-GRAPHS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-symmetric-rdf).

Evidence: [RDF 1.2 optional forms](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-generalized-rdf).

## IRI referent context

Status: **context**.

Owner/component: IRI publishers, namespace authorities and referencing specifications

Why separate today: Visible non-executable Concepts context with exact sources; responsibility is interpretation/publication evidence rather than a Rust scalar algorithm.

Current support and gaps: Does not satisfy or remove any separately specified executable IRI, media-parser, HTTP, graph or datatype obligation.

Inventory entries: [RDF11-IRI-DENOTATION](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#referents), [RDF11-IRI-AUTHORITY](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#referents), [RDF11-IRI-DEREFERENCE-GUIDANCE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#referents), [RDF11-IRI-REFERENT-SCOPE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#referents), [RDF11-IRI-INTERACTION-SCOPE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#referents), [RDF12-IRI-DENOTATION](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#referents), [RDF12-IRI-AUTHORITY](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#referents), [RDF12-IRI-DEREFERENCE-GUIDANCE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#referents), [RDF12-IRI-REFERENT-SCOPE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#referents), [RDF12-IRI-INTERACTION-SCOPE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#referents).

Evidence: [RDF 1.1 Concepts §1.3](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#referents); [RDF 1.2 Concepts §1.3](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#referents).

## Fragment referent context

Status: **context**.

Owner/component: Representation publishers and the selected media-type specifications

Why separate today: Visible non-executable Concepts context with exact sources; responsibility is interpretation/publication evidence rather than a Rust scalar algorithm.

Current support and gaps: Does not satisfy or remove any separately specified executable IRI, media-parser, HTTP, graph or datatype obligation.

Inventory entries: [RDF11-FRAGMENT-DENOTATION](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-fragID), [RDF11-FRAGMENT-MEDIA-CONSISTENCY](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-fragID), [RDF11-FRAGMENT-GLOBAL-CONSISTENCY](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-fragID), [RDF12-FRAGMENT-DENOTATION](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-fragID), [RDF12-FRAGMENT-MEDIA-CONSISTENCY](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-fragID), [RDF12-FRAGMENT-GLOBAL-CONSISTENCY](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-fragID).

Evidence: [RDF 1.1 Concepts §6](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-fragID); [RDF 1.2 Concepts §6](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-fragID).

## Reviewed source revisions

- [rdflib-turbo at `c4c9e0442fc6`](https://github.com/legra-ai/rdflib-turbo/tree/c4c9e0442fc6042dcbd67d3a78e9ece1789fb26f)
- [rdf-reasoning at `fffe711d070e`](https://github.com/legra-ai/rdf-reasoning/tree/fffe711d070e25bcafa8146c5887ea5e0046ca98)
- [inference-engine at `20d91522a206`](https://github.com/legra-ai/inference-engine/tree/20d91522a20657acba8113af2caa953ecf232c28)
- [iri-rfc3987 at `f912a102e565`](https://github.com/legra-ai/iri-rfc3987/tree/f912a102e5658f5ed8d2ea59dcf650fd08885e18)
- [rdf-winnow at `7388f1ac7fdc`](https://github.com/legra-ai/rdf-winnow/tree/7388f1ac7fdcbcfce82bc9e7f00ebfae89a95b49)

No joint ecosystem percentage is inferred from these references. The source/test inspection identifies components and gaps; it does not rerun their complete conformance suites or verify every release artifact. Every one of the 71 RDF 1.1 and 86 RDF 1.2 outside entries is assigned exactly once in the [responsibility data](../tests/fixtures/concepts-responsibilities.json); CI checks that assignment against the [requirement inventory](requirements.md).
