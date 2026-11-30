//! RDF direction-token requirement.

use crate::BaseDirection;

/// Spec: RDF 1.2 Concepts §3.4 Literals ("The textual representation of base
/// direction MUST be lowercase", added after CR 2026-04-07).
/// Requirement RDF12-DIRECTION-LOWERCASE: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Graph-Literal> — Serialized direction tokens are lowercase.
#[test]
fn base_direction_is_lowercase_only() {
    assert_eq!(
        serde_json::to_string(&BaseDirection::Rtl).unwrap(),
        r#""rtl""#
    );
    for upper in [r#""LTR""#, r#""Rtl""#] {
        assert!(serde_json::from_str::<BaseDirection>(upper).is_err());
    }
    assert_eq!(BaseDirection::Ltr.as_str(), "ltr");
}
