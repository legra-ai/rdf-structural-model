//! A constant-state preorder walk of the standard RDF triple-term spine.

use borrow_or_share::Bos;
use iri_rfc3987::Iri;

use crate::{
    BlankNodeId,
    Literal,
    ModelError,
    NestingDepth,
    NoExtension,
    Subject,
    Term,
    Triple,
};

/// A borrowed view of one visible term occurrence.
///
/// This transient access view borrows the original value, including its text
/// and payload. It is not another serialized RDF value representation.
/// Metadata such as a literal datatype or blank-node scope is not a separate
/// occurrence. Application extensions are opaque leaves.
#[derive(Debug)]
pub enum TermRef<'a, Text: Bos<str> + AsRef<str> = String, Extension = NoExtension> {
    /// An IRI occurrence, including predicates.
    Iri(&'a Iri<Text>),
    /// A scoped blank-node occurrence.
    BlankNode(&'a BlankNodeId<Text>),
    /// A complete literal occurrence; its metadata is not traversed as terms.
    Literal(&'a Literal<Text>),
    /// An object-position triple term, before its components are visited.
    Triple(&'a Triple<Text, Extension>),
    /// An opaque application-selected occurrence.
    Extension(&'a Extension),
}

impl<Text: Bos<str> + AsRef<str>, Extension> Copy for TermRef<'_, Text, Extension> {}

impl<Text: Bos<str> + AsRef<str>, Extension> Clone for TermRef<'_, Text, Extension> {
    fn clone(&self) -> Self {
        *self
    }
}

#[derive(Debug)]
enum State<'a, Text: Bos<str> + AsRef<str>, Extension> {
    Term(&'a Term<Text, Extension>),
    Subject(&'a Triple<Text, Extension>),
    Predicate(&'a Triple<Text, Extension>),
    Object(&'a Triple<Text, Extension>),
    Finished,
}

/// A borrowed preorder iterator over RDF term occurrences.
///
/// Standard subjects and predicates cannot contain triple terms, so recursion
/// only continues through the last (object) component. This permits constant
/// traversal state: no heap allocation, payload copying or recursive calls.
/// Repeated occurrences are yielded separately, in subject/predicate/object
/// order. Graph assertion membership is not inferred.
///
/// The same [`crate::MAX_TRIPLE_TERM_DEPTH`] as decoding applies. An oversized
/// manually constructed value yields one error and the iterator then ends.
#[derive(Debug)]
pub struct TermWalk<'a, Text: Bos<str> + AsRef<str> = String, Extension = NoExtension> {
    state: State<'a, Text, Extension>,
    depth: NestingDepth,
}

impl<'a, Text: Bos<str> + AsRef<str>, Extension> TermWalk<'a, Text, Extension> {
    pub(super) const fn from_term(term: &'a Term<Text, Extension>) -> Self {
        Self {
            state: State::Term(term),
            depth: NestingDepth::ROOT,
        }
    }

    pub(super) const fn from_triple(triple: &'a Triple<Text, Extension>) -> Self {
        Self {
            state: State::Subject(triple),
            depth: NestingDepth::ROOT,
        }
    }

    fn term(
        &mut self,
        term: &'a Term<Text, Extension>,
    ) -> Result<TermRef<'a, Text, Extension>, ModelError> {
        Ok(match term {
            Term::Iri(value) => TermRef::Iri(value),
            Term::BlankNode(value) => TermRef::BlankNode(value),
            Term::Literal(value) => TermRef::Literal(value),
            Term::Extension(value) => TermRef::Extension(value),
            Term::Triple(value) => {
                self.depth = self.depth.descend()?;
                self.state = State::Subject(value);
                TermRef::Triple(value)
            }
        })
    }
}

impl<'a, Text: Bos<str> + AsRef<str>, Extension> Iterator for TermWalk<'a, Text, Extension> {
    type Item = Result<TermRef<'a, Text, Extension>, ModelError>;

    fn next(&mut self) -> Option<Self::Item> {
        match core::mem::replace(&mut self.state, State::Finished) {
            State::Finished => None,
            State::Term(term) => Some(self.term(term)),
            State::Object(triple) => Some(self.term(triple.object())),
            State::Subject(triple) => {
                self.state = State::Predicate(triple);
                Some(Ok(match triple.subject() {
                    Subject::Iri(value) => TermRef::Iri(value),
                    Subject::BlankNode(value) => TermRef::BlankNode(value),
                    Subject::Extension(value) => TermRef::Extension(value),
                }))
            }
            State::Predicate(triple) => {
                self.state = State::Object(triple);
                Some(Ok(TermRef::Iri(triple.predicate())))
            }
        }
    }
}

impl<Text: Bos<str> + AsRef<str>, Extension> core::iter::FusedIterator
    for TermWalk<'_, Text, Extension>
{
}
