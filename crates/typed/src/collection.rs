//! What a collection is, where its records are kept, and how one of its
//! records is known.

use serde::{Deserialize, Serialize};

use crate::fields::Field;
use crate::views::View;
use kernel::worded::Rule;

/// When a record was made and when it was last changed: every record has
/// both without declaring them, and a calendar can go by either.
pub const STAMPS: &[&str] = &["created", "updated"];

/// The ways a collection can be laid out. Each is the same records: a
/// `table` is a row a record with a column a field; a `board` is the
/// records in columns by one of their choices; a `list` is a line a
/// record; a `gallery` is a card a record; a `calendar` is the records on
/// the days one of their dates says; a `study` is a record at a time,
/// asked by its title and answered by a text of it; a `chart` is the
/// records drawn as bars, lines or points, as its `chart` says
/// (`crate::charted`); a `form` is the questions others answer to add a
/// record, as its `form` says (`crate::forms`, card 926).
pub const LAYOUTS: &[&str] =
    &["table", "board", "list", "gallery", "calendar", "order", "study", "chart", "graph", "form"];

/// Where a collection's records are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Store {
    /// In this installation's own database.
    Local,
    /// As files in the project, one a record, in a folder named after the
    /// collection.
    Files,
    /// By a store service: a process some behaviour made and hosts, which
    /// answers at the collection's address (`at`).
    Service,
    /// As the Markdown files of a folder of the project (`at`; the one
    /// called what the collection is, unless said), each as it is: a
    /// library ([`crate::documents`]).
    Documents,
    /// As the folders of a folder of the project (`at`; the one called
    /// what the collection is, unless said) that each hold a page: mockups
    /// ([`crate::mockups`]).
    Mockups,
}

impl Store {
    pub fn parse(text: &str) -> Option<Store> {
        match text {
            "local" => Some(Store::Local),
            "files" => Some(Store::Files),
            "service" => Some(Store::Service),
            "documents" => Some(Store::Documents),
            "mockups" => Some(Store::Mockups),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Store::Local => "local",
            Store::Files => "files",
            Store::Service => "service",
            Store::Documents => "documents",
            Store::Mockups => "mockups",
        }
    }
}

/// Where a library keeps what its documents say beyond their title,
/// their text and where they are (`fields_kept`, as a behaviour writes it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldsKept {
    /// In a block of settings at the head of each file: what the files
    /// themselves say, read by anything else that reads them.
    #[default]
    File,
    /// Beside the files, in the factory's own data: a row of each
    /// document's, by its id, and nothing written into a file for it. A
    /// field a file's own block says is still read from there, and
    /// written there.
    Beside,
}

impl FieldsKept {
    pub fn parse(text: &str) -> Option<FieldsKept> {
        match text {
            "file" => Some(FieldsKept::File),
            "beside" => Some(FieldsKept::Beside),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            FieldsKept::File => "file",
            FieldsKept::Beside => "beside",
        }
    }

    /// Kept in the files, which is what saying nothing means.
    pub fn in_file(&self) -> bool {
        *self == FieldsKept::File
    }

    /// As it is kept in a table's row: nothing for the files.
    pub fn kept(self) -> Option<&'static str> {
        (!self.in_file()).then(|| self.as_str())
    }

    /// As a table's row keeps it.
    pub fn read(kept: Option<String>) -> FieldsKept {
        kept.as_deref().and_then(FieldsKept::parse).unwrap_or_default()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Collection {
    pub project: String,
    pub name: String,
    /// The model it is, where it is one: what this program itself reads
    /// of its records (`models`). Its fields are then at least the model's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub fields: Vec<Field>,
    pub views: Vec<View>,
    /// Which events are the history of its records, and how each is worded.
    #[serde(default)]
    pub history: Vec<Rule>,
    pub store: Store,
    /// For one kept by a store service: where that service answers.
    pub at: Option<String>,
    /// The instance whose behaviour declared it, or the type a person made
    /// it of (`type:<name>`), which alone declares it again.
    pub owner: Option<String>,
    /// The type it is of, where one made it (`resources::types`), and the
    /// version of it it was last declared at: set by the door that uses a
    /// type alone ([`crate::Spec::typed`]).
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub of_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_version: Option<i64>,
    /// The scope changing its records takes, beside what changing any
    /// record does (`declared`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub takes: Option<String>,
    /// The scope reading its records takes, beside what reading any record
    /// does: what it is kept private under (`closed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reads: Option<String>,
    /// The collection of the same project whose records its own steer:
    /// what those do, and for whom, goes by what a record here says. So a
    /// record here is added or changed by whoever could write each of
    /// those as it stands (`steered`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steers: Option<String>,
    /// For a library: where its documents' own fields are kept.
    #[serde(default, skip_serializing_if = "FieldsKept::in_file")]
    pub fields_kept: FieldsKept,
    /// What it says of how it is shown, and nothing else (`shown`): the
    /// table it sits beside, and its columns in groups.
    #[serde(flatten)]
    pub shown: crate::shown::Shown,
    pub created: i64,
    pub updated: i64,
    /// The ids its project had before its id was changed, which the ids of
    /// its records given then begin with, and keep (`projects::aliases`):
    /// filled by whoever reads it from what the projects know, and kept
    /// nowhere.
    #[serde(skip)]
    pub formers: Vec<String>,
}

impl Collection {
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.name == name)
    }

    /// Takes away the views its fields no longer allow (a board by a
    /// choice that is one no longer), as a declaration does, after `field`
    /// changed or went; refused where that would leave it none. Whether
    /// any went.
    pub fn tidy(&mut self, field: &str) -> kernel::Result<bool> {
        let fields = self.fields.clone();
        let before = self.views.len();
        let stands: Vec<View> =
            self.views.iter().filter(|view| view.check(&fields).is_ok()).cloned().collect();
        if stands.is_empty() && before > 0 {
            let view = self.views.first().map(|view| view.name.clone()).unwrap_or_default();
            return Err(kernel::Error::conflict(format!(
                "the view `{view}` of `{}` is laid out by `{field}` and is the only view the table has; save another \
                 view before changing or taking away the column it goes by",
                self.name
            )));
        }
        self.views = stands;
        Ok(self.views.len() != before)
    }
}

impl Collection {
    /// Whether `id` is how one of this collection's records is known.
    pub fn owns(&self, id: &str) -> bool {
        self.owns_as(&self.project, id) || self.formers.iter().any(|was| self.owns_as(was, id))
    }

    /// Whether `id` is one of its records', read as one given while its
    /// project was called `project`: an id a project had before its id was
    /// changed is how its rows given then are still known
    /// (`projects::aliases`). A document's or a mockup's is its file's.
    pub fn owns_as(&self, project: &str, id: &str) -> bool {
        if self.store == Store::Documents {
            return crate::documents::path_of(self, id).is_some();
        }
        if self.store == Store::Mockups {
            return crate::mockups::name_of(self, id).is_some();
        }
        id.rsplit_once('-')
            .and_then(|(_, number)| number.parse::<i64>().ok())
            .is_some_and(|number| ::windowed::record_id(project, &self.name, number) == id)
    }

    /// The folder of its project its records are kept in as files, from
    /// the top of the project (`""` for the project itself); nothing, for
    /// one kept in a database or by a store service.
    pub fn folder(&self) -> Option<String> {
        match self.store {
            Store::Documents | Store::Mockups => Some(crate::documents::folder(self).to_string()),
            Store::Files => Some(self.name.clone()),
            Store::Local | Store::Service => None,
        }
    }
}
