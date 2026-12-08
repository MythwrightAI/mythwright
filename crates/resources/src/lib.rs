//! `resources`: what a resource is, wherever it is kept (card 865, the
//! design `docs/design/primitives.md`, §1).
//!
//! A resource is named by **its address**, which says every part outright
//! and is never read out of an id: `page:<topic id>`,
//! `table:<project>/<name>`, `record:<project>/<table>/<id>`, `channel:<id>`,
//! `repository:<project>` (its home folder), `library:<project>/<name>`,
//! `agent:<name>`, `process:<instance id>`, `project:<id>` and `type:<name>`. A project
//! is called a project wherever it is read, by people and in the code alike ([`addresses`]; card 940).
//!
//! **Resolving one** asks first whether the reader may read it: the type's
//! scope before anything is looked up, so that a reader without it learns
//! nothing of what is there, and then the type's own check, every refusal
//! of which is answered in the words of an address of nothing. What is
//! kept from somebody is never named to them ([`resolved`]).
//!
//! **Its routes** are a router of its own state ([`Handles`]), merged by
//! `api` under `/api/resources` behind one layer that says who is asking
//! ([`Caller`]); its refusals are answered exactly as `api`'s are
//! ([`Refused`]).
//!
//! **A workspace's tree** (card 865, G3; [`tree`]) arranges its projects, its own pages and channels, folders
//! of its own and links to any resource in the side panel; it is read and changed under `/api/workspaces/{id}/tree`
//! ([`trees`]), each change one write that says `workspace.arranged` ([`events`]).
//!
//! **Resource types** (card 865, G4; [`types`]) are tables with a shape people make: kept by name, mirrored as files
//! of the application project ([`typefile`]), read and written under `/api/types` ([`type_routes`]), and used in a
//! project through one door that declares the table as its type and applies its blueprint (`used`).
//!
//! **Agent templates** (card 870) are read and written under `/api/agent/templates` ([`template_routes`]) by the same
//! layer: what they are and who may use one is `shaped::templated`'s.

pub mod addresses;
mod arranged;
mod captured;
pub mod events;
pub mod frames;
mod http;
pub mod insights;
pub mod measuring;
mod resolved;
pub mod servicekeys;
pub mod telemetry;
mod templateroutes;
pub mod tree;
pub mod typefile;
mod typekept;
mod typeroutes;
pub mod types;
mod used;

pub use addresses::Address;
pub use http::{Caller, Handles, Refused, routes, trees};
pub use resolved::{Resolved, resolve};
pub use templateroutes::templates as template_routes;
pub use typeroutes::types as type_routes;
