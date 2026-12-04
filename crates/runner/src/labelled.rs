//! The labels of an instance, which a person sees as a process: what its
//! blueprint labels its processes (`behaviour::Meta::labels`), with what a
//! person added and without what they took (`runs::labelled`).

use kernel::{Error, Principal, Result, Source};
use runs::InstanceInfo;
use serde_json::json;

use crate::engine::Engine;

/// Whether `label` may be a label: a word of letters, digits and dashes.
fn a_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= 40
        && label.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

impl Engine {
    /// The labels of `info`: what the blueprint it runs labels its
    /// processes, with what a person added and without what they took.
    pub fn labels_of(&self, info: &InstanceInfo) -> Vec<String> {
        let shipped = self.behaviour_meta(&info.source).map(|meta| meta.labels).unwrap_or_default();
        info.labelled.of(&shipped)
    }

    /// What `info` is called where a person sees it (card 901): what its
    /// blueprint says its processes are called (`Meta::process_name`),
    /// filled from the settings it was applied with. Read from the version
    /// it runs, and where that says none, from the one its name finds now,
    /// so that a process begun before its blueprint said one is named with
    /// nothing run again. Where neither says one, or what is said comes to
    /// nothing or cannot be filled, it is called by its blueprint and key.
    pub fn process_name_of(&self, info: &InstanceInfo) -> String {
        let said = |meta: Option<behaviour::Meta>| {
            meta.map(|meta| meta.process_name).filter(|said| !said.is_empty())
        };
        let named = info.behaviour.split('@').next().unwrap_or(&info.behaviour);
        let written = said(self.behaviour_meta(&info.source)).or_else(|| {
            info.source.starts_with(behaviour::SOURCE).then(|| said(self.behaviour_meta(named))).flatten()
        });
        let scope = serde_json::Map::from_iter([(
            "params".to_string(),
            serde_json::Value::Object(info.params.clone()),
        )]);
        let filled = written
            .and_then(|written| runs::holes::render(&serde_json::Value::String(written), &scope).ok())
            .map(|value| kernel::text::display(&value).trim().to_string())
            .filter(|filled| !filled.is_empty());
        filled.unwrap_or_else(|| match info.key.as_str() {
            "" => named.to_string(),
            key if key == named => named.to_string(),
            key => format!("{named} ({key})"),
        })
    }

    /// Adds `add` to the labels of `id` and takes `remove` from them, for
    /// `by`, in one write with what is said of it: its labels now.
    pub async fn label(
        &self,
        id: &str,
        add: &[String],
        remove: &[String],
        by: &Principal,
    ) -> Result<Vec<String>> {
        if let Some(wrong) = add.iter().chain(remove).find(|one| !a_label(one)) {
            return Err(Error::invalid(format!(
                "`{wrong}` is no label: a label is a word of lowercase letters, digits and dashes, such as `pipeline`"
            )));
        }
        let keeper = self.keeper(id).await;
        let Some(row) = keeper.inner.store.instance(id).await? else {
            return Err(Error::not_found(format!("there is no process `{id}`")));
        };
        let now = row.labelled.with(add, remove);
        if now == row.labelled {
            return Ok(self.labels_of(&row));
        }
        let labels = self.labels_of(&InstanceInfo { labelled: now.clone(), ..row });
        let said = json!({ "labels": labels, "added": add, "removed": remove });
        let source = Source { instance: Some(id.to_string()), ..Source::actor(by.actor()) };
        let says = vec![runs::to_say("instance.labelled", source, said)];
        keeper.inner.store.label(id, &now, says).await?;
        Ok(labels)
    }
}
