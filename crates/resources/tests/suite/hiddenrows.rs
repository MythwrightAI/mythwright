//! The address of a row held to its place (card 1850; decision 0012, D5): a page and an ask of an agent are rows of the
//! factory's own two tables, and one of a place whoever asks does not open is nothing there, whichever way its address
//! is written. Over a journal in memory, with an engine and agents that run nothing (as `hidden.rs` sets one up).

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use journal::{Db, Journal, Logs};
use kernel::place::{AGENT_REQUESTS, FACTORY};
use kernel::topics::TOPICS;
use kernel::{ErrorKind, ManualClock, Opens, Principal, PrincipalKind};
use resources::{Address, Handles, resolve};
use serde_json::{Value, json};
use studio::collections::Spec;

struct Rig {
    handles: Handles,
    hosting: hosting::Hosting,
    dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.handles.engine.halt();
        self.handles.agents.halt();
        self.handles.studio.halt();
        self.hosting.halt();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn ada() -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: "ada".into(),
        name: "Ada".into(),
        scopes: vec!["*".into()],
        key: None,
        held_back: Vec::new(),
        opens: Opens::Every,
    }
}

/// Grace, who opens `yard` and the workspace `ours`.
fn grace() -> Principal {
    let set = |of: &str| BTreeSet::from([of.to_string()]);
    Principal {
        id: "grace".into(),
        name: "Grace".into(),
        opens: Opens::Only { projects: set("yard"), workspaces: set("ours") },
        ..ada()
    }
}

async fn rig() -> Rig {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("resources-{}", &kernel::id::secret()[..12]));
    std::fs::create_dir_all(&dir).unwrap();
    let logs = Logs::new(dir.join("logs"));
    let studio = studio::Studio::open(
        journal.clone(),
        Db::memory().unwrap(),
        dir.join("projects"),
        dir.join("attached"),
    )
    .await
    .unwrap();
    for project in ["Shop", "Yard"] {
        studio.projects.create(project, None, &ada()).await.unwrap();
    }
    let hosting = hosting::Hosting::new(journal.clone(), logs.clone(), dir.join("run")).await.unwrap();
    let config = agents::Config {
        api_url: "http://127.0.0.1:7700".into(),
        home: dir.join("slots"),
        bin: dir.join("bin"),
        program: None,
        default_adapter: None,
        extensions: dir.join("extensions"),
        offered: None,
        signins: dir.join("signins"),
        seal: link::own::Own::open(&dir).unwrap().at_rest(),
        data: dir.clone(),
        // Never the home of whoever runs the tests.
        user_home: Some(dir.join("home")),
    };
    let agents =
        agents::Agents::open(journal.clone(), studio.clone(), hosting.clone(), config).await.unwrap();
    let engine = runner::Engine::new(journal.clone(), logs, runner::Registry::new()).await.unwrap();
    let kept = modules::Kept::open(journal.clone(), Arc::new(modules::Loader::new())).await.unwrap();
    let shaped = shaped::Shaped::open(shaped::Handed {
        journal: journal.clone(),
        studio: studio.clone(),
        engine: engine.clone(),
        agents: agents.clone(),
        kept: Arc::new(kept),
        packages: None,
        gives: false,
    })
    .await
    .unwrap();
    Rig { handles: Handles { journal, studio, engine, agents, shaped, secrets: None }, hosting, dir }
}

/// What `address` comes to for `by`: its name, or how it is refused.
async fn named(rig: &Rig, address: &Address, by: &Principal) -> Result<String, (ErrorKind, String)> {
    let resolved = resolve(&rig.handles, address, by).await;
    resolved.map(|resolved| resolved.name).map_err(|refused| (refused.kind, refused.message))
}

/// The address of the row `id` of the factory's `table`. Written out it is read as none, since `@` is no project's id:
/// what makes one without reading it is what asks here.
fn row(table: &str, id: &str) -> Address {
    let written = format!("record:{FACTORY}/{table}/{id}");
    assert_eq!(Address::parse(&written).unwrap_err().kind, ErrorKind::Invalid);
    Address::Record { group: FACTORY.into(), table: table.into(), id: id.into() }
}

#[tokio::test]
async fn the_address_of_a_row_of_a_place_not_opened_is_nothing_there_however_it_is_written() {
    let rig = rig().await;
    let studio = &rig.handles.studio;
    let text = json!({ "type": "text" });
    for table in [TOPICS, AGENT_REQUESTS] {
        let fields = json!({ "title": text, "project": text, "workspace": text, "agent_project": text });
        let spec = Spec::read(&fields, &Value::Null, None).unwrap();
        let kept = studio.collections.ensure(FACTORY, table, spec, None, &ada()).await.unwrap();
        for (place, opened) in [
            (json!({ "project": "shop" }), false),
            (json!({ "workspace": "theirs" }), false),
            (json!({ "project": "yard", "agent_project": "shop" }), table == TOPICS),
            (json!({ "project": "yard" }), true),
            (json!({ "workspace": "ours" }), true),
        ] {
            let mut said = place.as_object().unwrap().clone();
            said.insert("title".into(), json!("Zanzibar plans"));
            let id = studio.collections.add(&kept, said, 1.0, &ada()).await.unwrap().id;
            let mut ways = vec![row(table, &id)];
            ways.extend((table == TOPICS).then(|| Address::parse(&format!("page:{id}")).unwrap()));
            for way in ways {
                let nothing = (ErrorKind::NotFound, format!("there is nothing at `{way}`"));
                let hers = if opened { Ok("Zanzibar plans".to_string()) } else { Err(nothing) };
                assert_eq!(named(&rig, &way, &grace()).await, hers, "{place}");
                assert_eq!(named(&rig, &way, &ada()).await, Ok("Zanzibar plans".into()), "{place}");
            }
        }
        // As of a number nobody has, for whoever asks.
        let nobodys = row(table, &format!("@-{table}-999"));
        for by in [ada(), grace()] {
            let nothing = (ErrorKind::NotFound, format!("there is nothing at `{nobodys}`"));
            assert_eq!(named(&rig, &nobodys, &by).await, Err(nothing));
        }
    }
}
