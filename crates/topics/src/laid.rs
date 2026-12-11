//! A page's layout blocks with their ids (card 1221, `kernel::topics::laid`): what a blueprint, `mw` and an agent
//! name a block of a page by, as the client's Design panel does. Read from the page's words as whoever asks may read
//! the page; nothing is kept beside it, since a block's id is its own text. A block's keys (`kernel::topics::styled`)
//! are held to the design library of the page's project where it has one, as the panel holds them.

use design::render::Library;
use kernel::topics::{laid, styled};
use kernel::{Principal, Result};
use serde_json::{Value, json};
use studio::models::Topic;

use crate::Topics;

impl Topics {
    /// Every layout block of the page `named`, in the order it stands, as `by` may read the page: `{ "page",
    /// "blocks": [{ "id", "kind", "words", "in", "keys" }] }`, `id` null where the block says none, `in` the place in the
    /// list of the block it is inside, `again` where an earlier block says the same id, `wrong` where its id line is
    /// wrong, `keys` (where it says some) each `{ "key", "value", "wrong" }`.
    pub async fn laid(&self, named: &str, by: &Principal) -> Result<Value> {
        let record = self.page(named, by).await?;
        let topic = Topic::read(&record.data);
        let library = match &topic.project {
            Some(project) => match self.studio.projects.read(project, design::TOKENS).await {
                Ok(text) => Some(Library::of(Some(&text), &[])),
                Err(_) => None,
            },
            None => None,
        };
        let said = library.as_ref().map(design::topical::style_library).unwrap_or(Value::Null);
        let kind_of = |path: &str| said["tokens"][path].as_str().map(str::to_string);
        let widths: Vec<String> = said["breakpoints"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        let held = styled::Library { kind_of: &kind_of, breakpoints: &widths };
        let held = (!said.is_null()).then_some(&held);
        let blocks: Vec<Value> = laid::laid(&topic.body)
            .into_iter()
            .map(|block| {
                let mut shown =
                    json!({ "id": block.id, "kind": block.kind, "words": block.words, "in": block.within });
                if block.again {
                    shown["again"] = json!(true);
                }
                if let Some(wrong) = block.wrong {
                    shown["wrong"] = json!(wrong);
                }
                if !block.keys.is_empty() {
                    let pairs: Vec<(String, String)> =
                        block.keys.iter().map(|one| (one.key.clone(), one.value.clone())).collect();
                    let keys = styled::read(&block.kind, &pairs, held);
                    shown["keys"] = Value::Array(keys.iter().map(styled::StyleKey::as_value).collect());
                }
                shown
            })
            .collect();
        Ok(json!({ "page": record.id, "blocks": blocks }))
    }
}
