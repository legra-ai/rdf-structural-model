//! How a document introduced the datatype of a literal.

/// Whether a document wrote the datatype of a literal or its syntax implied
/// one.
///
/// RDF does not make this distinction: `"a"` and `"a"^^xsd:string` are the
/// same term, and neither [`crate::Literal`] nor its equality carries it.
/// Readers of concrete syntaxes know it, and report it with this type to
/// applications that keep the two apart, as Python's `RDFLib` does.
///
/// The object of a statement, or the object of the innermost triple term in
/// it, is the only place for a literal in RDF, so one answer describes a
/// statement.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum DatatypeOrigin {
    /// The document states the datatype, as `"a"^^xsd:string` in Turtle or
    /// `rdf:datatype` in RDF/XML does.
    Written,
    /// The syntax implies the datatype: `"a"`, `"a"@en` or `1` in Turtle,
    /// text without `rdf:datatype` in RDF/XML, a plain string in JSON-LD.
    Implied,
}

impl DatatypeOrigin {
    /// Whether the document states the datatype.
    #[must_use]
    pub const fn is_written(self) -> bool {
        matches!(self, Self::Written)
    }

    /// Whether the syntax implies the datatype.
    #[must_use]
    pub const fn is_implied(self) -> bool {
        matches!(self, Self::Implied)
    }
}

#[cfg(test)]
mod tests {
    use super::DatatypeOrigin;

    /// Spec: RDF 1.2 Concepts §3.4 — a simple literal is syntactic sugar for
    /// one with the datatype `xsd:string`; the origin is metadata beside it.
    #[test]
    fn origin_is_one_of_two_named_cases() {
        for (origin, name) in [
            (DatatypeOrigin::Written, "\"written\""),
            (DatatypeOrigin::Implied, "\"implied\""),
        ] {
            assert_ne!(origin.is_written(), origin.is_implied());
            assert_eq!(serde_json::to_string(&origin).unwrap(), name);
            assert_eq!(
                serde_json::from_str::<DatatypeOrigin>(name).unwrap(),
                origin
            );
        }
        assert!(DatatypeOrigin::Written.is_written());
    }
}
