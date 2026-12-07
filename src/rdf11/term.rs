//! RDF 1.1 term categories and allocation-free borrowed projections.
use borrow_or_share::Bos;
use iri_rfc3987::Iri;

use super::Rdf11Literal;
use crate::BlankNodeId;

/// An RDF 1.1 term, without nested triples or application extensions.
///
/// ```compile_fail
/// use rdf_structural_model::{Rdf11Term, Triple};
/// fn invalid(triple: Triple) -> Rdf11Term { Rdf11Term::Triple(Box::new(triple)) }
/// ```
/// ```compile_fail
/// use rdf_structural_model::{Rdf11Literal, Term};
/// let invalid = Term::Literal(Rdf11Literal::string("text"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "Text: serde::Serialize",
        deserialize = "Text: serde::Deserialize<'de>, Iri<Text>: serde::Deserialize<'de>"
    )
)]
pub enum Rdf11Term<Text: Bos<str> + AsRef<str> = String> {
    /// An absolute checked IRI.
    Iri(Iri<Text>),
    /// A scoped blank identity.
    BlankNode(BlankNodeId<Text>),
    /// A checked RDF 1.1 literal.
    Literal(Rdf11Literal<Text>),
}
/// Borrowed checked RDF 1.1 atomic fields; no nested handle is required.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
pub enum Rdf11TermView<'a> {
    /// A borrowed checked IRI.
    Iri(Iri<&'a str>),
    /// A borrowed scoped blank identity.
    BlankNode(BlankNodeId<&'a str>),
    /// A borrowed checked RDF 1.1 literal.
    Literal(Rdf11Literal<&'a str>),
}
impl Rdf11Term<String> {
    /// Borrow all term text without copying or allocation.
    #[must_use]
    pub fn as_ref(&self) -> Rdf11Term<&str> {
        match self {
            Self::Iri(iri) => Rdf11Term::Iri(iri.borrow()),
            Self::BlankNode(blank) => Rdf11Term::BlankNode(blank.as_ref()),
            Self::Literal(literal) => Rdf11Term::Literal(literal.as_ref()),
        }
    }
    /// Project checked fields without constructing an owned term.
    #[must_use]
    pub fn view(&self) -> Rdf11TermView<'_> {
        match self {
            Self::Iri(iri) => Rdf11TermView::Iri(iri.borrow()),
            Self::BlankNode(blank) => Rdf11TermView::BlankNode(blank.as_ref()),
            Self::Literal(literal) => Rdf11TermView::Literal(literal.as_ref()),
        }
    }
}
