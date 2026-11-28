//! How a package's manifest is read: the text as a tree with where each
//! thing is ([`syntax`]), what is said of something wrong in it
//! ([`diag`]), and what is written inside its values, an expression in
//! `${ ... }` ([`expr`]) and text with such holes in it ([`template`]),
//! which a package's agent and its declared actions are written with.
//!
//! It is what is left of the language blueprints were written in, kept for
//! the manifests packages are written in until those say what they do
//! another way.

pub mod diag;
pub mod expr;
pub mod syntax;
pub mod template;
