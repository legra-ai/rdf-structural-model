//! The literals that `rdf:PlainLiteral` stands for.

use crate::{
    LanguageTag,
    Literal,
};

/// The datatype IRI `rdf:PlainLiteral`
/// ([specification](https://www.w3.org/TR/rdf-plain-literal/)).
pub const RDF_PLAIN_LITERAL: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#PlainLiteral";

/// A text of `rdf:PlainLiteral` that can be read in two ways, in a syntax that
/// has a place of its own for the language and where none was given.
///
/// By [§3 of its specification](https://www.w3.org/TR/rdf-plain-literal/#Definition_of_the_rdf:PlainLiteral_Datatype)
/// `pl@fr` is the text `pl` in French. But programs also write a text without
/// a language with this datatype as it is, and then `pl@fr` is all text.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AmbiguousPlainLiteral {
    /// The text ends in `@` and a language tag.
    #[error(
        "the rdf:PlainLiteral ends in @{}: that is its language, or a part of its text",
        .0.as_str()
    )]
    Language(LanguageTag),
    /// The text ends in `@`, which says that it has no language.
    #[error(
        "the rdf:PlainLiteral ends in @: that says that it has no language, or is a part of its text"
    )]
    EmptyLanguage,
}

/// What follows the last `@` of an `rdf:PlainLiteral`.
enum Ending {
    /// A language tag.
    Language(LanguageTag),
    /// Nothing.
    EmptyLanguage,
    /// Something else, or there is no `@`: all of it is text.
    Text,
}

impl Ending {
    fn of(lexical: &str) -> Self {
        match lexical.rsplit_once('@') {
            Some((_, "")) => Self::EmptyLanguage,
            // Checked before it is copied: the ending can be most of a long
            // text.
            Some((_, tag)) if LanguageTag::try_new(tag).is_ok() => {
                LanguageTag::try_new(tag.to_owned()).map_or(Self::Text, Self::Language)
            }
            _ => Self::Text,
        }
    }
}

impl Literal<String> {
    /// The literal that `lexical` stands for with the datatype
    /// `rdf:PlainLiteral`: `tea@en` is `"tea"@en`, and `tea@` is `"tea"`.
    ///
    /// RDF has no literals with this datatype: programs
    /// [must write](https://www.w3.org/TR/rdf-plain-literal/#Syntax_for_rdf:PlainLiteral_Literals)
    /// the plain literal instead. So a reader of a syntax that has them, such
    /// as OWL functional syntax, calls this for every literal with the datatype
    /// [`RDF_PLAIN_LITERAL`]. The datatype itself, as the range of a property
    /// for example, is not a literal and stays.
    ///
    /// Do not call it in a reader of an RDF syntax, such as Turtle. There a
    /// term comes back exactly as it was written, also with this datatype.
    ///
    /// The last `@` counts: `a@b@en` is `"a@b"@en`. The language tag keeps its
    /// spelling. A text without `@`, or with something else than a language tag
    /// after the last one, is outside the
    /// [lexical space](https://www.w3.org/TR/rdf-plain-literal/#Definition_of_the_rdf:PlainLiteral_Datatype).
    /// Programs write such literals, so it is taken as the text that it is:
    /// `jane.doe@example.com` stays whole. But `jane@home` is `"jane"@home`,
    /// because `home` is a well-formed language tag.
    ///
    /// The OWL API reads `jane.doe@example.com` in OWL functional and
    /// Manchester syntax as `jane.doe` in the language `example.com`. This
    /// method differs on purpose, because that is no language tag.
    ///
    /// ```
    /// use rdf_structural_model::{
    ///     LanguageTag,
    ///     Literal,
    /// };
    ///
    /// let english = LanguageTag::try_new("en".to_owned())?;
    /// assert_eq!(
    ///     Literal::from_plain_literal("tea@en"),
    ///     Literal::language_tagged("tea", english)
    /// );
    /// assert_eq!(Literal::from_plain_literal("tea@"), Literal::string("tea"));
    /// assert_eq!(Literal::from_plain_literal("tea"), Literal::string("tea"));
    /// # Ok::<(), rdf_structural_model::ModelError>(())
    /// ```
    #[must_use]
    pub fn from_plain_literal(lexical: impl Into<String>) -> Self {
        let mut lexical = lexical.into();
        match Ending::of(&lexical) {
            Ending::Language(language) => {
                lexical.truncate(lexical.len() - language.as_str().len() - 1);
                Self::language_tagged(lexical, language)
            }
            Ending::EmptyLanguage => {
                lexical.pop();
                Self::string(lexical)
            }
            Ending::Text => Self::string(lexical),
        }
    }

    /// The same as [`from_plain_literal`](Self::from_plain_literal), for a
    /// syntax that has a place of its own for the language, where none was
    /// given: `xml:lang` in OWL/XML.
    ///
    /// All of `lexical` is then the text, unless it ends as an
    /// `rdf:PlainLiteral` with a language does. Nobody can say what the author
    /// of such a literal meant, so it is an error.
    ///
    /// ```
    /// use rdf_structural_model::Literal;
    ///
    /// assert_eq!(
    ///     Literal::from_plain_literal_without_language("tea"),
    ///     Ok(Literal::string("tea"))
    /// );
    /// assert!(Literal::from_plain_literal_without_language("tea@en").is_err());
    /// ```
    ///
    /// # Errors
    /// [`AmbiguousPlainLiteral`] when `lexical` ends in `@`, or in `@` and a
    /// language tag.
    pub fn from_plain_literal_without_language(
        lexical: impl Into<String>,
    ) -> Result<Self, AmbiguousPlainLiteral> {
        let lexical = lexical.into();
        match Ending::of(&lexical) {
            Ending::Language(language) => Err(AmbiguousPlainLiteral::Language(language)),
            Ending::EmptyLanguage => Err(AmbiguousPlainLiteral::EmptyLanguage),
            Ending::Text => Ok(Self::string(lexical)),
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{
        AmbiguousPlainLiteral,
        RDF_PLAIN_LITERAL,
    };
    use crate::{
        LanguageTag,
        Literal,
        LiteralFacets,
        RDF_NAMESPACE,
    };

    fn tag(spelling: &str) -> LanguageTag {
        LanguageTag::try_new(spelling.to_owned()).unwrap()
    }

    /// Each text with the literal that it stands for: the text and the
    /// spelling of the language tag.
    // bounded: one row for each kind of text.
    const FORMS: [(&str, &str, Option<&str>); 21] = [
        ("tea@en", "tea", Some("en")),
        ("tea@EN-us", "tea", Some("EN-us")),
        ("a@b@en", "a@b", Some("en")),
        ("pl@fr", "pl", Some("fr")),
        ("@en", "", Some("en")),
        ("tea @en", "tea ", Some("en")),
        ("a@x-a", "a", Some("x-a")),
        ("tea@", "tea", None),
        ("tea@@", "tea@", None),
        ("@", "", None),
        // Outside the lexical space.
        ("tea", "tea", None),
        ("", "", None),
        ("jane.doe@example.com", "jane.doe@example.com", None),
        ("tea @ noon", "tea @ noon", None),
        ("tea@en ", "tea@en ", None),
        ("a@en-", "a@en-", None),
        ("a@en_US", "a@en_US", None),
        ("a@x", "a@x", None),
        ("a@é", "a@é", None),
        ("a@de-1901-1901", "a@de-1901-1901", None),
        // `home` has the form of a language tag.
        ("jane@home", "jane", Some("home")),
    ];

    /// Spec: rdf:PlainLiteral §3, the lexical space and its mapping.
    #[test]
    fn a_text_stands_for_a_literal_with_or_without_a_language() {
        for (lexical, text, language) in FORMS {
            let literal = Literal::from_plain_literal(lexical);
            let expected = match language {
                Some(spelling) => Literal::language_tagged(text, tag(spelling)),
                None => Literal::string(text),
            };
            assert_eq!(literal, expected, "{lexical:?}");
            // Equality ignores the case of a tag; the spelling stays.
            let spelling = match literal.metadata().facets() {
                LiteralFacets::Language(found) => Some(found.as_str()),
                _ => None,
            };
            assert_eq!(spelling, language, "{lexical:?}");
        }
    }

    #[test]
    fn without_a_language_only_a_text_with_one_reading_is_a_literal() {
        for (lexical, text, language) in FORMS {
            let expected = match language {
                Some(spelling) => Err(AmbiguousPlainLiteral::Language(tag(spelling))),
                None if text == lexical => Ok(Literal::string(lexical)),
                None => Err(AmbiguousPlainLiteral::EmptyLanguage),
            };
            let literal = Literal::from_plain_literal_without_language(lexical);
            assert_eq!(literal, expected, "{lexical:?}");
        }
    }

    #[test]
    fn the_error_names_the_ending() {
        for (lexical, message) in [
            (
                "pl@fr",
                "the rdf:PlainLiteral ends in @fr: that is its language, or a part of its text",
            ),
            (
                "tea@",
                "the rdf:PlainLiteral ends in @: that says that it has no language, or is a \
                 part of its text",
            ),
        ] {
            let error = Literal::from_plain_literal_without_language(lexical).unwrap_err();
            assert_eq!(error.to_string(), message);
        }
    }

    #[test]
    fn the_datatype_is_in_the_rdf_namespace() {
        assert_eq!(
            RDF_PLAIN_LITERAL.strip_prefix(RDF_NAMESPACE),
            Some("PlainLiteral")
        );
    }

    proptest! {
        /// Spec: rdf:PlainLiteral §4: every plain literal has a form with the
        /// datatype, and it gives the same literal back.
        #[test]
        fn the_form_of_each_literal_gives_it_back(
            text in "[a-z@é \\-]{0,12}",
            spelling in proptest::option::of("[A-Za-z]{2,3}(-[A-Z]{2})?"),
        ) {
            let literal = match &spelling {
                Some(spelling) => Literal::language_tagged(text.clone(), tag(spelling)),
                None => Literal::string(text.clone()),
            };
            let lexical = format!("{text}@{}", spelling.unwrap_or_default());
            prop_assert_eq!(Literal::from_plain_literal(lexical), literal);
        }

        /// Where the second reading gives a literal, it is that of the first
        /// and all of the text; it refuses exactly where the first takes
        /// something from the text.
        #[test]
        fn the_two_readings_agree(lexical in "[a-zA-Z0-9@é \\-]{0,16}") {
            let literal = Literal::from_plain_literal(lexical.clone());
            if let Ok(same) = Literal::from_plain_literal_without_language(lexical.clone()) {
                prop_assert_eq!(same.lexical(), lexical.as_str());
                prop_assert_eq!(same, literal);
            } else {
                prop_assert_ne!(literal.lexical(), lexical.as_str());
            }
        }
    }
}
