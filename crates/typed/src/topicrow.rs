//! A topic's row as the keeper of topics reads it (`models::TOPIC`), apart from the models for room: a page of a wiki,
//! a forum's topic, and a branch of a page (card 1221, P7).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::models::{TOPIC, kept};

/// A topic, as the keeper of topics reads it out of its row. Its fields
/// are `TOPIC`'s, one for one; a test says so.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Topic {
    #[serde(default, deserialize_with = "kept")]
    pub title: String,
    /// Its Markdown.
    #[serde(default, deserialize_with = "kept")]
    pub body: String,
    /// What is known now, kept current: Markdown.
    #[serde(default, deserialize_with = "kept")]
    pub summary: String,
    /// Where it stands; nothing for a topic that is not tracked as a question.
    #[serde(default, deserialize_with = "kept")]
    pub status: Option<String>,
    /// The workspace it is the own of, where it is a workspace's.
    #[serde(default, deserialize_with = "kept")]
    pub workspace: Option<String>,
    /// The project it is of, where it is a project's.
    #[serde(default, deserialize_with = "kept")]
    pub project: Option<String>,
    /// Who follows it, each an actor.
    #[serde(default, deserialize_with = "kept")]
    pub followers: Vec<String>,
    /// The reply that answered it, by its number.
    #[serde(default, deserialize_with = "kept")]
    pub answer: Option<String>,
    /// The page it is under, by its id; nothing for a wiki.
    #[serde(default, deserialize_with = "kept")]
    pub parent: Option<String>,
    /// The kind of part it is the row of, where it is one (card 905, B3): set by the keeper alone.
    #[serde(default, deserialize_with = "kept")]
    pub home: Option<String>,
    /// That its block was taken out of the body of the page it is under, by whom (card 905, B1): the keeper's.
    #[serde(default, deserialize_with = "kept")]
    pub unplaced: Option<String>,
    /// What stands before its title: an emoji, or the name of an icon of
    /// the client's set; nothing for the plain page's.
    #[serde(default, deserialize_with = "kept")]
    pub icon: String,
    /// The wide picture across the top of its page: `attachment:<id>`,
    /// `library:<path>`, `gradient:<name>` or `colour:<name>`; nothing for none.
    #[serde(default, deserialize_with = "kept")]
    pub cover: String,
    /// How far down its cover's picture the band shows, 0 to 100; nothing for the middle.
    #[serde(default, deserialize_with = "kept")]
    pub cover_position: Option<f64>,
    /// How its page is drawn where a project's site shows it (`kernel::topics::page`), each nothing where it says nothing.
    #[serde(default, deserialize_with = "kept")]
    pub page_template: String,
    #[serde(default, deserialize_with = "kept")]
    pub page_width: String,
    #[serde(default, deserialize_with = "kept")]
    pub page_hero: String,
    #[serde(default, deserialize_with = "kept")]
    pub page_backgrounds: String,
    /// Whether it is drawn as a web page in the factory (`kernel::topics::page::WEB`); nothing is off.
    #[serde(default, deserialize_with = "kept")]
    pub page_web: Option<bool>,
    /// Its colour scheme, typeface and text size (`kernel::topics::page::SCHEME`, `TYPEFACE`, `TEXT`).
    #[serde(default, deserialize_with = "kept")]
    pub page_scheme: String,
    #[serde(default, deserialize_with = "kept")]
    pub page_typeface: String,
    #[serde(default, deserialize_with = "kept")]
    pub page_text: String,
    /// The moving pictures agents made of its passages and sections, in the order they were asked for, each as JSON
    /// (`kernel::topics::visual::visuals_of` reads them).
    #[serde(default, deserialize_with = "kept")]
    pub visuals: Vec<String>,
    /// Whether it has a discussion; nothing, for a topic of a program from before, is that it has.
    #[serde(default, deserialize_with = "kept")]
    pub discussion: Option<bool>,
    /// The page it is a branch of, by its id, where it is one (`kernel::topics::branch`): the keeper's alone.
    #[serde(default, deserialize_with = "kept")]
    pub branch_of: Option<String>,
    /// Its name as a branch ("Calm", "Bold"), where it is one.
    #[serde(default, deserialize_with = "kept")]
    pub branch: Option<String>,
    /// The projects' libraries placed under it among the pages, each as JSON (`kernel::topics::libraries::held_of`
    /// reads them): the keeper's alone (card 1474).
    #[serde(default, deserialize_with = "kept")]
    pub libraries: Vec<String>,
}

impl Topic {
    /// The topic a record's `data` holds; what is beyond the model is
    /// left where it is, since the keeper reads nothing of it.
    pub fn read(data: &Map<String, Value>) -> Topic {
        let own: Map<String, Value> = TOPIC
            .fields
            .iter()
            .filter_map(|has| data.get(has.name).map(|value| (has.name.to_string(), value.clone())))
            .collect();
        serde_json::from_value(Value::Object(own)).unwrap_or_default()
    }
}
