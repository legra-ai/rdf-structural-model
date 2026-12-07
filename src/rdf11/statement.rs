//! Individual RDF 1.1 statements and graph declarations, without containers.
use borrow_or_share::Bos;
use iri_rfc3987::Iri;

use super::Rdf11Term;
use crate::{
    GraphName,
    Subject,
};

/// A position-typed RDF 1.1 triple with no nested triple object.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "Text: serde::Serialize",
        deserialize = "Text: serde::Deserialize<'de>, Iri<Text>: serde::Deserialize<'de>"
    )
)]
pub struct Rdf11Triple<Text: Bos<str> + AsRef<str> = String> {
    subject: Subject<Text>,
    predicate: Iri<Text>,
    object: Rdf11Term<Text>,
}
impl<Text: Bos<str> + AsRef<str>> Rdf11Triple<Text> {
    /// Construct from checked position-typed components.
    #[must_use]
    pub const fn new(
        subject: Subject<Text>,
        predicate: Iri<Text>,
        object: Rdf11Term<Text>,
    ) -> Self {
        Self {
            subject,
            predicate,
            object,
        }
    }
    /// Checked subject.
    #[must_use]
    pub const fn subject(&self) -> &Subject<Text> {
        &self.subject
    }
    /// Checked predicate.
    #[must_use]
    pub const fn predicate(&self) -> &Iri<Text> {
        &self.predicate
    }
    /// RDF 1.1 object.
    #[must_use]
    pub const fn object(&self) -> &Rdf11Term<Text> {
        &self.object
    }
    /// Consume without cloning any component.
    #[must_use]
    pub fn into_parts(self) -> (Subject<Text>, Iri<Text>, Rdf11Term<Text>) {
        (self.subject, self.predicate, self.object)
    }
}
/// A triple associated with its default or named graph.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "Text: serde::Serialize",
        deserialize = "Text: serde::Deserialize<'de>, Iri<Text>: serde::Deserialize<'de>"
    )
)]
pub struct Rdf11Quad<Text: Bos<str> + AsRef<str> = String> {
    triple: Rdf11Triple<Text>,
    graph: GraphName<Text>,
}
impl<Text: Bos<str> + AsRef<str>> Rdf11Quad<Text> {
    /// Associate a triple with a graph without allocating a dataset.
    #[must_use]
    pub const fn new(triple: Rdf11Triple<Text>, graph: GraphName<Text>) -> Self {
        Self { triple, graph }
    }
    /// The individual triple.
    #[must_use]
    pub const fn triple(&self) -> &Rdf11Triple<Text> {
        &self.triple
    }
    /// Default or named graph position.
    #[must_use]
    pub const fn graph(&self) -> &GraphName<Text> {
        &self.graph
    }
    /// Consume without cloning components.
    #[must_use]
    pub fn into_parts(self) -> (Rdf11Triple<Text>, GraphName<Text>) {
        (self.triple, self.graph)
    }
}
/// Graph existence or an asserted quad; repeated declarations are idempotent.
/// Consumers own graph catalogs, set semantics, ordering and storage.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "Text: serde::Serialize",
        deserialize = "Text: serde::Deserialize<'de>, Iri<Text>: serde::Deserialize<'de>"
    )
)]
pub enum Rdf11DatasetItem<Text: Bos<str> + AsRef<str> = String> {
    /// Declare a graph independently of its assertions, including empty graphs.
    Graph(GraphName<Text>),
    /// One assertion, which also implies its graph exists.
    Quad(Rdf11Quad<Text>),
}
impl<Text: Bos<str> + AsRef<str>> Rdf11DatasetItem<Text> {
    /// Declare a graph without requiring an assertion.
    #[must_use]
    pub const fn declare_graph(graph: GraphName<Text>) -> Self {
        Self::Graph(graph)
    }
    /// The graph named by the declaration or assertion.
    #[must_use]
    pub const fn graph(&self) -> &GraphName<Text> {
        match self {
            Self::Graph(graph) => graph,
            Self::Quad(quad) => quad.graph(),
        }
    }
    /// An asserted triple, absent for a graph declaration.
    #[must_use]
    pub const fn triple(&self) -> Option<&Rdf11Triple<Text>> {
        match self {
            Self::Graph(_) => None,
            Self::Quad(quad) => Some(quad.triple()),
        }
    }
}
impl<Text: Bos<str> + AsRef<str>> From<Rdf11Quad<Text>> for Rdf11DatasetItem<Text> {
    fn from(quad: Rdf11Quad<Text>) -> Self {
        Self::Quad(quad)
    }
}
impl Rdf11Triple<String> {
    /// Borrow all checked fields without copying text or allocation.
    #[must_use]
    pub fn as_ref(&self) -> Rdf11Triple<&str> {
        let subject = match &self.subject {
            Subject::Iri(iri) => Subject::Iri(iri.borrow()),
            Subject::BlankNode(blank) => Subject::BlankNode(blank.as_ref()),
            Subject::Extension(extension) => match *extension {},
        };
        Rdf11Triple::new(subject, self.predicate.borrow(), self.object.as_ref())
    }
}
impl Rdf11Quad<String> {
    /// Borrow all checked fields without copying text or allocation.
    #[must_use]
    pub fn as_ref(&self) -> Rdf11Quad<&str> {
        Rdf11Quad::new(self.triple.as_ref(), borrow_graph(&self.graph))
    }
}
impl Rdf11DatasetItem<String> {
    /// Borrow declarations and assertions without copying text or allocation.
    #[must_use]
    pub fn as_ref(&self) -> Rdf11DatasetItem<&str> {
        match self {
            Self::Graph(graph) => Rdf11DatasetItem::Graph(borrow_graph(graph)),
            Self::Quad(quad) => Rdf11DatasetItem::Quad(quad.as_ref()),
        }
    }
}
fn borrow_graph(graph: &GraphName) -> GraphName<&str> {
    match graph {
        GraphName::Default => GraphName::Default,
        GraphName::Iri(iri) => GraphName::Iri(iri.borrow()),
        GraphName::BlankNode(blank) => GraphName::BlankNode(blank.as_ref()),
        GraphName::Extension(extension) => match *extension {},
    }
}
