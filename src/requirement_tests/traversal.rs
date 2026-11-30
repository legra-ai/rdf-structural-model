//! Structural occurrence and groundness requirements, including resource
//! errors.

use iri_rfc3987::Iri;

use crate::{
    BlankNodeId,
    Literal,
    MAX_TRIPLE_TERM_DEPTH,
    ModelError,
    NestingDepth,
    Subject,
    Term,
    TermRef,
    Triple,
};

fn iri(text: &str) -> Iri<String> {
    Iri::parse(text).unwrap().into()
}

fn blank(label: &str) -> BlankNodeId {
    BlankNodeId::try_new(iri("urn:scope"), label.to_owned()).unwrap()
}

fn triple(object: Term) -> Triple {
    Triple::new(Subject::Iri(iri("urn:s")), iri("urn:p"), object)
}

fn nested(depth: usize) -> Term {
    let mut term = Term::Literal(Literal::string("leaf"));
    for _ in 0..depth {
        term = Term::triple(triple(term));
    }
    term
}

/// Requirement RDF12-TERM-OCCURRENCE: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-terms> — Recursive term occurrence.
#[test]
fn walk_yields_each_occurrence_in_subject_predicate_object_order() {
    let statement = triple(Term::triple(triple(Term::Literal(Literal::string("leaf")))));
    // bounded: two triples yield six component occurrences.
    let kinds: Vec<_> = statement
        .walk()
        .map(|term| match term.unwrap() {
            TermRef::Iri(value) => value.as_str(),
            TermRef::Literal(value) => value.lexical(),
            TermRef::Triple(_) => "triple",
            _ => panic!("unexpected term kind"),
        })
        .collect();
    assert_eq!(
        kinds,
        ["urn:s", "urn:p", "triple", "urn:s", "urn:p", "leaf"]
    );
    let Term::Triple(inner) = statement.object() else {
        panic!("triple term")
    };
    let Term::Literal(literal) = inner.object() else {
        panic!("literal")
    };
    assert!(statement.walk().any(
        |term| matches!(term.unwrap(), TermRef::Literal(value) if core::ptr::eq(value, literal))
    ));
}

/// Requirement RDF12-TERM-OCCURRENCE: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-terms> — Components appear; literal datatype and blank-node scope metadata do not become additional terms.
#[test]
fn occurrence_queries_preserve_scope_and_ignore_nonterm_metadata() {
    let literal = Literal::typed("payload", iri("urn:datatype")).unwrap();
    let statement: Triple = Triple::new(
        Subject::BlankNode(blank("same")),
        iri("urn:p"),
        Term::Literal(literal),
    );
    assert!(statement.contains(&Term::BlankNode(blank("same"))).unwrap());
    let other_scope = BlankNodeId::try_new(iri("urn:other-scope"), "same".to_owned()).unwrap();
    assert!(!statement.contains(&Term::BlankNode(other_scope)).unwrap());
    assert!(!statement.contains(&Term::Iri(iri("urn:datatype"))).unwrap());
    assert!(!statement.contains(&Term::Iri(iri("urn:scope"))).unwrap());
    let wrapped = Term::triple(statement.clone());
    assert!(wrapped.contains(&wrapped).unwrap());
    assert!(!statement.contains(&wrapped).unwrap());
}

/// Requirement RDF12-GROUNDNESS: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-terms> — IRIs and literals are ground; a triple term is ground exactly when its components are ground.
#[test]
fn groundness_checks_blank_nodes_inside_nested_subjects_and_objects() {
    assert!(Term::<String>::Iri(iri("urn:x")).is_ground().unwrap());
    assert!(
        Term::<String>::Literal(Literal::string("literal"))
            .is_ground()
            .unwrap()
    );
    assert!(!Term::<String>::BlankNode(blank("b")).is_ground().unwrap());
    assert!(nested(3).is_ground().unwrap());
    let subject_blank = Triple::new(
        Subject::BlankNode(blank("s")),
        iri("urn:p"),
        Term::Literal(Literal::string("value")),
    );
    assert!(
        !Term::triple(triple(Term::triple(subject_blank)))
            .is_ground()
            .unwrap()
    );
    assert!(
        !triple(Term::triple(triple(Term::BlankNode(blank("o")))))
            .is_ground()
            .unwrap()
    );
}

/// Spec: RDF 1.2 Concepts §3.2; extensions are outside its groundness
/// definition.
#[test]
fn opaque_extensions_are_visitable_without_clone_but_have_no_assumed_groundness() {
    struct Opaque;
    let value: Term<String, Opaque> = Term::Extension(Opaque);
    let view = value.walk().next().unwrap().unwrap();
    let copied = view;
    assert!(matches!(view, TermRef::Extension(_)));
    assert!(matches!(copied, TermRef::Extension(_)));
    assert_eq!(
        value.is_ground(),
        Err(ModelError::OpaqueExtensionGroundness)
    );
    let statement = Triple::new(Subject::BlankNode(blank("b")), iri("urn:p"), value);
    assert_eq!(
        statement.is_ground(),
        Err(ModelError::OpaqueExtensionGroundness)
    );
}

/// Spec: RDF 1.2 Concepts §3.2; borrowing changes ownership, not occurrence or
/// groundness.
#[test]
fn borrowed_terms_walk_and_query_without_lexical_copies() {
    let owned = nested(2);
    let bytes = postcard::to_allocvec(&owned).unwrap();
    let borrowed: Term<&str> = postcard::from_bytes(&bytes).unwrap();
    assert!(borrowed.is_ground().unwrap());
    let needle = Term::Iri(Iri::parse("urn:p").unwrap());
    assert!(borrowed.contains(&needle).unwrap());
    for occurrence in borrowed.walk() {
        if let TermRef::Literal(literal) = occurrence.unwrap() {
            let pointer = literal.lexical().as_ptr();
            assert!(
                pointer >= bytes.as_ptr() && pointer < bytes.as_ptr().wrapping_add(bytes.len())
            );
        }
    }
    assert!(owned.as_ref().is_ground().unwrap());
}

/// Spec: RDF 1.2 Concepts §3.2; the crate's depth policy is a separate resource
/// boundary.
#[test]
fn traversal_is_fused_after_depth_error_and_queries_do_not_hide_bad_tails() {
    let limit = MAX_TRIPLE_TERM_DEPTH.get();
    assert!(nested(limit).is_ground().unwrap());
    let too_deep = nested(limit + 1);
    let expected = ModelError::NestingTooDeep {
        limit: MAX_TRIPLE_TERM_DEPTH,
        depth: NestingDepth::new(limit + 1),
    };
    let mut walk = too_deep.walk();
    loop {
        if let Err(error) = walk.next().expect("depth error must be produced") {
            assert_eq!(error, expected);
            break;
        }
    }
    assert!(walk.next().is_none());
    assert!(walk.next().is_none());
    assert_eq!(too_deep.is_ground(), Err(expected.clone()));
    assert_eq!(
        too_deep.contains(&Term::Iri(iri("urn:s"))),
        Err(expected.clone())
    );
    assert_eq!(
        Term::<String>::Iri(iri("urn:s")).contains(&too_deep),
        Err(expected.clone())
    );
    let statement = Triple::new(Subject::BlankNode(blank("early")), iri("urn:p"), too_deep);
    assert_eq!(statement.is_ground(), Err(expected));
}

/// Spec: RDF 1.2 §3.2; occurrence uses term identity, not datatype value
/// equality.
#[test]
fn literal_and_extension_occurrences_preserve_explicit_identity() {
    let statement = triple(Term::Literal(
        Literal::typed("005", iri("http://www.w3.org/2001/XMLSchema#integer")).unwrap(),
    ));
    assert!(
        statement
            .contains(&Term::Literal(
                Literal::typed("005", iri("http://www.w3.org/2001/XMLSchema#integer")).unwrap()
            ))
            .unwrap()
    );
    assert!(
        !statement
            .contains(&Term::Literal(
                Literal::typed("5", iri("http://www.w3.org/2001/XMLSchema#integer")).unwrap()
            ))
            .unwrap()
    );
    let extension: Term<String, u8> = Term::Extension(7);
    assert!(extension.contains(&Term::Extension(7)).unwrap());
    assert!(!extension.contains(&Term::Extension(8)).unwrap());
    let statement = Triple::new(
        Subject::Extension(7_u8),
        iri("urn:p"),
        Term::Literal(Literal::string("leaf")),
    );
    assert!(matches!(
        statement.walk().next().unwrap().unwrap(),
        TermRef::Extension(&7)
    ));
    assert_eq!(
        statement.is_ground(),
        Err(ModelError::OpaqueExtensionGroundness)
    );
}
