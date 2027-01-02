//! The agent templates a factory offers (card 870): those that ship
//! (`behaviours::TEMPLATES`) and the factory's own, each a file of the
//! application project's `agents/` ([`crate::templates`] reads one), with
//! who vouched for what each says.
//!
//! A template is written by one hand and applied by another: an agent
//! holding `projects` may write the application project's files. So a
//! template is used only where its text is one somebody vouched for:
//! - what ships, unchanged, is vouched for by shipping;
//! - saving one through its routes vouches for the text saved, as the
//!   saver, who manages the factory (`admin`) and holds `agents:write` and
//!   every scope it gives;
//! - one written another way (an editor, an agent, a merge) is vouched for
//!   by somebody holding the same, after reading it (`vouch`), and taking an
//!   upgrade's merge of one vouches as whoever takes it, where they may.
//!
//! What was vouched for is kept as the text's hash and who, in what is kept
//! of the parts ([`crate::State::vouched`]). A template whose file says
//! anything else is listed as changed since, and refused at every door.

use kernel::{Error, Principal, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Shaped;
use crate::templates::{self, FOLDER, Template, path_of};

/// Who vouched for a template's text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vouched {
    /// The hash of the text vouched for.
    pub hash: String,
    /// Who, as an actor.
    pub by: String,
}

/// A template's text as the factory has it, and whose it is.
enum Stands {
    /// What ships, as it ships.
    Shipped(String),
    /// The factory's: one that ships changed here (`shipped`), or its own.
    Own { text: String, shipped: bool },
    /// Still marking a place both sides changed: read as nothing.
    Marked { shipped: bool },
}

fn shipped_text(name: &str) -> Option<&'static str> {
    behaviours::TEMPLATES.iter().find(|(one, _)| *one == name).map(|(_, text)| *text)
}

impl Shaped {
    fn stands(&self, name: &str) -> Option<Stands> {
        let path = path_of(name);
        let shipped = shipped_text(name);
        let Some(file) = self.file(&path) else {
            return shipped.map(|text| Stands::Shipped(text.to_string()));
        };
        if crate::merged::has_conflicts(&file) {
            return Some(Stands::Marked { shipped: shipped.is_some() });
        }
        match self.own(&path) {
            Some(text) if Some(text.as_str()) != shipped => {
                Some(Stands::Own { text, shipped: shipped.is_some() })
            }
            _ => Some(Stands::Shipped(file)),
        }
    }

    /// Whether `text`, of the template at `path`, is one somebody vouched for.
    fn vouched_for(&self, path: &str, text: &str) -> Option<Vouched> {
        let vouched = self.state().vouched.get(path).cloned()?;
        (vouched.hash == modules::hash(text.as_bytes())).then_some(vouched)
    }

    /// The name of every template there is: those that ship and the factory's own.
    fn template_names(&self) -> Vec<String> {
        let mut names: Vec<String> = behaviours::TEMPLATES.iter().map(|(name, _)| name.to_string()).collect();
        if let Some(folder) = self.folder() {
            for entry in std::fs::read_dir(folder.join(FOLDER)).into_iter().flatten().flatten() {
                let file = format!("{FOLDER}/{}", entry.file_name().to_string_lossy());
                if let Some(name) = templates::name_of(&file) {
                    names.push(name.to_string());
                }
            }
        }
        names.sort();
        names.dedup();
        names
    }

    /// One template as it is listed: what it says, whether it ships and is
    /// as it ships, and whether it may be used, with why not where it may not.
    fn listed(&self, name: &str) -> Option<Value> {
        let stands = self.stands(name)?;
        let path = path_of(name);
        let (text, shipped, changed) = match &stands {
            Stands::Shipped(text) => (Some(text.clone()), true, false),
            Stands::Own { text, shipped } => (Some(text.clone()), *shipped, true),
            Stands::Marked { shipped } => (None, *shipped, true),
        };
        let read = match &text {
            Some(text) => templates::read(name, text),
            None => Err(format!(
                "it still marks a place both it and the new version changed (`{}`): put that right first",
                crate::merged::MINE
            )),
        };
        let vouched = match (&stands, &text) {
            (Stands::Shipped(_), _) => Some(json!({ "by": "shipped" })),
            (_, Some(text)) => self.vouched_for(&path, text).map(|vouched| json!({ "by": vouched.by })),
            _ => None,
        };
        let changed_at = self.folder().and_then(|folder| std::fs::metadata(folder.join(&path)).ok());
        let changed_at = changed_at.and_then(|meta| meta.modified().ok()).and_then(|at| {
            at.duration_since(std::time::UNIX_EPOCH).ok().map(|since| since.as_millis() as i64)
        });
        let mut one = match &read {
            Ok(template) => template.shown(),
            Err(_) => json!({ "name": name, "title": name, "offered": false }),
        };
        one["path"] = json!(path);
        one["shipped"] = json!(shipped);
        one["changed"] = json!(changed);
        one["own"] = json!(!shipped);
        one["vouched"] = json!(vouched.is_some());
        if let Some(vouched) = vouched {
            one["vouched_by"] = vouched["by"].clone();
        }
        if changed {
            one["changed_at"] = json!(changed_at);
        }
        if let Err(why) = read {
            one["unfit"] = json!(why);
        }
        one["text"] = json!(text);
        Some(one)
    }

    /// Every template, as it is listed, by name.
    pub fn templates(&self) -> Vec<Value> {
        self.template_names().iter().filter_map(|name| self.listed(name)).collect()
    }

    /// The template `name` as it is listed, with its text.
    pub fn template(&self, name: &str) -> Result<Value> {
        self.listed(name).ok_or_else(|| missing(name))
    }

    /// The template `name`, to make an agent from: refused where there is
    /// none, it cannot be read, or its text is not one somebody vouched for.
    pub fn template_to_use(&self, name: &str) -> Result<Template> {
        let path = path_of(name);
        let text = match self.stands(name).ok_or_else(|| missing(name))? {
            Stands::Shipped(text) => text,
            Stands::Marked { .. } => {
                return Err(Error::invalid(format!(
                    "the template `{name}` still marks a place both it and the new version changed: put that \
                     right in `{path}` of the application project first"
                )));
            }
            Stands::Own { text, shipped } => {
                if self.vouched_for(&path, &text).is_none() {
                    let who = self.state().vouched.get(&path).map(|vouched| vouched.by.clone());
                    let since =
                        who.map_or_else(|| "was written".to_string(), |who| format!("{who} vouched for it"));
                    let back =
                        if shipped { ", or put back what ships, which is vouched for already" } else { "" };
                    return Err(Error::invalid(format!(
                        "the template `{name}` changed since {since}: look at it and vouch for it (`{cli} agent \
                         template vouch {name}`){back}",
                        cli = brand::CLI
                    )));
                }
                text
            }
        };
        templates::read(name, &text)
            .map_err(|why| Error::invalid(format!("the template `{name}` cannot be used: {why}")))
    }

    /// Writes `text` as the template `name` of the application project, as
    /// `who`, and vouches for it as them.
    pub async fn save_template(&self, name: &str, text: &str, who: &Principal) -> Result<Value> {
        if !templates::is_name(name) {
            return Err(Error::invalid(format!(
                "`{name}` cannot be a template's name: a word of small letters, digits and `-`"
            )));
        }
        let template = templates::read(name, text)
            .map_err(|why| Error::invalid(format!("this cannot be the template `{name}`: {why}")))?;
        may_vouch(&template, who, &self.studio().identity)?;
        let application = self.application().ok_or_else(|| {
            Error::not_found(format!(
                "templates of your own are files of the application project, which this factory has not got: \
                 `{} part set-up` gives it",
                brand::CLI
            ))
        })?;
        let mut saved = text.to_owned();
        if template.model.is_none() {
            let agents = &self.inner.agents;
            let id = agents.default_model(&agents.default_adapter()).await?;
            saved = format!("model = {}\n{text}", serde_json::json!(id));
            templates::read(name, &saved).map_err(Error::invalid)?;
        }
        let text = saved.as_str();
        self.studio().projects.write(&application, &path_of(name), text, who).await?;
        self.vouched(name, text, who).await?;
        self.template(name)
    }

    /// Vouches for the template `name` as its file says it now, as `who`.
    pub async fn vouch_template(&self, name: &str, who: &Principal) -> Result<Value> {
        let text = match self.stands(name).ok_or_else(|| missing(name))? {
            Stands::Own { text, .. } => text,
            Stands::Shipped(_) => return self.template(name),
            Stands::Marked { .. } => {
                return Err(Error::invalid(format!(
                    "the template `{name}` still marks a place both it and the new version changed: put that right \
                     first"
                )));
            }
        };
        let template = templates::read(name, &text)
            .map_err(|why| Error::invalid(format!("the template `{name}` cannot be used: {why}")))?;
        may_vouch(&template, who, &self.studio().identity)?;
        self.vouched(name, &text, who).await?;
        self.template(name)
    }

    /// Vouches for `text` of the template at `path`, as `who`, where they
    /// may: what taking an upgrade's merge of one does.
    pub(crate) async fn vouch_taken(&self, path: &str, text: &str, who: &Principal) {
        let Some(name) = templates::name_of(path) else { return };
        if let Ok(template) = templates::read(name, text)
            && may_vouch(&template, who, &self.studio().identity).is_ok()
        {
            let _ = self.vouched(name, text, who).await;
        }
    }

    async fn vouched(&self, name: &str, text: &str, who: &Principal) -> Result<()> {
        let (path, by) = (path_of(name), who.actor());
        let vouched = Vouched { hash: modules::hash(text.as_bytes()), by: by.clone() };
        let said = json!({ "path": path, "by": by });
        self.keep(move |state| drop(state.vouched.insert(path, vouched)), Some(("part.vouched", said)))
            .await?;
        Ok(())
    }

    /// Takes the factory's own template `name` away, into the Trash.
    pub async fn remove_template(&self, name: &str, who: &Principal) -> Result<()> {
        who.require("agents:write")?;
        if shipped_text(name).is_some() {
            return Err(Error::invalid(format!(
                "`{name}` ships, and is not taken away: say `offered = false` in it to offer it no more, or put back \
                 what ships"
            )));
        }
        let application = self.application().ok_or_else(|| missing(name))?;
        if self.file(&path_of(name)).is_none() {
            return Err(missing(name));
        }
        self.studio().projects.delete(&application, &path_of(name), who).await?;
        let path = path_of(name);
        self.keep(move |state| drop(state.vouched.remove(&path)), None).await?;
        Ok(())
    }
}

/// Whether `who` may save or vouch for what `template` gives: the factory's
/// owner or whoever manages it (`admin`, the owner's word), since a template
/// is where every agent made from it starts, and is held as the factory's
/// own settings are; and holding `agents:write` and everything it gives,
/// since whoever adds an agent from it may hold more than whoever wrote it.
fn may_vouch(template: &Template, who: &Principal, identity: &studio::Identity) -> Result<()> {
    if !who.can("admin") {
        return Err(Error::denied(format!(
            "{} may not save an agent template or vouch for one: only the factory's owner and whoever manages it \
             (`admin`) do, since a template is where every agent made from it starts. Ask one of them, or add the \
             agent from a template as it is",
            who.name
        )));
    }
    who.require("agents:write")?;
    if let Some(beyond) = template.holds.iter().find(|scope| !who.can(scope)) {
        return Err(Error::denied(format!(
            "{} cannot vouch for the template `{}`: it gives `{beyond}`, which they do not hold",
            who.name, template.name
        )));
    }
    // A group it names gives what the group holds (card 1065): held by whoever vouches, as each scope it gives is.
    for word in &template.groups {
        let group = identity.group(word)?;
        if let Some(beyond) = group.holds.iter().find(|scope| !who.can(scope)) {
            return Err(Error::denied(format!(
                "{} cannot vouch for the template `{}`: its group `{}` gives `{beyond}`, which they do not hold",
                who.name, template.name, group.name
            )));
        }
    }
    Ok(())
}

fn missing(name: &str) -> Error {
    Error::not_found(format!(
        "there is no agent template called `{name}`: `{} agent templates` lists them",
        brand::CLI
    ))
}

impl Shaped {
    /// What a door said of an agent, `spec` and `more`, with the template
    /// it named under it, where it named one (`template`): refused, with
    /// nothing applied, where that template may not be used.
    pub async fn from_template(
        &self,
        template: Option<&str>,
        spec: agents::SlotSpec,
        mut more: kernel::Fields,
    ) -> Result<(agents::SlotSpec, kernel::Fields)> {
        let Some(name) = template.filter(|name| !name.is_empty()) else { return Ok((spec, more)) };
        // An agent that is there keeps the project it works in unless the door says another: a template is where a
        // new one starts, and is no way to move one.
        let found = self.inner.agents.find(&kernel::text::slug(&spec.name)).await?;
        let template = self.template_to_use(name)?;
        // One this factory does not start is said of by what it holds alone.
        let outside = found.as_ref().is_some_and(agents::Slot::external)
            || spec.adapter.as_deref() == Some(agents::EXTERNAL);
        if outside {
            let scopes = spec.scopes.clone().or_else(|| Some(template.holds.clone()));
            return Ok((agents::SlotSpec { scopes, ..spec }, more));
        }
        let project = spec.project.clone();
        let (mut spec, said) = template.under(spec);
        if found.is_some() {
            spec.project = project;
        }
        more.extend(said);
        Ok((spec, more))
    }
}
