//! What loads a behaviour, handed to a sandbox by whoever makes it: the
//! daemon hands the WebAssembly host's, which this crate never links, and
//! here a stand-in written in Rust.

use std::sync::Arc;

use behaviour::{Behaviour, Failed, Kind, Loads, Meta};
use serde_json::{Value, json};

use crate::Rig;

const QUIET: &str = "blueprint: quiet\nsteps:\n  ready: { do: noop }\n";

/// A behaviour that ends passed, called what its text says.
struct Ends(Meta);

impl Behaviour for Ends {
    fn meta(&self) -> &Meta {
        &self.0
    }
    fn next(&self, _: &Value) -> Result<Value, Failed> {
        Ok(json!({ "end": "passed" }))
    }
}

/// Loads a script whose whole text is its name; refuses every other kind.
struct Named;

impl Loads for Named {
    fn load(&self, kind: Kind, source: &str) -> Result<Arc<dyn Behaviour>, String> {
        if kind != Kind::Script {
            return Err(format!("a {} is not loaded by this stand-in", format!("{kind:?}").to_lowercase()));
        }
        let meta = Meta { name: source.to_string(), ends: vec!["passed".into()], ..Meta::default() };
        Ok(Arc::new(Ends(meta)))
    }
}

#[tokio::test]
async fn a_sandbox_loads_a_behaviour_through_what_it_was_handed_and_says_why_where_it_cannot() {
    let rig = Rig::loading(QUIET, Arc::new(Named)).await;
    let loaded = rig.sandbox.behaviour(Kind::Script, "council").unwrap();
    assert_eq!(loaded.meta().name, "council");
    assert_eq!(loaded.next(&json!({})).unwrap(), json!({ "end": "passed" }));
    let refused = rig.sandbox.behaviour(Kind::Module, "(module)").err().unwrap().message;
    assert_eq!(refused, "the behaviour was not loaded: a module is not loaded by this stand-in");
    rig.end().await;

    let handed_none = Rig::new(QUIET).await;
    let refused = handed_none.sandbox.behaviour(Kind::Script, "council").err().unwrap().message;
    assert!(refused.contains("made with nothing that loads a behaviour"), "{refused}");
    handed_none.end().await;
}
