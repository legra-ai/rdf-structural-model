---
title: Experimental extensions
permalink: /extensions/
nav_order: 4
---
# Experimental extensions

## Typed application payloads

The extension parameter defaults to uninhabited `NoExtension`. A standard-only decoder rejects extension payloads. An application can explicitly choose a typed extension enum to carry additional terms or references, and remains responsible for their semantics and backend support. Predicates in standard `Triple` values remain IRIs.

Do not encode private storage addresses as pretend standard RDF strings or IRIs. Storage IDs, placement, encryption and resolution belong in caller-owned types and adapters.

## Optional byte literals

```toml
[dependencies]
rdf-structural-model = { version = "0.7.1", features = ["experimental-byte-literals"] }
```

This feature exposes `ByteLiteral<Bytes, Text>` (default `Vec<u8>, String`) and a metadata-only profile validator. It does not change `Literal`, enable a different RDF dialect, or claim a W3C RDF 1.3 standard.

```rust
use iri_rfc3987::Iri;
use rdf_structural_model::{ByteLiteral, LiteralFacets, LiteralMetadata};

let metadata = LiteralMetadata::new(
    Iri::parse("mime:application/octet-stream").unwrap().into(),
    LiteralFacets::None,
);
let literal = ByteLiteral::try_new(vec![0, 255, 128], metadata).unwrap();
assert_eq!(literal.as_ref().payload(), &[0, 255, 128]);
```

The payload is arbitrary exact bytes, including invalid UTF-8. Equality and hashing compare the payload slice and metadata, excluding carrier bookkeeping. No datatype-value comparison, payload decoding or MIME-type validation occurs.

## Experimental metadata profile

| Datatype | Allowed facets |
| --- | --- |
| `rdf:langString` | Language required, direction forbidden. |
| `rdf:dirLangString` | Language and direction required. |
| IRI beginning exactly `mime:` | Optional language; direction only with language. |
| Every other datatype | No language or direction. |

The facet type makes direction without language impossible. `ByteLiteral::try_new` checks this profile; streaming adapters can call `LiteralMetadata::validate_experimental_byte_literal()` before receiving payload bytes.

Embed a byte literal using `Term::Extension` with an explicitly selected extension type. Feature activation alone never makes a standard-only decoder accept it.

## Borrowing and serialization

`as_ref()` borrows payload and metadata without copying bytes. Checked deserialization applies even when the value is nested. Postcard can lend payload byte slices and metadata strings from its input. JSON byte arrays decode into owned payloads; borrowing requires a lending format.

See the feature-gated [ByteLiteral API](https://legra-ai.github.io/rdf-structural-model/api/rdf_structural_model/struct.ByteLiteral.html). The [coverage matrix](coverage.md) separates this contract from standard RDF values.
