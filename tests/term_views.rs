//! Borrowed adapter projections preserve the shared model without structural
//! allocation.
use std::hint::black_box;

use iri_rfc3987::Iri;
use proptest::prelude::*;
use rdf_structural_model::{
    BaseDirection,
    BlankNodeId,
    GeneralizedTerm,
    GeneralizedTriple,
    LanguageTag,
    Literal,
    Subject,
    Term,
    TermView,
    Triple,
};

fn iri(value: &str) -> Iri<String> {
    Iri::parse(value).unwrap().into()
}

fn nested() -> Term {
    let mut term = Term::Literal(Literal::directional(
        "exact lexical form",
        LanguageTag::try_new("EN-us".to_owned()).unwrap(),
        BaseDirection::Rtl,
    ));
    for _ in 0..32 {
        term = Term::triple(Triple::new(Subject::Iri(iri("urn:s")), iri("urn:p"), term));
    }
    term
}

/// Spec: RDF 1.2 Concepts §3.4 and §3.6; borrowing must preserve nested term
/// structure.
#[test]
fn nested_views_allocate_nothing_and_borrow_the_original_triples() {
    let term = nested();
    // Positive control: the documented structural as_ref projection owns boxes.
    let boxed = allocation_counter::measure(|| {
        black_box(term.as_ref());
    });
    assert!(boxed.count_total >= 32);
    let mut depth = 0;
    let borrowed = allocation_counter::measure(|| {
        let mut current = &term;
        while let TermView::Triple(triple) = black_box(current.view()) {
            let Term::Triple(original) = current else {
                panic!("original triple")
            };
            assert!(std::ptr::eq(triple, original.as_ref()));
            current = triple.object();
            depth += 1;
        }
        let TermView::Literal(view) = current.view() else {
            panic!("literal leaf")
        };
        let Term::Literal(original) = current else {
            panic!("original literal")
        };
        assert_eq!(view, original.as_ref());
        assert_eq!(view.lexical().as_ptr(), original.lexical().as_ptr());
    });
    assert_eq!(depth, 32);
    assert_eq!(borrowed.count_total, 0);
    assert_eq!(borrowed.bytes_total, 0);
}

/// Spec: RDF 1.2 Concepts §3.3–§3.5; identity includes exact text and scoped
/// blanks.
#[test]
fn atomic_views_borrow_checked_values_and_extensions_without_cloning() {
    struct CannotClone(String);
    let scope = iri("urn:scope:one");
    let blank = BlankNodeId::try_new(scope, "abstract blank identity".to_owned()).unwrap();
    let terms: [Term<String, CannotClone>; 4] = [
        Term::Iri(iri("urn:Exact:IRI")),
        Term::BlankNode(blank),
        Term::Literal(
            Literal::typed("005", iri("http://www.w3.org/2001/XMLSchema#integer")).unwrap(),
        ),
        Term::Extension(CannotClone("opaque caller payload".to_owned())),
    ];
    let measured = allocation_counter::measure(|| {
        for term in &terms {
            match (term, term.view()) {
                (Term::Iri(original), TermView::Iri(view)) => {
                    assert_eq!(view.as_str().as_ptr(), original.as_str().as_ptr());
                }
                (Term::BlankNode(original), TermView::BlankNode(view)) => {
                    assert_eq!(view.label().as_ptr(), original.label().as_ptr());
                    assert_eq!(
                        view.scope().as_str().as_ptr(),
                        original.scope().as_str().as_ptr()
                    );
                }
                (Term::Literal(original), TermView::Literal(view)) => {
                    assert_eq!(view, original.as_ref());
                    assert_eq!(view.lexical().as_ptr(), original.lexical().as_ptr());
                }
                (Term::Extension(original), TermView::Extension(view)) => {
                    assert!(std::ptr::eq(original, view));
                    assert_eq!(view.0, "opaque caller payload");
                }
                _ => panic!("view changed the term category"),
            }
        }
    });
    assert_eq!(measured.count_total, 0);
}

/// Spec: RDF 1.2 Concepts §7.1–§7.2; a projection must not narrow generalized
/// positions.
#[test]
fn generalized_nested_handles_preserve_literal_subject_and_predicate() {
    let term: GeneralizedTerm = GeneralizedTerm::Triple(Box::new(GeneralizedTriple::new(
        GeneralizedTerm::Literal(Literal::string("subject")),
        GeneralizedTerm::Literal(Literal::string("predicate")),
        GeneralizedTerm::Triple(Box::new(GeneralizedTriple::new(
            GeneralizedTerm::Iri(iri("urn:s")),
            GeneralizedTerm::Iri(iri("urn:p")),
            GeneralizedTerm::Literal(Literal::string("object")),
        ))),
    )));
    let measured = allocation_counter::measure(|| {
        let TermView::Triple(outer) = term.view() else {
            panic!("outer triple")
        };
        assert!(matches!(outer.subject().view(), TermView::Literal(_)));
        assert!(matches!(outer.predicate().view(), TermView::Literal(_)));
        let TermView::Triple(inner) = outer.object().view() else {
            panic!("inner triple")
        };
        let TermView::Literal(object) = inner.object().view() else {
            panic!("inner object")
        };
        assert_eq!(object.lexical(), "object");
    });
    assert_eq!(measured.count_total, 0);
}

proptest! {
    /// Spec: RDF 1.2 Concepts §3.4; arbitrary literal payloads retain exact lexical bytes.
    #[test]
    fn literal_views_preserve_arbitrary_lexical_payloads(text in any::<String>()) {
        let term: Term = Term::Literal(Literal::string(text));
        let TermView::Literal(view) = term.view() else { prop_assert!(false); return Ok(()); };
        let Term::Literal(original) = &term else { unreachable!() };
        prop_assert_eq!(view.lexical(), original.lexical());
        prop_assert_eq!(view.lexical().as_ptr(), original.lexical().as_ptr());
    }
}

/// Spec: RDF 1.2 Concepts §3.4–§3.6; a read projection retains ordinary model
/// identity.
#[test]
fn projected_model_values_round_trip_through_json_and_postcard() {
    let term = nested();
    let json = serde_json::to_string(&term.view()).unwrap();
    assert_eq!(json, serde_json::to_string(&term).unwrap());
    let decoded: Term = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, term);
    let bytes = postcard::to_allocvec(&term.view()).unwrap();
    assert_eq!(bytes, postcard::to_allocvec(&term).unwrap());
    let decoded: Term = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(decoded, term);
}

/// Spec: RDF 1.2 Concepts §7.2; generalized values retain their explicit domain
/// on decoding.
#[test]
fn generalized_view_serialization_keeps_nonstandard_positions_explicit() {
    let term: GeneralizedTerm = GeneralizedTerm::Triple(Box::new(GeneralizedTriple::new(
        GeneralizedTerm::Literal(Literal::string("literal subject")),
        GeneralizedTerm::Literal(Literal::string("literal predicate")),
        GeneralizedTerm::Literal(Literal::string("literal object")),
    )));
    let json = serde_json::to_string(&term.view()).unwrap();
    let decoded: GeneralizedTerm = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, term);
    assert!(serde_json::from_str::<Term>(&json).is_err());
    let bytes = postcard::to_allocvec(&term.view()).unwrap();
    let decoded: GeneralizedTerm = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(decoded, term);
}

/// Spec: RDF 1.2 Concepts §3.5; equal local labels in independent scopes remain
/// distinct.
#[test]
fn views_do_not_merge_independent_blank_node_domains() {
    let a: Term = Term::BlankNode(BlankNodeId::try_new(iri("urn:a"), "same".into()).unwrap());
    let b: Term = Term::BlankNode(BlankNodeId::try_new(iri("urn:b"), "same".into()).unwrap());
    assert_ne!(a.view(), b.view());
}

/// Spec: RDF 1.2 Concepts §3.4 and §3.6; backend reads borrow checked fields
/// without owning a model tree.
#[test]
fn a_backend_can_project_a_nonserializable_triple_handle_without_model_allocation() {
    struct StorageTriple<'a> {
        object: &'a str,
    }
    let storage = StorageTriple {
        object: "native lexical bytes",
    };
    let measured = allocation_counter::measure(|| {
        let view: TermView<'_, &StorageTriple<'_>> = TermView::Triple(&storage);
        let TermView::Triple(triple) = view else {
            panic!("backend handle")
        };
        assert!(std::ptr::eq(triple, &raw const storage));
        let literal = Literal::try_new(
            triple.object,
            rdf_structural_model::LiteralMetadata::new(
                Iri::parse(rdf_structural_model::XSD_STRING).unwrap(),
                rdf_structural_model::LiteralFacets::None,
            ),
        )
        .unwrap();
        let object: TermView<'_, &StorageTriple<'_>> = TermView::Literal(literal);
        let TermView::Literal(value) = object else {
            panic!("literal projection")
        };
        assert_eq!(value.lexical().as_ptr(), storage.object.as_ptr());
    });
    assert_eq!(measured.count_total, 0);
}
