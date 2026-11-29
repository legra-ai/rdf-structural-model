---
title: Getting started
permalink: /getting-started/
nav_order: 1
---
# Getting started

Add the crate and its shared IRI type:

```toml
[dependencies]
rdf-structural-model = "0.7.1"
iri-rfc3987 = "=0.3.9"
```

These versions form the published dependency cohort. The crate's default feature set is empty. There are no RDF-version switches; the optional experimental feature is described in [Extensions](extensions.md).

## Construct one statement

```rust
use iri_rfc3987::Iri;
use rdf_structural_model::{BlankNodeId, GraphName, Literal, Quad, Subject, Term, Triple};

let scope = Iri::parse("urn:import:document-a").unwrap().into();
let node = BlankNodeId::try_new(scope, "b0".to_owned()).unwrap();
let statement: Triple = Triple::new(
    Subject::BlankNode(node),
    Iri::parse("https://example.org/name").unwrap().into(),
    Term::Literal(Literal::string("Alice")),
);
let quad = Quad::new(statement, GraphName::Default);
assert!(matches!(quad.as_ref().graph(), GraphName::Default));
```

Assign a distinct scope IRI to each independent import. Reuse a scope only when those inputs intentionally share a blank-node domain. Scope is application context, not a minted global identifier for an RDF blank node.

`Triple` is one statement and `Quad` adds its graph position. Neither is a graph container. Consume statements incrementally in your own parser, store or evaluator.

## Keep lexical identity

```rust
use iri_rfc3987::Iri;
use rdf_structural_model::Literal;

let datatype = Iri::parse("http://www.w3.org/2001/XMLSchema#integer").unwrap();
let padded = Literal::typed("005", datatype.clone().into()).unwrap();
let plain = Literal::typed("5", datatype.into()).unwrap();
assert_ne!(padded, plain);
```

The constructor checks metadata coherence. It does not evaluate an integer's lexical form or compare its datatype value. See [Standard values](standard-values.md) and the [API reference](https://legra-ai.github.io/rdf-structural-model/api/rdf_structural_model/index.html).
