//! RDF Skolem replacement is explicit, scoped and separate from reasoning.

use iri_rfc3987::Iri;

use crate::{
    BlankNodeId,
    DatasetItem,
    GraphName,
    Literal,
    ModelError,
    Quad,
    Skolemizer,
    Subject,
    Term,
    Triple,
};

fn iri(value: &str) -> Iri<String> {
    Iri::parse(value).unwrap().into()
}
fn blank(scope: &str, label: &str) -> BlankNodeId {
    BlankNodeId::try_new(iri(scope), label.to_owned()).unwrap()
}
fn mapper() -> Skolemizer {
    Skolemizer::try_new(iri("https://example.org/.well-known/genid/import-1/")).unwrap()
}

/// Requirement RDF11-SKOLEM-RECOGNITION: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-skolemization> — Recognizable well-known genid IRIs.
/// Requirement RDF12-SKOLEM-RECOGNITION: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-skolemization> — Recognizable well-known genid IRIs.
#[test]
fn checked_namespace_and_serialization_retain_recognizable_genid_iris() {
    let skolem = mapper();
    assert!(
        skolem
            .iri(&blank("urn:scope", "b"))
            .as_str()
            .starts_with("https://example.org/.well-known/genid/import-1/")
    );
    assert_eq!(
        serde_json::from_str::<Skolemizer>(&serde_json::to_string(&skolem).unwrap()).unwrap(),
        skolem
    );
    assert_eq!(
        postcard::from_bytes::<Skolemizer>(&postcard::to_allocvec(&skolem).unwrap()).unwrap(),
        skolem
    );
    for invalid in [
        "https://example.org?/.well-known/genid/run/",
        "https://example.org#/.well-known/genid/run/",
        "urn:scope",
        "https://example.org/.well-known/genid/",
        "https://example.org/.well-known/genid/../",
        "https://example.org/.well-known/genid/run/?q",
        "https://example.org/.well-known/genid/run/#f",
        "https://user@example.org/.well-known/genid/run/",
        "https:///.well-known/genid/run/",
    ] {
        let namespace = iri(invalid);
        assert_eq!(
            Skolemizer::try_new(namespace.clone()),
            Err(ModelError::InvalidSkolemNamespace)
        );
        let json = serde_json::to_string(&namespace).unwrap();
        assert!(serde_json::from_str::<Skolemizer>(&json).is_err());
        assert!(
            postcard::from_bytes::<Skolemizer>(&postcard::to_allocvec(&namespace).unwrap())
                .is_err()
        );
    }
}

/// Spec: RDF 1.1 §3.5 / RDF 1.2 Appendix B. Injectivity is local; global
/// freshness additionally requires a caller-reserved namespace.
#[test]
fn mapping_is_injective_in_scope_and_label_without_a_graph_sized_registry() {
    let skolem = mapper();
    // bounded: six deliberately ambiguous/unicode identifier pairs.
    let nodes = [
        blank("urn:a", "b/c"),
        blank("urn:a/b", "c"),
        blank("urn:a", "%2F"),
        blank("urn:a", "/"),
        blank("urn:a", "é"),
        blank("urn:a", "e\u{301}"),
    ];
    for (i, a) in nodes.iter().enumerate() {
        assert_eq!(skolem.iri(a), skolem.iri(&a.as_ref()));
        for b in &nodes[i + 1..] {
            assert_ne!(skolem.iri(a), skolem.iri(b));
        }
    }
    let other =
        Skolemizer::try_new(iri("https://example.org/.well-known/genid/import-2/")).unwrap();
    assert_ne!(skolem.iri(&nodes[0]), other.iri(&nodes[0]));
}

/// Requirement RDF11-SKOLEM-OPTION: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-skolemization> — Explicit optional blank-node replacement.
/// Requirement RDF12-SKOLEM-OPTION: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-skolemization> — Explicit optional blank-node replacement.
#[test]
fn replacement_is_consistent_across_nested_terms_graph_names_and_declarations() {
    let skolem = mapper();
    let b = blank("urn:scope", "same");
    let expected = skolem.iri(&b);
    let literal = Literal::typed("005", iri("http://www.w3.org/2001/XMLSchema#integer")).unwrap();
    let inner = Triple::new(
        Subject::BlankNode(b.clone()),
        iri("urn:p"),
        Term::Literal(literal.clone()),
    );
    let outer = Triple::new(
        Subject::BlankNode(b.clone()),
        iri("urn:p"),
        Term::triple(inner),
    );
    let result = skolem
        .quad(Quad::new(outer, GraphName::BlankNode(b.clone())))
        .unwrap();
    assert_eq!(result.graph(), &GraphName::Iri(expected.clone()));
    assert_eq!(result.triple().subject(), &Subject::Iri(expected.clone()));
    assert!(result.triple().is_ground().unwrap());
    assert!(result.triple().contains(&Term::Literal(literal)).unwrap());
    let declaration = skolem
        .dataset_item(DatasetItem::declare_graph(GraphName::BlankNode(b)))
        .unwrap();
    assert_eq!(
        declaration,
        DatasetItem::declare_graph(GraphName::Iri(expected))
    );
    let plain = Term::Iri(iri("urn:unchanged"));
    assert_eq!(skolem.term(plain.clone()).unwrap(), plain);
    assert_eq!(skolem.graph_name(GraphName::Default), GraphName::Default);
}

/// Spec: RDF 1.2 §3.6; replacement retains the existing depth boundary.
#[test]
fn replacement_checks_full_depth_before_recursing() {
    let mut value = Term::BlankNode(blank("urn:scope", "b"));
    for _ in 0..crate::MAX_TRIPLE_TERM_DEPTH.get() {
        value = Term::triple(Triple::new(Subject::Iri(iri("urn:s")), iri("urn:p"), value));
    }
    assert!(mapper().term(value.clone()).unwrap().is_ground().unwrap());
    value = Term::triple(Triple::new(Subject::Iri(iri("urn:s")), iri("urn:p"), value));
    assert!(matches!(
        mapper().term(value),
        Err(ModelError::NestingTooDeep { .. })
    ));
}
