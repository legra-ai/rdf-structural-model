# Explicit RDF Skolemization

`Skolemizer` replaces scoped blank nodes with recognizable IRIs under a
caller-reserved namespace. It implements optional replacement from RDF 1.1
Concepts §3.5 and RDF 1.2 Concepts Appendix B. It does not allocate existential
witnesses during reasoning or change ordinary term construction.

```rust
use iri_rfc3987::Iri;
use rdf_structural_model::{BlankNodeId, Skolemizer, Term};

// Reserve this namespace under an authority you control, fresh against all
// existing IRIs and other producers. The constructor cannot prove that fact.
let skolem = Skolemizer::try_new(
    Iri::parse("https://example.org/.well-known/genid/import-2026-12-01/")
        .unwrap().into(),
).unwrap();
let blank = BlankNodeId::try_new(
    Iri::parse("urn:document:one").unwrap().into(), "b0".to_owned(),
).unwrap();
let expected = skolem.iri(&blank);
assert_eq!(skolem.term(Term::BlankNode(blank)).unwrap(), Term::Iri(expected));
```

Namespace paths have exactly the shape `/.well-known/genid/<token>/`, with a
nonempty ASCII alphanumeric, hyphen or underscore token. HTTP and HTTPS are
supported. User information, query strings and fragments are rejected. This is
one deliberate recognizable namespace policy; the RDF specification also permits
other Skolem IRI policies. Constructor and JSON/Postcard decoding apply the same
checks.

The suffix encodes the exact UTF-8 bytes of the scope and label as lowercase
hexadecimal segments separated by `/`. Distinct scoped identities cannot collide
inside one namespace. Unicode spelling is not normalized. The mapping does not
use a digest, a random generator, a counter or a graph-sized registry. Hexadecimal
encoding is reversible and does not hide sensitive scope/label information.

The caller must control the authority and reserve the namespace exclusively,
fresh against existing IRIs in every position (including predicates, nested
terms and graph names), other producers and other uses. The model cannot
prove those external facts. Reuse the mapping when the same scoped blank identity
must be preserved; use distinct scopes for independently imported blank domains.
A scope identifies the input blank-node domain, not a graph name: a blank
shared across graphs remains shared after replacement. Using a different
namespace deliberately creates different replacement IRIs.

`term`, `triple`, `quad` and `dataset_item` consume standard owned values. They
replace subjects, objects, recursively nested triple components and blank graph
names consistently. `graph_name` also handles empty graph declarations; the
default graph stays unnamed. Existing IRIs, predicate IRIs and literal lexical
forms/metadata remain unchanged. Nested depth is checked before recursive
replacement; a failure returns no partially transformed value. Opaque extension types and generalized values are outside this API.

Apply the same mapper item by item to a caller-owned stream. Each item remains
bounded by its own value size and the existing triple-term depth limit. No graph
is collected. The caller decides when the complete transformed graph is published
and owns transaction, graph-set and dataset-uniqueness rules. This API does not
claim that partial processing is an atomic whole-graph transformation.

Skolem IRIs denote resources, whereas blank nodes express existence. The output
is a different RDF graph. This transformation is not graph isomorphism,
canonicalization, datatype evaluation or permission to replace reasoning witnesses
with fixed named resources.
