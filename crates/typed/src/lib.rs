//! A table as plain values: what a collection is and where its records
//! are kept (`Collection`, `Store`), what its records are made of and
//! whether what is written fits (`fields`), what giving a field a value
//! takes (`takes`, `stood`), what an event of a record carries of it
//! (`fieldsaid`) and which of its earlier words a change keeps
//! (`earlier`), what a behaviour says a collection is and
//! what reading or changing one takes (`declared`), the rows a row
//! waits on and those it blocks (`depends`), its views (`views`), the
//! names one may say where it is sent (`sent`) and whose each is (`whose`),
//! how it is shown (`shown`), what somebody chose of its columns
//! (`chosen`) and where they stand (`placed`), what acts on its rows by itself (`automations`), what a
//! column that is pressed does (`button`), what fills its rows from
//! elsewhere (`contract`) and when a file of them is read again (`when`),
//! a file's columns guessed (`guessed`), a row's page (`paged`) and the
//! columns a filter is asked of (`held`), what a behaviour's step did to a
//! row and who the row is credited to (`through`), who alone writes the rows of
//! a table kept by what keeps it (`kept`), what a change to a row was in words
//! (`came`), the blueprints a row names to be begun (`begins`), the icon a field declares (`icons`), the
//! colours of a choice's options (`hues`), what a column and its options
//! say of themselves (`described`), what a number may be (`within`), how a
//! record kept as a file is known (`documents`, `mockups`), and the
//! records this program itself reads, field by field (`models`); and
//! the plain words and figures of a board's cards (`boarded`), why a closed card was closed (`closing`), and where a
//! card's change can be tried (`tried`).
//!
//! None of it asks anything of a database, a journal or a project's
//! files: the studio keeps the tables and asks this of them, and offers
//! it under the names it had there (`studio::collections`,
//! `studio::models`, `studio::shown`).

pub mod automations;
pub mod begins;
pub mod boarded;
pub mod button;
pub mod came;
pub mod changed;
pub mod charted;
pub mod chosen;
pub mod closing;
mod collection;
pub mod coloured;
pub mod columned;
pub mod contract;
pub mod dated;
pub mod declared;
pub mod depends;
pub mod described;
pub mod documents;
pub mod earlier;
pub mod eased;
pub mod fields;
pub mod fieldsaid;
pub mod forms;
pub mod guards;
pub mod guessed;
pub mod held;
pub mod hues;
pub mod icons;
pub mod kept;
pub mod mockups;
pub mod models;
pub mod named;
pub mod paged;
pub mod parts;
pub mod placed;
pub mod queried;
pub mod reshaped;
pub mod rows;
pub mod run_mode;
pub mod runs_kept;
pub mod sent;
pub mod shipped;
pub mod shown;
pub mod stood;
pub mod takes;
pub mod through;
pub mod topicrow;
pub mod tried;
pub mod typedrule;
pub mod views;
pub mod when;
pub mod whose;
pub mod within;
pub mod written;

pub use collection::{Collection, FieldsKept, LAYOUTS, STAMPS, Store};
pub use declared::Spec;
pub use fields::{Field, KINDS, Takes};
pub use views::View;

/// The name of the collection that is a project's board.
pub const BOARD: &str = "board";
