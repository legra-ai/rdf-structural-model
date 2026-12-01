//! Read projections over checked values and caller-owned nested-triple handles.

use iri_rfc3987::Iri;

use crate::{
    BlankNodeId,
    GeneralizedTerm,
    GeneralizedTriple,
    Literal,
    NoExtension,
    Term,
    Triple,
};

/// A borrowed term projection whose nested triple representation is
/// caller-owned.
///
/// Unlike [`crate::TermRef`], this does not require the backend to own a
/// complete [`Term`] first. Atomic values retain the shared checked IRI,
/// blank-node and literal types; `Nested` can be a borrowed native triple or a
/// snapshot-bound handle. Projecting a triple does not recursively copy its
/// structure.
///
/// A backend must preserve the handle's lifetime, graph scope, term category
/// and declared extension semantics. An opaque handle is not proof of a valid
/// RDF triple, and this projection neither validates its contents nor resolves
/// it. Position validation, nesting limits and storage failures belong to that
/// backend. A generalized handle must not masquerade as a standard triple.
///
/// Serialization is available when both caller-owned payloads implement it.
/// JSON and Postcard preserve the ordinary model representation when
/// projecting model values. Decode into [`Term`] or [`GeneralizedTerm`], not
/// into a backend resource handle. Other formats may distinguish enum names.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
pub enum TermView<'a, Nested, Extension = NoExtension> {
    /// A checked absolute IRI borrowing its original text.
    Iri(Iri<&'a str>),
    /// A checked blank identity borrowing both its explicit scope and label.
    BlankNode(BlankNodeId<&'a str>),
    /// An exact lexical literal borrowing its payload and metadata text.
    Literal(Literal<&'a str>),
    /// A caller-owned handle to one nested triple, without recursive
    /// projection.
    Triple(Nested),
    /// An explicitly selected extension; no implicit interpretation is
    /// supplied.
    Extension(Extension),
}

impl<Extension> Term<String, Extension> {
    /// Borrow one term's checked atomic fields or its original nested triple.
    ///
    /// This allocates nothing, including for nested triples and extensions.
    /// Follow [`Triple::object`] and call this method again to inspect nested
    /// objects without constructing a boxed borrowed copy of the whole tree.
    #[must_use]
    pub fn view(&self) -> TermView<'_, &Triple<String, Extension>, &Extension> {
        match self {
            Self::Iri(iri) => TermView::Iri(iri.borrow()),
            Self::BlankNode(blank) => TermView::BlankNode(blank.as_ref()),
            Self::Literal(literal) => TermView::Literal(literal.as_ref()),
            Self::Triple(triple) => TermView::Triple(triple.as_ref()),
            Self::Extension(extension) => TermView::Extension(extension),
        }
    }
}

impl<Extension> GeneralizedTerm<String, Extension> {
    /// Borrow a generalized term without narrowing any nested triple position.
    ///
    /// This allocates nothing. The nested handle borrows the existing
    /// [`GeneralizedTriple`], including its subject and predicate term domains.
    #[must_use]
    pub fn view(&self) -> TermView<'_, &GeneralizedTriple<String, Extension>, &Extension> {
        match self {
            Self::Iri(iri) => TermView::Iri(iri.borrow()),
            Self::BlankNode(blank) => TermView::BlankNode(blank.as_ref()),
            Self::Literal(literal) => TermView::Literal(literal.as_ref()),
            Self::Triple(triple) => TermView::Triple(triple.as_ref()),
            Self::Extension(extension) => TermView::Extension(extension),
        }
    }
}
