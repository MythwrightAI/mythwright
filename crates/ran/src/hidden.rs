//! A page's hidden tests, read and kept through the one door that asks for
//! the right to change the page: what they are is [`crate::tested`].

use kernel::{Error, Principal, Result, Source};
use serde_json::{Value, json};

use crate::kept::{self, Hidden};
use crate::pages::Page;
use crate::tested::{self, LONGEST};
use crate::{Asked, Ran};

impl Ran {
    /// Refuses unless `by` may change `page`, as its words are changed: a
    /// topic's as its table's records are, a document's as its project's files.
    pub(crate) async fn may_change(&self, page: &Page, by: &Principal) -> Result<()> {
        let held = match page.id.strip_prefix("topic:") {
            Some(_) => {
                let topics =
                    self.inner.studio.collections.get(kernel::place::FACTORY, kernel::topics::TOPICS);
                by.require("records:write").and(topics.await?.may_change(by))
            }
            None => by.require("projects:write"),
        };
        held.map_err(|refused| {
            Error::denied(format!(
                "The hidden tests of a page are read and changed by whoever may change the page: {}",
                refused.message
            ))
        })
    }

    /// The hidden tests of `page`, each by its name, for whoever may change it.
    pub async fn tests(&self, page: &str, by: &Principal) -> Result<Value> {
        self.on()?;
        let page = self.page(page, by).await?;
        self.may_change(&page, by).await?;
        let id = page.id.clone();
        let kept =
            self.inner.journal.db().call(move |connection| kept::tests_of(connection, &id, None)).await?;
        let mut said = Vec::new();
        for hidden in kept {
            let who = self.who(&hidden.by).await;
            said.push(json!({ "name": hidden.name, "tests": hidden.tests, "by": hidden.by, "who": who, "at": hidden.at }));
        }
        Ok(json!({ "page": page.id, "tests": said }))
    }

    /// Keeps `page`'s hidden tests called `name` (taken away where `tests`
    /// is empty), as `by`, who may change the page: they are said changed
    /// (`code.tests`) without a word of what they are.
    pub async fn set_tests(&self, page: &str, name: &str, tests: &str, by: &Principal) -> Result<Value> {
        self.on()?;
        if !tested::name_ok(name) {
            return Err(Error::invalid(format!(
                "Hidden tests are named by letters, digits, `-` and `_`, at most {} of them, as the block's fence \
                 names them (`tests=rate`); not `{name}`.",
                tested::LONGEST_NAME
            )));
        }
        if tests.len() > LONGEST {
            return Err(Error::invalid(format!("A block's hidden tests hold at most {LONGEST} bytes.")));
        }
        let page = self.page(page, by).await?;
        page.not_a_part()?;
        self.may_change(&page, by).await?;
        let hidden = Hidden {
            name: name.to_string(),
            tests: tests.to_string(),
            by: by.actor(),
            at: self.inner.journal.now_ms(),
        };
        let data =
            json!({ "page": page.id, "name": name, "by": hidden.by, "kept": !tests.trim().is_empty() });
        // Heard as the page is read: that they changed is no word of what they are.
        let source = Source::actor(by.actor()).taking(page.takes.as_deref());
        let id = page.id.clone();
        let said = data.clone();
        self.inner
            .journal
            .write(move |writing| {
                if kept::set_tests(writing.transaction(), &id, &hidden)? {
                    writing.say_here("code.tests", source, said)?;
                }
                Ok(())
            })
            .await?;
        Ok(data)
    }

    /// The hidden tests a run of `page` joins: those the run names, else
    /// those the block's fence names as the page keeps it.
    pub(crate) async fn tests_for(&self, page: &Page, asked: &Asked) -> Result<Option<Hidden>> {
        let named = asked.tests.clone().or_else(|| crate::blocks::nth(&page.text, asked.block)?.tests);
        let Some(name) = named.filter(|name| tested::name_ok(name)) else { return Ok(None) };
        let id = page.id.clone();
        let found = self
            .inner
            .journal
            .db()
            .call(move |connection| kept::tests_of(connection, &id, Some(&name)))
            .await?;
        Ok(found.into_iter().next())
    }
}

impl Asked {
    /// What a run is asked as, from what the route was sent: `{ "page",
    /// "block", "code"?, "language"?, "tests"?, "allow"?: [..], "seconds"? }`.
    pub fn read(body: &Value) -> Result<Asked> {
        let text = |name: &str| body.get(name).and_then(Value::as_str).map(str::to_string);
        let page = text("page").ok_or_else(|| Error::invalid("Say which `page` the block is of."))?;
        let block = body
            .get("block")
            .and_then(Value::as_u64)
            .ok_or_else(|| Error::invalid("Say which `block` of the page, from nought."))?;
        let allow = body
            .get("allow")
            .and_then(Value::as_array)
            .map(|words| words.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default();
        Ok(Asked {
            page,
            block: block as usize,
            code: text("code"),
            language: text("language"),
            tests: text("tests"),
            allow,
            seconds: body.get("seconds").and_then(Value::as_u64),
        })
    }
}
