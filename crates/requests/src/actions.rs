//! The steps any blueprint can take with requests, a project's pipeline's
//! above all: `requests.run`, a collection of saved requests run and what
//! it came to measured and said (`collected`); and `http.request`, one
//! request to an address outside the factory, sent by the daemon and
//! checked as a saved request is (`outside`, `checks`).
//!
//! Each is done as whoever the run is: what the instance was applied
//! with. `http.request` takes `http:send` as its capability, so a
//! blueprint that may decide it is applied only by whoever holds it; a
//! collection that holds a request to an address is refused by name
//! where whoever runs it does not.

use std::sync::{Arc, OnceLock};

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use conductor::{ActionError, ActionResult, Registry};
use kernel::BoxFut;
use serde_json::{Value, json};

use crate::Requests;
use crate::checks::{self, Answer};
use crate::outside::{self, SCOPE};
use crate::sent::KEPT;
use crate::written::{self, Goes, cut};

/// What the keeper of saved requests is found by as a step runs: handed
/// once the daemon's routes are there to be asked, which is after the
/// actions are registered. Nothing, where the daemon is going.
pub type Keeper = Arc<dyn Fn() -> Option<Requests> + Send + Sync>;
/// Where it is handed.
pub type Later = Arc<OnceLock<Keeper>>;

/// What the actions are called.
pub const RUN: &str = "requests.run";
pub const HTTP: &str = "http.request";

/// The most of what an address answers that is read.
const MOST: usize = 4 * 1024 * 1024;
/// How long `http.request` is measured as.
pub const SENT: &str = "http.request";

/// Adds `requests.run` and `http.request`.
pub fn register(registry: &mut Registry, later: Later) {
    let spec = ActionSpec::new(
        RUN,
        "Run a collection of a project's saved requests: every one kept in a folder (and the folders in it), sent \
         in turn as a person sends each, each answer kept with what came of its checks; measured and said \
         (`requests.ran`) with how many passed, how many failed and how long it took. Fails where any failed, \
         unless told not to.",
    )
    .arg("project", T::String, "which project (default: this instance's)")
    .arg("folder", T::String, "the folder whose requests are run (default: every saved request)")
    .arg("environment", T::String, "the environment each is sent under (default: each one's own)")
    .arg("failing", T::Bool, "whether the step fails where a request failed (default: true)")
    .capability("records:write")
    .output("passed", "how many were answered as their checks say")
    .output("failed", "how many were not, or could not be sent")
    .output("ms", "how long it took, every one of them")
    .output("requests", "each as it went: its id, title, kept answer, status, time, checks and whether it passed");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let later = later.clone();
        Box::pin(async move {
            let keeper = later.get().and_then(|keeper| keeper()).ok_or_else(|| {
                ActionError::new(
                    "the daemon is going, and sends no saved request: run this again once it is back",
                )
            })?;
            let project = project_of(cx.project(), &args)?;
            let said = |name: &str| args.get(name).and_then(Value::as_str).map(str::to_string);
            let folder = said("folder").unwrap_or_default();
            let environment = said("environment").filter(|name| !name.trim().is_empty());
            let ran = keeper.run_collection(&project, &folder, environment, cx.principal()).await?;
            if ran.failed > 0 && args.get("failing").and_then(Value::as_bool).unwrap_or(true) {
                return Err(ActionError::new(ran.failures()).with_data(ran.as_value()));
            }
            Ok(ran.as_value())
        })
    });

    let spec = ActionSpec::new(
        HTTP,
        "Send one request to an address outside the factory (`http://…`), from the daemon, so that a browser's \
         rules for another origin do not stand in its way; and check what came back as a saved request's checks \
         are written, a line each. Takes `http:send`. Fails where a check failed, unless told not to.",
    )
    .required("url", T::String, "where it is sent, whole: `http://127.0.0.1:8080/health`")
    .arg("method", T::String, "GET, POST, PUT, PATCH or DELETE (default: GET)")
    .arg("headers", T::String, "a header a line, `Name: value`")
    .arg("body", T::Any, "what is sent: text as it is, anything else as its JSON")
    .arg("checks", T::String, "a check a line: `status is 200`, `$.ok equals true`, `within 500 ms`")
    .arg("failing", T::Bool, "whether the step fails where a check failed (default: true)")
    .capability(SCOPE)
    .output("status", "the status it was answered with")
    .output("ms", "how long it took to be answered, whole")
    .output("headers", "the headers it was answered with, each `[name, value]`")
    .output("body", "what came back, as text, to what is kept")
    .output("checks", "what came of each check, a line each")
    .output("passed", "whether every check held; nothing, where it said none");
    registry.add_fn(spec, |cx, args| -> BoxFut<'static, ActionResult> {
        Box::pin(async move {
            let said = |name: &str| args.get(name).and_then(Value::as_str).unwrap_or_default().to_string();
            let url = said("url");
            outside::may_send(&url, cx.principal())?;
            let address = outside::address(&url)?;
            let method = match said("method") {
                method if method.trim().is_empty() => "GET".to_string(),
                method => written::method(&method)?,
            };
            let headers = written::headers(&said("headers"), Goes::Outside)?;
            let read = checks::read(&said("checks"))?;
            let body = match args.get("body") {
                None | Some(Value::Null) => None,
                Some(Value::String(text)) => Some(text.clone()),
                Some(other) => Some(other.to_string()),
            };
            let came = outside::send(&method, address, &headers, body, MOST).await?;
            let answered = Answer { status: came.status, ms: came.ms, body: &came.text };
            let ran: Vec<checks::Came> = read.iter().map(|(line, check)| checks::held(line, check, answered)).collect();
            let passed = checks::passed(&ran);
            let lines: Vec<String> = ran.iter().map(checks::Came::line).collect();
            let project = cx.project().unwrap_or_default().to_string();
            let held = passed.unwrap_or(came.status < 400);
            cx.engine().journal().measure(SENT, &[("project", &project)], came.ms as f64, held);
            let (kept, _) = cut(&came.text, KEPT);
            let output = json!({
                "status": came.status, "ms": came.ms, "headers": came.headers, "body": kept, "cut": came.cut || kept.len() < came.text.len(),
                "checks": lines, "passed": passed,
            });
            if passed == Some(false) && args.get("failing").and_then(Value::as_bool).unwrap_or(true) {
                let failed: Vec<&String> = lines.iter().filter(|line| line.starts_with("failed")).collect();
                let failed: Vec<&str> = failed.iter().map(|line| line.as_str()).collect();
                return Err(ActionError::new(format!("`{url}` was answered, and {}", failed.join("; ")))
                    .with_data(output));
            }
            Ok(output)
        })
    });
}

/// The project a step names, or its instance's.
fn project_of(own: Option<&str>, args: &kernel::Fields) -> Result<String, ActionError> {
    match args.get("project").and_then(Value::as_str).filter(|project| !project.is_empty()) {
        Some(project) => Ok(project.to_string()),
        None => own.map(str::to_string).ok_or_else(|| {
            ActionError::new("which project? give `project`, or apply this blueprint within one")
        }),
    }
}
