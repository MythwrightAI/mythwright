//! A blueprint of somebody's own that stands and is given its settings anew:
//! one that says `asked_as_carried` is asked then, as one in Rust is, and
//! shown what it was; one that does not say it is asked nothing. Played with
//! real scripts on an engine of its own. Nothing here waits on time.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use behaviour::{Kind, Loads, Shipped};
use journal::{EventQuery, Journal, Logs};
use kernel::{ManualClock, Principal};
use modules::Loader;
use runner::{Apply, Engine, Registry};
use serde_json::{Value, json};

/// How long something is waited for before the test fails for it.
const PATIENCE: Duration = Duration::from_secs(20);

/// One that stands, takes its settings where it is, and says so whenever it
/// is asked as it is given them anew: how many it had, and how many it has.
const STANDS: &str = r#"
var meta = {
  name: "NAME",
  version: "1",
  takes: [{ name: "many", kind: "number" }],
  hears: [{ name: "poke", on: "never.said" }],
  ends: ["on"],
  carried: true,
  SAYS
};
function next(view) {
  if (view.by !== "on_update" || (view.done || []).length) return { end: "on" };
  const said = { topic: "asked.anew", had: view.was.params.many, has: view.about.many };
  return { do: [{ key: "told", do: "emit", with: said }] };
}
"#;

struct Rig {
    engine: Engine,
    journal: Journal,
    dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.engine.halt();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Rig {
    /// An engine that has `scripts`, each loaded as a person's is.
    async fn new(scripts: &[String]) -> Rig {
        let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
        let dir =
            PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("carried-{}", kernel::id::secret()));
        let engine = Engine::new(journal.clone(), Logs::new(dir.clone()), Registry::new()).await.unwrap();
        let mut found = Shipped::default();
        for script in scripts {
            found.add(Loader::new().load(Kind::Script, script).unwrap());
        }
        engine.set_behaviours(Arc::new(found));
        Rig { engine, journal, dir }
    }

    /// Applies `name` with `many`, and waits for the run that came of it.
    async fn apply(&self, name: &str, many: i64) {
        let request = Apply {
            params: kernel::fields(json!({ "many": many })),
            key: Some(name.to_string()),
            ..Apply::new(format!("{name}@1"), Principal::system())
        };
        let run = self.engine.apply(request).await.unwrap().run.expect("a run was begun");
        let ended = tokio::time::timeout(PATIENCE, self.engine.wait_run(&run)).await.unwrap().unwrap();
        assert_eq!(ended.error, None, "{name}");
    }

    /// What was said by whoever was asked as it was given its settings anew.
    async fn told(&self) -> Vec<(Value, Value)> {
        let query = EventQuery { topics: "asked.anew".into(), ..Default::default() };
        let said = self.journal.read(query).await.unwrap();
        said.into_iter().map(|event| (event.data["had"].clone(), event.data["has"].clone())).collect()
    }
}

#[tokio::test]
async fn a_script_that_says_it_is_asked_as_it_is_given_its_settings_anew_is_and_one_that_does_not_is_not() {
    let script = |name: &str, says: &str| STANDS.replace("NAME", name).replace("SAYS", says);
    let rig = Rig::new(&[script("asks", "asked_as_carried: true"), script("quiet", "")]).await;
    for name in ["asks", "quiet"] {
        rig.apply(name, 1).await;
    }
    assert_eq!(rig.told().await, [], "nothing is asked so as one begins");
    rig.apply("quiet", 2).await;
    assert_eq!(rig.told().await, [], "one that does not say it is asked nothing");
    rig.apply("asks", 2).await;
    assert_eq!(rig.told().await, [(json!(1), json!(2))], "and one that says it is shown what it was");
}
