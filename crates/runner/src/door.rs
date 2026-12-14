//! An action asked by a door (a route, the command line, the factory's bot)
//! rather than by a step of a run: done here as whoever asked, held to what
//! it takes as a step's action is, with no run around it. And an action done
//! as a part of another's, within the same step, for whoever that one says.
//!
//! So an action that is one immediate change is reached the same way by a
//! blueprint's step and by a person at any door (decision 0044): one path,
//! credited to whoever asked, whichever door they asked at.

use std::sync::Arc;

use kernel::{Cancel, Fields, Principal, Source};

use crate::action::{ActionCx, ActionError, ActionResult, CxInner, check_args};
use crate::engine::Engine;
use runs::sink::{self, Sink};

impl Engine {
    /// Does `action` for `project` as `principal` asked it at a door, and
    /// says what it came to. Refused, as a step's would be, where they may
    /// not use it or what they handed it is not what it takes; the runner's
    /// own (`wait`, `call`, …) happen only in a run, and are refused here.
    pub async fn act(
        &self,
        action: &str,
        project: Option<String>,
        principal: Principal,
        args: Fields,
    ) -> ActionResult {
        // By the conductor that runs the project, where it has one of its own.
        if let Ok(conductor) = self.of(project.as_deref()).await
            && !Arc::ptr_eq(&conductor.inner, &self.inner)
        {
            return Box::pin(conductor.act(action, project, principal, args)).await;
        }
        if behaviour::intrinsic(action).is_some() {
            return Err(ActionError::new(format!(
                "`{action}` is the runner's own and happens only in a run: apply a blueprint that does it"
            )));
        }
        let Some(handler) = self.registry().get(action) else {
            return Err(ActionError::new(match self.registry().absent(action, false) {
                Some(why) => why,
                None => format!("there is no action called `{action}`"),
            }));
        };
        runs::ran::may_use(&principal, handler.spec()).map_err(ActionError::new)?;
        check_args(handler.spec(), &args)?;
        let source = Source { actor: Some(principal.actor()), ..Source::default() };
        let (sink, _matched) = Sink::new(
            self.inner.own.clone(),
            self.inner.logs.clone(),
            sink::log_id("door", action),
            source,
            Vec::new(),
        );
        let cx = ActionCx {
            inner: Arc::new(CxInner {
                engine: self.clone(),
                process: String::new(),
                behaviour: String::new(),
                project,
                run: String::new(),
                step: String::new(),
                attempt: 1,
                principal,
                cancel: Cancel::new(),
                env: Default::default(),
                sink: Arc::new(sink),
                labels: Default::default(),
                element: None,
                secrets: Default::default(),
                kept: true,
                again: false,
                around: None,
                doing: "asked at a door".into(),
                limit: None,
                anew: None,
            }),
        };
        handler.run(cx, args).await
    }
}

impl ActionCx {
    /// This step, for `project` and as `principal`: what an action that does
    /// its work by others hands each of them (`call`). The run, the step and
    /// where its lines go stay as they are.
    pub fn asking(&self, project: Option<&str>, principal: Principal) -> ActionCx {
        let was = &self.inner;
        ActionCx {
            inner: Arc::new(CxInner {
                engine: was.engine.clone(),
                process: was.process.clone(),
                behaviour: was.behaviour.clone(),
                project: project.map(str::to_string),
                run: was.run.clone(),
                step: was.step.clone(),
                attempt: was.attempt,
                principal,
                cancel: was.cancel.clone(),
                env: was.env.clone(),
                sink: was.sink.clone(),
                labels: was.labels.clone(),
                element: was.element.clone(),
                secrets: was.secrets.clone(),
                kept: was.kept,
                again: was.again,
                around: was.around.clone(),
                doing: was.doing.clone(),
                limit: was.limit,
                anew: was.anew.clone(),
            }),
        }
    }

    /// Does `action` as a part of this one, with this context: held to what
    /// it takes, as whoever this context is for, as a step's action is.
    pub async fn call(&self, action: &str, args: Fields) -> ActionResult {
        let Some(handler) = self.engine().registry().get(action) else {
            return Err(ActionError::new(format!("there is no action called `{action}` here")));
        };
        runs::ran::may_use(self.principal(), handler.spec()).map_err(ActionError::new)?;
        check_args(handler.spec(), &args)?;
        handler.run(self.clone(), args).await
    }
}
