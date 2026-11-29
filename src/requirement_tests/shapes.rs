//! Direct assertions for the abstract model's distinct components.

use iri_rfc3987::Iri;

use crate::{
    BlankNodeId,
    GeneralizedGraphName,
    GeneralizedTerm,
    GeneralizedTriple,
    GraphName,
    LanguageTag,
    Literal,
    ModelError,
    Quad,
    Subject,
    Term,
    Triple,
};

fn iri(text: &str) -> Iri<String> {
    Iri::parse(text).unwrap().into()
}

fn blank(text: &str) -> BlankNodeId {
    BlankNodeId::try_new(iri("urn:scope"), text.to_owned()).unwrap()
}

fn triple(subject: Subject, predicate: &str, object: Term) -> Triple {
    Triple::new(subject, iri(predicate), object)
}

/// Spec: RDF 1.1 §3.1 / RDF 1.2 §3.1, each component's allowed domain.
/// Requirement RDF11-SUBJECT: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-triples> — Subject domain: IRI or blank node.
/// Requirement RDF12-SUBJECT: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-triples> — Subject domain: IRI or blank node.
/// Requirement RDF11-PREDICATE: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-triples> — Predicate domain: IRI only.
/// Requirement RDF12-PREDICATE: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-triples> — Predicate domain: IRI only.
/// Requirement RDF11-BASIC-OBJECT: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-triples> — Basic object domain: IRI, blank node or literal.
/// Requirement RDF12-BASIC-OBJECT: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-triples> — Basic object domain: IRI, blank node or literal.
#[test]
fn triples_accept_all_basic_position_combinations_and_reject_non_iri_predicates() {
    // bounded: two subject kinds by three basic object kinds.
    for subject in [Subject::Iri(iri("urn:s")), Subject::BlankNode(blank("b"))] {
        for object in [
            Term::Iri(iri("urn:o")),
            Term::BlankNode(blank("b")),
            Term::Literal(Literal::string("v")),
        ] {
            let value = triple(subject.clone(), "urn:p", object.clone());
            assert_eq!(value.subject(), &subject);
            assert_eq!(value.predicate().as_str(), "urn:p");
            assert_eq!(value.object(), &object);
        }
    }
    for predicate in [
        GeneralizedTerm::<String>::BlankNode(blank("p")),
        GeneralizedTerm::Literal(Literal::string("p")),
    ] {
        let value = GeneralizedTriple::new(
            GeneralizedTerm::Iri(iri("urn:s")),
            predicate,
            GeneralizedTerm::Iri(iri("urn:o")),
        );
        assert_eq!(Triple::try_from(value), Err(ModelError::InvalidPredicate));
    }
}

/// Spec: RDF 1.2 §3.1, triple equality requires equality of all three
/// components.
/// Requirement RDF12-TRIPLE-EQUALITY: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-triples> — Triple equality depends on subject, predicate and object independently.
/// Requirement RDF12-TERM-EQUALITY: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-terms> — Term equality respects kind and corresponding component equality.
/// Requirement RDF12-TRIPLE-TERM-EQUALITY: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-triple-terms> — Triple-term equality is structural triple equality.
#[test]
fn triple_equality_changes_with_each_component_independently() {
    let original = triple(Subject::Iri(iri("urn:s")), "urn:p", Term::Iri(iri("urn:o")));
    assert_eq!(original, original.clone());
    for changed in [
        triple(
            Subject::Iri(iri("urn:other")),
            "urn:p",
            Term::Iri(iri("urn:o")),
        ),
        triple(
            Subject::Iri(iri("urn:s")),
            "urn:other",
            Term::Iri(iri("urn:o")),
        ),
        triple(
            Subject::Iri(iri("urn:s")),
            "urn:p",
            Term::Iri(iri("urn:other")),
        ),
    ] {
        assert_ne!(original, changed);
    }
    assert_ne!(Term::triple(original.clone()), Term::Iri(iri("urn:o")));
    assert_eq!(Term::triple(original.clone()), Term::triple(original));
}

/// Spec: RDF 1.1 §3.1 / RDF 1.2 §3.2, term kinds are disjoint.
/// Requirement RDF11-DISTINCT-KINDS: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-triples> — IRI, literal and blank-node kinds remain distinguishable.
/// Requirement RDF12-DISTINCT-KINDS: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-terms> — IRI, literal and blank-node kinds remain distinguishable.
/// Requirement RDF11-BLANK-DISJOINT: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-blank-nodes> — Blank-node identity is distinct from IRI/literal identity.
/// Requirement RDF12-BLANK-DISJOINT: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-blank-nodes> — Blank-node identity is distinct from IRI/literal identity.
/// Requirement RDF12-TERM-EQUALITY: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-terms> — Term equality respects kind and corresponding component equality.
#[test]
fn identical_text_does_not_collapse_distinct_term_kinds() {
    let text = "urn:identical";
    let terms: [Term; 3] = [
        Term::Iri(iri(text)),
        Term::BlankNode(blank(text)),
        Term::Literal(Literal::string(text)),
    ];
    for (index, term) in terms.iter().enumerate() {
        assert_eq!(term, &term.clone());
        for other in &terms[index + 1..] {
            assert_ne!(term, other);
        }
    }
}

/// Spec: RDF 1.1 §3.2 / RDF 1.2 §3.3, IRI syntax and optional fragment.
/// Requirement RDF11-IRI-SYNTAX: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs> — IRI syntax excludes relative references.
/// Requirement RDF12-IRI-SYNTAX: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs> — IRI syntax excludes relative references.
/// Requirement RDF11-IRI-FRAGMENT: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs> — An IRI can contain a fragment identifier.
/// Requirement RDF12-IRI-FRAGMENT: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs> — An IRI can contain a fragment identifier.
#[test]
fn iri_admission_rejects_relative_references_and_keeps_unicode_and_fragments() {
    for text in [
        "relative",
        "../relative",
        "#fragment",
        "",
        "http://example.org/a b",
    ] {
        assert!(Iri::parse(text).is_err(), "{text}");
        let json = serde_json::to_string(text).unwrap();
        assert!(serde_json::from_str::<Iri<String>>(&json).is_err());
        let bytes = postcard::to_allocvec(text).unwrap();
        assert!(postcard::from_bytes::<Iri<&str>>(&bytes).is_err());
    }
    for text in ["https://example.org/é#part", "urn:example:a#part"] {
        let value: Term = Term::Iri(iri(text));
        let bytes = postcard::to_allocvec(&value).unwrap();
        assert_eq!(postcard::from_bytes::<Term>(&bytes).unwrap(), value);
        let Term::Iri(decoded) = value else {
            panic!("IRI")
        };
        assert_eq!(decoded.as_str(), text);
    }
}

/// Spec: RDF 1.2 §2.2 and §3.4, scalar strings and exact case-sensitive lexical
/// identity.
/// Requirement RDF12-SCALAR-STRINGS: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#rdf-strings> — RDF strings include empty scalar sequences and exclude surrogates.
/// Requirement RDF12-STRING-EQUALITY: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#rdf-strings> — String identity preserves code-point sequence and case.
#[test]
fn lexical_identity_preserves_scalar_sequence_without_normalization() {
    for (first, second) in [("é", "e\u{301}"), ("Text", "text"), ("\0", "")] {
        assert_ne!(Literal::string(first), Literal::string(second));
    }
    for raw in [
        r#"{"lexical":"\uD800","metadata":{"datatype":"urn:type","facets":"None"}}"#,
        r#"{"lexical":"\uDFFF","metadata":{"datatype":"urn:type","facets":"None"}}"#,
    ] {
        assert!(serde_json::from_str::<Literal>(raw).is_err());
    }
    assert_eq!(Literal::string("").lexical(), "");
}

/// Spec: RDF 1.1 §3.3 / RDF 1.2 §3.4, lexical, datatype, language components.
/// Requirement RDF11-LITERAL-LEXICAL-EQ: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal> — Literal identity includes exact lexical form.
/// Requirement RDF12-LITERAL-LEXICAL-EQ: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Graph-Literal> — Literal identity includes exact lexical form.
/// Requirement RDF11-LITERAL-DATATYPE-EQ: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal> — Literal identity includes the datatype IRI.
/// Requirement RDF12-LITERAL-DATATYPE-EQ: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Graph-Literal> — Literal identity includes the datatype IRI.
/// Requirement RDF11-LITERAL-LANG-EQ: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal> — Literal identity distinguishes different language tags and absent language.
/// Requirement RDF12-LITERAL-LANG-EQ: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Graph-Literal> — Literal identity distinguishes different language tags and absent language.
#[test]
fn each_literal_identity_component_is_observable() {
    let datatype = iri("urn:a");
    let original = Literal::typed("same", datatype.clone()).unwrap();
    assert_ne!(original, Literal::typed("other", datatype).unwrap());
    assert_ne!(original, Literal::typed("same", iri("urn:b")).unwrap());
    let language =
        |tag: &str| Literal::language_tagged("same", LanguageTag::try_new(tag.to_owned()).unwrap());
    assert_ne!(language("en"), language("fr"));
    assert_ne!(original, language("en"));
}

/// Spec: RDF 1.1 §3.4 / RDF 1.2 §3.5, implementation identifiers need no RDF
/// syntax spelling.
/// Requirement RDF11-BLANK-IDENTIFIER: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-blank-nodes> — Implementation identifiers need not be concrete-syntax tokens.
/// Requirement RDF12-BLANK-IDENTIFIER: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-blank-nodes> — Implementation identifiers need not be concrete-syntax tokens.
#[test]
fn blank_node_identifiers_do_not_inherit_turtle_token_rules() {
    for identifier in ["not a Turtle label", "\0", "é/名", "urn:iri-looking-label"] {
        let value = blank(identifier);
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(serde_json::from_str::<BlankNodeId>(&json).unwrap(), value);
        assert_eq!(value.label(), identifier);
    }
}

/// Spec: RDF 1.1 §4 / RDF 1.2 §4, graph names and shared blank-node identity.
/// Requirement RDF11-GRAPH-NAME: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset> — Graph-name domain: IRI or blank node; default graph is unnamed.
/// Requirement RDF12-GRAPH-NAME: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset> — Graph-name domain: IRI or blank node; default graph is unnamed.
/// Requirement RDF11-BLANK-SHARING: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-dataset> — Blank-node identity can be shared between graph positions.
/// Requirement RDF12-BLANK-SHARING: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-dataset> — Blank-node identity can be shared between graph positions.
#[test]
fn graph_positions_keep_shared_blank_nodes_and_reject_literal_names() {
    let node = blank("shared");
    let statement = triple(
        Subject::BlankNode(node.clone()),
        "urn:p",
        Term::BlankNode(node.clone()),
    );
    let value = Quad::new(statement, GraphName::BlankNode(node.clone()));
    let bytes = postcard::to_allocvec(&value).unwrap();
    let restored: Quad = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(
        restored.triple().subject(),
        &Subject::BlankNode(node.clone())
    );
    assert_eq!(restored.triple().object(), &Term::BlankNode(node.clone()));
    assert_eq!(restored.graph(), &GraphName::BlankNode(node));
    assert_eq!(
        GraphName::<String>::try_from(GeneralizedGraphName::Term(GeneralizedTerm::Literal(
            Literal::string("graph")
        ))),
        Err(ModelError::InvalidGraphName)
    );
    assert_ne!(
        GraphName::<String>::Default,
        GraphName::Iri(iri("urn:default"))
    );
}
