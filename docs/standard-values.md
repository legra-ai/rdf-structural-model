---
title: Standard RDF values
permalink: /standard-values/
nav_order: 2
---
# Standard RDF values

## Position types

`Subject` permits an IRI or scoped blank node in the standard profile. A `Triple` predicate is an IRI. Its `Term` object can be an IRI, blank node, literal or recursive triple term. Caller-selected extension variants are explicitly outside that standard profile.

`GraphName` distinguishes the default graph from IRI and blank-node graph names. `Quad` combines one triple with a graph name; it does not assert dataset-level uniqueness or graph equality.

## Literal metadata

`Literal` holds exact UTF-8 lexical text and `LiteralMetadata`. `LiteralFacets` is none, a language, or a language with direction.

- `rdf:langString` requires language without direction.
- `rdf:dirLangString` requires language and `ltr` or `rtl` direction.
- Every other standard datatype forbids these facets.

`LiteralMetadata::new` can represent extended metadata. Call `validate_standard()` to check the standard pairing without accessing payload text. `Literal::try_new` performs that check automatically; deserialization also checks it.

```rust
use rdf_structural_model::{BaseDirection, LanguageTag, Literal};

let tag = LanguageTag::try_new("en-US".to_owned()).unwrap();
let text = Literal::directional("Hello", tag, BaseDirection::Ltr);
assert_eq!(text.lexical(), "Hello");
```

Language tags are RFC 5646 well-formed, not necessarily IANA-registered. Their identity ignores ASCII case while serialization preserves spelling. Invalid tags produce structured `LanguageTagError` reasons and subtag indices. Direction tokens are lowercase `ltr` and `rtl`.

### `rdf:PlainLiteral`

OWL has literals with the datatype [`rdf:PlainLiteral`](https://www.w3.org/TR/rdf-plain-literal/), where the language is a part of the text. RDF has not, so a reader of an OWL syntax turns them into the literal that they stand for:

```rust
use rdf_structural_model::{LanguageTag, Literal};

let english = LanguageTag::try_new("en".to_owned()).unwrap();
assert_eq!(Literal::from_plain_literal("tea@en"), Literal::language_tagged("tea", english));
assert_eq!(Literal::from_plain_literal("tea@"), Literal::string("tea"));
```

By the specification every such text has an `@`. Programs also write `tea` and `jane.doe@example.com` with this datatype. Those stay as they are, because no language tag follows the last `@`.

## Identity and order

IRI identity uses exact text, without normalization. Blank-node identity combines scope and local identifier. Literal identity includes lexical form, datatype and facets; numeric value comparison belongs in an evaluator.

Structural ordering agrees with equality and hashing. Terms order by kind (IRI, blank node, literal, triple term, extension), then their structural fields. Literals compare lexical form, datatype and facets. This order is suitable for structural sorting; it is not SPARQL ordering or graph isomorphism.

## Triple terms and reification

Triple terms occur in standard object position. `Reification` recognizes or rebuilds `reifier rdf:reifies <<( triple )>>`. Recognizing it does not assert the enclosed triple. A different predicate or a non-triple-term object is an error.

Recursive decoding and generalized-to-standard conversion enforce `MAX_TRIPLE_TERM_DEPTH` (32 enclosing triple terms). Manually assembling values does not replace input-adapter budgets.

## Generalized values

`GeneralizedTerm`, `GeneralizedTriple`, `GeneralizedGraphName` and `GeneralizedQuad` model the explicit nonstandard generalized domain. They permit literals or triple terms in positions that standard RDF excludes. Standard-to-generalized conversion is infallible; `TryFrom` back to standard values rejects invalid positions and excessive nesting without silently dropping statements.

See [Coverage](coverage.md) for the precise standard boundary and [Ownership and serialization](serialization.md) for decoding behavior.
