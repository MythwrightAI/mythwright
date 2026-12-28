//! What a name, or a kept source, comes to: the definition an instance is
//! given.
//!
//! An instance runs a behaviour. What it keeps as its source names the
//! behaviour and its version (`behaviour:std/review@12`, as
//! [`behaviour::of_source`] reads it), and what it is given is made from
//! what that behaviour says of itself ([`Engine::behaviour_checked`]). A
//! name finds a behaviour of this program's, of a package or that the
//! factory keeps ([`Engine::source_named`]).
//!
//! A source that names no behaviour is a text of the language that was removed, which a program
//! from before ran and this one does not: a definition is refused for one,
//! saying so. What a factory from before left running on a text is carried
//! to its behaviour, or ended, as a conductor starts (`crate::upgraded`),
//! before anything asks for a definition of it.

use std::sync::Arc;

use kernel::{Error, Result, Source};
use runs::Shape;

use crate::engine::{Apply, Engine};

/// A source read to be applied: the definition it is, and the params
/// asked as it takes them.
pub(crate) struct Read {
    pub source: String,
    pub shape: Arc<Shape>,
    pub params: kernel::Fields,
}

/// Why a source that names no behaviour is not run.
pub(crate) fn retired(name: &str) -> String {
    format!(
        "`{name}` is a text of the language that was removed, and this program runs blueprints only: start the blueprint that took its \
         place, or load one of your own (`blueprint load`)"
    )
}

pub(crate) type Notice = Arc<dyn Fn(String, String) -> kernel::BoxFut<'static, ()> + Send + Sync>;
impl Engine {
    /// An inherited restriction for processes that borrow authority only for shipped code.
    pub const SHIPPED_ONLY: &'static str = "_shipped_only";

    /// Tell the people responsible for a project when a loan prevents work.
    pub fn on_restricted(&self, notice: Notice) {
        let _ = self.inner.set.restricted.set(notice);
    }

    /// Why `name`, which somebody loaded, may not be started under
    /// `process`, which is limited to what ships: for an action that asks
    /// before it changes anything, in the words the apply itself is refused
    /// in, and told to the same people.
    pub async fn refuses_loaded(&self, name: &str, process: &str, project: Option<&str>) -> Error {
        self.shipped_refusal(name, Some(process), project, false).await
    }

    pub(crate) async fn shipped_refusal(
        &self,
        name: &str,
        process: Option<&str>,
        project: Option<&str>,
        ending: bool,
    ) -> Error {
        let mut next = process.map(str::to_owned);
        let mut seen = std::collections::HashSet::new();
        let mut root = None;
        let mut started = name.to_owned();
        while let Some(id) = next {
            if !seen.insert(id.clone()) {
                break;
            }
            let Ok(info) = self.process(&id).await else { break };
            if !info.labels.contains_key(Self::SHIPPED_ONLY) {
                break;
            }
            started = info.behaviour;
            // An unsuccessful first run cannot be applied again. A standing
            // parent, however, can take over even when the child failed.
            if info.status == runs::InstanceStatus::Active && !(ending && Some(id.as_str()) == process) {
                root = Some(id);
            }
            next = info.parent;
        }
        let for_whom = process.map(|id| format!(" for process `{id}`")).unwrap_or_default();
        let next = match root {
            Some(id) => format!(
                "Someone with `blueprints:run` can run `{} apply --process {id} --force`. The process and the children it reapplies will run with their rights.",
                brand::CLI
            ),
            None => format!(
                "Start `{started}` anew as someone who may run `{name}` and has the rights its steps need."
            ),
        };
        let message = format!(
            "Blueprint `{name}` could not run{for_whom} because borrowed rights allow only shipped blueprints. {next}"
        );
        if let (Some(project), Some(notice)) = (project, self.inner.set.restricted.get()) {
            notice(project.to_owned(), message.clone()).await;
        }
        Error::denied(message)
    }

    /// The definition to apply for `request`, with the params it was asked
    /// with.
    pub(crate) async fn read(
        &self,
        request: &Apply,
        caller: Option<Source>,
        within: Option<&str>,
    ) -> Result<Read> {
        let (name, project) = (request.behaviour.as_str(), request.project.as_deref());
        let source = match &request.source {
            Some(source) => source.clone(),
            None => self.source_named(name, project).await.ok_or_else(|| {
                // Where what finds blueprints says more of the name than that it is none (one retired), that.
                let said = self
                    .behaviour_found(project, name, None)
                    .err()
                    .filter(|why| !why.contains("no blueprint"));
                Error::not_found(said.unwrap_or_else(|| format!("there is no blueprint called `{name}`")))
            })?,
        };
        // This restriction travels with calls across restarts. Check the actual version,
        // since a local replacement may have been selected since the parent began.
        if request.labels.contains_key(Self::SHIPPED_ONLY) && self.loaded_source(&source) {
            let caller = caller.as_ref().and_then(|s| s.instance.as_deref()).or(within);
            // A direct reapply comes by key, without a calling step.
            let existing = match (caller, request.key.as_deref()) {
                (None, Some(key)) => {
                    self.inner.store.live_process_by_key(request.parent.as_deref(), key, project).await?
                }
                _ => None,
            };
            let process =
                caller.or_else(|| existing.as_ref().map(|p| p.id.as_str())).or(request.parent.as_deref());
            return Err(self.shipped_refusal(name, process, project, false).await);
        }
        let shape = self.compile_new(name, &source, project)?;
        // A behaviour that takes settings beside those it names is handed only those it names.
        let given = self.with_defaults(name, &shape.params, self.handed(&source, &request.params));
        let params = shape.resolve_params(&given).map_err(Error::invalid)?;
        Ok(Read { source, shape, params })
    }

    /// What `source` is checked as: what the behaviour it names says of
    /// itself, made a definition; or why it cannot be.
    pub(crate) fn check_own(&self, source: &str) -> std::result::Result<Shape, String> {
        match self.behaviour_checked(source) {
            Some(checked) => checked,
            None => {
                Err(retired(&source.lines().next().unwrap_or_default().chars().take(80).collect::<String>()))
            }
        }
    }

    /// The definition of a source that is already an instance's.
    pub fn compile(&self, name: &str, source: &str, project: Option<&str>) -> Result<Arc<Shape>> {
        self.compile_new(name, source, project)
    }

    /// The definition of a source an instance is to be given.
    pub fn compile_new(&self, name: &str, source: &str, project: Option<&str>) -> Result<Arc<Shape>> {
        let _ = project;
        match self.behaviour_checked(source) {
            Some(Ok(shape)) => Ok(Arc::new(shape)),
            Some(Err(why)) => Err(Error::invalid(why)),
            None => Err(Error::invalid(retired(name))),
        }
    }
}
