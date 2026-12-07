//! Revision-specific RDF 1.1 values that coexist with checked RDF 1.2 values.
mod literal;
mod statement;
mod term;
pub use literal::Rdf11Literal;
pub use statement::{
    Rdf11DatasetItem,
    Rdf11Quad,
    Rdf11Triple,
};
pub use term::{
    Rdf11Term,
    Rdf11TermView,
};

#[cfg(test)]
mod tests;
