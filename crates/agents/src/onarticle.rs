//! An agent named in a comment on words of an article read beside a page (card 1272): the comment is the page's, on
//! a part of it that names the article (`kernel::onarticle`), and it asks as any comment on the page's words does
//! (`topical`), held to who may be asked there. What the agent is given differs: the article as the factory keeps it,
//! the words quoted and the thread, and nothing of the page's own words or its wiki (`topics::onarticle`).

use serde_json::Value;
use topics::onarticle::Article;

use crate::Agents;

impl Agents {
    /// The article the comment `event` said on `record` is on, where it is on an article's words: its address as the
    /// page says it, and what the factory keeps of it.
    pub(crate) fn on_article(&self, event: &kernel::Event, record: &studio::Record) -> Option<Article> {
        let anchor = event.data.get("anchor")?;
        let part = anchor["part"].as_str()?;
        let key = kernel::onarticle::key_of_part(part)?;
        let text =
            |value: &Value, key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let says = ["body", "summary"]
            .map(|field| record.data.get(field).and_then(Value::as_str).unwrap_or_default());
        let url = kernel::onarticle::linked_as(says, part).unwrap_or_default();
        let kept = self
            .inner
            .articles
            .get()
            .and_then(|folder| std::fs::read(folder.join(format!("{key}.json"))).ok())
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .unwrap_or(Value::Null);
        Some(Article {
            url,
            title: text(&kept, "title"),
            site: text(&kept, "site"),
            words: kernel::onarticle::words_of(&kept["blocks"]),
            said: text(&kept, "said"),
            quote: text(anchor, "quote"),
            page: record.data.get("title").and_then(Value::as_str).unwrap_or_default().to_string(),
        })
    }
}
