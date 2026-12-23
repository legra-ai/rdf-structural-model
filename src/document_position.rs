//! Places in the text of a document.

use std::fmt;
use std::num::NonZeroU64;

/// A place in a document that a reader reports, such as where reading failed.
///
/// The byte offset counts from zero, the line from one. A line ends with a
/// line feed, so CR LF ends one line and a lone CR ends none.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
pub struct DocumentPosition {
    byte_offset: u64,
    line: NonZeroU64,
}

impl DocumentPosition {
    /// The first byte of a document.
    pub const START: Self = Self {
        byte_offset: 0,
        line: NonZeroU64::MIN,
    };

    /// The place `byte_offset` bytes into the document, on line `line`.
    #[must_use]
    pub const fn new(byte_offset: u64, line: NonZeroU64) -> Self {
        Self { byte_offset, line }
    }

    /// Bytes of the document before this place.
    #[must_use]
    pub const fn byte_offset(self) -> u64 {
        self.byte_offset
    }

    /// The line of this place, counted from one.
    #[must_use]
    pub const fn line(self) -> NonZeroU64 {
        self.line
    }

    /// The place after `bytes`, which follow this place in the document.
    ///
    /// A reader that discards input in blocks can call this once per block:
    /// the result does not depend on how the document is divided.
    #[must_use]
    pub fn after(self, bytes: &[u8]) -> Self {
        Self {
            byte_offset: self.byte_offset.saturating_add(bytes.len() as u64),
            line: self.line.saturating_add(Self::line_feeds(bytes)),
        }
    }

    /// Counts in blocks whose count fits a byte, which compiles to vector
    /// instructions.
    fn line_feeds(bytes: &[u8]) -> u64 {
        const BLOCK: usize = u8::MAX as usize;
        bytes
            .chunks(BLOCK)
            .map(|block| {
                let count: u8 = block.iter().map(|&byte| u8::from(byte == b'\n')).sum();
                u64::from(count)
            })
            .sum()
    }
}

impl fmt::Display for DocumentPosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}, byte {}", self.line, self.byte_offset)
    }
}

#[cfg(test)]
mod tests {
    use super::DocumentPosition;

    fn place(byte_offset: u64, line: u64) -> DocumentPosition {
        DocumentPosition::new(byte_offset, line.try_into().unwrap())
    }

    /// Spec: RDF 1.2 Concepts §1.9 — positions describe a concrete document,
    /// not an RDF value.
    #[test]
    fn a_line_ends_with_a_line_feed() {
        let start = DocumentPosition::START;
        assert_eq!(start, place(0, 1));
        assert_eq!(start.after(b""), start);
        assert_eq!(start.after(b"a\r\nb\rc\n"), place(7, 3));
        assert_eq!(start.after(b"a\r\nb").to_string(), "line 2, byte 4");
    }

    /// Spec: RDF 1.2 Concepts §1.9 — the division of the input into reads
    /// does not change a position.
    #[test]
    fn a_position_does_not_depend_on_the_division_into_blocks() {
        let text = "\n".repeat(700) + &"line of text\n".repeat(90);
        let whole = DocumentPosition::START.after(text.as_bytes());
        assert_eq!(whole, place(text.len() as u64, 791));
        for size in [1, 7, 254, 255, 256, 511] {
            let split = text
                .as_bytes()
                .chunks(size)
                .fold(DocumentPosition::START, DocumentPosition::after);
            assert_eq!(split, whole);
        }
    }

    /// Spec: RDF 1.2 Concepts §1.9 — serialized positions keep the line
    /// counted from one.
    #[test]
    fn a_position_round_trips_and_has_no_line_zero() {
        let position = place(12, 3);
        let text = serde_json::to_string(&position).unwrap();
        assert_eq!(text, r#"{"byte_offset":12,"line":3}"#);
        assert_eq!(
            serde_json::from_str::<DocumentPosition>(&text).unwrap(),
            position
        );
        assert!(serde_json::from_str::<DocumentPosition>(r#"{"byte_offset":0,"line":0}"#).is_err());
    }
}
