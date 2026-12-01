//! Borrowed structural occurrences, without collecting graph-sized relations.

mod query;
mod walk;

pub use walk::{
    TermRef,
    TermWalk,
};
