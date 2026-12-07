//! Checked RDF 1.1 literals, distinct from RDF 1.2 facet constraints.
use borrow_or_share::Bos;
use iri_rfc3987::Iri;

use crate::{
    LanguageTag,
    Literal,
    LiteralFacets,
    LiteralMetadata,
    ModelError,
    RDF_LANG_STRING,
    XSD_STRING,
};

/// An exact RDF 1.1 literal; only `rdf:langString` requires language metadata.
///
/// Datatype lexical/value validity is separate from structural validity.
/// A facet-free `rdf:dirLangString` is representable here, but not as
/// [`Literal`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(
    try_from = "Input<Text>",
    bound(
        serialize = "Text: serde::Serialize",
        deserialize = "Text: serde::Deserialize<'de>, Iri<Text>: serde::Deserialize<'de>"
    )
)]
pub struct Rdf11Literal<Text: Bos<str> + AsRef<str> = String> {
    lexical: Text,
    metadata: LiteralMetadata<Text>,
}
impl<Text: Bos<str> + AsRef<str>> Rdf11Literal<Text> {
    /// Construct checked RDF 1.1 metadata without interpreting lexical values.
    ///
    /// # Errors
    /// Rejects directional facets or language/datatype disagreement.
    pub fn try_new(lexical: Text, metadata: LiteralMetadata<Text>) -> Result<Self, ModelError> {
        let valid = match metadata.facets() {
            LiteralFacets::None => metadata.datatype().as_str() != RDF_LANG_STRING,
            LiteralFacets::Language(_) => metadata.datatype().as_str() == RDF_LANG_STRING,
            LiteralFacets::Directional { .. } => false,
        };
        if !valid {
            return Err(ModelError::InconsistentLiteralFacets);
        }
        Ok(Self { lexical, metadata })
    }
    /// Exact lexical spelling.
    #[must_use]
    pub fn lexical(&self) -> &str {
        self.lexical.as_ref()
    }
    /// Checked RDF 1.1 literal metadata.
    #[must_use]
    pub const fn metadata(&self) -> &LiteralMetadata<Text> {
        &self.metadata
    }
}
impl Rdf11Literal<String> {
    /// Construct a non-language typed literal, including unknown datatype IRIs.
    ///
    /// # Errors
    /// Rejects `rdf:langString`, which requires language metadata.
    pub fn typed(lexical: impl Into<String>, datatype: Iri<String>) -> Result<Self, ModelError> {
        Self::try_new(
            lexical.into(),
            LiteralMetadata::new(datatype, LiteralFacets::None),
        )
    }
    /// Construct a string literal without changing lexical spelling.
    #[must_use]
    pub fn string(lexical: impl Into<String>) -> Self {
        Self {
            lexical: lexical.into(),
            metadata: LiteralMetadata::new(Self::builtin(XSD_STRING), LiteralFacets::None),
        }
    }
    /// Construct a language-tagged literal from a checked language tag.
    #[must_use]
    pub fn language_tagged(lexical: impl Into<String>, language: LanguageTag) -> Self {
        Self {
            lexical: lexical.into(),
            metadata: LiteralMetadata::new(
                Self::builtin(RDF_LANG_STRING),
                LiteralFacets::Language(language),
            ),
        }
    }
    fn builtin(iri: &'static str) -> Iri<String> {
        Iri::parse(iri)
            .expect("built-in datatype IRI is valid")
            .into()
    }
    /// Borrow lexical and metadata text without copying or allocation.
    #[must_use]
    pub fn as_ref(&self) -> Rdf11Literal<&str> {
        Rdf11Literal {
            lexical: &self.lexical,
            metadata: self.metadata.as_ref(),
        }
    }
}
impl<Text: Bos<str> + AsRef<str>> TryFrom<Rdf11Literal<Text>> for Literal<Text> {
    type Error = ModelError;
    fn try_from(value: Rdf11Literal<Text>) -> Result<Self, Self::Error> {
        Self::try_new(value.lexical, value.metadata)
    }
}
impl<Text: Bos<str> + AsRef<str>> TryFrom<Literal<Text>> for Rdf11Literal<Text> {
    type Error = ModelError;
    fn try_from(value: Literal<Text>) -> Result<Self, Self::Error> {
        let (lexical, metadata) = value.into_parts();
        Self::try_new(lexical, metadata)
    }
}
#[derive(serde::Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(deserialize = "Text: serde::Deserialize<'de>, Iri<Text>: serde::Deserialize<'de>")
)]
struct Input<Text: Bos<str> + AsRef<str>> {
    lexical: Text,
    metadata: LiteralMetadata<Text>,
}
impl<Text: Bos<str> + AsRef<str>> TryFrom<Input<Text>> for Rdf11Literal<Text> {
    type Error = ModelError;
    fn try_from(value: Input<Text>) -> Result<Self, Self::Error> {
        Self::try_new(value.lexical, value.metadata)
    }
}
