//! What says who looks after what is applied at the top (`Supervisors`), and what `instance.finished` says of it
//! (`said`). Out of `runner`'s `supervised`, which offers each under the name it had.

/// What says who looks after what is applied at the top: installed once
/// by whoever runs the factory (`runner::Engine::set_supervisors`).
pub trait Supervisors: Send + Sync {
    /// Who looks after what is applied at the top for `project` (None:
    /// the factory), of `behaviour`; None for nobody.
    fn of(&self, project: Option<&str>, behaviour: &str) -> Option<String>;

    /// Why an apply of `behaviour` under `key` for `project` as
    /// `principal` is refused, where what answers keeps that for its own;
    /// None where it is not. `at` is whether it is at the top, and the
    /// behaviour of what is live under the key there already, if anything.
    fn refuses(
        &self,
        _project: Option<&str>,
        _behaviour: &str,
        _key: &str,
        _principal: &kernel::Principal,
        _at: (bool, Option<&str>),
    ) -> Option<String> {
        None
    }
}

/// What `instance.finished` says, with what looks after the instance
/// beside it where something does: nothing more where nothing does.
pub fn said(mut said: serde_json::Value, supervisor: Option<String>) -> serde_json::Value {
    if let (Some(supervisor), Some(fields)) = (supervisor, said.as_object_mut()) {
        fields.insert("supervisor".into(), serde_json::Value::String(supervisor));
    }
    said
}
