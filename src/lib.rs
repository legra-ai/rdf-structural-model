#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod blank_node;
mod borrowed;
#[cfg(feature = "experimental-byte-literals")]
mod byte_literal;
mod dataset_item;
mod decode;
mod direction;
mod error;
mod generalized;
mod language;
mod literal;
mod nesting;
mod order;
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
#[cfg(feature = "experimental-byte-literals")]
pub use byte_literal::ByteLiteral;
pub use dataset_item::DatasetItem;
pub use direction::BaseDirection;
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
