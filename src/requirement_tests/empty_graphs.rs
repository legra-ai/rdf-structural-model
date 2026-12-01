//! Empty graph existence is representable independently of quads.

use std::collections::BTreeSet;

use iri_rfc3987::Iri;

use crate::{
    BlankNodeId,
    DatasetItem,
    GraphName,
    Literal,
    Quad,
    Subject,
    Term,
    Triple,
};

fn iri(text: &str) -> Iri<String> {
    Iri::parse(text).unwrap().into()
}

fn graph_names() -> [GraphName; 3] {
    [
        GraphName::Default,
        GraphName::Iri(iri("urn:empty")),
        GraphName::BlankNode(BlankNodeId::try_new(iri("urn:import"), "graph".to_owned()).unwrap()),
    ]
}

/// Requirement RDF11-EMPTY-GRAPH-DECLARATION: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset> — A graph can exist without triples.
/// Requirement RDF12-EMPTY-GRAPH-DECLARATION: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset> — A graph can exist without triples.
#[test]
fn declarations_retain_empty_default_iri_and_blank_node_graphs() {
    for graph in graph_names() {
        let declaration = DatasetItem::declare_graph(graph.clone());
        assert_eq!(declaration.graph(), &graph);
        assert!(declaration.triple().is_none());
        let json = serde_json::to_string(&declaration).unwrap();
        let bytes = postcard::to_allocvec(&declaration).unwrap();
        assert_eq!(
            serde_json::from_str::<DatasetItem>(&json).unwrap(),
            declaration
        );
        assert_eq!(
            postcard::from_bytes::<DatasetItem>(&bytes).unwrap(),
            declaration
        );
        let borrowed: DatasetItem<&str> = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(serde_json::to_string(&borrowed).unwrap(), json);
        assert_eq!(serde_json::to_string(&declaration.as_ref()).unwrap(), json);
    }
}

/// Spec: RDF 1.1 §4 / RDF 1.2 §4.3; declaring a graph does not assert a triple.
#[test]
fn declarations_and_statements_preserve_distinct_roles_in_a_stream() {
    let graph = GraphName::Iri(iri("urn:populated"));
    let statement: Triple = Triple::new(
        Subject::Iri(iri("urn:s")),
        iri("urn:p"),
        Term::Literal(Literal::string("payload")),
    );
    let quad = Quad::new(statement.clone(), graph.clone());
    // bounded: four items prove an empty graph survives alongside one quad.
    let entries = [
        DatasetItem::declare_graph(GraphName::Iri(iri("urn:empty"))),
        DatasetItem::declare_graph(graph.clone()),
        DatasetItem::from(quad),
        DatasetItem::declare_graph(graph),
    ];
    let graphs: BTreeSet<_> = entries.iter().map(DatasetItem::graph).collect();
    assert_eq!(graphs.len(), 2);
    assert_eq!(entries.iter().filter_map(DatasetItem::triple).count(), 1);
    assert_eq!(entries[2].triple(), Some(&statement));
    let json = serde_json::to_string(&entries).unwrap();
    let decoded: [DatasetItem; 4] = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, entries);
}

/// Spec: RDF 1.1 §4 / RDF 1.2 §4; standard graph names do not include literals
/// or undeclared extensions.
#[test]
fn declarations_keep_checked_graph_name_and_explicit_extension_boundaries() {
    let extended = DatasetItem::<String, u8>::declare_graph(GraphName::Extension(7));
    let json = serde_json::to_string(&extended).unwrap();
    let bytes = postcard::to_allocvec(&extended).unwrap();
    assert_eq!(
        postcard::from_bytes::<DatasetItem<String, u8>>(&bytes).unwrap(),
        extended
    );
    assert!(serde_json::from_str::<DatasetItem>(&json).is_err());
    assert!(postcard::from_bytes::<DatasetItem>(&bytes).is_err());
    for invalid in [
        r#"{"Graph":{"Literal":"not a graph name"}}"#,
        r#"{"Graph":{"BlankNode":{"scope":"urn:scope","label":""}}}"#,
        r#"{"Graph":{"Iri":"urn:g"},"unknown":true}"#,
    ] {
        assert!(serde_json::from_str::<DatasetItem>(invalid).is_err());
    }
}

/// Spec: RDF 1.2 §3.6; wrapping a quad does not reset checked decoding depth.
#[test]
fn statement_items_keep_the_existing_triple_term_depth_boundary() {
    for depth in [
        crate::MAX_TRIPLE_TERM_DEPTH.get(),
        crate::MAX_TRIPLE_TERM_DEPTH.get() + 1,
    ] {
        let mut term = Term::Literal(Literal::string("leaf"));
        for _ in 0..depth {
            term = Term::triple(Triple::new(Subject::Iri(iri("urn:s")), iri("urn:p"), term));
        }
        let item: DatasetItem = Quad::new(
            Triple::new(Subject::Iri(iri("urn:s")), iri("urn:p"), term),
            GraphName::Default,
        )
        .into();
        let json = serde_json::to_string(&item).unwrap();
        let bytes = postcard::to_allocvec(&item).unwrap();
        let valid = depth == crate::MAX_TRIPLE_TERM_DEPTH.get();
        assert_eq!(serde_json::from_str::<DatasetItem>(&json).is_ok(), valid);
        assert_eq!(postcard::from_bytes::<DatasetItem>(&bytes).is_ok(), valid);
        assert_eq!(
            postcard::from_bytes::<DatasetItem<&str>>(&bytes).is_ok(),
            valid
        );
    }
}
