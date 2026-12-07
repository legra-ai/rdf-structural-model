//! Checked IRI dependency invariants at the model term boundary.
use std::hash::{
    DefaultHasher,
    Hash,
    Hasher,
};

use iri_rfc3987::{
    Iri,
    IriRef,
};

use crate::Term;

fn hash(value: &impl Hash) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}

/// Requirement RDF11-IRI-SYNTAX: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-SYNTAX: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// Checked absolute values still compose into owned and borrowed terms and
/// checked transport.
#[test]
fn checked_iri_values_enter_owned_and_borrowed_model_terms() {
    // bounded: two fixed absolute IRI fixtures.
    for text in ["https://example.org/café#term", "urn:example:item"] {
        let parsed = Iri::parse(text).unwrap();
        let owned: Term = Term::iri(parsed.to_owned());
        let borrowed: Term<&str> = Term::iri(parsed);
        let Term::Iri(borrowed_iri) = &borrowed else {
            panic!("borrowed IRI term required")
        };
        assert_eq!(borrowed_iri.as_str(), text);
        assert_eq!(hash(&owned), hash(&borrowed));
        let Term::Iri(actual) = &owned else {
            panic!("IRI term required")
        };
        assert_eq!(actual.as_str(), text);
        let json = serde_json::to_string(&owned).unwrap();
        assert_eq!(serde_json::from_str::<Term>(&json).unwrap(), owned);
        assert_eq!(serde_json::from_str::<Term<&str>>(&json).unwrap(), borrowed);
        let bytes = postcard::to_allocvec(&owned).unwrap();
        assert_eq!(postcard::from_bytes::<Term>(&bytes).unwrap(), owned);
        assert_eq!(
            postcard::from_bytes::<Term<&str>>(&bytes).unwrap(),
            borrowed
        );
    }
}

/// Requirement RDF11-IRI-SYNTAX: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-SYNTAX: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// Empty reference defaults remain valid references, requiring an explicit base
/// before term construction.
#[test]
fn empty_reference_defaults_require_resolution_before_model_construction() {
    let owned_reference = IriRef::<String>::default();
    let borrowed_reference = IriRef::<&str>::default();
    assert_eq!(owned_reference.as_str(), "");
    assert_eq!(borrowed_reference.as_str(), "");
    assert!(!owned_reference.has_scheme());
    assert!(!borrowed_reference.has_scheme());
    assert!(Iri::parse(owned_reference.as_str()).is_err());
    assert!(Iri::parse(borrowed_reference.as_str()).is_err());
    let base = Iri::parse("https://example.org/base?query").unwrap();
    let owned_term: Term = Term::iri(owned_reference.resolve_against(&base).unwrap());
    let borrowed_term: Term = Term::iri(borrowed_reference.resolve_against(&base).unwrap());
    assert_eq!(owned_term, borrowed_term);
    let Term::Iri(actual) = owned_term else {
        panic!("resolved IRI term required")
    };
    assert_eq!(actual.as_str(), base.as_str());
}

/// Requirement RDF11-IRI-SYNTAX: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-SYNTAX: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// Explicit URI mapping returns the same checked IRI type consumed by the
/// model.
#[test]
fn mapped_uri_values_compose_without_changing_original_model_identity() {
    let source = Iri::parse("https://example.org/café%2f").unwrap();
    let mapped = source.to_uri();
    assert_eq!(mapped.as_str(), "https://example.org/caf%C3%A9%2f");
    let original_term: Term = Term::iri(source.to_owned());
    let mapped_term: Term = Term::iri(mapped);
    assert_ne!(original_term, mapped_term);
    let Term::Iri(original) = original_term else {
        panic!("original IRI term required")
    };
    assert_eq!(original.as_str(), source.as_str());
}
