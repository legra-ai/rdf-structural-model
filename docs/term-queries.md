# Term queries and empty graphs

`Term::walk` visits the root term and then each nested triple's subject,
predicate and object. `Triple::walk` starts with its components: an asserted
triple does not implicitly occur as a triple term in itself. Repeated
occurrences remain repeated. Literal datatype IRIs and blank-node scope IRIs
are metadata, not additional term occurrences.

```rust
use iri_rfc3987::Iri;
use rdf_structural_model::{Literal, Subject, Term, Triple};

let statement: Triple = Triple::new(
    Subject::Iri(Iri::parse("urn:s").unwrap().into()),
    Iri::parse("urn:p").unwrap().into(),
    Term::Literal(Literal::string("leaf")),
);
assert_eq!(statement.walk().count(), 3);
assert!(statement.is_ground().unwrap());
assert!(statement.contains(&Term::Literal(Literal::string("leaf"))).unwrap());
let term = Term::triple(statement);
assert_eq!(term.walk().count(), 4);
assert!(term.contains(&term).unwrap());
```

The iterator borrows original values and uses constant state without heap
allocation. `TermRef` is a transient borrowed view, not another serialization
shape. Owned and borrowed text models share the same operations. These helpers
cover standard `Term` and `Triple`, not generalized values or a graph store.

`contains` compares term identity: literal lexical forms remain significant and
blank-node scopes remain distinct. It checks both complete trees before
comparison. An early match cannot hide an invalid nested tail. All helpers use
the same `MAX_TRIPLE_TERM_DEPTH` boundary as decoding; the iterator returns one
depth error and then ends.

Extensions are opaque leaves. Occurrence queries compare their explicit payload
identity. `is_ground` returns `ModelError::OpaqueExtensionGroundness` because the
model cannot know whether application payloads contain blank nodes. A known
blank node does not hide an unsupported extension later in the value.

## Preserve graph existence

A quad alone cannot represent an empty graph. `DatasetItem::Graph` declares
existence independently of statements; it does not assert that a graph must
remain empty. A quad also implies graph existence.

```rust
use iri_rfc3987::Iri;
use rdf_structural_model::{DatasetItem, GraphName};

let empty: DatasetItem = DatasetItem::declare_graph(
    GraphName::Iri(Iri::parse("urn:empty").unwrap().into()),
);
assert!(empty.triple().is_none());
let encoded = serde_json::to_string(&empty).unwrap();
assert_eq!(serde_json::from_str::<DatasetItem>(&encoded).unwrap(), empty);
```

Default, IRI-named and scoped blank-node-named graphs are supported, including
owned and borrowed JSON/Postcard decoding. Graph names retain their existing
checked decoding rules. `DatasetItem::as_ref` borrows lexical bytes; as with
`Quad::as_ref`, nested triple terms still allocate structural boxes.

Declarations are declarative data, not insert/delete operations. Repeated
declarations add no meaning and item order defines no transaction protocol.
Consumers own graph uniqueness, set semantics and exactly one default graph.
The crate does not allocate graph collections, assign fresh identifiers or
answer graph-wide occurrence/groundness queries.
