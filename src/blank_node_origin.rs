//! How a document introduced a blank node.

/// Whether a document labelled a blank node or its syntax implied one.
///
/// RDF does not make this distinction: both kinds denote the same sort of
/// node, and neither [`crate::BlankNodeId`] nor its equality carries it.
/// Readers of concrete syntaxes know it, and report it with this type to
/// applications that treat the two differently, such as an editor that shows
/// the author's own labels, or a store that may drop the labels nobody wrote.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum BlankNodeOrigin {
    /// The document names the node, as `_:x` in Turtle or `rdf:nodeID="x"`
    /// in RDF/XML does, so it can refer to the node more than once.
    Labelled,
    /// The syntax implies the node without naming it: `[ ]`, a cell of
    /// `( )` or an unnamed reifier in Turtle, a node element without
    /// identifier in RDF/XML, a node object without `@id` in JSON-LD.
    Anonymous,
}

impl BlankNodeOrigin {
    /// Whether the document names the node.
    #[must_use]
    pub const fn is_labelled(self) -> bool {
        matches!(self, Self::Labelled)
    }

    /// Whether the syntax implies the node without naming it.
    #[must_use]
    pub const fn is_anonymous(self) -> bool {
        matches!(self, Self::Anonymous)
    }
}

#[cfg(test)]
mod tests {
    use super::BlankNodeOrigin;

    /// Spec: RDF 1.2 Concepts §3.5 — blank node identifiers are not part of
    /// the abstract syntax; the origin is metadata beside the value.
    #[test]
    fn origin_is_one_of_two_named_cases() {
        for (origin, name) in [
            (BlankNodeOrigin::Labelled, "\"labelled\""),
            (BlankNodeOrigin::Anonymous, "\"anonymous\""),
        ] {
            assert_ne!(origin.is_labelled(), origin.is_anonymous());
            assert_eq!(serde_json::to_string(&origin).unwrap(), name);
            assert_eq!(
                serde_json::from_str::<BlankNodeOrigin>(name).unwrap(),
                origin
            );
        }
        assert!(BlankNodeOrigin::Labelled.is_labelled());
    }
}
