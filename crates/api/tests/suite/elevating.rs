//! How the rig asks elevated, as the command line on this machine does
//! (`people::elevated`, `Rig::sent`): a nonce the node gives and what the
//! rig's data folder proves of it, beside the owner's session; and a
//! request that is never asked again elevated, for a test of the refusal.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{ANSWERED, Rig};

impl Rig {
    /// What elevates one request by itself (`x-elevate`): a nonce the node
    /// gave, and what the rig's data folder proves of it.
    pub async fn elevation_proof(&self) -> String {
        let asked = self.sent_with(Method::POST, "/api/auth/once/asked", None, Some(json!({})), None).await;
        let nonce = asked.1["nonce"].as_str().expect("a nonce to prove").to_string();
        let proof = api::opened::proves(&self.config.data_dir, &nonce).expect("the rig's data folder proves");
        format!("{nonce}.{proof}")
    }

    /// The same, never asked again elevated: what a test of the refusal sends.
    pub async fn unelevated(&self, method: Method, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        self.sent_with(method, path, Some(&self.token), body, None).await
    }

    pub(crate) async fn sent_with(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
        elevated: Option<String>,
    ) -> (StatusCode, Value) {
        let mut request = self.client.request(method.clone(), format!("{}{path}", self.url));
        if let Some(token) = token.filter(|token| !token.is_empty()) {
            request = request.bearer_auth(token);
        }
        if let Some(elevated) = elevated {
            request = request.header("x-elevate", elevated);
        }
        if let Some(body) = &body {
            request = request.json(body);
        }
        // A node that never answers is a test that says so and which
        // request it was, not one that waits for ever and its gate with
        // it: what a route still has to ask a journal that has shut at a
        // place it was told is never done.
        let answered = tokio::time::timeout(ANSWERED, async {
            let response = request.send().await.unwrap();
            let status = response.status();
            (status, response.text().await.unwrap())
        });
        let Ok((status, text)) = answered.await else {
            // Where it sticks, where it is the journal's having shut: what
            // the route asked after the place, and where it asked it.
            let held = self.node().app.journal.held_up();
            let held = match held.is_empty() {
                true => String::new(),
                false => format!(
                    "\nwhat was asked of a journal after it shut, never to be done:\n  {}",
                    held.join("\n  ")
                ),
            };
            // Setting up a play applies both the board and the fleet.
            // Name the blueprint without printing its parameters.
            let applying = match (path, body.as_ref().and_then(|b| b.get("blueprint"))) {
                ("/api/apply", Some(Value::String(name))) => format!(" ({name})"),
                _ => String::new(),
            };
            let load =
                hosting::measured::load().map_or_else(|| "unavailable".to_owned(), |n| format!("{n:.2}"));
            panic!(
                "timed out waiting for: the node's answer to {method} {path}{applying}\n\
                 one-minute load average: {load}{held}"
            )
        };
        (status, serde_json::from_str(&text).unwrap_or(Value::String(text)))
    }
}
