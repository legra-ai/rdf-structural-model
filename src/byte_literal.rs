//! Experimental exact byte payloads, independent of storage and value
//! evaluation.
use std::hash::{
    Hash,
    Hasher,
};

use borrow_or_share::Bos;
use iri_rfc3987::Iri;
use serde::ser::SerializeStruct;

use crate::{
    LiteralMetadata,
    ModelError,
};

/// An experimental literal whose payload is arbitrary bytes, not an RDF string.
///
/// This is a portable extension contract, not a W3C RDF datatype or dialect.
/// Exact payload bytes, datatype and facets participate in identity. Datatype
/// value evaluation, MIME interpretation and payload-size budgets are
/// caller-owned. Unknown datatypes are permitted without language/direction
/// facets. Language datatypes require their standard facets; `mime:` datatype
/// IRIs additionally permit optional language and direction. Direction always
/// requires language.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(
    try_from = "ByteLiteralInput<Bytes, Text>",
    bound(
        deserialize = "Bytes: serde_bytes::Deserialize<'de>, Text: serde::Deserialize<'de>, Iri<Text>: serde::Deserialize<'de>"
    )
)]
pub struct ByteLiteral<Bytes: AsRef<[u8]> = Vec<u8>, Text: Bos<str> + AsRef<str> = String> {
    payload: Bytes,
    metadata: LiteralMetadata<Text>,
}

impl<Bytes: AsRef<[u8]>, Text: Bos<str> + AsRef<str>> ByteLiteral<Bytes, Text> {
    /// Check the experimental datatype/facet profile without reading the
    /// payload.
    ///
    /// All byte sequences are representable; successful construction does not
    /// establish membership in the datatype's lexical or value space.
    ///
    /// # Errors
    /// Returns [`ModelError::InconsistentLiteralFacets`] for disallowed facets.
    pub fn try_new(payload: Bytes, metadata: LiteralMetadata<Text>) -> Result<Self, ModelError> {
        metadata.validate_experimental_byte_literal()?;
        Ok(Self { payload, metadata })
    }

    /// The exact payload, without text decoding or normalization.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        self.payload.as_ref()
    }

    /// Datatype and language/direction independent of payload storage.
    #[must_use]
    pub const fn metadata(&self) -> &LiteralMetadata<Text> {
        &self.metadata
    }
}

impl<Bytes: AsRef<[u8]>> ByteLiteral<Bytes, String> {
    /// Borrow payload and metadata without copying payload bytes.
    #[must_use]
    pub fn as_ref(&self) -> ByteLiteral<&[u8], &str> {
        ByteLiteral {
            payload: self.payload(),
            metadata: self.metadata.as_ref(),
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        deserialize = "Bytes: serde_bytes::Deserialize<'de>, Text: serde::Deserialize<'de>, Iri<Text>: serde::Deserialize<'de>"
    )
)]
struct ByteLiteralInput<Bytes: AsRef<[u8]>, Text: Bos<str> + AsRef<str>> {
    #[serde(with = "serde_bytes")]
    payload: Bytes,
    metadata: LiteralMetadata<Text>,
}

impl<Bytes: AsRef<[u8]>, Text: Bos<str> + AsRef<str>> TryFrom<ByteLiteralInput<Bytes, Text>>
    for ByteLiteral<Bytes, Text>
{
    type Error = ModelError;
    fn try_from(input: ByteLiteralInput<Bytes, Text>) -> Result<Self, Self::Error> {
        Self::try_new(input.payload, input.metadata)
    }
}

impl<Bytes, OtherBytes, Text> PartialEq<ByteLiteral<OtherBytes, Text>> for ByteLiteral<Bytes, Text>
where
    Bytes: AsRef<[u8]>,
    OtherBytes: AsRef<[u8]>,
    Text: Bos<str> + AsRef<str> + PartialEq,
{
    fn eq(&self, other: &ByteLiteral<OtherBytes, Text>) -> bool {
        self.payload() == other.payload() && self.metadata == other.metadata
    }
}
impl<Bytes: AsRef<[u8]>, Text: Bos<str> + AsRef<str> + Eq> Eq for ByteLiteral<Bytes, Text> {}
impl<Bytes: AsRef<[u8]>, Text: Bos<str> + AsRef<str> + Hash> Hash for ByteLiteral<Bytes, Text> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.payload().hash(state);
        self.metadata.hash(state);
    }
}

impl<Text: Bos<str> + AsRef<str>> LiteralMetadata<Text> {
    /// Check the explicit experimental byte-literal datatype/facet profile.
    ///
    /// This metadata-only check performs no payload access or value evaluation.
    /// It permits optional language/direction for exact `mime:` datatype IRIs;
    /// every other datatype uses the standard structural facet pairing. It
    /// does not validate a MIME media type or change
    /// [`Self::validate_standard`].
    ///
    /// # Errors
    /// Returns [`ModelError::InconsistentLiteralFacets`] for disallowed facets.
    pub fn validate_experimental_byte_literal(&self) -> Result<(), ModelError> {
        if self.datatype().as_str().starts_with("mime:") {
            Ok(())
        } else {
            self.validate_standard()
        }
    }
}

impl<Bytes: AsRef<[u8]>, Text: Bos<str> + AsRef<str> + serde::Serialize> serde::Serialize
    for ByteLiteral<Bytes, Text>
{
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut output = serializer.serialize_struct("ByteLiteral", 2)?;
        output.serialize_field("payload", serde_bytes::Bytes::new(self.payload()))?;
        output.serialize_field("metadata", &self.metadata)?;
        output.end()
    }
}
