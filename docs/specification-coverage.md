---
title: Specification breadth and responsibility
permalink: /specification-coverage/
nav_order: 8
---
# Specification breadth and responsibility

## Specification breadth

This counts implemented entries against **all entries in our RDF Concepts inventory**, including intentional omissions. It does not measure Rust test coverage or the whole RDF specification family.

| Concepts revision | Implemented | Known limitations | Not implemented here | Inventory total | Implemented share |
| --- | ---: | ---: | ---: | ---: | ---: |
| RDF 1.1 | 22 | 2 | 20 | 44 | 50.0% |
| RDF 1.2 | 34 | 0 | 28 | 62 | 54.8% |

The denominator is a curated, unweighted clause inventory, not an exhaustive measure of every sentence or transitive RFC/XSD obligation. Clauses differ greatly in size: several graph-isomorphism clauses count separately, while datatype families are grouped. These percentages are a transparent inventory indicator, not a W3C score or proof of full conformance. A known limitation is not counted as implemented merely because its rejection is tested.

## What outside this crate means

It means **not implemented by rdf-structural-model**, not unimportant, impossible to share, or automatically implemented elsewhere. The current crate represents individual values. Graph membership needs a collection/backend; datatype interpretation has value semantics distinct from term identity; document and HTTP behavior need input/output context. Combining crates still requires adapters, matching identity contracts and end-to-end tests.

Some boundaries are design choices rather than technical necessities. Pure term occurrence/groundness helpers could fit this crate, and portable empty-graph declarations deserve a representation design decision. They are currently gaps/candidates, not capabilities that this page authorizes or claims to add.

## Existing crates, partial support and gaps

Review date: 2026-11-30. Pinned public source, documentation and test inspection; no downstream conformance suites rerun. This is not a joint ecosystem coverage score.

`rdflib-turbo` is a Python distribution with native Rust components; its `rdflib-turbo-native` component is marked `publish = false`. Naming that repository is not claiming there is a standalone published Rust dependency for this model to adopt. The vendored RDFC implementation and its documented identity choices must be reviewed separately from upstream crates with similar names.

| Responsibility | Entries | Logical owner / existing component | Evidence status |
| --- | ---: | --- | --- |
| [Overall conformance claims](#overall-conformance-claims) | 2 | An implementation plus its selected syntax/semantics test harness. No single Concepts-conformance crate. | composition |
| [Graphs, datasets and empty graphs](#graphs-datasets-and-empty-graphs) | 6 | Graph/dataset runtime; existing example: rdflib-turbo, using its native Rust component rdflib-turbo-native. | partial |
| [Graph and dataset isomorphism](#graph-and-dataset-isomorphism) | 11 | An algorithm over a graph/dataset interface; existing example: rdflib-turbo canonicalization/compare, backed by its vendored oxrdf RDFC-1.0 component. | partial |
| [Datatype recognition, values and numeric rounding](#datatype-recognition-values-and-numeric-rounding) | 9 | Shared semantics layer: rdf-reasoning primitives; execution/graph policy: inference-engine or another consumer. | partial |
| [Optional datatype warnings](#optional-datatype-warnings) | 2 | The consuming application or executor; rdf-reasoning can supply typed semantic diagnostics. | consumer |
| [HTML, XMLLiteral and JSON value semantics](#html-xmlliteral-and-json-value-semantics) | 6 | A datatype-semantics implementation, composed by a consumer. No complete public Rust owner was verified in this review. | gap |
| [Skolem identifiers and graph rewriting](#skolem-identifiers-and-graph-rewriting) | 6 | Application-owned identifier allocation plus graph transformation. No standalone public Rust implementation was verified. | gap |
| [Unicode NFC producer guidance](#unicode-nfc-producer-guidance) | 1 | Input/output producer policy; unicode-normalization supplies an existing NFC utility. | utility |
| [Version labels and announcement order](#version-labels-and-announcement-order) | 1 | Format-specific parser/serializer and HTTP adapter. rdf-winnow supplies lexical primitives, not complete document/version handling. | gap |
| [IRI reference resolution](#iri-reference-resolution) | 1 | iri-rfc3987: IriRef::resolve_against, called by an input adapter before constructing model values. | available |
| [Scheme-specific IRI rules](#scheme-specific-iri-rules) | 1 | Scheme-aware input adapters; no single all-scheme validator was verified. | consumer |
| [Term occurrence and groundness](#term-occurrence-and-groundness) | 2 | A reusable value-level traversal could fit rdf-structural-model; graph-wide queries belong to a graph/analysis layer. No general model helper currently exists. | candidate |

## Overall conformance claims

Status: **composition**.

Owner/component: An implementation plus its selected syntax/semantics test harness. No single Concepts-conformance crate.

Why separate today: Concepts defines the vocabulary for other specifications; a value library cannot certify a complete parser, store or evaluator.

Current support and gaps: The percentages describe this curated Concepts inventory only. They are not scores for the whole RDF document family, and composition is not automatically conformant.

Inventory entries: [RDF11-CONFORMANCE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#conformance), [RDF12-CONFORMANCE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#conformance).

Evidence: [RDF 1.1 conformance scope](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#conformance); [RDF 1.2 conformance scope](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#conformance).

## Graphs, datasets and empty graphs

Status: **partial**.

Owner/component: Graph/dataset runtime; existing example: rdflib-turbo, using its native Rust component rdflib-turbo-native.

Why separate today: Set membership, graph registries and collection-level uniqueness need a collection or backend contract. One Quad cannot declare that an empty named graph exists.

Current support and gaps: The reviewed runtime has graph/dataset APIs and an empty-graph registration regression. It is Python-facing; its native component is not a separately published general-purpose Rust crate. Runtime identity choices and full RDF 1.2 admission still need their own checks. A portable empty-graph declaration could be a future representation design; it is not implemented here.

Inventory entries: [RDF11-GRAPH-SET](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-rdf-graph), [RDF11-DATASET-DEFAULT](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset), [RDF11-DATASET-UNIQUE-NAMES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset), [RDF12-GRAPH-SET](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-rdf-graph), [RDF12-DATASET-DEFAULT](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset), [RDF12-DATASET-UNIQUE-NAMES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset).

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

Inventory entries: [RDF11-DATATYPE-DEFINITION](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Datatypes), [RDF11-XSD-TYPES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes), [RDF11-XSD-IRI-MEANING](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#datatype-iris), [RDF11-LITERAL-VALUE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal), [RDF12-DATATYPE-DEFINITION](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Datatypes), [RDF12-XSD-TYPES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes), [RDF12-XSD-IRI-MEANING](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#datatype-iris), [RDF12-LITERAL-VALUE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#literal-value), [RDF12-DOUBLE-ROUNDING](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes).

Evidence: [Default datatype boundary](https://github.com/legra-ai/rdf-reasoning/blob/fffe711d070e25bcafa8146c5887ea5e0046ca98/docs/decisions/0016-rdf12-default-datatypes.md); [Integer/decimal and floating lexical support](https://github.com/legra-ai/rdf-reasoning/blob/fffe711d070e25bcafa8146c5887ea5e0046ca98/README.md#integer-and-decimal-literal-interpretation); [Executor scope](https://github.com/legra-ai/inference-engine/blob/20d91522a20657acba8113af2caa953ecf232c28/docs/alpha-scope.md).

## Optional datatype warnings

Status: **consumer**.

Owner/component: The consuming application or executor; rdf-reasoning can supply typed semantic diagnostics.

Why separate today: Whether to warn, where to attach a source location and how to report it depend on the consumer. A shared value constructor has no input document or reporting sink.

Current support and gaps: Typed primitives/diagnostics are available, but optional application warnings are not a capability that this crate can certify for every consumer.

Inventory entries: [RDF11-DATATYPE-WARNINGS](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal), [RDF12-DATATYPE-WARNINGS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#literal-value).

Evidence: [Typed lexical errors and adapter responsibilities](https://github.com/legra-ai/rdf-reasoning/blob/fffe711d070e25bcafa8146c5887ea5e0046ca98/README.md#integer-and-decimal-literal-interpretation); [Execution and conformance limits](https://github.com/legra-ai/inference-engine/blob/20d91522a20657acba8113af2caa953ecf232c28/docs/conformance.md).

## HTML, XMLLiteral and JSON value semantics

Status: **gap**.

Owner/component: A datatype-semantics implementation, composed by a consumer. No complete public Rust owner was verified in this review.

Why separate today: DOM fragment interpretation, I-JSON validation and compound value equality require semantic processing and dependencies beyond retaining lexical bytes. These must not silently change term identity.

Current support and gaps: rdf-reasoning numeric primitives may be useful for JSON number mapping, but that does not implement JSON parsing/I-JSON/object equality. No complete HTML/XMLLiteral/JSON semantic implementation is claimed here; consumer-specific parsing is not evidence of full compliance.

Inventory entries: [RDF11-HTML-VALUES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-html), [RDF11-XML-VALUES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-XMLLiteral), [RDF12-HTML-VALUES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-html), [RDF12-XML-VALUES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-XMLLiteral), [RDF12-JSON-VALUES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-json), [RDF12-JSON-NUMBER-ROUNDING](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-json).

Evidence: [Numeric primitive scope](https://github.com/legra-ai/rdf-reasoning/blob/fffe711d070e25bcafa8146c5887ea5e0046ca98/README.md#float-and-double-literal-interpretation); [RDF 1.2 additional datatype definitions](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-additional-datatypes).

## Skolem identifiers and graph rewriting

Status: **gap**.

Owner/component: Application-owned identifier allocation plus graph transformation. No standalone public Rust implementation was verified.

Why separate today: Freshness authority, identifier retention and rewriting an entire blank-node domain require application and graph context. BlankNodeId deliberately does not allocate global identifiers.

Current support and gaps: rdflib-turbo follows RDFLib graph-ID policy in graph creation, but that is not proof of a complete, portable Skolem rewrite. No crate-wide global allocator or hidden rewrite is introduced to manufacture coverage.

Inventory entries: [RDF11-SKOLEM-OPTION](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-skolemization), [RDF11-SKOLEM-FRESH](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-skolemization), [RDF11-SKOLEM-RECOGNITION](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-skolemization), [RDF12-SKOLEM-OPTION](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-skolemization), [RDF12-SKOLEM-FRESH](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-skolemization), [RDF12-SKOLEM-RECOGNITION](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-skolemization).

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

Inventory entries: [RDF12-VERSION-LABELS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#defined-version-labels).

Evidence: [Lexical-only parser scope](https://github.com/legra-ai/rdf-winnow/blob/7388f1ac7fdcbcfce82bc9e7f00ebfae89a95b49/README.md).

## IRI reference resolution

Status: **available**.

Owner/component: iri-rfc3987: IriRef::resolve_against, called by an input adapter before constructing model values.

Why separate today: The model preserves supplied IRI text and has no base IRI context. Resolution must precede identity comparison, not occur as a hidden normalization in Eq/Hash.

Current support and gaps: The generic resolution primitive is available. Correct adapter use and scheme-specific validity remain separate requirements.

Inventory entries: [RDF12-IRI-RESOLUTION](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs).

Evidence: [Reference resolution API](https://github.com/legra-ai/iri-rfc3987/blob/f912a102e5658f5ed8d2ea59dcf650fd08885e18/README.md#resolving-references).

## Scheme-specific IRI rules

Status: **consumer**.

Owner/component: Scheme-aware input adapters; no single all-scheme validator was verified.

Why separate today: Generic RFC syntax and resolution are reusable. Rules for HTTP, DID and arbitrary other schemes have different authorities and policies.

Current support and gaps: iri-rfc3987 does not claim to enforce every scheme specification. A parsed Iri alone is not proof of those additional requirements.

Inventory entries: [RDF12-IRI-SCHEMES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs).

Evidence: [Generic parsing and resolution scope](https://github.com/legra-ai/iri-rfc3987/blob/f912a102e5658f5ed8d2ea59dcf650fd08885e18/README.md).

## Term occurrence and groundness

Status: **candidate**.

Owner/component: A reusable value-level traversal could fit rdf-structural-model; graph-wide queries belong to a graph/analysis layer. No general model helper currently exists.

Why separate today: Unlike storage or HTTP, walking an owned term tree is not inherently outside a structural model. The current label records an absent helper, not a technical reason to forbid it here.

Current support and gaps: inference-engine has bounded nested-term traversal for its specific reasoning workflow, not a general public Term::is_ground/occurrence API. These remain uncovered helpers/design candidates; a shared API and resource/identity contract would need a separate design.

Inventory entries: [RDF12-TERM-OCCURRENCE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-terms), [RDF12-GROUNDNESS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-terms).

Evidence: [Workflow-specific nested-term traversal](https://github.com/legra-ai/inference-engine/blob/20d91522a20657acba8113af2caa953ecf232c28/src/reasoning/target/grounding.rs).

## Reviewed source revisions

- [rdflib-turbo at `c4c9e0442fc6`](https://github.com/legra-ai/rdflib-turbo/tree/c4c9e0442fc6042dcbd67d3a78e9ece1789fb26f)
- [rdf-reasoning at `fffe711d070e`](https://github.com/legra-ai/rdf-reasoning/tree/fffe711d070e25bcafa8146c5887ea5e0046ca98)
- [inference-engine at `20d91522a206`](https://github.com/legra-ai/inference-engine/tree/20d91522a20657acba8113af2caa953ecf232c28)
- [iri-rfc3987 at `f912a102e565`](https://github.com/legra-ai/iri-rfc3987/tree/f912a102e5658f5ed8d2ea59dcf650fd08885e18)
- [rdf-winnow at `7388f1ac7fdc`](https://github.com/legra-ai/rdf-winnow/tree/7388f1ac7fdcbcfce82bc9e7f00ebfae89a95b49)

No joint ecosystem percentage is inferred from these references. The source/test inspection identifies components and gaps; it does not rerun their complete conformance suites or verify every release artifact. Every one of the 20 RDF 1.1 and 28 RDF 1.2 outside entries is assigned exactly once in the [responsibility data](../tests/fixtures/concepts-responsibilities.json); CI checks that assignment against the [requirement inventory](requirements.md).
