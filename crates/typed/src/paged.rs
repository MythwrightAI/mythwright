//! A row's page (card 1114, decision 0022): as Notion's database rows are pages, every row of a table the factory's
//! journal keeps has a page of writing under its properties, kept in the row as a document field no table declares,
//! [`PAGE`]. It is the row's: written with the row's other fields and at every door that writes them, kept in its
//! history and its earlier text, searched as its words are, carried by the Trash, a copy and a move with the row, and
//! read and written by whoever may read and write the row.
//!
//! Not every table has one ([`Paged`]): a board's card, a page of a wiki and a library's document are pages already
//! (their `body`, their file), a mockup is its folder, and a table that declares a field called [`PAGE`] keeps it as
//! its own. A table whose rows are kept outside the factory (as files, by a store service) has nowhere to keep one,
//! and says so where one is written. A table whose rows are written only by what keeps it (a pipeline's,
//! `crate::kept`) has one that is read, and written only by what keeps it, as its other fields are.

use std::borrow::Cow;
use std::sync::LazyLock;

use crate::fields::Field;
use crate::{Collection, Store};

/// What a row's page is called: the field of its data it is kept in, and what people read.
pub const PAGE: &str = "page";

/// How a table's rows stand to having a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paged {
    /// Each row has one, written by whoever may write the row.
    Written,
    /// Each row has one, written only by what keeps the table (a pipeline, a blueprint), and read by anybody else.
    Kept,
    /// Its rows are kept outside the factory: there is nowhere to keep a page.
    Outside,
    /// Its rows are pages already, or the table says what `page` is itself.
    Own,
}

/// The field a row's page is, as a write checks it: a document, never required, and set aside from every view.
static FIELD: LazyLock<Field> =
    LazyLock::new(|| Field { hidden: true, ..Field::plain(PAGE.into(), "document".into(), Vec::new()) });

impl Collection {
    /// How this table's rows stand to having a page.
    pub fn paged(&self) -> Paged {
        let own = self.name == crate::BOARD
            || self.model.as_deref() == Some(kernel::topics::MODEL)
            || self.fields.iter().any(|field| field.name == PAGE);
        match self.store {
            _ if own => Paged::Own,
            Store::Documents | Store::Mockups => Paged::Own,
            Store::Files | Store::Service => Paged::Outside,
            Store::Local if self.shown.written_by_hand() => Paged::Written,
            Store::Local => Paged::Kept,
        }
    }

    /// The field a row's page is kept in, where its rows have one.
    pub fn page_field(&self) -> Option<&'static Field> {
        matches!(self.paged(), Paged::Written | Paged::Kept).then(|| &*FIELD)
    }

    /// A field the table declares, or the row's page ([`PAGE`]) where its rows have one: what a row keeps of what
    /// is written to it.
    pub fn field_or_page(&self, name: &str) -> Option<&Field> {
        self.field(name).or_else(|| (name == PAGE).then(|| self.page_field()).flatten())
    }

    /// The fields it declares, and the row's page after them where its rows have one: what is read of a row's words
    /// (its earlier text, what search finds it by).
    pub fn fields_and_page(&self) -> Cow<'_, [Field]> {
        match self.page_field() {
            None => Cow::Borrowed(&self.fields),
            Some(page) => Cow::Owned(self.fields.iter().chain([page]).cloned().collect()),
        }
    }
}

/// Why `page` is refused of a table whose rows have none of their own, in a sentence; nothing where it is not.
pub fn refused(table: &Collection) -> Option<String> {
    match table.paged() {
        Paged::Outside => Some(format!(
            "the rows of `{}` are kept outside the factory ({}), which has nowhere to keep a row's page: write \
             what it is to say in a field of the table",
            table.name,
            table.store.as_str()
        )),
        _ => None,
    }
}
