//! Explicit value-by-value RDF blank-node replacement.

use borrow_or_share::Bos;
use iri_rfc3987::Iri;

use crate::{
    BlankNodeId,
    DatasetItem,
    GraphName,
    ModelError,
    Quad,
    Subject,
    Term,
    Triple,
};

/// A stateless mapping into a caller-reserved recognizable Skolem namespace.
///
/// The caller MUST control the authority and reserve this namespace exclusively
/// for this mapping, fresh against existing IRIs and other producers. This type
/// validates syntax and guarantees injectivity within the namespace; it cannot
/// verify ownership or global freshness against any pre-existing IRI, including
/// predicates, graph names and nested terms. Scope identifies the input blank
/// domain, not an individual graph. Reuse the same namespace for the same
/// intended blank-node domain across streamed statements.
///
/// The namespace is HTTP(S), with path `/.well-known/genid/<token>/`, where
/// `<token>` is nonempty ASCII alphanumerics, hyphens or underscores. Each
/// generated suffix is lowercase UTF-8 hex(scope), `/`, UTF-8 hex(label). This
/// preserves exact scoped identity without normalization, hashing or a
/// registry. Hex encoding is reversible and is not a privacy mechanism.
///
/// This is an explicit RDF transformation, not existential witness allocation
/// or graph canonicalization. Standard owned values only are transformed;
/// opaque extensions require application-defined semantics.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "Iri<String>", into = "Iri<String>")]
pub struct Skolemizer {
    namespace: Iri<String>,
}

impl Skolemizer {
    /// Configure a namespace whose ownership and freshness the caller assures.
    ///
    /// # Errors
    /// Returns [`ModelError::InvalidSkolemNamespace`] for a namespace outside
    /// the documented HTTP(S) well-known shape.
    pub fn try_new(namespace: Iri<String>) -> Result<Self, ModelError> {
        let (scheme, rest) = namespace
            .as_str()
            .split_once("://")
            .ok_or(ModelError::InvalidSkolemNamespace)?;
        let (authority, path) = rest
            .split_once('/')
            .ok_or(ModelError::InvalidSkolemNamespace)?;
        let token = path
            .strip_prefix(".well-known/genid/")
            .and_then(|value| value.strip_suffix('/'))
            .ok_or(ModelError::InvalidSkolemNamespace)?;
        if !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
            || namespace.as_str().contains(['?', '#'])
            || authority.is_empty()
            || authority.starts_with(':')
            || authority.contains('@')
            || token.is_empty()
            || !token
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(ModelError::InvalidSkolemNamespace);
        }
        Ok(Self { namespace })
    }

    /// The caller-reserved namespace, including its terminal slash.
    #[must_use]
    pub const fn namespace(&self) -> &Iri<String> {
        &self.namespace
    }

    /// Map one scoped blank identity, including borrowed identifiers.
    ///
    /// The mapping is injective within this namespace and independent of input
    /// order. Only the resulting IRI is allocated; no identity map is retained.
    ///
    /// # Panics
    /// Panics if the IRI parser rejects a validated namespace followed by
    /// hexadecimal path segments, indicating an internal invariant violation.
    #[must_use]
    pub fn iri<Text: Bos<str> + AsRef<str>>(&self, blank: &BlankNodeId<Text>) -> Iri<String> {
        let mut value = self.namespace.as_str().to_owned();
        Self::append_hex(&mut value, blank.scope().as_str());
        value.push('/');
        Self::append_hex(&mut value, blank.label());
        Iri::parse_owned(value)
            .expect("validated namespace plus hexadecimal path segments is an IRI")
    }

    fn append_hex(output: &mut String, text: &str) {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        for byte in text.bytes() {
            output.push(char::from(HEX[usize::from(byte >> 4)]));
            output.push(char::from(HEX[usize::from(byte & 15)]));
        }
    }

    /// Replace all standard blank-node occurrences in a term, consuming it.
    /// Literal lexical bytes and metadata, and pre-existing IRIs, are retained.
    ///
    /// # Errors
    /// Returns [`ModelError::NestingTooDeep`] before recursive replacement if
    /// any component exceeds the model's decoding limit.
    pub fn term(&self, term: Term) -> Result<Term, ModelError> {
        term.walk().try_for_each(|value| value.map(|_| ()))?;
        Ok(self.term_checked(term))
    }

    /// Replace all blank nodes in a triple, including nested triple terms.
    ///
    /// # Errors
    /// Returns [`ModelError::NestingTooDeep`] before recursive replacement.
    pub fn triple(&self, triple: Triple) -> Result<Triple, ModelError> {
        triple.walk().try_for_each(|value| value.map(|_| ()))?;
        Ok(self.triple_checked(triple))
    }

    /// Replace blank nodes in the statement and its graph name.
    ///
    /// # Errors
    /// Returns [`ModelError::NestingTooDeep`] for an oversized statement.
    pub fn quad(&self, quad: Quad) -> Result<Quad, ModelError> {
        let (triple, graph) = quad.into_parts();
        Ok(Quad::new(self.triple(triple)?, self.graph_name(graph)))
    }

    /// Replace a blank graph name; the default graph remains unnamed.
    #[must_use]
    pub fn graph_name(&self, graph: GraphName) -> GraphName {
        match graph {
            GraphName::BlankNode(blank) => GraphName::Iri(self.iri(&blank)),
            GraphName::Default | GraphName::Iri(_) => graph,
            GraphName::Extension(never) => match never {},
        }
    }

    /// Transform a single graph declaration or quad without collecting a
    /// dataset.
    ///
    /// # Errors
    /// Returns [`ModelError::NestingTooDeep`] for an oversized statement.
    pub fn dataset_item(&self, item: DatasetItem) -> Result<DatasetItem, ModelError> {
        match item {
            DatasetItem::Graph(graph) => Ok(DatasetItem::Graph(self.graph_name(graph))),
            DatasetItem::Quad(quad) => self.quad(quad).map(DatasetItem::Quad),
        }
    }

    fn term_checked(&self, term: Term) -> Term {
        match term {
            Term::BlankNode(blank) => Term::Iri(self.iri(&blank)),
            Term::Triple(triple) => Term::triple(self.triple_checked(*triple)),
            Term::Iri(_) | Term::Literal(_) => term,
            Term::Extension(never) => match never {},
        }
    }

    fn triple_checked(&self, triple: Triple) -> Triple {
        let (subject, predicate, object) = triple.into_parts();
        let subject = match subject {
            Subject::BlankNode(blank) => Subject::Iri(self.iri(&blank)),
            Subject::Iri(_) => subject,
            Subject::Extension(never) => match never {},
        };
        Triple::new(subject, predicate, self.term_checked(object))
    }
}

impl TryFrom<Iri<String>> for Skolemizer {
    type Error = ModelError;
    fn try_from(value: Iri<String>) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}

impl From<Skolemizer> for Iri<String> {
    fn from(value: Skolemizer) -> Self {
        value.namespace
    }
}
