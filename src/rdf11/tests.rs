//! RDF 1.1 boundaries coexist with RDF 1.2 invariants.
use std::collections::hash_map::DefaultHasher;
use std::hash::{
    Hash,
    Hasher,
};

use iri_rfc3987::Iri;

use crate::{
    BaseDirection,
    GraphName,
    LanguageTag,
    Literal,
    LiteralFacets,
    LiteralMetadata,
    RDF_DIR_LANG_STRING,
    RDF_LANG_STRING,
    Rdf11DatasetItem,
    Rdf11Literal,
    Rdf11Quad,
    Rdf11Term,
    Rdf11TermView,
    Rdf11Triple,
    Subject,
};

/// Requirement RDF11-LANG-PAIRING: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal>
/// Requirement RDF12-LANG-PAIRING: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Graph-Literal>
#[test]
fn rdf11_accepts_facet_free_directional_datatype_without_weakening_rdf12() {
    let datatype: Iri<String> = Iri::parse(RDF_DIR_LANG_STRING).unwrap().into();
    let value = Rdf11Literal::typed("exact", datatype.clone()).unwrap();
    assert_eq!(value.lexical(), "exact");
    assert!(Literal::typed("exact", datatype).is_err());
    assert!(Literal::try_from(value).is_err());
}

#[test]
fn checked_pairing_and_cross_revision_conversions_preserve_common_values() {
    let tag = LanguageTag::try_new("EN".to_owned()).unwrap();
    let language = Rdf11Literal::language_tagged("text", tag.clone());
    let current = Literal::try_from(language.clone()).unwrap();
    assert_eq!(Rdf11Literal::try_from(current).unwrap(), language);
    assert!(
        Rdf11Literal::try_from(Literal::directional("x", tag.clone(), BaseDirection::Ltr)).is_err()
    );
    let iri = |s| Iri::parse(s).unwrap().into();
    assert!(Rdf11Literal::typed("x", iri(RDF_LANG_STRING)).is_err());
    for datatype in ["urn:unknown", RDF_DIR_LANG_STRING] {
        assert!(
            Rdf11Literal::try_new(
                "x".to_owned(),
                LiteralMetadata::new(iri(datatype), LiteralFacets::Language(tag.clone()))
            )
            .is_err()
        );
    }
    assert!(
        Rdf11Literal::typed(
            "not-an-integer",
            iri("http://www.w3.org/2001/XMLSchema#integer")
        )
        .is_ok()
    );
}

#[test]
fn owned_borrowed_and_binary_transport_recheck_revision_boundaries() {
    let iri = Iri::parse(RDF_DIR_LANG_STRING).unwrap().into();
    let value = Rdf11Literal::typed("exact lexical", iri).unwrap();
    let json = serde_json::to_string(&value).unwrap();
    let borrowed: Rdf11Literal<&str> = serde_json::from_str(&json).unwrap();
    assert_eq!(borrowed, value.as_ref());
    assert!(serde_json::from_str::<Literal>(&json).is_err());
    let bytes = postcard::to_allocvec(&value).unwrap();
    assert_eq!(postcard::from_bytes::<Rdf11Literal>(&bytes).unwrap(), value);
    assert!(postcard::from_bytes::<Literal>(&bytes).is_err());
    let directional = Literal::directional(
        "x",
        LanguageTag::try_new("en".to_owned()).unwrap(),
        BaseDirection::Rtl,
    );
    assert!(
        serde_json::from_str::<Rdf11Literal>(&serde_json::to_string(&directional).unwrap())
            .is_err()
    );
    assert!(
        postcard::from_bytes::<Rdf11Literal>(&postcard::to_allocvec(&directional).unwrap())
            .is_err()
    );
    let unknown = json.replacen('{', "{\"unknown\":true,", 1);
    assert!(serde_json::from_str::<Rdf11Literal>(&unknown).is_err());
}

/// Requirement RDF11-GRAPH-NAME: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset>
/// Requirement RDF11-EMPTY-GRAPH-DECLARATION: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset>
#[test]
fn triple_objects_empty_graphs_and_borrowed_views_preserve_standard_values() {
    let iri = |s| Iri::parse(s).unwrap().into();
    let literal = Rdf11Literal::typed("object", iri(RDF_DIR_LANG_STRING)).unwrap();
    let term = Rdf11Term::Literal(literal);
    let measured = allocation_counter::measure(|| {
        let Rdf11TermView::Literal(view) = term.view() else {
            panic!("literal view")
        };
        let Rdf11Term::Literal(original) = &term else {
            panic!("literal term")
        };
        assert_eq!(view.lexical().as_ptr(), original.lexical().as_ptr());
        std::hint::black_box(term.as_ref());
    });
    assert_eq!(measured.count_total, 0);
    let triple = Rdf11Triple::new(Subject::Iri(iri("urn:s")), iri("urn:p"), term);
    let quad = Rdf11Quad::new(triple, GraphName::Iri(iri("urn:g")));
    let item = Rdf11DatasetItem::from(quad);
    let json = serde_json::to_string(&item).unwrap();
    let borrowed: Rdf11DatasetItem<&str> = serde_json::from_str(&json).unwrap();
    assert_eq!(borrowed, item.as_ref());
    assert_eq!(
        postcard::from_bytes::<Rdf11DatasetItem>(&postcard::to_allocvec(&item).unwrap()).unwrap(),
        item
    );
    for graph in [GraphName::Default, GraphName::Iri(iri("urn:empty"))] {
        let declaration = Rdf11DatasetItem::declare_graph(graph);
        assert!(declaration.triple().is_none());
        assert_eq!(
            serde_json::from_str::<Rdf11DatasetItem>(&serde_json::to_string(&declaration).unwrap())
                .unwrap(),
            declaration
        );
    }
    assert!(serde_json::from_str::<Rdf11Term>("{\"Triple\":{}}").is_err());
    assert!(serde_json::from_str::<Rdf11Term>("{\"Extension\":{}}").is_err());
}

/// Requirement RDF11-BLANK-IDENTITY: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-blank-nodes>
/// Requirement RDF11-BLANK-SHARING: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset>
#[test]
fn scoped_blanks_shared_across_graph_and_object_keep_exact_identity() {
    let scope: Iri<String> = Iri::parse("urn:document").unwrap().into();
    let blank = crate::BlankNodeId::try_new(scope, "shared".to_owned()).unwrap();
    let triple = Rdf11Triple::new(
        Subject::BlankNode(blank.clone()),
        Iri::parse("urn:p").unwrap().into(),
        Rdf11Term::BlankNode(blank.clone()),
    );
    let quad = Rdf11Quad::new(triple, GraphName::BlankNode(blank));
    let bytes = postcard::to_allocvec(&quad).unwrap();
    let decoded: Rdf11Quad = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(decoded, quad);
    let (triple, graph) = decoded.into_parts();
    let (subject, _, object) = triple.into_parts();
    let (Subject::BlankNode(subject), GraphName::BlankNode(graph), Rdf11Term::BlankNode(object)) =
        (subject, graph, object)
    else {
        panic!("blank positions")
    };
    assert_eq!(subject, graph);
    assert_eq!(subject, object);
    let measured = allocation_counter::measure(|| {
        std::hint::black_box(quad.as_ref());
    });
    assert_eq!(measured.count_total, 0);
}

/// Requirement RDF11-LANG-PAIRING: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal>
#[test]
fn direct_rdf11_constructor_rejects_every_directional_metadata_pairing() {
    for datatype in [RDF_LANG_STRING, RDF_DIR_LANG_STRING, "urn:unknown"] {
        for direction in [BaseDirection::Ltr, BaseDirection::Rtl] {
            let metadata = LiteralMetadata::new(
                Iri::parse(datatype).unwrap().into(),
                LiteralFacets::Directional {
                    language: LanguageTag::try_new("en".to_owned()).unwrap(),
                    direction,
                },
            );
            assert_eq!(
                Rdf11Literal::try_new("x".to_owned(), metadata),
                Err(crate::ModelError::InconsistentLiteralFacets)
            );
        }
    }
}

/// Requirement RDF11-LANG-CASE: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal>
/// Requirement RDF11-LITERAL-LANG-EQ: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal>
/// Requirement RDF11-LITERAL-LEXICAL-EQ: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal>
/// Requirement RDF11-LITERAL-DATATYPE-EQ: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal>
#[test]
fn composed_language_literals_normalize_identity_and_preserve_transport_spelling() {
    let upper =
        Rdf11Literal::language_tagged("chat", LanguageTag::try_new("EN".to_owned()).unwrap());
    let lower =
        Rdf11Literal::language_tagged("chat", LanguageTag::try_new("en".to_owned()).unwrap());
    assert_eq!(upper, lower);
    let mut upper_hash = DefaultHasher::new();
    let mut lower_hash = DefaultHasher::new();
    upper.hash(&mut upper_hash);
    lower.hash(&mut lower_hash);
    assert_eq!(upper_hash.finish(), lower_hash.finish());
    assert_ne!(
        upper,
        Rdf11Literal::language_tagged("Chat", LanguageTag::try_new("en".to_owned()).unwrap())
    );
    assert_ne!(
        upper,
        Rdf11Literal::language_tagged("chat", LanguageTag::try_new("fr".to_owned()).unwrap())
    );
    let lexical = "chat";
    assert_ne!(
        Rdf11Literal::typed(lexical, Iri::parse("urn:a").unwrap().into()).unwrap(),
        Rdf11Literal::typed(lexical, Iri::parse("urn:b").unwrap().into()).unwrap()
    );
    for value in [upper, lower] {
        let json = serde_json::to_string(&value).unwrap();
        let json_borrowed: Rdf11Literal<&str> = serde_json::from_str(&json).unwrap();
        let bytes = postcard::to_allocvec(&value).unwrap();
        let binary_borrowed: Rdf11Literal<&str> = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(json_borrowed, value.as_ref());
        assert_eq!(binary_borrowed, value.as_ref());
        let LiteralFacets::Language(original) = value.metadata().facets() else {
            panic!("language")
        };
        for decoded in [&json_borrowed, &binary_borrowed] {
            let LiteralFacets::Language(tag) = decoded.metadata().facets() else {
                panic!("language")
            };
            assert_eq!(tag.as_str(), original.as_str());
        }
    }
}

/// Requirement RDF11-LANG-PAIRING: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal>
/// Requirement RDF11-GRAPH-NAME: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset>
/// Requirement RDF11-EMPTY-GRAPH-DECLARATION: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset>
#[test]
fn exceptional_literals_and_composed_statements_decode_borrowed_postcard() {
    let literal =
        Rdf11Literal::typed("exact", Iri::parse(RDF_DIR_LANG_STRING).unwrap().into()).unwrap();
    let bytes = postcard::to_allocvec(&literal).unwrap();
    assert_eq!(
        postcard::from_bytes::<Rdf11Literal<&str>>(&bytes).unwrap(),
        literal.as_ref()
    );
    let term = Rdf11Term::Literal(literal);
    let bytes = postcard::to_allocvec(&term).unwrap();
    assert_eq!(
        postcard::from_bytes::<Rdf11Term<&str>>(&bytes).unwrap(),
        term.as_ref()
    );
    let triple = Rdf11Triple::new(
        Subject::Iri(Iri::parse("urn:s").unwrap().into()),
        Iri::parse("urn:p").unwrap().into(),
        term,
    );
    let quad = Rdf11Quad::new(triple, GraphName::Iri(Iri::parse("urn:g").unwrap().into()));
    let bytes = postcard::to_allocvec(&quad).unwrap();
    assert_eq!(
        postcard::from_bytes::<Rdf11Quad<&str>>(&bytes).unwrap(),
        quad.as_ref()
    );
    let item = Rdf11DatasetItem::from(quad);
    let bytes = postcard::to_allocvec(&item).unwrap();
    assert_eq!(
        postcard::from_bytes::<Rdf11DatasetItem<&str>>(&bytes).unwrap(),
        item.as_ref()
    );
    let empty =
        Rdf11DatasetItem::declare_graph(GraphName::Iri(Iri::parse("urn:empty").unwrap().into()));
    let bytes = postcard::to_allocvec(&empty).unwrap();
    let decoded: Rdf11DatasetItem<&str> = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(decoded, empty.as_ref());
    assert!(decoded.triple().is_none());
}
