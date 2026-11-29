#![cfg(feature = "experimental-byte-literals")]
//! Experimental byte-literal identity, profile checks and nested serialization.
use std::collections::hash_map::DefaultHasher;
use std::hash::{
    Hash,
    Hasher,
};

use iri_rfc3987::Iri;
use rdf_structural_model::{
    BaseDirection,
    ByteLiteral,
    GraphName,
    LanguageTag,
    Literal,
    LiteralFacets,
    LiteralMetadata,
    ModelError,
    Quad,
    Subject,
    Term,
    Triple,
};

#[derive(serde::Serialize)]
struct Invalid {
    payload: Vec<u8>,
    metadata: LiteralMetadata,
}

fn metadata(datatype: &str, facets: LiteralFacets) -> LiteralMetadata {
    LiteralMetadata::new(Iri::parse(datatype).unwrap().into(), facets)
}
fn language() -> LiteralFacets {
    LiteralFacets::Language(LanguageTag::try_new("EN-us".to_owned()).unwrap())
}
fn directional() -> LiteralFacets {
    LiteralFacets::Directional {
        language: LanguageTag::try_new("AR".to_owned()).unwrap(),
        direction: BaseDirection::Rtl,
    }
}
#[test]
fn byte_literals_preserve_every_byte_and_exact_identity() {
    let bytes = vec![0, 255, 128, 13, 10];
    let value = ByteLiteral::try_new(
        bytes.clone(),
        metadata("mime:application/octet-stream", directional()),
    )
    .unwrap();
    assert_eq!(value.payload(), bytes);
    assert_eq!(value.metadata().facets(), &directional());
    let borrowed = value.as_ref();
    assert_eq!(borrowed.payload().as_ptr(), value.payload().as_ptr());
    let same = ByteLiteral::try_new(
        bytes.clone(),
        metadata("mime:application/octet-stream", directional()),
    )
    .unwrap();
    assert_eq!(value, same);
    let hash = |v: &ByteLiteral| {
        let mut h = DefaultHasher::new();
        v.hash(&mut h);
        h.finish()
    };
    assert_eq!(hash(&value), hash(&same));
    assert_ne!(
        value,
        ByteLiteral::try_new(vec![0, 255, 128, 10, 13], same.metadata().clone()).unwrap()
    );
    assert_ne!(
        value,
        ByteLiteral::try_new(bytes, metadata("mime:text/plain", directional())).unwrap()
    );
}
#[test]
fn facet_policy_is_checked_without_changing_standard_literals() {
    for (datatype, allowed) in [
        (
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#langString",
            [false, true, false],
        ),
        (
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#dirLangString",
            [false, false, true],
        ),
        ("mime:text/plain", [true, true, true]),
        ("urn:unknown-datatype", [true, false, false]),
    ] {
        for (facets, allowed) in [LiteralFacets::None, language(), directional()]
            .into_iter()
            .zip(allowed)
        {
            let meta = metadata(datatype, facets);
            let actual = ByteLiteral::try_new(vec![255], meta);
            assert_eq!(actual.is_ok(), allowed);
            if !allowed {
                assert_eq!(actual.unwrap_err(), ModelError::InconsistentLiteralFacets);
            }
        }
    }
    assert!(Literal::try_new("text".to_owned(), metadata("mime:text/plain", language())).is_err());
}
#[test]
fn nested_json_and_postcard_preserve_extended_values_and_checked_decode() {
    let value =
        ByteLiteral::try_new(vec![0, 255, 128], metadata("mime:text/plain", language())).unwrap();
    let quad: Quad<String, ByteLiteral> = Quad::new(
        Triple::new(
            Subject::Iri(Iri::parse("urn:s").unwrap().into()),
            Iri::parse("urn:p").unwrap().into(),
            Term::Extension(value.clone()),
        ),
        GraphName::Default,
    );
    let json = serde_json::to_string(&quad).unwrap();
    assert!(json.contains("EN-us"));
    assert_eq!(
        serde_json::from_str::<Quad<String, ByteLiteral>>(&json).unwrap(),
        quad
    );
    let binary = postcard::to_allocvec(&quad).unwrap();
    let decoded: Quad<&str, ByteLiteral<&[u8], &str>> = postcard::from_bytes(&binary).unwrap();
    let Term::Extension(decoded) = decoded.triple().object() else {
        panic!("missing extension")
    };
    assert_eq!(decoded.payload(), value.payload());
    let start = binary.as_ptr() as usize;
    assert!((start..start + binary.len()).contains(&(decoded.payload().as_ptr() as usize)));
    assert!(serde_json::from_str::<Quad>(&json).is_err());
    let invalid =
        r#"{"payload":[255],"metadata":{"datatype":"urn:plain","facets":{"Language":"en"}}}"#;
    assert!(serde_json::from_str::<ByteLiteral>(invalid).is_err());
    let bad = postcard::to_allocvec(&Invalid {
        payload: vec![255],
        metadata: metadata("urn:plain", language()),
    })
    .unwrap();
    assert!(postcard::from_bytes::<ByteLiteral>(&bad).is_err());
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct PayloadCarrier {
    bytes: [u8; 3],
    bookkeeping: u8,
}
impl AsRef<[u8]> for PayloadCarrier {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}
#[test]
fn payload_carrier_bookkeeping_does_not_enter_literal_identity() {
    let left = ByteLiteral::try_new(
        PayloadCarrier {
            bytes: [0, 255, 128],
            bookkeeping: 1,
        },
        metadata("mime:text/plain", language()),
    )
    .unwrap();
    let right = ByteLiteral::try_new(
        PayloadCarrier {
            bytes: [0, 255, 128],
            bookkeeping: 2,
        },
        metadata("mime:text/plain", language()),
    )
    .unwrap();
    assert_eq!(left, right);
    let json = serde_json::to_string(&left).unwrap();
    let decoded: ByteLiteral = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.payload(), left.payload());
    assert!(!json.contains("bookkeeping"));
    let mut left_hash = DefaultHasher::new();
    let mut right_hash = DefaultHasher::new();
    left.hash(&mut left_hash);
    right.hash(&mut right_hash);
    assert_eq!(left_hash.finish(), right_hash.finish());
}

#[test]
fn streaming_metadata_checks_the_same_profile_without_a_payload() {
    let extended = metadata("mime:text/plain", language());
    assert!(extended.validate_standard().is_err());
    assert!(extended.validate_experimental_byte_literal().is_ok());
    let invalid = metadata("urn:plain", language());
    assert_eq!(
        invalid.validate_experimental_byte_literal(),
        Err(ModelError::InconsistentLiteralFacets)
    );
    assert_eq!(
        ByteLiteral::try_new(Vec::<u8>::new(), invalid).unwrap_err(),
        ModelError::InconsistentLiteralFacets
    );
}
