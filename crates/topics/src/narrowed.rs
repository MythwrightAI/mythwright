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
}

impl Narrowed {
    /// What a list's query says, each said once: `discussion=on|off`, `status=<status>`, `followed=true|false`.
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
                        "pages are narrowed by `discussion`, `status` and `followed`, not `{other}`"
                    ));
                }
            }
        }
        Ok(narrowed)
    }

    /// The pages, as they are handed out (`crate::shown`), that are what is asked, as `actor` asks it.
    pub fn of(&self, pages: Vec<Value>, actor: &str) -> Vec<Value> {
        pages.into_iter().filter(|page| self.holds(&page["data"], actor)).collect()
    }

    fn holds(&self, data: &Value, actor: &str) -> bool {
        let on = data[kernel::topics::DISCUSSION] != Value::Bool(false);
        let follows = data["followers"].as_array().is_some_and(|all| all.iter().any(|one| one == actor));
        self.discussion.is_none_or(|wanted| wanted == on)
            && self.status.as_deref().is_none_or(|wanted| data["status"].as_str() == Some(wanted))
            && self.followed.is_none_or(|wanted| wanted == (follows && on))
    }
}
