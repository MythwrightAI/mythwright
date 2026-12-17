//! A handler that fires at a time of day (`at:`, `behaviour::at`). When
//! it last fired is kept beside its instance's rows in the write that
//! makes the run it starts (`Store::insert_run_beside`), so a time that
//! came while the conductor was stopped or held is fired once as it is
//! back (the last of them), and none twice. Kept before the run, a time
//! whose run never came of it (held, ended, the write refused, the daemon
//! gone between the two) was taken for fired, and that day's run was lost.

use std::time::Duration;

use serde_json::json;

use super::Handler;

impl Handler {
    pub(super) async fn at(&mut self, written: &str) {
        let journal = self.engine.own().clone();
        let clock = journal.clock().clone();
        let mut scope = self.engine.base_scope(&self.live);
        scope.retain(|name, _| matches!(name.as_str(), "params" | "instance" | "target"));
        let (text, at) = match runs::holes::at_filled(written, &scope) {
            Ok(at) => at,
            Err(error) => {
                let error = format!("the handler `{}` never fires: {error}", self.trigger.name);
                let data = json!({ "handler": self.trigger.name, "error": error });
                self.engine.emit("handler.failed", kernel::Source::process(&self.live.id), data).await;
                return;
            }
        };
        let memory = format!("{}/{}", self.live.id, self.trigger.name);
        let kept = journal.kv_get(runs::beside::AT, &memory).await.ok().flatten();
        let made =
            self.engine.inner.store.process(&self.live.id).await.ok().flatten().map(|made| made.created);
        let (mut last, keep) = behaviour::at::begun(kept.as_ref(), &text, clock.now_ms(), made);
        if keep {
            let began = behaviour::at::kept(&text, last);
            let _ = self.engine.tried(|| journal.kv_set(runs::beside::AT, &memory, &began)).await;
        }
        loop {
            let now = clock.now_ms();
            match at.due(last, now) {
                Ok(due) => {
                    let fired = behaviour::at::kept(&text, due);
                    let data = json!({ "handler": self.trigger.name, "at": due });
                    let event = json!({ "topic": "timer", "ts": clock.now_ms(), "data": data });
                    let begun = self.begin(event, &journal, 0, Some((runs::beside::AT, &fired))).await;
                    if !begun && (self.cancel.is_cancelled() || self.retired()) {
                        return;
                    }
                    // Not begun, as its run could not be written, it is not
                    // fired again until a start finds it still due.
                    last = due;
                }
                Err(None) => return,
                Err(Some(next)) => tokio::select! {
                    () = clock.sleep(Duration::from_millis((next - now).max(0) as u64)) => {}
                    () = self.cancel.cancelled() => return,
                    () = self.heard.retire.cancelled() => return,
                },
            }
        }
    }
}
