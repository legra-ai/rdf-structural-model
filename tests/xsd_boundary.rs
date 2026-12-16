//! RDF 1.1 Concepts §3.3 and RDF 1.2 Concepts §3.4 distinguish literal
//! term identity from the datatype's interpretation of the lexical form.

use iri_rfc3987::Iri;
use rdf_structural_model::{
    Literal,
    Rdf11Literal,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use xsd_datatypes::{
    XsdNumericDatatype,
    XsdNumericValue,
};

fn check_transport<L: Serialize + DeserializeOwned>(
    literal: &L,
    fields: impl Fn(&L) -> (&str, &str),
    lexical: &str,
    expected: Option<&XsdNumericValue>,
) {
    let json = serde_json::to_vec(literal).unwrap();
    let binary = postcard::to_allocvec(literal).unwrap();
    for decoded in [
        serde_json::from_slice::<L>(&json).unwrap(),
        postcard::from_bytes::<L>(&binary).unwrap(),
    ] {
        let (actual_lexical, datatype) = fields(&decoded);
        assert_eq!(actual_lexical, lexical);
        let selected = XsdNumericDatatype::try_from_iri(datatype).unwrap();
        assert_eq!(selected, XsdNumericDatatype::Integer);
        let result = selected.parse_lexical(actual_lexical).ok();
        assert_eq!(result.as_ref(), expected);
    }
}

#[test]
fn integer_spellings_preserve_term_identity_and_reach_shared_xsd_mapping() {
    let datatype: Iri<String> = Iri::parse(XsdNumericDatatype::Integer.iri())
        .unwrap()
        .into();
    let rdf11 = |lexical| Rdf11Literal::typed(lexical, datatype.clone()).unwrap();
    let rdf12 = |lexical| Literal::typed(lexical, datatype.clone()).unwrap();
    assert_ne!(rdf11("+001"), rdf11("1"));
    assert_ne!(rdf12("+001"), rdf12("1"));

    let expected = XsdNumericDatatype::Integer.parse_lexical("1").unwrap();
    for lexical in ["+001", "1", " 1 "] {
        let value = (lexical != " 1 ").then_some(&expected);
        check_transport(
            &rdf11(lexical),
            |value| (value.lexical(), value.metadata().datatype().as_str()),
            lexical,
            value,
        );
        check_transport(
            &rdf12(lexical),
            |value| (value.lexical(), value.metadata().datatype().as_str()),
            lexical,
            value,
        );
    }
}
