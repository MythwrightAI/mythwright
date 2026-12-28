//! The one door that uses a type in a project, and updates it there (design §7, *Using a type in a group*):
//! `type use` and `type update`, their routes and New → *type* in the side panel all come here.
//!
//! It is two steps. It declares the table itself, owned by the type (`type:<name>`, which `Collections::ensure`
//! admits alone over such a table), made anew, written by hand, keeping the history every table people write keeps,
//! and stamped with the type and its version (`Spec::typed`, which nothing a blueprint says reaches). Then it applies
//! the type's blueprint at the top of the group under `type.<name>`, or stops what runs there where the type names
//! none. A stop between the two leaves the table with no process, and Use or Update again mends it.
//!
//! A field the type no longer has is computed here, never by a behaviour: each field declared of the table (not one
//! people added, which is kept beside as it is) that the type lacks is declared again hidden and not needed, so a
//! declaration never sees fewer fields and drops nothing, and a new row is made without it.

use kernel::{Error, Principal, Result};
use runner::{Apply, ProcessFilter};
use serde_json::{Value, json};

use crate::Handles;
use crate::types::{Type, key_of, owner_of};

/// What is said to whoever asks of a group's table of a type that is kept from them, or that it does not have: the
/// same words, so that nothing is said of the one kept.
pub fn not_yours(group: &str, name: &str) -> String {
    format!("`{group}` has no table of the type `{name}` to update: use the type there first")
}

/// Refuses using `one` to whoever does not hold what it takes, before anything is written.
fn may_use(one: &Type, group: &str, by: &Principal) -> Result<()> {
    // What keeps it is applied as whoever uses it: by its name (`run:<name>`) or any (decision 0033).
    let runs = one.blueprint.as_deref().is_none_or(|blueprint| by.may_apply(blueprint));
    if by.can("projects:write") && runs {
        return Ok(());
    }
    let name = &one.name;
    Err(Error::denied(match &one.blueprint {
        Some(blueprint) => format!(
            "using the type `{name}` in `{group}` makes a table (which takes `projects:write`) and starts what keeps \
             it (which takes `{}`, or `blueprints:run`); ask somebody who holds them",
            kernel::principal::run_scope(blueprint)
        ),
        None => format!(
            "using the type `{name}` in `{group}` makes a table, which takes `projects:write`; ask somebody who holds it"
        ),
    }))
}

impl Handles {
    /// What using or updating the type `name` in `group` comes to, with nothing written: the table, whether it is
    /// made, the fields it gains and those hidden, what changing, reading and steering its records take from and to
    /// (card 907, K1), and the blueprint's version from and to. A table kept from whoever asks is not planned for
    /// them, in words that say nothing of it.
    pub async fn type_plan(&self, group: &str, name: &str, by: &Principal) -> Result<Value> {
        let one = self.type_named(name, by).await?;
        self.studio.projects.get(group).await?;
        let table = self.studio.collections.find(group, name).await?;
        if table.as_ref().is_some_and(|table| table.open_to(by).is_err()) {
            return Err(Error::not_found(not_yours(group, name)));
        }
        let declared: Vec<String> = table
            .iter()
            .flat_map(|table| table.fields.iter().filter(|field| !field.added && !field.hidden))
            .map(|field| field.name.clone())
            .collect();
        let wanted = one.declared_fields()?;
        let added: Vec<&String> = wanted.keys().filter(|field| !declared.contains(field)).collect();
        let hidden: Vec<&String> = declared.iter().filter(|field| !wanted.contains_key(*field)).collect();
        let running = self.type_process(group, name).await?;
        let was = |of: fn(&typed::Collection) -> &Option<String>| {
            table.as_ref().and_then(|table| of(table).clone())
        };
        let (takes, reads, steers) =
            (was(|table| &table.takes), was(|table| &table.reads), was(|table| &table.steers));
        // Declared again so that it steers nothing, or something else, takes `admin` (`Collections::ensure`).
        let steering_takes_admin = steers.is_some() && steers != one.steers;
        Ok(json!({
            "group": group, "type": name, "table": name, "made": table.is_none(),
            "version": { "from": table.as_ref().and_then(|table| table.type_version), "to": one.version },
            "fields": { "added": added, "hidden": hidden },
            "permissions": {
                "takes": { "from": takes, "to": one.takes },
                "reads": { "from": reads, "to": one.reads },
                "steers": { "from": steers, "to": one.steers, "takes_admin": steering_takes_admin },
            },
            "blueprint": {
                "from": running.as_ref().map(|process| process.behaviour.clone()),
                "to": one.blueprint,
            },
        }))
    }

    /// Uses the type `name` in `group`, or updates it there: the table declared as the type says, and its blueprint
    /// applied (or what ran stopped). Answers the table, its process, and what was done.
    pub async fn use_type(&self, group: &str, name: &str, by: &Principal) -> Result<Value> {
        let one = self.type_named(name, by).await?;
        may_use(&one, group, by)?;
        self.studio.projects.get(group).await?;
        let plan = self.type_plan(group, name, by).await?;
        let mut fields = one.declared_fields()?;
        if let Some(table) = self.studio.collections.find(group, name).await? {
            let gone: Vec<&typed::fields::Field> = table
                .fields
                .iter()
                .filter(|field| !field.added && !fields.contains_key(&field.name))
                .collect();
            for field in gone {
                let mut about = typed::written::field(field);
                about.insert("hidden".into(), json!(true));
                about.remove("required");
                fields.insert(field.name.clone(), Value::Object(about));
            }
        }
        let spec = one.spec(fields)?.typed(name, one.version);
        self.studio.collections.ensure(group, name, spec, Some(&owner_of(name)), by).await?;
        let process = match &one.blueprint {
            Some(pinned) => {
                let mut apply = Apply::new(pinned.clone(), by.clone());
                apply.key = Some(key_of(name));
                apply.project = Some(group.to_string());
                // What keeps a table of a type is the group's, under none of its environments.
                apply.environment = Some(String::new());
                // The version that keeps the table there already goes on; another is asked for whoever uses the type.
                let running = self.type_process(group, name).await?;
                if running.is_some_and(|one| one.behaviour == *pinned) {
                    apply.source = self.engine.source_written(pinned, Some(group)).await;
                }
                Some(self.engine.apply(apply).await?.instance)
            }
            None => {
                if let Some(running) = self.type_process(group, name).await? {
                    self.engine.stop(&running.id).await?;
                }
                None
            }
        };
        let mut answer = plan;
        answer["process"] = json!(process);
        Ok(answer)
    }

    /// What runs under `type.<name>` at the top of `group`, where something does.
    async fn type_process(&self, group: &str, name: &str) -> Result<Option<runner::ProcessInfo>> {
        let filter = ProcessFilter {
            live_only: true,
            roots_only: true,
            project: Some(group.to_string()),
            limit: 1000,
            ..ProcessFilter::default()
        };
        let key = key_of(name);
        Ok(self.engine.processes(filter).await?.into_iter().find(|one| one.key == key))
    }
}
