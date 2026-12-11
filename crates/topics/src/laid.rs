//! A page's layout blocks with their ids (card 1221, `kernel::topics::laid`): what a blueprint, `mw` and an agent
//! name a block of a page by, as the client's Design panel does. Read from the page's words as whoever asks may read
//! the page; nothing is kept beside it, since a block's id is its own text.

use kernel::topics::laid;
use kernel::{Principal, Result};
use serde_json::{Value, json};
use studio::models::Topic;

use crate::Topics;

impl Topics {
    /// Every layout block of the page `named`, in the order it stands, as `by` may read the page: `{ "page",
    /// "blocks": [{ "id", "kind", "words", "in" }] }`, `id` null where the block says none, `in` the place in the list
    /// of the block it is inside, `again` where an earlier block says the same id, `wrong` where its id line is wrong.
    pub async fn laid(&self, named: &str, by: &Principal) -> Result<Value> {
        let record = self.page(named, by).await?;
        let blocks: Vec<Value> = laid::laid(&Topic::read(&record.data).body)
            .into_iter()
            .map(|block| {
                let mut said =
                    json!({ "id": block.id, "kind": block.kind, "words": block.words, "in": block.within });
                if block.again {
                    said["again"] = json!(true);
                }
                if let Some(wrong) = block.wrong {
                    said["wrong"] = json!(wrong);
                }
                said
            })
            .collect();
        Ok(json!({ "page": record.id, "blocks": blocks }))
    }
}
