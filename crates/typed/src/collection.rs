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
/// the days one of their dates says.
pub const LAYOUTS: &[&str] = &["table", "board", "list", "gallery", "calendar", "order"];

/// Where a collection's records are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Store {
    /// In this installation's own database.
    Local,
    /// As files in the project, one a record, in a folder named after the
    /// collection.
    Files,
    /// By a store service: a process some blueprint made and hosts, which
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
    /// The instance whose blueprint declared it.
    pub owner: Option<String>,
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
    /// What it says of how it is shown, and nothing else (`shown`): the
    /// table it sits beside, and its columns in groups.
    #[serde(flatten)]
    pub shown: crate::shown::Shown,
    pub created: i64,
    pub updated: i64,
}

impl Collection {
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.name == name)
    }
}

impl Collection {
    /// Whether `id` is how one of this collection's records is known.
    pub fn owns(&self, id: &str) -> bool {
        if self.store == Store::Documents {
            return crate::documents::path_of(self, id).is_some();
        }
        if self.store == Store::Mockups {
            return crate::mockups::name_of(self, id).is_some();
        }
        id.rsplit_once('-')
            .and_then(|(_, number)| number.parse::<i64>().ok())
            .is_some_and(|number| ::windowed::record_id(&self.project, &self.name, number) == id)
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
