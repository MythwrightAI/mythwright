//! A collection of saved requests run as one: every request kept in a
//! folder (and the folders in it), one after another, as a person sends
//! each, each answer kept with what came of its checks. What it came to
//! (how many passed, how many failed, how long it all took) is measured
//! and said (`requests.ran`), so that a pipeline's step, a blueprint or a
//! person running one finds it in the project's measurements and events.

use std::time::Instant;

use kernel::{Error, ErrorKind, Principal, Result, Source};
use serde_json::{Value, json};
use studio::models::Request as Saved;

use crate::sent::Asked;
use crate::{RESPONSES, Requests};

/// What a collection run is measured as, and said as.
pub const RAN: &str = "requests.ran";

/// What running a collection came to.
#[derive(Clone, Debug)]
pub struct Ran {
    pub folder: String,
    pub passed: usize,
    pub failed: usize,
    pub ms: u64,
    /// Each request as it went, in the order it was sent.
    pub each: Vec<Value>,
}

impl Ran {
    /// As it is answered and handed on as a step's output.
    pub fn as_value(&self) -> Value {
        json!({
            "folder": self.folder, "passed": self.passed, "failed": self.failed, "ms": self.ms,
            "requests": self.each,
        })
    }

    /// What it says where some failed: how many, and which, with why.
    pub fn failures(&self) -> String {
        let which: Vec<String> = self
            .each
            .iter()
            .filter(|one| one["passed"] == json!(false))
            .map(|one| {
                let why = one["why"].as_str().map(str::to_string).unwrap_or_else(|| {
                    let failed: Vec<&str> = one["checks"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .filter(|line| line.starts_with("failed"))
                        .collect();
                    match failed.as_slice() {
                        [] => format!("answered {}", one["status"]),
                        failed => failed.join("; "),
                    }
                });
                format!("`{}` ({why})", one["title"].as_str().unwrap_or_default())
            })
            .collect();
        format!(
            "{} of the {} requests of {} failed: {}",
            self.failed,
            self.passed + self.failed,
            called(&self.folder),
            which.join(", ")
        )
    }
}

/// A folder as it is said: the collection, or every saved request.
fn called(folder: &str) -> String {
    match folder.is_empty() {
        true => "the project".into(),
        false => format!("`{folder}`"),
    }
}

/// Whether a request kept in `kept` is of the collection `folder`: in it,
/// or in a folder in it. Every request is of the collection of no folder.
pub fn in_folder(kept: &str, folder: &str) -> bool {
    let (kept, folder) = (kept.trim().trim_matches('/'), folder.trim().trim_matches('/'));
    folder.is_empty() || kept == folder || kept.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))
}

impl Requests {
    /// Sends every request of `project` kept in `folder`, in the order they
    /// were made, under `environment` where one is said and each one's own
    /// otherwise, as `by`. A request one may not send (one to an address
    /// outside the factory, by somebody without the scope) stops the run
    /// with why; anything else that goes wrong in sending one fails that one.
    pub async fn run_collection(
        &self,
        project: &str,
        folder: &str,
        environment: Option<String>,
        by: &Principal,
    ) -> Result<Ran> {
        by.require("records:write")?;
        let folder = folder.trim().trim_matches('/').to_string();
        let of: Vec<_> = self
            .list(project, by)
            .await?
            .into_iter()
            .filter(|record| in_folder(&Saved::read(&record.data).folder, &folder))
            .collect();
        if of.is_empty() {
            return Err(Error::not_found(format!(
                "`{project}` has no saved request in {}: save one there first (`{} api save`, or Save in Try)",
                called(&folder),
                brand::CLI
            )));
        }
        let began = Instant::now();
        let (mut passed, mut failed, mut each) = (0, 0, Vec::new());
        for record in of {
            let title = Saved::read(&record.data).title;
            let asked = Asked { environment: environment.clone(), sent_as: None };
            let went = match self.send(project, &record.id, asked, by).await {
                Ok(sent) => {
                    let answer = &sent["answer"];
                    let status = answer["status"].as_u64().unwrap_or_default();
                    let held = answer["passed"].as_bool().unwrap_or(status < 400);
                    json!({
                        "request": record.id, "title": title, "response": sent["response"]["id"],
                        "status": status, "ms": answer["ms"], "passed": held, "checks": answer["checks"],
                    })
                }
                Err(err) if err.kind == ErrorKind::Denied => return Err(err),
                Err(err) => {
                    json!({ "request": record.id, "title": title, "passed": false, "why": err.message })
                }
            };
            match went["passed"] == json!(true) {
                true => passed += 1,
                false => failed += 1,
            }
            each.push(went);
        }
        let ran = Ran { folder, passed, failed, ms: began.elapsed().as_millis() as u64, each };
        let journal = self.engine.journal();
        journal.measure(RAN, &[("project", project)], ran.ms as f64, ran.failed == 0);
        let reads = self.studio.collections.get(project, RESPONSES).await?.reads;
        let about = json!({
            "project": project, "folder": ran.folder, "passed": ran.passed, "failed": ran.failed, "ms": ran.ms,
            "by": by.actor(),
        });
        journal.emit(RAN, Source::actor(by.actor()).taking(reads.as_deref()), about).await?;
        Ok(ran)
    }
}
