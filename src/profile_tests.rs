//! Structural cases grouped by RDF profile, without a profile-validator API.

use iri_rfc3987::Iri;
use serde::Serialize;

use crate::{
    BaseDirection,
    BlankNodeId,
    GraphName,
    LanguageTag,
    Literal,
    LiteralFacets,
    LiteralMetadata,
    ModelError,
    Quad,
    RDF_DIR_LANG_STRING,
    Rdf11Literal,
    Subject,
    Term,
    Triple,
    XSD_STRING,
};

fn iri(text: &str) -> Iri<String> {
    Iri::parse(text).unwrap().into()
}

fn graphs() -> [GraphName; 3] {
    [
        GraphName::Default,
        GraphName::Iri(iri("urn:graph")),
        GraphName::BlankNode(BlankNodeId::try_new(iri("urn:import"), "graph".to_owned()).unwrap()),
    ]
}

fn quad(object: Term, graph: GraphName) -> Quad {
    Quad::new(
        Triple::new(
            Subject::Iri(iri("urn:subject")),
            iri("urn:predicate"),
            object,
        ),
        graph,
    )
}

fn assert_round_trip(value: &Quad) {
    let json = serde_json::to_string(value).unwrap();
    assert_eq!(serde_json::from_str::<Quad>(&json).unwrap(), *value);
    let bytes = postcard::to_allocvec(value).unwrap();
    assert_eq!(postcard::from_bytes::<Quad>(&bytes).unwrap(), *value);
    let borrowed: Quad<&str> = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(serde_json::to_string(&borrowed).unwrap(), json);
    assert_eq!(serde_json::to_string(&value.as_ref()).unwrap(), json);
}

/// Spec: RDF 1.1 Concepts §3.3; RDF 1.2 Concepts §3.4.
/// Requirement RDF11-SIMPLE-STRING: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal> — Simple string representation agrees with explicit xsd:string.
/// Requirement RDF12-SIMPLE-STRING: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#representation-of-literals> — Simple string representation agrees with explicit xsd:string.
#[test]
fn rdf11_simple_string_and_explicit_xsd_string_are_the_same_term() {
    let simple = Literal::string("unchanged\ntext");
    let typed = Literal::typed("unchanged\ntext", iri(XSD_STRING)).unwrap();
    assert_eq!(simple, typed);
    assert_eq!(simple.metadata().facets(), &LiteralFacets::None);
    assert_eq!(
        postcard::to_allocvec(&simple).unwrap(),
        postcard::to_allocvec(&typed).unwrap()
    );
    for graph in graphs() {
        assert_round_trip(&quad(Term::Literal(simple.clone()), graph));
    }
}

#[derive(Serialize)]
struct LiteralInput {
    lexical: String,
    metadata: LiteralMetadata,
}

/// Spec: RDF 1.1 Concepts §3.3; RDF 1.2 Concepts §3.4.
/// Explicit RDF families retain their respective datatype and facet contracts.
/// Requirement RDF11-RESERVED-DATATYPE: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal> — Historical facet-free use of an IRI now reserved by RDF 1.2.
#[test]
fn rdf11_accepts_facet_free_datatype_while_rdf12_requires_direction_facets() {
    let historical = Rdf11Literal::typed("legacy value", iri(RDF_DIR_LANG_STRING)).unwrap();
    assert_eq!(historical.lexical(), "legacy value");
    assert_eq!(
        historical.metadata().datatype().as_str(),
        RDF_DIR_LANG_STRING
    );
    assert_eq!(historical.metadata().facets(), &LiteralFacets::None);
    let json = serde_json::to_string(&historical).unwrap();
    let bytes = postcard::to_allocvec(&historical).unwrap();
    assert_eq!(
        serde_json::from_str::<Rdf11Literal>(&json).unwrap(),
        historical
    );
    assert_eq!(
        postcard::from_bytes::<Rdf11Literal>(&bytes).unwrap(),
        historical
    );
    let metadata = LiteralMetadata::new(iri(RDF_DIR_LANG_STRING), LiteralFacets::None);
    assert_eq!(
        metadata.validate_standard(),
        Err(ModelError::InconsistentLiteralFacets)
    );
    assert_eq!(
        Literal::typed("legacy value", iri(RDF_DIR_LANG_STRING)),
        Err(ModelError::InconsistentLiteralFacets)
    );
    let input = LiteralInput {
        lexical: "legacy value".to_owned(),
        metadata,
    };
    let json = serde_json::to_string(&input).unwrap();
    let bytes = postcard::to_allocvec(&input).unwrap();
    assert!(serde_json::from_str::<Literal>(&json).is_err());
    assert!(serde_json::from_str::<Literal<&str>>(&json).is_err());
    assert!(postcard::from_bytes::<Literal>(&bytes).is_err());
    assert!(postcard::from_bytes::<Literal<&str>>(&bytes).is_err());
}

/// Spec: RDF 1.1 Concepts §§3.3, 5; RDF 1.2 Concepts §§3.4, 5, Appendix A.
/// Requirement RDF11-DATATYPE-IRI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal> — A literal retains its datatype IRI.
/// Requirement RDF12-DATATYPE-IRI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Graph-Literal> — A literal retains its datatype IRI.
/// Requirement RDF11-ILL-TYPED-ACCEPT: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal> — Ill-typed lexical forms remain structural literals.
/// Requirement RDF12-ILL-TYPED-ACCEPT: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#literal-value> — Ill-typed lexical forms remain structural literals.
/// Requirement RDF11-UNKNOWN-DATATYPE: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#datatype-iris> — Unknown datatype payloads are retained without evaluation.
/// Requirement RDF12-UNKNOWN-DATATYPE: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#datatype-iris> — Unknown datatype payloads are retained without evaluation.
#[test]
fn datatype_payloads_remain_opaque_in_each_standard_graph_position() {
    // bounded: five fixed datatype fixtures, each in three graph positions.
    for (datatype, lexical) in [
        ("http://www.w3.org/2001/XMLSchema#integer", "not-an-integer"),
        (
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#HTML",
            "<b>text</b>",
        ),
        (
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#XMLLiteral",
            "<x>text</x>",
        ),
        (
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#JSON",
            "{not: valid}",
        ),
        ("urn:application:unknown-datatype", "exact\0bytes"),
    ] {
        let literal = Literal::typed(lexical, iri(datatype)).unwrap();
        assert_eq!(literal.lexical(), lexical);
        assert_eq!(literal.metadata().datatype().as_str(), datatype);
        for graph in graphs() {
            assert_round_trip(&quad(Term::Literal(literal.clone()), graph));
        }
    }
}

/// Spec: RDF 1.2 Concepts §§2, 3.4, 4.3: basic includes directional literals.
/// Requirement RDF12-DIRECTION-VALUES: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Graph-Literal> — Both ltr and rtl are represented distinctly.
#[test]
fn rdf12_basic_directional_values_preserve_spelling_and_both_directions() {
    for direction in [BaseDirection::Ltr, BaseDirection::Rtl] {
        let literal = Literal::directional(
            "exact\ntext",
            LanguageTag::try_new("EN-us".to_owned()).unwrap(),
            direction,
        );
        assert_eq!(literal.metadata().datatype().as_str(), RDF_DIR_LANG_STRING);
        assert_eq!(literal.metadata().validate_standard(), Ok(()));
        let LiteralFacets::Directional {
            language,
            direction: actual,
        } = literal.metadata().facets()
        else {
            panic!("directional facets required");
        };
        assert_eq!(language.as_str(), "EN-us");
        assert_eq!(*actual, direction);
        for graph in graphs() {
            assert_round_trip(&quad(Term::Literal(literal.clone()), graph));
        }
    }
}

/// Spec: RDF 1.2 Concepts §§2, 3.1, 3.6: full adds object-position triples.
/// Requirement RDF12-TRIPLE-OBJECT: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-triples> — Full RDF 1.2 admits recursively nested object-position triples.
#[test]
fn rdf12_full_nested_objects_do_not_become_standard_subjects() {
    let leaf = Triple::new(
        Subject::Iri(iri("urn:inner-subject")),
        iri("urn:inner-predicate"),
        Term::Literal(Literal::string("leaf")),
    );
    let nested = Term::triple(Triple::new(
        Subject::Iri(iri("urn:middle-subject")),
        iri("urn:middle-predicate"),
        Term::triple(leaf),
    ));
    assert_eq!(
        Subject::try_from(nested.clone()),
        Err(ModelError::InvalidSubject)
    );
    for graph in graphs() {
        assert_round_trip(&quad(nested.clone(), graph));
    }
}
