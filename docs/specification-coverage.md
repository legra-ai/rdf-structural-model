---
title: Specification breadth and responsibility
permalink: /specification-coverage/
nav_order: 8
---
# Specification breadth and responsibility

## Specification breadth

This is this crate's contribution to the reviewed executable-contract inventory. Guidance and umbrella declarations remain visible separately. It is not source-code coverage or exhaustive W3C certification.

| Concepts revision | Implemented | Known limitations | Not implemented here | Owned elsewhere | Ecosystem gap | Contract total | Implemented share | Other visible entries | Inventory total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| RDF 1.1 | 27 | 0 | 59 | 56 | 3 | 86 | 31.4% | 12 | 98 |
| RDF 1.2 | 39 | 0 | 75 | 63 | 12 | 114 | 34.2% | 11 | 125 |

All 223 reviewed entries remain visible: 200 implementable contracts, 11 guidance items, 10 declarations and 2 external obligations. Each row records its category and rationale in the [inventory](../tests/fixtures/concepts-requirements.json).

Every contract not implemented here names either the legra-ai crate and component that implements it, checked against a pinned source revision, or an explicit ecosystem gap. Owned elsewhere is attribution, not a conformance result for that crate.

The denominator is curated and unweighted, not exhaustive of every sentence or transitive RFC/XSD obligation. Optional algorithms, conditional obligations, blocked or ambiguous contracts and unfinished implementations remain in the denominator. Refusal-only tests and documented provider preconditions do not establish an implemented positive algorithm. Clauses differ greatly in size. Each of the 39 compatible XSD datatypes has its own conditional interpretation entry in each revision. Separate guidance and declaration tracking does not assert that those statements are unimportant or satisfied.

## What outside this crate means

It means **not implemented by rdf-structural-model**, not unimportant, impossible to share, or automatically implemented elsewhere. The current crate represents individual values. Graph membership needs a collection/backend; datatype interpretation has value semantics distinct from term identity; document and HTTP behavior need input/output context. Combining crates still requires adapters, matching identity contracts and end-to-end tests.

Value-level traversal, groundness, empty-graph declarations and explicit Skolem replacement are implemented here. Graph-wide queries and collection invariants still require the caller-owned relation. Skolem namespace ownership and global freshness remain external preconditions, distinct from the checked mapping.

## Existing crates, partial support and gaps

Review date: 2026-12-17. Pinned public source, documentation and test inspection; no downstream conformance suites rerun. This is not a joint ecosystem coverage score.

`rdflib-turbo` is a Python distribution with native Rust components; its `rdflib-turbo-native` component is marked `publish = false`. Naming that repository is not claiming there is a standalone published Rust dependency for this model to adopt. The vendored RDFC implementation and its documented identity choices must be reviewed separately from upstream crates with similar names.

| Responsibility | Entries | Logical owner / existing component | Evidence status |
| --- | ---: | --- | --- |
| [Overall conformance claims](#overall-conformance-claims) | 4 | An implementation plus its selected syntax/semantics test harness. No single Concepts-conformance crate. | composition |
| [Graphs, datasets and empty graphs](#graphs-datasets-and-empty-graphs) | 10 | Graph/dataset runtime; existing example: rdflib-turbo, using its native Rust component rdflib-turbo-native. | partial |
| [Graph and dataset isomorphism](#graph-and-dataset-isomorphism) | 11 | An algorithm over a graph/dataset interface; existing example: rdflib-turbo canonicalization/compare, backed by its vendored oxrdf RDFC-1.0 component. | partial |
| [Datatype recognition, values and numeric rounding](#datatype-recognition-values-and-numeric-rounding) | 87 | xsd-datatypes: per-datatype lexical-to-value mappings and checked values; rdf-reasoning: `XsdDatatype` / `XsdInterpretation` dispatch and RDF datatype recognition; execution/graph policy: inference-engine or another consumer. | partial |
| [Optional datatype warnings](#optional-datatype-warnings) | 2 | The consuming application or executor; rdf-reasoning can supply typed semantic diagnostics. | consumer |
| [HTML and historical XMLLiteral value semantics](#html-and-historical-xmlliteral-value-semantics) | 4 | rdf-reasoning `Rdf11XmlCanonicalForm` owns the historical XMLLiteral canonical mapping; RDF 1.1 XML values and RDF 1.1/1.2 HTML values remain ecosystem gaps. | gap |
| [RDF 1.2 XMLLiteral value semantics](#rdf-12-xmlliteral-value-semantics) | 1 | rdf-reasoning, RdfXmlLiteralValue. | available |
| [JSON datatype values and numeric rounding](#json-datatype-values-and-numeric-rounding) | 2 | rdf-reasoning, RdfJsonValue. | available |
| [Skolem namespace ownership and global freshness](#skolem-namespace-ownership-and-global-freshness) | 3 | Caller controlling a reserved namespace; rdf-structural-model supplies checked stateless Skolemizer replacement. | consumer |
| [Unicode NFC producer guidance](#unicode-nfc-producer-guidance) | 1 | Input/output producer policy; unicode-normalization supplies an existing NFC utility. | utility |
| [Version labels and announcement order](#version-labels-and-announcement-order) | 6 | rdf-line-codec `VersionAnnouncement` / `RdfVersion` and rdf-turtle-codec version announcement; version-dependent semantics and HTTP negotiation remain ecosystem gaps. | gap |
| [IRI reference resolution](#iri-reference-resolution) | 4 | iri-rfc3987: IriRef::resolve_against, called by an input adapter before constructing model values. | available |
| [Scheme-specific IRI rules](#scheme-specific-iri-rules) | 1 | Scheme-aware input adapters; no single all-scheme validator was verified (ecosystem gap). | consumer |
| [Graph-wide occurrence and groundness](#graph-wide-occurrence-and-groundness) | 2 | Graph/analysis layer over caller-owned triples; no published crate implements these graph-level helpers yet (ecosystem gap). | consumer |
| [Optional generalized and symmetric RDF](#optional-generalized-and-symmetric-rdf) | 3 | rdflib-turbo holds generalized datasets through its vendored oxrdf `GeneralizedDataset`; symmetric RDF remains an ecosystem gap. | gap |
| [IRI referent context](#iri-referent-context) | 10 | IRI publishers, namespace authorities and referencing specifications | context |
| [Fragment referent context](#fragment-referent-context) | 6 | Representation publishers and the selected media-type specifications | context |

## Owners of contracts not implemented here

| Owning crate | Contracts |
| --- | ---: |
| `iri-rfc3987` | 4 |
| `rdf-line-codec` | 2 |
| `rdf-reasoning` | 10 |
| `rdf-turtle-codec` | 1 |
| `rdflib-turbo` | 23 |
| `xsd-datatypes` | 79 |
| Ecosystem gap | 15 |


## Overall conformance claims

Status: **composition**.

Owner/component: An implementation plus its selected syntax/semantics test harness. No single Concepts-conformance crate.

Why separate today: Concepts defines the vocabulary for other specifications; a value library cannot certify a complete parser, store or evaluator.

Current support and gaps: The percentages describe this curated Concepts inventory only. They are not scores for the whole RDF document family, and composition is not automatically conformant.

Inventory entries:

- [RDF11-CONFORMANCE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#conformance)
- [RDF12-CONFORMANCE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#conformance)
- [RDF12-CONFORMANCE-FULL](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#conformance) — **ecosystem gap**: No crate certifies Full conformance; rdflib-turbo ADR 0085 profiles are accepted but not yet executable.
- [RDF12-CONFORMANCE-BASIC](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#conformance) — **ecosystem gap**: No crate certifies Basic conformance; rdflib-turbo ADR 0085 profiles are accepted but not yet executable.

Evidence: [RDF 1.1 conformance scope](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#conformance); [RDF 1.2 conformance scope](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#conformance).

## Graphs, datasets and empty graphs

Status: **partial**.

Owner/component: Graph/dataset runtime; existing example: rdflib-turbo, using its native Rust component rdflib-turbo-native.

Why separate today: Set membership, graph registries and collection-level uniqueness require a collection or backend contract. DatasetItem now represents empty graph existence independently of quads.

Current support and gaps: DatasetItem declarations preserve empty graphs but do not enforce collection-level uniqueness or allocate a dataset. The reviewed runtime is Python-facing; its native component is not a separately published general-purpose Rust crate. Full RDF 1.2 runtime admission still needs independent checks.

Inventory entries:

- [RDF11-GRAPH-SET](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-rdf-graph) — `rdflib-turbo`: native `NativeDataset` / `DatasetState` (`src/native_dataset.rs`, `src/dataset_state.rs`)
- [RDF11-DATASET-DEFAULT](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset) — `rdflib-turbo`: native `DatasetState`; Python `Dataset.default_graph` (`python/rdflib_turbo/graph.py`)
- [RDF11-DATASET-UNIQUE-NAMES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset) — `rdflib-turbo`: native `DatasetState` graph-name registration (`src/dataset_state.rs`)
- [RDF12-GRAPH-SET](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-rdf-graph) — `rdflib-turbo`: native `NativeDataset` / `DatasetState` (`src/native_dataset.rs`, `src/dataset_state.rs`)
- [RDF12-DATASET-DEFAULT](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset) — `rdflib-turbo`: native `DatasetState`; Python `Dataset.default_graph` (`python/rdflib_turbo/graph.py`)
- [RDF12-DATASET-UNIQUE-NAMES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset) — `rdflib-turbo`: native `DatasetState` graph-name registration (`src/dataset_state.rs`)
- [RDF11-GRAPH-NODES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-triples) — `rdflib-turbo`: Python `subjects` / `objects` reads (`python/rdflib_turbo/_reads.py`)
- [RDF11-DATASET-GRAPH-FALLBACK](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset-conneg) — `rdflib-turbo`: Python `Dataset.default_graph` (`python/rdflib_turbo/graph.py`)
- [RDF12-GRAPH-NODES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-triples) — `rdflib-turbo`: Python `subjects` / `objects` reads (`python/rdflib_turbo/_reads.py`)
- [RDF12-DATASET-GRAPH-FALLBACK](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset-conneg) — `rdflib-turbo`: Python `Dataset.default_graph` (`python/rdflib_turbo/graph.py`)

Evidence: [Graph/dataset API and limits](https://github.com/legra-ai/rdflib-turbo/blob/e214426c648685e01513058d09c3ccd6ec1369af/README.md); [Graph creation and empty registration cases](https://github.com/legra-ai/rdflib-turbo/blob/e214426c648685e01513058d09c3ccd6ec1369af/tests/test_dataset_graph_creation.py); [Native Rust component and publish=false](https://github.com/legra-ai/rdflib-turbo/blob/e214426c648685e01513058d09c3ccd6ec1369af/Cargo.toml).

## Graph and dataset isomorphism

Status: **partial**.

Owner/component: An algorithm over a graph/dataset interface; existing example: rdflib-turbo canonicalization/compare, backed by its vendored oxrdf RDFC-1.0 component.

Why separate today: Finding a consistent blank-node mapping needs the graph relation, not just equality of one value. The model must not replace term identity with graph equivalence.

Current support and gaps: Native canonicalization and compare APIs exist with work budgets. The facade isomorphism mode deliberately uses RDFLib term identity, including simple-string versus explicit xsd:string distinctions; it is not a blanket implementation of this model's standard identity. Full RDF 1.2 recursive triple-term and empty-named-graph comparison is not established by the reviewed evidence. The vendored implementation is not a new standalone dependency being proposed here.

Inventory entries:

- [RDF11-ISOMORPHISM-BIJECTIVE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#graph-isomorphism) — `rdflib-turbo`: `canonical::CanonicalForm` RDFC-1.0 labelling and isomorphism (`src/canonical`)
- [RDF11-ISOMORPHISM-BLANKS](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#graph-isomorphism) — `rdflib-turbo`: `canonical::CanonicalForm` RDFC-1.0 labelling and isomorphism (`src/canonical`)
- [RDF11-ISOMORPHISM-FIXED-TERMS](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#graph-isomorphism) — `rdflib-turbo`: `canonical::CanonicalForm` RDFC-1.0 labelling and isomorphism (`src/canonical`)
- [RDF11-ISOMORPHISM-GRAPH-EQUIVALENCE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#graph-isomorphism) — `rdflib-turbo`: `canonical::CanonicalForm` RDFC-1.0 labelling and isomorphism (`src/canonical`)
- [RDF11-DATASET-ISOMORPHISM](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset-isomorphism) — `rdflib-turbo`: `canonical::CanonicalForm` with `CanonicalScope` over named graphs (`src/canonical`)
- [RDF12-ISOMORPHISM-BIJECTIVE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#graph-isomorphism) — `rdflib-turbo`: `canonical::CanonicalForm` RDFC-1.0 labelling and isomorphism (`src/canonical`)
- [RDF12-ISOMORPHISM-BLANKS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#graph-isomorphism) — `rdflib-turbo`: `canonical::CanonicalForm` RDFC-1.0 labelling and isomorphism (`src/canonical`)
- [RDF12-ISOMORPHISM-FIXED-TERMS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#graph-isomorphism) — `rdflib-turbo`: `canonical::CanonicalForm` RDFC-1.0 labelling and isomorphism (`src/canonical`)
- [RDF12-ISOMORPHISM-GRAPH-EQUIVALENCE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#graph-isomorphism) — `rdflib-turbo`: `canonical::CanonicalForm` RDFC-1.0 labelling and isomorphism (`src/canonical`)
- [RDF12-DATASET-ISOMORPHISM](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset-isomorphism) — `rdflib-turbo`: `canonical::CanonicalForm` with `CanonicalScope` over named graphs (`src/canonical`)
- [RDF12-ISOMORPHISM-TRIPLE-TERMS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#graph-isomorphism) — `rdflib-turbo`: `canonical::CanonicalForm` relabels blank nodes nested in triple terms (`src/canonical/form.rs`)

Evidence: [Canonicalization algorithm, identity modes and limits](https://github.com/legra-ai/rdflib-turbo/blob/e214426c648685e01513058d09c3ccd6ec1369af/docs/adr/0080-native-rdfc-canonicalization.md); [Graph/dataset comparison cases](https://github.com/legra-ai/rdflib-turbo/blob/e214426c648685e01513058d09c3ccd6ec1369af/tests/test_compare.py); [Triple-term relabelling in CanonicalForm](https://github.com/legra-ai/rdflib-turbo/blob/e214426c648685e01513058d09c3ccd6ec1369af/src/canonical/form.rs).

## Datatype recognition, values and numeric rounding

Status: **partial**.

Owner/component: xsd-datatypes: per-datatype lexical-to-value mappings and checked values; rdf-reasoning: `XsdDatatype` / `XsdInterpretation` dispatch and RDF datatype recognition; execution/graph policy: inference-engine or another consumer.

Why separate today: Datatype value equality and lexical-to-value conversion are different from exact RDF term identity. Rejecting ill-typed lexical payloads in Literal would discard structurally valid terms. Shared semantic primitives already have a separate home.

Current support and gaps: xsd-datatypes implements lexical-to-value mappings for all 39 RDF-compatible XSD datatypes; rdf-reasoning re-exports them and dispatches by exact datatype IRI. Neither selects an RDF recognition map for a caller or proves datatype entailment; inference-engine executes selected contracts and explicitly limits its alpha admission. Linking these crates does not prove full RDF conformance.

Inventory entries:

- [RDF11-DATATYPE-DEFINITION](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Datatypes) — `rdf-reasoning`: `XsdDatatype` / `XsdInterpretation` dispatch over the 39 XSD datatypes (`src/xsd_dispatch`)
- [RDF11-XSD-IRI-MEANING](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#datatype-iris) — `rdf-reasoning`: `XsdDatatype` exact full-IRI selection (`src/xsd_dispatch/selector.rs`)
- [RDF11-LITERAL-VALUE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal) — `rdf-reasoning`: `XsdInterpretation` / `XsdValue` (`src/xsd_dispatch`); `LITERAL_VALUE_RELATION` (`src/literal.rs`)
- [RDF12-DATATYPE-DEFINITION](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Datatypes) — `rdf-reasoning`: `XsdDatatype` / `XsdInterpretation` dispatch over the 39 XSD datatypes (`src/xsd_dispatch`)
- [RDF12-XSD-IRI-MEANING](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#datatype-iris) — `rdf-reasoning`: `XsdDatatype` exact full-IRI selection (`src/xsd_dispatch/selector.rs`)
- [RDF12-LITERAL-VALUE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#literal-value) — `rdf-reasoning`: `XsdInterpretation` / `XsdValue` (`src/xsd_dispatch`); `LITERAL_VALUE_RELATION` (`src/literal.rs`)
- [RDF12-DOUBLE-ROUNDING](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Float` / `Double` target-width roundTiesToEven conversion (`src/numeric/floating.rs`)
- [RDF11-XSD-string](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::String` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF11-XSD-boolean](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdBooleanValue` (`src/xsd_boolean.rs`)
- [RDF11-XSD-decimal](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Decimal` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-integer](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Integer` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-double](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Double` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-float](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Float` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-date](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::Date` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF11-XSD-time](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::Time` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF11-XSD-dateTime](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::DateTime` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF11-XSD-dateTimeStamp](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::DateTimeStamp` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF11-XSD-gYear](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::GYear` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF11-XSD-gMonth](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::GMonth` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF11-XSD-gDay](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::GDay` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF11-XSD-gYearMonth](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::GYearMonth` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF11-XSD-gMonthDay](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::GMonthDay` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF11-XSD-duration](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdDurationDatatype::Duration` / `XsdDurationValue` (`src/xsd_duration.rs`)
- [RDF11-XSD-yearMonthDuration](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdDurationDatatype::YearMonthDuration` / `XsdDurationValue` (`src/xsd_duration.rs`)
- [RDF11-XSD-dayTimeDuration](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdDurationDatatype::DayTimeDuration` / `XsdDurationValue` (`src/xsd_duration.rs`)
- [RDF11-XSD-byte](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Byte` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-short](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Short` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-int](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Int` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-long](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Long` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-unsignedByte](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::UnsignedByte` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-unsignedShort](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::UnsignedShort` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-unsignedInt](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::UnsignedInt` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-unsignedLong](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::UnsignedLong` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-positiveInteger](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::PositiveInteger` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-nonNegativeInteger](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::NonNegativeInteger` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-negativeInteger](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::NegativeInteger` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-nonPositiveInteger](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::NonPositiveInteger` / `XsdNumericValue` (`src/numeric`)
- [RDF11-XSD-hexBinary](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdHexBinaryValue` (`src/xsd_binary.rs`)
- [RDF11-XSD-base64Binary](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdBase64BinaryValue` (`src/xsd_binary.rs`)
- [RDF11-XSD-anyURI](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdAnyUriValue` (`src/xsd_any_uri.rs`)
- [RDF11-XSD-language](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::Language` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF11-XSD-normalizedString](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::NormalizedString` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF11-XSD-token](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::Token` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF11-XSD-NMTOKEN](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::NmToken` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF11-XSD-Name](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::Name` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF11-XSD-NCName](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::NcName` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF12-XSD-string](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::String` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF12-XSD-boolean](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdBooleanValue` (`src/xsd_boolean.rs`)
- [RDF12-XSD-decimal](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Decimal` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-integer](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Integer` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-double](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Double` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-float](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Float` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-date](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::Date` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF12-XSD-time](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::Time` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF12-XSD-dateTime](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::DateTime` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF12-XSD-dateTimeStamp](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::DateTimeStamp` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF12-XSD-gYear](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::GYear` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF12-XSD-gMonth](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::GMonth` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF12-XSD-gDay](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::GDay` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF12-XSD-gYearMonth](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::GYearMonth` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF12-XSD-gMonthDay](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdCalendarDatatype::GMonthDay` / `XsdCalendarValue` (`src/xsd_calendar`)
- [RDF12-XSD-duration](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdDurationDatatype::Duration` / `XsdDurationValue` (`src/xsd_duration.rs`)
- [RDF12-XSD-yearMonthDuration](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdDurationDatatype::YearMonthDuration` / `XsdDurationValue` (`src/xsd_duration.rs`)
- [RDF12-XSD-dayTimeDuration](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdDurationDatatype::DayTimeDuration` / `XsdDurationValue` (`src/xsd_duration.rs`)
- [RDF12-XSD-byte](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Byte` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-short](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Short` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-int](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Int` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-long](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::Long` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-unsignedByte](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::UnsignedByte` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-unsignedShort](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::UnsignedShort` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-unsignedInt](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::UnsignedInt` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-unsignedLong](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::UnsignedLong` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-positiveInteger](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::PositiveInteger` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-nonNegativeInteger](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::NonNegativeInteger` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-negativeInteger](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::NegativeInteger` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-nonPositiveInteger](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdNumericDatatype::NonPositiveInteger` / `XsdNumericValue` (`src/numeric`)
- [RDF12-XSD-hexBinary](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdHexBinaryValue` (`src/xsd_binary.rs`)
- [RDF12-XSD-base64Binary](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdBase64BinaryValue` (`src/xsd_binary.rs`)
- [RDF12-XSD-anyURI](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdAnyUriValue` (`src/xsd_any_uri.rs`)
- [RDF12-XSD-language](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::Language` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF12-XSD-normalizedString](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::NormalizedString` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF12-XSD-token](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::Token` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF12-XSD-NMTOKEN](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::NmToken` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF12-XSD-Name](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::Name` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF12-XSD-NCName](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes) — `xsd-datatypes`: `XsdStringDatatype::NcName` / `XsdStringValue` (`src/xsd_string.rs`)
- [RDF11-XSD-UNSUITABLE-TYPES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes)
- [RDF12-XSD-UNSUITABLE-TYPES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes)

Evidence: [Default datatype boundary](https://github.com/legra-ai/rdf-reasoning/blob/0992833e9355ebdf73c4d054ecc33c280d7c96d0/docs/decisions/0016-rdf12-default-datatypes.md); [Integer/decimal and floating lexical support](https://github.com/legra-ai/rdf-reasoning/blob/0992833e9355ebdf73c4d054ecc33c280d7c96d0/README.md#integer-and-decimal-literal-interpretation); [Executor scope](https://github.com/legra-ai/inference-engine/blob/870a59dc248a057fbef3a24410eb61140b4d9edd/docs/alpha-scope.md); [xsd-datatypes coverage of the 39 lexical-to-value mappings](https://github.com/legra-ai/xsd-datatypes/blob/a49304417637a38c081168fb0ab652a07dfddf0e/docs/coverage.md).

## Optional datatype warnings

Status: **consumer**.

Owner/component: The consuming application or executor; rdf-reasoning can supply typed semantic diagnostics.

Why separate today: Whether to warn, where to attach a source location and how to report it depend on the consumer. A shared value constructor has no input document or reporting sink.

Current support and gaps: Typed primitives/diagnostics are available, but optional application warnings are not a capability that this crate can certify for every consumer.

Inventory entries:

- [RDF11-DATATYPE-WARNINGS](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal)
- [RDF12-DATATYPE-WARNINGS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#literal-value)

Evidence: [Typed lexical errors and adapter responsibilities](https://github.com/legra-ai/rdf-reasoning/blob/0992833e9355ebdf73c4d054ecc33c280d7c96d0/README.md#integer-and-decimal-literal-interpretation); [Execution and conformance limits](https://github.com/legra-ai/inference-engine/blob/870a59dc248a057fbef3a24410eb61140b4d9edd/docs/conformance.md).

## HTML and historical XMLLiteral value semantics

Status: **gap**.

Owner/component: rdf-reasoning `Rdf11XmlCanonicalForm` owns the historical XMLLiteral canonical mapping; RDF 1.1 XML values and RDF 1.1/1.2 HTML values remain ecosystem gaps.

Why separate today: DOM fragment interpretation, normalization and node equality are semantic operations beyond retaining literal lexical bytes. They must remain distinct from term identity.

Current support and gaps: rdf-reasoning supplies `Rdf11XmlCanonicalForm` (XML 1.0 exclusive canonicalization with comments) and the separate RDF 1.2 XML 1.1 mapping. Canonical bytes are not RDF 1.1 DOM value identity, and no crate parses HTML no-context fragments. A parser alone does not establish DOM equality, normalization and the selected specification contract.

Inventory entries:

- [RDF11-HTML-VALUES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-html) — **ecosystem gap**: No crate implements rdf:HTML DOM fragment parsing and value equality.
- [RDF11-XML-VALUES](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-XMLLiteral) — **ecosystem gap**: No crate implements the RDF 1.1 XML 1.0 DOM value space and node equality; rdf-reasoning `RdfXmlLiteralValue` is RDF 1.2 XML 1.1 and `Rdf11XmlCanonicalForm` compares canonical bytes, not DOM identity.
- [RDF12-HTML-VALUES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-html) — **ecosystem gap**: No crate implements rdf:HTML DOM fragment parsing and value equality.
- [RDF11-XML-CANONICAL-MAPPING](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-XMLLiteral) — `rdf-reasoning`: `Rdf11XmlCanonicalForm` exclusive XML 1.0 canonicalization with comments (`src/rdf_xml/canonical.rs`)

Evidence: [Reviewed shared semantic release](https://github.com/legra-ai/rdf-reasoning/blob/0992833e9355ebdf73c4d054ecc33c280d7c96d0/README.md); [RDF 1.2 additional datatype definitions](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-additional-datatypes); [Rdf11XmlCanonicalForm](https://github.com/legra-ai/rdf-reasoning/blob/0992833e9355ebdf73c4d054ecc33c280d7c96d0/src/rdf_xml/canonical.rs).

## RDF 1.2 XMLLiteral value semantics

Status: **available**.

Owner/component: rdf-reasoning, RdfXmlLiteralValue.

Why separate today: DOM fragment interpretation, normalization and node equality are semantic operations beyond retaining literal lexical bytes. They must remain distinct from term identity.

Current support and gaps: The released mapping checks self-contained XML 1.1 content and namespace constraints, normalizes exclusive Text nodes and compares DOM node structure. It retains namespace declarations, element prefixes and CDATA boundaries; attribute order and attribute prefixes do not affect equality. Checked lexical-string Serde reinterprets values on decode. Limits are 1 MiB, 64 child edges and 65,536 retained nodes/attributes; resource refusal is distinct from invalid lexical input. This explicit interpreter does not add a default datatype map, preset or engine capability, and does not claim historical RDF 1.1 XML semantics.

Inventory entries:

- [RDF12-XML-VALUES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-XMLLiteral) — `rdf-reasoning`: `RdfXmlLiteralValue` (`src/rdf_xml`)

Evidence: [Published semantic implementation](https://github.com/legra-ai/rdf-reasoning/blob/0992833e9355ebdf73c4d054ecc33c280d7c96d0/src/rdf_xml/mod.rs); [Requirement-linked Rust unit tests](https://github.com/legra-ai/rdf-reasoning/blob/0992833e9355ebdf73c4d054ecc33c280d7c96d0/src/rdf_xml/tests.rs); [Exact interpretation contract](https://github.com/legra-ai/rdf-reasoning/blob/0992833e9355ebdf73c4d054ecc33c280d7c96d0/docs/decisions/0026-rdf12-xml-literal-values.md); [Published registry release](https://crates.io/crates/rdf-reasoning/2.23.15).

## JSON datatype values and numeric rounding

Status: **available**.

Owner/component: rdf-reasoning, RdfJsonValue.

Why separate today: JSON lexical-to-value interpretation has semantic equality distinct from exact RDF literal term identity. This structural crate retains lexical bytes; the semantic crate interprets them explicitly.

Current support and gaps: The released mapping checks RFC8259/I-JSON, rejects decoded duplicate names and forbidden characters, compares unordered object maps and ordered lists, and converts numbers directly to binary64 with signed zero, rounding and overflow to infinity. Checked JSON/Postcard transport retains original lexical spelling. Explicit per-literal limits are 1 MiB, 32 child edges and 65,536 values; resource refusal is not ill-typedness. This does not expand a default datatype map, preset or engine capability, and no combined RDF conformance score is claimed.

Inventory entries:

- [RDF12-JSON-VALUES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-json) — `rdf-reasoning`: `RdfJsonValue` (`src/rdf_json.rs`)
- [RDF12-JSON-NUMBER-ROUNDING](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-json) — `rdf-reasoning`: `RdfJsonValue` direct binary64 number conversion (`src/rdf_json.rs`)

Evidence: [Published semantic implementation](https://github.com/legra-ai/rdf-reasoning/blob/0992833e9355ebdf73c4d054ecc33c280d7c96d0/src/rdf_json.rs); [Requirement-linked Rust unit tests](https://github.com/legra-ai/rdf-reasoning/blob/0992833e9355ebdf73c4d054ecc33c280d7c96d0/src/rdf_json_tests.rs); [Exact interpretation contract](https://github.com/legra-ai/rdf-reasoning/blob/0992833e9355ebdf73c4d054ecc33c280d7c96d0/docs/decisions/0025-rdf-json-values.md); [Published registry release](https://crates.io/crates/rdf-reasoning/2.23.15).

## Skolem namespace ownership and global freshness

Status: **consumer**.

Owner/component: Caller controlling a reserved namespace; rdf-structural-model supplies checked stateless Skolemizer replacement.

Why separate today: The model implements recognizable IRI construction and consistent recursive replacement. Authority control and freshness against other producers and existing IRIs are external facts.

Current support and gaps: A namespace constructor validates syntax, not ownership or global uniqueness. Hex(scope)/hex(label) is injective within that namespace and deliberately exposes reversible identity bytes. Consumers reserve the namespace, preserve intended scope sharing and decide when to apply this optional transformation.

Inventory entries:

- [RDF11-SKOLEM-FRESH](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-skolemization) — **ecosystem gap**: No crate reserves a Skolem namespace or guarantees global freshness; rdf-structural-model `Skolemizer` replaces labels under a caller-owned namespace only.
- [RDF12-SKOLEM-FRESH](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-skolemization) — **ecosystem gap**: No crate reserves a Skolem namespace or guarantees global freshness; rdf-structural-model `Skolemizer` replaces labels under a caller-owned namespace only.
- [RDF12-SKOLEM-ENTAILMENT](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-skolemization) — **ecosystem gap**: No crate establishes the Skolemization entailment guarantee; rdf-reasoning and inference-engine explicitly refuse Skolem substitution.

Evidence: [Limited graph-ID policy evidence](https://github.com/legra-ai/rdflib-turbo/blob/e214426c648685e01513058d09c3ccd6ec1369af/tests/test_dataset_graph_creation.py).

## Unicode NFC producer guidance

Status: **utility**.

Owner/component: Input/output producer policy; unicode-normalization supplies an existing NFC utility.

Why separate today: Choosing normalized output is a producer decision. Normalizing an existing Literal during comparison or storage would change its exact lexical identity.

Current support and gaps: The NFC utility exists; it is not an RDF implementation and does not mean callers apply the recommendation. No dependency is added to this model.

Inventory entries:

- [RDF11-NFC-GUIDANCE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal)

Evidence: [Unicode normalization utility and nfc example](https://github.com/unicode-rs/unicode-normalization#readme).

## Version labels and announcement order

Status: **gap**.

Owner/component: rdf-line-codec `VersionAnnouncement` / `RdfVersion` and rdf-turtle-codec version announcement; version-dependent semantics and HTTP negotiation remain ecosystem gaps.

Why separate today: A term does not know whether it arrived in Turtle, N-Triples or an HTTP response. Version directives and headers must be interpreted at the document/transport boundary.

Current support and gaps: The codecs recognize the 1.1, 1.2-basic and 1.2 labels and writers announce the version before the first item; the announcement is a hint and the caller still selects the grammar. No published crate selects RDF Semantics by label or negotiates RDF versions over HTTP. Do not confuse JSON-LD parser version options with RDF 1.1/1.2 version labels.

Inventory entries:

- [RDF12-VERSION-LABELS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#defined-version-labels) — `rdf-line-codec`: `VersionAnnouncement::{V11, V12Basic, V12}` recognition with `RdfVersion` grammar selection (`src/syntax.rs`); rdf-turtle-codec reads the same labels (`src/read/names.rs`)
- [RDF12-VERSION-SUBSET](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#defined-version-labels) — `rdf-line-codec`: `RdfVersion::V12` grammar admits RDF 1.1 records (`src/syntax.rs`)
- [RDF12-VERSION-SEMANTICS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#defined-version-labels) — **ecosystem gap**: No crate selects RDF 1.1 versus RDF 1.2 Semantics by version label; rdf-reasoning presets target RDF 1.2 only.
- [RDF12-VERSION-EARLY](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#defined-version-labels) — `rdf-turtle-codec`: Turtle/TriG writer announces the version before the first item (`src/write.rs`); rdf-line-codec `stage_version_announcement`
- [RDF12-HTTP-VERSION-SERVER](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#sec-version-conneg) — **ecosystem gap**: No published crate negotiates RDF versions over HTTP.
- [RDF12-HTTP-VERSION-CLIENT](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#sec-version-conneg) — **ecosystem gap**: No published crate negotiates RDF versions over HTTP.

Evidence: [Lexical-only parser scope](https://github.com/legra-ai/rdf-winnow/blob/d42cbbe9fdc85e790a7c1175530cf52c1d5b847f/README.md); [Line codec version labels](https://github.com/legra-ai/rdf-line-codec/blob/08c93dfd87046e3f4513ea4501efb00127068250/src/syntax.rs); [Turtle writer version announcement](https://github.com/legra-ai/rdf-turtle-codec/blob/854daa30cb05355c334c8bde466fb5531959e181/src/write.rs).

## IRI reference resolution

Status: **available**.

Owner/component: iri-rfc3987: IriRef::resolve_against, called by an input adapter before constructing model values.

Why separate today: The model preserves supplied IRI text and has no base IRI context. Resolution must precede identity comparison, not occur as a hidden normalization in Eq/Hash.

Current support and gaps: The generic resolution primitive is available. Correct adapter use and scheme-specific validity remain separate requirements.

Inventory entries:

- [RDF12-IRI-RESOLUTION](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs) — `iri-rfc3987`: `IriRef::resolve_against` (`src/imp/iri_ref.rs`)
- [RDF11-IRI-TO-URI](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs) — `iri-rfc3987`: `Iri::to_uri` / `IriRef::to_uri_reference` (`src/uri_mapping.rs`)
- [RDF12-IRI-TO-URI](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs) — `iri-rfc3987`: `Iri::to_uri` / `IriRef::to_uri_reference` (`src/uri_mapping.rs`)
- [RDF11-IRI-RESOLUTION](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs) — `iri-rfc3987`: `IriRef::resolve_against` (`src/imp/iri_ref.rs`)

Evidence: [Reference resolution API](https://github.com/legra-ai/iri-rfc3987/blob/538eddb0122484df7d23baca13c51d530ba2f936/README.md#resolving-references).

## Scheme-specific IRI rules

Status: **consumer**.

Owner/component: Scheme-aware input adapters; no single all-scheme validator was verified (ecosystem gap).

Why separate today: Generic RFC syntax and resolution are reusable. Rules for HTTP, DID and arbitrary other schemes have different authorities and policies.

Current support and gaps: iri-rfc3987 does not claim to enforce every scheme specification. A parsed Iri alone is not proof of those additional requirements.

Inventory entries:

- [RDF12-IRI-SCHEMES](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs) — **ecosystem gap**: No crate validates scheme-specific IRI requirements; iri-rfc3987 explicitly excludes them.

Evidence: [Generic parsing and resolution scope](https://github.com/legra-ai/iri-rfc3987/blob/538eddb0122484df7d23baca13c51d530ba2f936/README.md).

## Graph-wide occurrence and groundness

Status: **consumer**.

Owner/component: Graph/analysis layer over caller-owned triples; no published crate implements these graph-level helpers yet (ecosystem gap).

Why separate today: Term and Triple provide walk, contains and is_ground. Graph-wide answers additionally require the consumer-owned assertion relation.

Current support and gaps: The model does not store a graph or scan a backend. Opaque extension groundness fails explicitly rather than assuming application semantics.

Inventory entries:

- [RDF12-GRAPH-TERM-OCCURRENCE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-terms) — **ecosystem gap**: No graph-level occurrence query that descends into triple terms was found; rdflib-turbo pattern reads match top-level positions only.
- [RDF12-GRAPH-GROUNDNESS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-terms) — **ecosystem gap**: No crate exposes graph groundness over a graph collection.

Evidence: [Workflow-specific nested-term traversal](https://github.com/legra-ai/inference-engine/blob/870a59dc248a057fbef3a24410eb61140b4d9edd/src/reasoning/target/grounding.rs).

## Optional generalized and symmetric RDF

Status: **gap**.

Owner/component: rdflib-turbo holds generalized datasets through its vendored oxrdf `GeneralizedDataset`; symmetric RDF remains an ecosystem gap.

Why separate today: These informative extensions are separate from standard RDF statement positions.

Current support and gaps: Representing generalized terms does not establish graph membership or a complete selected extension contract.

Inventory entries:

- [RDF11-GENERALIZED-GRAPHS](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-generalized-rdf) — `rdflib-turbo`: vendored oxrdf `GeneralizedDataset` held by `DatasetState` (`src/dataset_generalized_tests.rs`)
- [RDF12-GENERALIZED-GRAPHS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-generalized-rdf) — `rdflib-turbo`: vendored oxrdf `GeneralizedDataset` held by `DatasetState` (`src/dataset_generalized_tests.rs`)
- [RDF12-SYMMETRIC-GRAPHS](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-symmetric-rdf) — **ecosystem gap**: No crate implements the optional symmetric RDF statement positions.

Evidence: [RDF 1.2 optional forms](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-generalized-rdf).

## IRI referent context

Status: **context**.

Owner/component: IRI publishers, namespace authorities and referencing specifications

Why separate today: Visible non-executable Concepts context with exact sources; responsibility is interpretation/publication evidence rather than a Rust scalar algorithm.

Current support and gaps: Does not satisfy or remove any separately specified executable IRI, media-parser, HTTP, graph or datatype obligation.

Inventory entries:

- [RDF11-IRI-DENOTATION](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#referents)
- [RDF11-IRI-AUTHORITY](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#referents)
- [RDF11-IRI-DEREFERENCE-GUIDANCE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#referents)
- [RDF11-IRI-REFERENT-SCOPE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#referents)
- [RDF11-IRI-INTERACTION-SCOPE](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#referents)
- [RDF12-IRI-DENOTATION](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#referents)
- [RDF12-IRI-AUTHORITY](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#referents)
- [RDF12-IRI-DEREFERENCE-GUIDANCE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#referents)
- [RDF12-IRI-REFERENT-SCOPE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#referents)
- [RDF12-IRI-INTERACTION-SCOPE](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#referents)

Evidence: [RDF 1.1 Concepts §1.3](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#referents); [RDF 1.2 Concepts §1.3](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#referents).

## Fragment referent context

Status: **context**.

Owner/component: Representation publishers and the selected media-type specifications

Why separate today: Visible non-executable Concepts context with exact sources; responsibility is interpretation/publication evidence rather than a Rust scalar algorithm.

Current support and gaps: Does not satisfy or remove any separately specified executable IRI, media-parser, HTTP, graph or datatype obligation.

Inventory entries:

- [RDF11-FRAGMENT-DENOTATION](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-fragID)
- [RDF11-FRAGMENT-MEDIA-CONSISTENCY](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-fragID)
- [RDF11-FRAGMENT-GLOBAL-CONSISTENCY](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-fragID)
- [RDF12-FRAGMENT-DENOTATION](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-fragID)
- [RDF12-FRAGMENT-MEDIA-CONSISTENCY](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-fragID)
- [RDF12-FRAGMENT-GLOBAL-CONSISTENCY](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-fragID)

Evidence: [RDF 1.1 Concepts §6](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-fragID); [RDF 1.2 Concepts §6](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-fragID).

## Reviewed source revisions

- [rdflib-turbo at `e214426c6486`](https://github.com/legra-ai/rdflib-turbo/tree/e214426c648685e01513058d09c3ccd6ec1369af)
- [rdf-reasoning at `0992833e9355`](https://github.com/legra-ai/rdf-reasoning/tree/0992833e9355ebdf73c4d054ecc33c280d7c96d0)
- [inference-engine at `870a59dc248a`](https://github.com/legra-ai/inference-engine/tree/870a59dc248a057fbef3a24410eb61140b4d9edd)
- [iri-rfc3987 at `538eddb01224`](https://github.com/legra-ai/iri-rfc3987/tree/538eddb0122484df7d23baca13c51d530ba2f936)
- [rdf-winnow at `d42cbbe9fdc8`](https://github.com/legra-ai/rdf-winnow/tree/d42cbbe9fdc85e790a7c1175530cf52c1d5b847f)
- [xsd-datatypes at `a49304417637`](https://github.com/legra-ai/xsd-datatypes/tree/a49304417637a38c081168fb0ab652a07dfddf0e)
- [rdf-line-codec at `08c93dfd8704`](https://github.com/legra-ai/rdf-line-codec/tree/08c93dfd87046e3f4513ea4501efb00127068250)
- [rdf-turtle-codec at `854daa30cb05`](https://github.com/legra-ai/rdf-turtle-codec/tree/854daa30cb05355c334c8bde466fb5531959e181)

No joint ecosystem percentage is inferred from these references. The source/test inspection identifies components and gaps; it does not rerun their complete conformance suites or verify every release artifact. Every one of the 71 RDF 1.1 and 86 RDF 1.2 outside entries is assigned exactly once in the [responsibility data](../tests/fixtures/concepts-responsibilities.json); CI checks that assignment against the [requirement inventory](requirements.md).
