//! What a handler hears, where it names a setting (`${params.topic}`):
//! filled as `where` and `at` are, only of one that hears what is said
//! from outside, and only to a topic that may be said so.

use serde_json::{Value, json};

use super::Handler;
use runs::holes;

impl Handler {
    /// What it hears, with a setting it names filled (`${params.topic}`),
    /// as `where` and `at` are: only of one that hears what is said from
    /// outside, and only to a topic that may be said so. An outside topic is
    /// never what the runner says of its own steps and runs, which is what
    /// lets a hole there be passed over in what is owed them
    /// (`runs::ran::heard_by`).
    pub(super) fn heard(&self, pattern: &str) -> Result<String, String> {
        if !holes::has_holes(pattern) {
            return Ok(pattern.to_string());
        }
        if !self.trigger.outside {
            return Err(format!(
                "the handler `{}` hears `{pattern}`, and only one that hears what is said from outside \
                 (`outside: true`) may name a setting there",
                self.trigger.name
            ));
        }
        let mut scope = self.engine.base_scope(&self.live);
        scope.retain(|name, _| name == "params");
        let filled = holes::render(&Value::String(pattern.to_string()), &scope)?;
        let topic = filled.as_str().unwrap_or_default().to_string();
        behaviour::outside::sayable(&topic).map_err(|error| {
            format!(
                "the handler `{}` hears nothing, since `{pattern}` came to `{topic}`: {}",
                self.trigger.name, error.message
            )
        })?;
        Ok(topic)
    }

    pub(super) async fn hears_nothing(&self, error: String) {
        let source = kernel::Source::instance(&self.live.id);
        let data = json!({ "handler": self.trigger.name, "error": error });
        self.engine.emit("handler.failed", source, data).await;
    }
}
