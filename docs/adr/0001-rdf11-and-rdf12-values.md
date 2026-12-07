# ADR 0001: Simultaneous RDF 1.1 and RDF 1.2 values

Status: Accepted

## Decision

Concrete `Rdf11Literal`, `Rdf11Term`, `Rdf11Triple`, `Rdf11Quad` and
`Rdf11DatasetItem` types represent the
[RDF 1.1 abstract syntax](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/).
The ordinary `Literal`, `Term` and statement types enforce
[RDF 1.2](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/) invariants.
Both families coexist in one program without revision Cargo features or a
runtime profile-scanning application.

RDF 1.1 reserves only `rdf:langString` for a language tag. A facet-free literal
whose datatype is `rdf:dirLangString` is representable as RDF 1.1 but violates
RDF 1.2's language-and-direction iff conditions. Neither revision is modeled
as an unrestricted structural subset of the other. Datatype lexical validity
and value interpretation are separate from structural acceptance.

RDF 1.1 terms contain IRIs, scoped blanks and RDF 1.1 literals, without nested
triple or application-extension variants. Checked subjects, graph names,
language tags and literal metadata are shared. Literal constructors and Serde
apply the chosen family's invariants. Cross-family literal conversions are
explicit and fallible, preserving fields without invented facets or coercion.

Owned and borrowed forms preserve the same checked type. A small RDF 1.1 term
view borrows atomics without allocation and cannot project a nested triple.
Dataset items declare empty graphs independently of assertions; consumers own
set membership, graph catalogs and storage. No whole-graph container is supplied.
