#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod blank_node;
mod blank_node_label;
mod blank_node_origin;
mod borrowed;
#[cfg(feature = "experimental-byte-literals")]
mod byte_literal;
mod dataset_item;
mod datatype_origin;
mod decode;
mod direction;
mod document_position;
mod error;
mod generalized;
mod language;
mod literal;
mod nesting;
mod order;
mod plain_literal;
#[cfg(test)]
mod profile_tests;
mod reification;
#[cfg(test)]
mod requirement_tests;
mod skolemization;
mod statement;
mod term;
mod traversal;
mod view;
mod vocabulary;

pub use blank_node::BlankNodeId;
pub use blank_node_label::BlankNodeLabel;
pub use blank_node_origin::BlankNodeOrigin;
#[cfg(feature = "experimental-byte-literals")]
pub use byte_literal::ByteLiteral;
pub use dataset_item::DatasetItem;
pub use datatype_origin::DatatypeOrigin;
pub use direction::BaseDirection;
pub use document_position::DocumentPosition;
pub use error::ModelError;
pub use generalized::{
    GeneralizedGraphName,
    GeneralizedQuad,
    GeneralizedTerm,
    GeneralizedTriple,
};
pub use language::{
    LanguageTag,
    LanguageTagError,
    LanguageTagErrorReason,
    SubtagIndex,
};
pub use literal::{
    Literal,
    LiteralFacets,
    LiteralMetadata,
};
pub use nesting::{
    MAX_TRIPLE_TERM_DEPTH,
    NestingDepth,
};
pub use plain_literal::{
    AmbiguousPlainLiteral,
    RDF_PLAIN_LITERAL,
};
pub use reification::Reification;
pub use skolemization::Skolemizer;
pub use statement::{
    GraphName,
    Quad,
    Triple,
};
pub use term::{
    NoExtension,
    Subject,
    Term,
};
pub use traversal::{
    TermRef,
    TermWalk,
};
pub use view::TermView;
pub use vocabulary::{
    RDF_DIR_LANG_STRING,
    RDF_LANG_STRING,
    RDF_NAMESPACE,
    RDF_REIFIES,
    XSD_STRING,
};

mod rdf11;
pub use rdf11::{
    Rdf11DatasetItem,
    Rdf11Literal,
    Rdf11Quad,
    Rdf11Term,
    Rdf11TermView,
    Rdf11Triple,
};
