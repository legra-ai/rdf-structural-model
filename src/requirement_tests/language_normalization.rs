//! Composed literal identity under the chosen lowercase language-tag policy.
use std::hash::{
    DefaultHasher,
    Hash,
    Hasher,
};

use borrow_or_share::Bos;
use iri_rfc3987::Iri;

use crate::{
    BaseDirection,
    LanguageTag,
    Literal,
    LiteralFacets,
    RDF_LANG_STRING,
    Term,
};

fn hash(value: &impl Hash) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}

fn literal(spelling: &str) -> Literal {
    Literal::language_tagged(
        "stable text",
        LanguageTag::try_new(spelling.to_owned()).unwrap(),
    )
}

fn spelling<Text: Bos<str> + AsRef<str>>(literal: &Literal<Text>) -> &str {
    let LiteralFacets::Language(language) = literal.metadata().facets() else {
        panic!("language-tagged literal required")
    };
    language.as_str()
}

/// Requirement RDF11-LANG-CASE: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal>.
/// The selected N(tag)=ASCII lowercase key governs composed literal and term
/// identity.
#[test]
fn rdf11_lowercase_language_key_defines_owned_and_borrowed_literal_identity() {
    let canonical = literal("en-us");
    // bounded: three fixed five-byte language representations.
    for source in ["EN-us", "en-US", "en-us"] {
        let value = literal(source);
        assert_eq!(spelling(&value), source);
        assert_eq!(value.metadata().datatype().as_str(), RDF_LANG_STRING);
        assert_eq!(value, canonical);
        assert_eq!(value.cmp(&canonical), std::cmp::Ordering::Equal);
        assert_eq!(hash(&value), hash(&canonical));
        let borrowed = value.as_ref();
        let canonical_borrowed = canonical.as_ref();
        assert_eq!(borrowed, canonical_borrowed);
        assert_eq!(hash(&borrowed), hash(&canonical_borrowed));
        assert_eq!(hash(&value), hash(&borrowed));
        assert_eq!(spelling(&borrowed), source);

        let term: Term = Term::Literal(value);
        let canonical_term: Term = Term::Literal(canonical.clone());
        assert_eq!(term, canonical_term);
        assert_eq!(term.as_ref(), canonical_term.as_ref());
        assert_eq!(hash(&term), hash(&term.as_ref()));
        assert_eq!(hash(&term), hash(&canonical_term));
    }
}

/// Requirement RDF11-LANG-CASE: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal>.
/// Source spelling survives owned and borrowed JSON/Postcard transport
/// independently of N(tag).
#[test]
fn rdf11_language_source_spelling_survives_json_and_postcard_literal_transport() {
    let canonical = literal("en-us");
    for source in ["EN-us", "en-US"] {
        let value = literal(source);
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(serde_json::to_string(&value.as_ref()).unwrap(), json);
        let decoded: Literal = serde_json::from_str(&json).unwrap();
        let borrowed: Literal<&str> = serde_json::from_str(&json).unwrap();
        assert_eq!(spelling(&decoded), source);
        assert_eq!(spelling(&borrowed), source);
        assert_eq!(decoded, canonical);
        assert_eq!(borrowed, canonical.as_ref());
        assert_eq!(hash(&decoded), hash(&borrowed));

        let bytes = postcard::to_allocvec(&value).unwrap();
        assert_eq!(postcard::to_allocvec(&value.as_ref()).unwrap(), bytes);
        let decoded: Literal = postcard::from_bytes(&bytes).unwrap();
        let borrowed: Literal<&str> = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(spelling(&decoded), source);
        assert_eq!(spelling(&borrowed), source);
        assert_eq!(decoded, canonical);
        assert_eq!(borrowed, canonical.as_ref());
        assert_eq!(hash(&decoded), hash(&borrowed));
    }
    assert_ne!(
        serde_json::to_string(&literal("EN-us")).unwrap(),
        serde_json::to_string(&literal("en-US")).unwrap()
    );
    assert_ne!(
        postcard::to_allocvec(&literal("EN-us")).unwrap(),
        postcard::to_allocvec(&literal("en-US")).unwrap()
    );
}

/// Requirement RDF11-LANG-CASE: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Graph-Literal>.
/// Lowercasing language identity does not normalize lexical forms or conflate
/// languages and datatypes. RDF 1.2 directional facets also retain their
/// distinct identity.
#[test]
fn lowercase_language_policy_preserves_other_literal_identity_components() {
    let original = literal("EN-us");
    let different_language = literal("fr-US");
    let different_lexical = Literal::language_tagged(
        "STABLE text",
        LanguageTag::try_new("en-us".to_owned()).unwrap(),
    );
    assert_ne!(original, different_language);
    assert_ne!(original.as_ref(), different_language.as_ref());
    assert_ne!(original, different_lexical);
    assert_ne!(original.as_ref(), different_lexical.as_ref());

    let integer = Literal::typed(
        "5",
        Iri::parse("http://www.w3.org/2001/XMLSchema#integer")
            .unwrap()
            .into(),
    )
    .unwrap();
    let decimal = Literal::typed(
        "5",
        Iri::parse("http://www.w3.org/2001/XMLSchema#decimal")
            .unwrap()
            .into(),
    )
    .unwrap();
    assert_ne!(integer, decimal);
    assert_ne!(integer.as_ref(), decimal.as_ref());

    let ltr = Literal::directional(
        "stable text",
        LanguageTag::try_new("EN-us".to_owned()).unwrap(),
        BaseDirection::Ltr,
    );
    let ltr_lower = Literal::directional(
        "stable text",
        LanguageTag::try_new("en-US".to_owned()).unwrap(),
        BaseDirection::Ltr,
    );
    let rtl = Literal::directional(
        "stable text",
        LanguageTag::try_new("en-US".to_owned()).unwrap(),
        BaseDirection::Rtl,
    );
    assert_eq!(ltr, ltr_lower);
    assert_eq!(hash(&ltr), hash(&ltr_lower));
    assert_eq!(ltr.as_ref(), ltr_lower.as_ref());
    assert_ne!(ltr, rtl);
    assert_ne!(ltr.as_ref(), rtl.as_ref());
    assert_ne!(original, ltr);
    assert_ne!(original.as_ref(), ltr.as_ref());
}
