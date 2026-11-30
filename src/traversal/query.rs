//! Queries over borrowed occurrences; no hidden extension semantics.

use borrow_or_share::Bos;

use super::{
    TermRef,
    TermWalk,
};
use crate::{
    ModelError,
    Term,
    Triple,
};

impl<Text: Bos<str> + AsRef<str>, Extension> TermWalk<'_, Text, Extension> {
    fn check(mut self) -> Result<(), ModelError> {
        self.try_for_each(|value| value.map(|_| ()))
    }

    fn ground(self) -> Result<bool, ModelError> {
        let mut ground = true;
        for value in self {
            match value? {
                TermRef::BlankNode(_) => ground = false,
                TermRef::Extension(_) => return Err(ModelError::OpaqueExtensionGroundness),
                _ => {}
            }
        }
        Ok(ground)
    }

    fn find_occurrence(self, needle: &Term<Text, Extension>) -> Result<bool, ModelError>
    where
        Text: PartialEq,
        Extension: PartialEq,
    {
        for value in self {
            if value?.matches(needle) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl<Text: Bos<str> + AsRef<str> + PartialEq, Extension: PartialEq> TermRef<'_, Text, Extension> {
    fn matches(self, needle: &Term<Text, Extension>) -> bool {
        match (self, needle) {
            (Self::Iri(a), Term::Iri(b)) => a == b,
            (Self::BlankNode(a), Term::BlankNode(b)) => a == b,
            (Self::Literal(a), Term::Literal(b)) => a == b,
            (Self::Triple(a), Term::Triple(b)) => a == b.as_ref(),
            (Self::Extension(a), Term::Extension(b)) => a == b,
            _ => false,
        }
    }
}

impl<Text: Bos<str> + AsRef<str>, Extension> Term<Text, Extension> {
    /// Walk this term, including itself, then nested triple components.
    ///
    /// Opaque extensions are leaves. The iterator borrows original values,
    /// preserves repeated occurrences and applies the decoding depth limit.
    #[must_use]
    pub const fn walk(&self) -> TermWalk<'_, Text, Extension> {
        TermWalk::from_term(self)
    }

    /// Whether this term and every nested component contain no blank node.
    ///
    /// # Errors
    /// Returns [`ModelError::NestingTooDeep`] or
    /// [`ModelError::OpaqueExtensionGroundness`]. A false result never hides
    /// an unsupported extension or an oversized tail.
    pub fn is_ground(&self) -> Result<bool, ModelError> {
        self.walk().ground()
    }

    /// Whether `needle` occurs as this term or one of its nested components.
    ///
    /// Both complete trees are depth-checked before structural comparison, so
    /// an early match cannot hide an oversized tail. Opaque extensions compare
    /// as whole leaves using their own equality; their contents are not
    /// visited.
    ///
    /// # Errors
    /// Returns [`ModelError::NestingTooDeep`] for an oversized tree or needle.
    pub fn contains(&self, needle: &Self) -> Result<bool, ModelError>
    where
        Text: PartialEq,
        Extension: PartialEq,
    {
        needle.walk().check()?;
        self.walk().check()?;
        self.walk().find_occurrence(needle)
    }
}

impl<Text: Bos<str> + AsRef<str>, Extension> Triple<Text, Extension> {
    /// Walk subject, predicate, object and any nested triple-term components.
    ///
    /// The asserted triple itself is not yielded as a triple-term occurrence.
    /// No graph, assertion membership or metadata-derived terms are invented.
    #[must_use]
    pub const fn walk(&self) -> TermWalk<'_, Text, Extension> {
        TermWalk::from_triple(self)
    }

    /// Whether all components are ground under RDF 1.2's recursive definition.
    ///
    /// # Errors
    /// Returns [`ModelError::NestingTooDeep`] or
    /// [`ModelError::OpaqueExtensionGroundness`], including after an earlier
    /// blank-node occurrence.
    pub fn is_ground(&self) -> Result<bool, ModelError> {
        self.walk().ground()
    }

    /// Whether `needle` appears in this triple, recursively through objects.
    ///
    /// The root asserted triple is not implicitly a term appearing in itself.
    ///
    /// # Errors
    /// Returns [`ModelError::NestingTooDeep`] before comparison if either
    /// complete tree exceeds the decoding limit.
    pub fn contains(&self, needle: &Term<Text, Extension>) -> Result<bool, ModelError>
    where
        Text: PartialEq,
        Extension: PartialEq,
    {
        needle.walk().check()?;
        self.walk().check()?;
        self.walk().find_occurrence(needle)
    }
}
