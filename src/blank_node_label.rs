//! Labels of blank nodes that every concrete syntax can write.

use std::fmt::Write as _;

use crate::BlankNodeOrigin;

/// The label that a reader gives a blank node of a document.
///
/// Each label is valid in N-Triples, N-Quads, Turtle, `TriG`, RDF/XML
/// and JSON-LD, so a program can write what it read with the labels kept. It
/// follows from the value here alone: the same document gives the same labels
/// in every read, two different nodes of a document never get the same label,
/// and a reader remembers nothing for that.
///
/// # Writing the same file again
///
/// A program that keeps a made label writes `_:_-7` for `[]`. In that file
/// the label is the document's own, so the next read gives `_-d_-7`, and the
/// one after that `_-d_-d_-7`. The graph stays the same, but the file changes
/// and grows each time. No rule can avoid this for every label without
/// remembering all labels of the document.
///
/// So a formatter, or another program that must write the same file again,
/// doesn't keep a label whose [`origin`](Self::origin) is
/// [`BlankNodeOrigin::Anonymous`]. It writes `[]`, or numbers these nodes in
/// the order of its output.
///
/// ```
/// use rdf_structural_model::BlankNodeLabel;
///
/// assert_eq!(BlankNodeLabel::Anonymous(7).to_string(), "_-7");
/// assert_eq!(BlankNodeLabel::Document("x").to_string(), "x");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlankNodeLabel<'a> {
    /// A node that the document doesn't name. The reader numbers these nodes,
    /// each with a number of its own.
    Anonymous(u64),
    /// The node that the document names, without `_:`.
    ///
    /// The label stays as it is, with two exceptions. One that starts with
    /// [`BlankNodeLabel::RESERVED`] gets `_-d` in front. One that some syntax
    /// can't write, such as `1` in RDF/XML, becomes `_-x` and its bytes in
    /// hexadecimal.
    Document(&'a str),
}

impl BlankNodeLabel<'_> {
    /// What a label starts with that isn't the document's own as it is.
    pub const RESERVED: &'static str = "_-";

    /// After [`Self::RESERVED`]: a label of the document that starts with it.
    const KEPT: char = 'd';

    /// After [`Self::RESERVED`]: a label in hexadecimal.
    const HEXADECIMAL: char = 'x';

    /// Whether [`Self::Document`] changes `label` because of how it starts.
    ///
    /// A reader whose syntax has only labels that it wants to keep needs to
    /// ask no more than this for each of them.
    #[must_use]
    #[inline]
    pub fn is_reserved(label: &str) -> bool {
        label.starts_with(Self::RESERVED)
    }

    /// Whether the reader that gave `label` made it for a node that the
    /// document doesn't name, or has it from the document.
    ///
    /// Ask this only for a label of a reader that uses this type. In the text
    /// of a document, `_-7` is a name like any other.
    #[must_use]
    #[inline]
    pub fn origin(label: &str) -> BlankNodeOrigin {
        match label.strip_prefix(Self::RESERVED) {
            Some(rest) if !rest.starts_with([Self::KEPT, Self::HEXADECIMAL]) => {
                BlankNodeOrigin::Anonymous
            }
            _ => BlankNodeOrigin::Labelled,
        }
    }

    /// Append the label to `text`, which a reader can use again and again.
    #[inline]
    pub fn push_onto(self, text: &mut String) {
        match self {
            Self::Anonymous(number) => {
                text.push_str(Self::RESERVED);
                Self::push_decimal(number, text);
            }
            Self::Document(label) if !Self::is_writable(label) => {
                text.reserve(Self::RESERVED.len() + 1 + 2 * label.len());
                text.push_str(Self::RESERVED);
                text.push(Self::HEXADECIMAL);
                for byte in label.bytes() {
                    write!(text, "{byte:02x}").expect("a string takes all text");
                }
            }
            Self::Document(label) => {
                if Self::is_reserved(label) {
                    text.push_str(Self::RESERVED);
                    text.push(Self::KEPT);
                }
                text.push_str(label);
            }
        }
    }

    /// Without the formatter, which costs more than the rest of the label.
    fn push_decimal(number: u64, text: &mut String) {
        let mut digits = [0; 20];
        let mut at = digits.len();
        let mut rest = number;
        loop {
            at -= 1;
            digits[at] = b'0' + (rest % 10) as u8;
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        text.push_str(std::str::from_utf8(&digits[at..]).expect("ASCII digits"));
    }

    /// Whether `label` is an XML `NCName` that doesn't end with a dot. Each
    /// such name is a `BLANK_NODE_LABEL` of Turtle and N-Triples too.
    fn is_writable(label: &str) -> bool {
        let mut characters = label.chars();
        characters.next().is_some_and(Self::starts_name)
            && characters.all(Self::continues_name)
            && !label.ends_with('.')
    }

    const fn starts_name(character: char) -> bool {
        matches!(character,
            'A'..='Z' | '_' | 'a'..='z'
            | '\u{c0}'..='\u{d6}' | '\u{d8}'..='\u{f6}' | '\u{f8}'..='\u{2ff}'
            | '\u{370}'..='\u{37d}' | '\u{37f}'..='\u{1fff}' | '\u{200c}'..='\u{200d}'
            | '\u{2070}'..='\u{218f}' | '\u{2c00}'..='\u{2fef}' | '\u{3001}'..='\u{d7ff}'
            | '\u{f900}'..='\u{fdcf}' | '\u{fdf0}'..='\u{fffd}' | '\u{10000}'..='\u{effff}')
    }

    const fn continues_name(character: char) -> bool {
        Self::starts_name(character)
            || matches!(character,
                '-' | '.' | '0'..='9' | '\u{b7}' | '\u{300}'..='\u{36f}' | '\u{203f}'..='\u{2040}')
    }
}

impl std::fmt::Display for BlankNodeLabel<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut text = String::new();
        self.push_onto(&mut text);
        f.write_str(&text)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use proptest::prelude::*;

    use super::BlankNodeLabel;
    use crate::BlankNodeOrigin;

    fn document(label: &str) -> String {
        BlankNodeLabel::Document(label).to_string()
    }

    #[test]
    fn labels_that_every_syntax_can_write_stay_as_they_are() {
        for label in ["x", "_", "b0", "a.b-c", "é", "a\u{b7}", "_x-", "g12"] {
            assert_eq!(document(label), label);
            assert_eq!(BlankNodeLabel::origin(label), BlankNodeOrigin::Labelled);
        }
    }

    #[test]
    fn other_labels_are_changed_so_that_they_can_be_written() {
        for (label, expected) in [
            ("", "_-x"),
            ("1", "_-x31"),
            ("a.", "_-x612e"),
            ("a/b", "_-x612f62"),
            ("a:b", "_-x613a62"),
            ("a b", "_-x612062"),
            ("-a", "_-x2d61"),
            ("_-7", "_-d_-7"),
            ("_-7.", "_-x5f2d372e"),
            ("_-d_-7", "_-d_-d_-7"),
        ] {
            assert_eq!(document(label), expected);
            assert_eq!(BlankNodeLabel::origin(expected), BlankNodeOrigin::Labelled);
        }
    }

    #[test]
    fn nodes_without_a_name_are_numbered() {
        for (number, expected) in [
            (0, "_-0"),
            (10, "_-10"),
            (u64::MAX, "_-18446744073709551615"),
        ] {
            assert_eq!(BlankNodeLabel::Anonymous(number).to_string(), expected);
            assert_eq!(BlankNodeLabel::origin(expected), BlankNodeOrigin::Anonymous);
        }
    }

    #[test]
    fn a_kept_label_is_the_documents_own_in_the_next_read() {
        let made = BlankNodeLabel::Anonymous(7).to_string();
        let second = document(&made);
        let third = document(&second);
        assert_eq!([&*second, &*third], ["_-d_-7", "_-d_-d_-7"]);
        assert_eq!(BlankNodeLabel::origin(&made), BlankNodeOrigin::Anonymous);
        assert_eq!(BlankNodeLabel::origin(&second), BlankNodeOrigin::Labelled);
    }

    #[test]
    fn a_label_is_appended() {
        let mut text = String::from("_:");
        BlankNodeLabel::Anonymous(3).push_onto(&mut text);
        assert_eq!(text, "_:_-3");
    }

    proptest! {
        #[test]
        fn every_label_is_writable_and_different(
            labels in proptest::collection::hash_set("(_-)?[dx]?(\\PC|[0-9a-f._-]){0,6}", 0..40),
            numbers in proptest::collection::hash_set(0_u64..100, 0..40),
        ) {
            let count = labels.len() + numbers.len();
            let made: HashSet<String> = labels
                .iter()
                .map(|label| document(label))
                .chain(numbers.into_iter().map(|it| BlankNodeLabel::Anonymous(it).to_string()))
                .collect();
            prop_assert_eq!(made.len(), count);
            for label in made {
                prop_assert!(BlankNodeLabel::is_writable(&label), "{}", label);
            }
        }
    }
}
