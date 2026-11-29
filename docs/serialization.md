---
title: Ownership and serialization
permalink: /serialization/
nav_order: 3
---
# Ownership and serialization

## Borrowed values

The text parameter defaults to `String`; choose `&str` for borrowed text. `as_ref()` lends text and extension payloads. Nested triple terms allocate structural boxes while borrowing their lexical payloads.

```rust
use rdf_structural_model::Literal;

let owned = Literal::string("exact lexical form");
let encoded = serde_json::to_string(&owned).unwrap();
let borrowed: Literal<&str> = serde_json::from_str(&encoded).unwrap();
assert_eq!(borrowed, owned.as_ref());
```

Borrowed decoding requires a format that can lend the needed input. An escaped JSON string may require an owned value. Choose ownership explicitly; there is no automatic owned fallback.

## Checked Serde

JSON and non-self-describing formats such as Postcard use the same semantic types. Decoding rejects invalid language tags, empty blank-node identities, inconsistent standard facets, unknown fields, unsupported extension payloads and excessive recursive term depth.

```rust
use rdf_structural_model::Literal;

let original = Literal::string("unchanged");
let encoded = postcard::to_allocvec(&original).unwrap();
let decoded: Literal<&str> = postcard::from_bytes(&encoded).unwrap();
assert_eq!(decoded, original.as_ref());
```

These encodings are not RDF concrete syntaxes, a canonical hash preimage or a promised stable wire protocol. The model preserves structural values; a protocol must define its own framing and stability contract.

## Memory boundaries

A value is one caller-bounded structural item. Owned text and byte payloads must fit the caller's budget; the crate does not promise that a whole graph or large literal fits in memory. Keep graph-sized relations streamed, paged or externally stored. Use metadata-only validation before receiving large payloads, and keep payload resolution in the caller.

There is no graph container, I/O, global identifier allocator, global mutable state or payload resolver. See [Extensions](extensions.md) for optional exact-byte values and [API documentation](https://legra-ai.github.io/rdf-structural-model/api/rdf_structural_model/index.html) for generic signatures.
