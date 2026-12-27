//! The forum's views of the pages: those with a discussion, what is asked,
//! answered or closed, and what somebody follows, each a narrowing of the
//! pages listed (`GET /api/pages`, `page list`).

use serde_json::Value;

/// What the pages listed are narrowed to; nothing said is every page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Narrowed {
    /// Whether their discussion is on (`true`) or off.
    pub discussion: Option<bool>,
    /// Where they stand, of `kernel::topics::STATUSES`: a page whose discussion is off stands nowhere.
    pub status: Option<String>,
    /// Whether whoever asks follows them.
    pub followed: Option<bool>,
    /// Leave out bodies, summaries and the details of visuals after filtering.
    pub without_words: bool,
}

impl Narrowed {
    /// The list's filters and whether to include words (`words=on|off`, on by default).
    pub fn read(said: &[(String, String)]) -> Result<Narrowed, String> {
        let mut narrowed = Narrowed::default();
        for (key, value) in said {
            let yes = |on: &str, off: &str| match value.as_str() {
                one if one == on => Ok(true),
                one if one == off => Ok(false),
                _ => Err(format!("`{key}` is `{on}` or `{off}`, not `{value}`")),
            };
            match key.as_str() {
                "discussion" => narrowed.discussion = Some(yes("on", "off")?),
                "followed" => narrowed.followed = Some(yes("true", "false")?),
                "words" => narrowed.without_words = !yes("on", "off")?,
                "status" if kernel::topics::STATUSES.contains(&value.as_str()) => {
                    narrowed.status = Some(value.clone());
                }
                "status" => {
                    return Err(format!(
                        "`status` is one of {}, not `{value}`",
                        kernel::topics::STATUSES.join(", ")
                    ));
                }
                other => {
                    return Err(format!(
                        "pages are narrowed by `discussion`, `status`, `followed` and `words`, not `{other}`"
                    ));
                }
            }
        }
        Ok(narrowed)
    }

    /// The pages, as they are handed out (`crate::shown`), that are what is asked, as `actor` asks it.
    pub fn of(&self, mut pages: Vec<Value>, actor: &str) -> Vec<Value> {
        pages.retain(|page| self.holds(&page["data"], actor));
        if self.without_words {
            for page in &mut pages {
                leave_out_words(page);
            }
        }
        pages
    }

    fn holds(&self, data: &Value, actor: &str) -> bool {
        let on = data[kernel::topics::DISCUSSION] != Value::Bool(false);
        let follows = data["followers"].as_array().is_some_and(|all| all.iter().any(|one| one == actor));
        self.discussion.is_none_or(|wanted| wanted == on)
            && self.status.as_deref().is_none_or(|wanted| data["status"].as_str() == Some(wanted))
            && self.followed.is_none_or(|wanted| wanted == (follows && on))
    }
}

/// Wiki pages and library documents have the same data shape by the time they are listed.
fn leave_out_words(page: &mut Value) {
    let Some(data) = page.get_mut("data").and_then(Value::as_object_mut) else { return };
    data.remove("body");
    data.remove("summary");
    if let Some(visuals) = data.get_mut(kernel::topics::visual::VISUALS).and_then(Value::as_array_mut) {
        for visual in visuals.iter_mut().filter_map(Value::as_object_mut) {
            visual.retain(|key, _| matches!(key.as_str(), "id" | "kind" | "status"));
        }
    }
}
