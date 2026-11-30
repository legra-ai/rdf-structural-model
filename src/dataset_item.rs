//! Individual dataset declarations and statements, without a dataset container.

use borrow_or_share::Bos;
use iri_rfc3987::Iri;

use crate::{
    GraphName,
    NoExtension,
    Quad,
    Triple,
};

/// One declarative item in a dataset description.
///
/// A graph declaration records existence independently of any statements, so
/// empty named graphs are not lost in a quad-only representation. A quad also
/// implies its graph exists. Declarations do not assert triples or require a
/// graph to remain empty; multiple declarations have no additional graph-level
/// meaning. Item order does not define a transaction or update protocol.
///
/// Consumers own collection-level graph uniqueness, duplicate elimination and
/// storage. This type neither allocates a dataset nor creates identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "Text: serde::Serialize, Extension: serde::Serialize",
        deserialize = "Text: serde::Deserialize<'de>, Iri<Text>: serde::Deserialize<'de>, Extension: serde::Deserialize<'de>"
    )
)]
pub enum DatasetItem<Text: Bos<str> + AsRef<str> = String, Extension = NoExtension> {
    /// Declare that this graph exists, including when it has no quads.
    Graph(GraphName<Text, Extension>),
    /// One statement in the indicated graph.
    Quad(Quad<Text, Extension>),
}

impl<Text: Bos<str> + AsRef<str>, Extension> DatasetItem<Text, Extension> {
    /// Declare graph existence without asserting a statement.
    #[must_use]
    pub const fn declare_graph(graph: GraphName<Text, Extension>) -> Self {
        Self::Graph(graph)
    }

    /// The graph declared by this item or containing its statement.
    #[must_use]
    pub const fn graph(&self) -> &GraphName<Text, Extension> {
        match self {
            Self::Graph(graph) => graph,
            Self::Quad(quad) => quad.graph(),
        }
    }

    /// The statement, if this item is a quad rather than a graph declaration.
    #[must_use]
    pub const fn triple(&self) -> Option<&Triple<Text, Extension>> {
        match self {
            Self::Graph(_) => None,
            Self::Quad(quad) => Some(quad.triple()),
        }
    }
}

impl<Text: Bos<str> + AsRef<str>, Extension> From<Quad<Text, Extension>>
    for DatasetItem<Text, Extension>
{
    fn from(quad: Quad<Text, Extension>) -> Self {
        Self::Quad(quad)
    }
}

impl<Extension> DatasetItem<String, Extension> {
    /// Borrow text and extension payloads without copying lexical bytes.
    ///
    /// As with [`Quad::as_ref`], nested triple terms allocate structural boxes.
    #[must_use]
    pub fn as_ref(&self) -> DatasetItem<&str, &Extension> {
        match self {
            Self::Graph(graph) => DatasetItem::Graph(graph.as_ref()),
            Self::Quad(quad) => DatasetItem::Quad(quad.as_ref()),
        }
    }
}
