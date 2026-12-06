//! A run handed to whoever asks, as `api` hands every run (`api::handed::run`): whole where they may be told what set
//! it off, otherwise without what it kept of that. This crate cannot name `api`, so `api` hands the doing of it in
//! (`App::hand`), and every run read here leaves through [`run`].

use std::sync::Arc;

use kernel::{BoxFut, Principal};
use runner::RunInfo;
use serde_json::Value;

use crate::App;

/// A run as `api` hands it to whoever asks (`api::handed::run`).
pub type Hand = Arc<dyn Fn(Principal, RunInfo) -> BoxFut<'static, Value> + Send + Sync>;

/// `read` as it is handed to `who`.
pub async fn run(app: &App, who: &Principal, read: RunInfo) -> Value {
    (app.hand)(who.clone(), read).await
}
