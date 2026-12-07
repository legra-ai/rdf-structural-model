//! Identity invariants are shared independently of a backend.

use iri_rfc3987::Iri;

use crate::{
    BaseDirection,
    BlankNodeId,
    LanguageTag,
    Literal,
    Term,
};

fn iri(value: &str) -> Iri<String> {
    Iri::parse(value).unwrap().into()
}

/// Spec: RDF 1.2 Concepts §3.4 Literals.
/// Requirement RDF11-LITERAL-LEXICAL-EQ: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal> — Literal identity includes exact lexical form.
/// Requirement RDF12-LITERAL-LEXICAL-EQ: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Graph-Literal> — Literal identity includes exact lexical form.
#[test]
fn literal_identity_preserves_lexical_form() {
    let datatype = iri("http://www.w3.org/2001/XMLSchema#integer");
    assert_ne!(
        Literal::typed("005", datatype.clone()).unwrap(),
        Literal::typed("5", datatype).unwrap()
    );
}

/// Spec: RDF 1.2 Concepts §3.4 Literals.
/// Requirement RDF12-DIRECTION-EQUALITY: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Graph-Literal> — Literal identity distinguishes opposite base directions.
/// Requirement RDF12-LANG-CASE: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Graph-Literal> — Language tag equality ignores ASCII case.
/// Requirement RDF11-LANG-CASE: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal> — Language identity uses the selected lowercase normalization.
#[test]
fn language_identity_is_case_insensitive_and_direction_sensitive() {
    let upper = Literal::language_tagged("text", LanguageTag::try_new("EN-us".to_owned()).unwrap());
    let lower = Literal::language_tagged("text", LanguageTag::try_new("en-US".to_owned()).unwrap());
    assert_eq!(upper, lower);
    assert_ne!(
        Literal::directional(
            "text",
            LanguageTag::try_new("en".to_owned()).unwrap(),
            BaseDirection::Ltr
        ),
        Literal::directional(
            "text",
            LanguageTag::try_new("en".to_owned()).unwrap(),
            BaseDirection::Rtl
        ),
    );
}

/// Spec: RDF 1.2 Concepts §3.5 Blank Nodes.
/// Requirement RDF11-BLANK-IDENTITY: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-blank-nodes> — Blank-node sameness is preserved within the assigned domain.
/// Requirement RDF12-BLANK-IDENTITY: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-blank-nodes> — Blank-node sameness is preserved within the assigned domain.
#[test]
fn blank_node_labels_are_scoped() {
    let a = BlankNodeId::try_new(iri("urn:source:a"), "b0".to_owned()).unwrap();
    let b = BlankNodeId::try_new(iri("urn:source:b"), "b0".to_owned()).unwrap();
    assert_ne!(a, b);
    assert!(BlankNodeId::try_new(iri("urn:source:a"), String::new()).is_err());
    let _: Term = Term::BlankNode(a);
}

/// Spec: RDF 1.2 Concepts §3.4 Literals.
/// Requirement RDF11-LANG-WELLFORMED: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal> — Language tags are nonempty and BCP47 well-formed.
/// Requirement RDF12-LANG-WELLFORMED: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Graph-Literal> — Language tags are nonempty and BCP47 well-formed.
#[test]
fn well_formed_language_tags_include_private_use_and_grandfathered_forms() {
    for tag in [
        "en",
        "zh-Hant-TW",
        "x-private",
        "i-klingon",
        "en-a-abc-x-private",
    ] {
        assert!(LanguageTag::try_new(tag.to_owned()).is_ok(), "{tag}");
    }
    for tag in [
        "",
        "e",
        "en_uk",
        "en--uk",
        "en-123456789",
        "de-1901-1901",
        "en-a-abc-a-def",
    ] {
        assert!(LanguageTag::try_new(tag.to_owned()).is_err(), "{tag}");
    }
}
