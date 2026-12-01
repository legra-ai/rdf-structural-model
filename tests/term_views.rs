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
