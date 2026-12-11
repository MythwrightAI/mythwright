//! A page as plain values (the code's topic): what a page says of itself,
//! how its title is told from another's, what a change of it comes to and
//! where a reply goes among the others; its tree (`topics::tree`), its
//! cover, settings and links, and its tables and what is held in them.
//!
//! It stands on nothing in the workspace, and is below `kernel`, which
//! offers it under the name it always had (`kernel::topics`) and keeps a
//! page's visuals beside it (`kernel::topics::visual`), which are said in
//! words of `kernel`'s own: split out of `kernel` to keep that crate under
//! its size (card 1134). Its cases are in the kernel's suite.

pub mod topics;
