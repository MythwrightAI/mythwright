//! Resolve a program's choice once. Only old slots and outside agents may remain unnamed.
use crate::{Agents, Slot};
use kernel::{Error, Result, Source};
use serde_json::json;

pub(crate) fn named(value: &str) -> bool {
    !matches!(value.trim(), "" | "default" | "needs a model")
}

impl Agents {
    /// A remembered match needs no program launch. Confirm a miss once before refusing a turn.
    pub(crate) async fn offers_model(&self, adapter: &str, id: &str) -> Result<bool> {
        let known = self.knows_models(adapter);
        let offered = self.models(adapter, false).await?;
        if offered.iter().any(|model| model.id == id) {
            return Ok(true);
        }
        Ok(known && self.models(adapter, true).await?.iter().any(|model| model.id == id))
    }

    pub async fn default_model(&self, adapter: &str) -> Result<String> {
        // A single implementation registered directly has no package or model catalogue.
        if self.extension(adapter).is_none()
            && self
                .inner
                .adapters
                .lock()
                .expect("agents lock")
                .get(adapter)
                .is_some_and(|one| one.fixed_model())
        {
            return Ok(adapter.to_owned());
        }
        let models = self
            .models(adapter, true)
            .await
            .map_err(|why| Error::invalid(format!("say a model for `{adapter}`: {}", why.message)))?;
        if let Some(model) = models.iter().find(|m| m.default && named(&m.id)) {
            return Ok(model.id.clone());
        }
        let choices = models.iter().filter(|m| named(&m.id)).map(|m| m.id.as_str()).collect::<Vec<_>>();
        let offered = if choices.is_empty() { "none listed".into() } else { choices.join(", ") };
        Err(Error::invalid(format!(
            "say a model for `{adapter}` with `--model` or the model field. Models offered: {offered}"
        )))
    }

    /// Run once after all directly configured programs and packages have been registered.
    pub async fn name_old_models(&self) -> Result<()> {
        let mut defaults = std::collections::HashMap::new();
        for slot in self.slots().await? {
            if slot.external() || slot.model.as_deref().is_some_and(named) {
                continue;
            }
            if !defaults.contains_key(&slot.adapter) {
                defaults.insert(slot.adapter.clone(), self.default_model(&slot.adapter).await.ok());
            }
            if let Some(id) = &defaults[&slot.adapter] {
                self.name_missing(&slot, id).await?;
            }
        }
        Ok(())
    }

    pub(crate) async fn name_missing(&self, slot: &Slot, model: &str) -> Result<()> {
        let (name, model, now) = (slot.name.clone(), model.to_owned(), self.inner.journal.now_ms());
        let data = json!({"slot": name, "adapter":slot.adapter, "project":slot.project, "model":model});
        self.inner.journal.write(move |writing| {
            if writing.transaction().execute(
                "UPDATE slots SET model=?2, updated=?3 WHERE name=?1 AND coalesce(trim(model),'') IN ('','default')",
                rusqlite::params![name,model,now],
            )? == 1 {
                writing.say("agent.slot.updated", Source::actor("system"), data)?;
            }
            Ok(())
        }).await.map(drop)
    }
}
