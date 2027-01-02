//! A keystroke of the search (`GET /api/search`, what Ctrl+K asks as
//! somebody types) on a factory of many projects, channels, agents,
//! processes and runs (card 1344). What it finds by what things are called
//! is what reading every process and run whole would give; what it asks
//! of the databases is held to `[keystroke]` of `build-budget.toml`, and
//! does not grow with the runs where nothing typed could begin a run's id;
//! and where its time goes is measured part by part (`search.answered`).
//! No time is held here: those are the machine's. Where
//! `KEYSTROKE_COSTS` is set, a factory of a size like one in use is seeded
//! and the time of each keystroke is said by part (*What a keystroke of
//! the search costs* in `docs/build-times.md`).

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use futures_util::future::join_all;
use kernel::Principal;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use studio::search::Named;

use crate::Rig;
use crate::apart::COUNTER;

/// What each process seeded runs: one step, which says something.
const HELLO: &str = "blueprint: hello\nsteps:\n  say: { do: log, with: { message: hello } }\n";

/// What was seeded that a search may name whole.
struct Seeded {
    run: String,
    instance: String,
}

/// A factory of `projects` projects, each with `each` processes applied
/// under keys of their own (a run each), three channels with a few
/// messages, and an agent for every other project; and a counter in the
/// first project, which hears what is said of it.
async fn seeded(rig: &Rig, projects: usize, each: usize) -> Seeded {
    let hello = rig.loaded(HELLO).await;
    let mut last = Value::Null;
    for n in 0..projects {
        let project = format!("proj{n}");
        rig.send("/api/projects", json!({ "name": format!("Proj{n}"), "set_up": false })).await;
        let applies = (0..each).map(|k| {
            let body =
                json!({ "blueprint": hello, "key": format!("k{k}"), "project": project, "wait": true });
            async move { rig.send("/api/apply", body).await }
        });
        last = join_all(applies).await.pop().unwrap_or(last);
        for c in 0..3 {
            let made = rig
                .send("/api/channels", json!({ "name": format!("chan{n}x{c}"), "project": project }))
                .await;
            let channel = made["id"].as_str().unwrap().to_string();
            for m in 0..3 {
                let body = json!({ "body": format!("search the index for what was said, {n} {c} {m}") });
                rig.send(&format!("/api/channels/{channel}/messages"), body).await;
            }
        }
        if n % 2 == 0 {
            let agent = json!({ "name": format!("helper{n}"), "adapter": "builtin", "project": project });
            rig.send("/api/agents", agent).await;
        }
    }
    let asked = json!({ "source": COUNTER, "project": "proj0", "key": "counter", "wait": true });
    assert_eq!(rig.send("/api/apply", asked).await["finished"]["status"], "ok");
    rig.node().app.studio.search.catch_up().await.unwrap();
    let text = |key: &str| last[key].as_str().unwrap_or_else(|| panic!("{key} in {last}")).to_string();
    Seeded { run: text("run"), instance: text("instance") }
}

/// What is said of the first project `runs` times, each heard by its
/// counter as a run of its own: runs and no process.
async fn more_runs(rig: &Rig, runs: u64) {
    for n in 0..runs - 1 {
        rig.send("/api/emit/s.thing", json!({ "project": "proj0", "n": n })).await;
    }
    crate::apart::thing(rig, "proj0", runs - 1).await;
}

/// What the search answers to `asked` (what follows `/api/search?`).
async fn searched(rig: &Rig, asked: &str) -> Value {
    rig.read(&format!("/api/search?{asked}")).await
}

/// Something found by what it is called, as `named_whole` makes it.
fn named(
    (reference, kind): (String, &'static str),
    (project, title): (Option<String>, String),
    (also, place): (Vec<String>, Option<String>),
    link: Value,
) -> Named {
    Named { reference, kind, project, title, also, place, link }
}

/// What is found by what it is called, as the search found it before card
/// 1344: every kind read one after the other, and of the runner the 500
/// newest processes and the 200 newest runs read whole, whatever was typed.
async fn named_whole(rig: &Rig, text: &str, kinds: &[String], projects: &[String]) -> Vec<Named> {
    let app = &rig.node().app;
    let who = Principal::system();
    let asks = |one: &str| kinds.is_empty() || kinds.iter().any(|kind| kind == one);
    let within =
        |of: Option<&str>| projects.is_empty() || of.is_some_and(|of| projects.iter().any(|one| one == of));
    let project = projects.first().cloned();
    let mut all = Vec::new();
    if asks("project") {
        for one in app.studio.projects.list().await.unwrap() {
            if within(Some(&one.id)) {
                let link = json!({ "id": one.id });
                let reference = (format!("project:{}", one.id), "project");
                all.push(named(reference, (Some(one.id.clone()), one.name), (vec![one.id], None), link));
            }
        }
    }
    if asks("channel") {
        for one in app.studio.channels.readable(&who).await.unwrap() {
            if !one.conversation && within(one.project.as_deref()) {
                let title = one.title.unwrap_or_else(|| format!("#{}", one.name));
                let link = json!({ "channel": one.id });
                let reference = (format!("channel:{}", one.id), "channel");
                all.push(named(reference, (one.project, title), (vec![], None), link));
            }
        }
    }
    if asks("person") && project.is_none() {
        for one in app.studio.identity.accounts().await.unwrap() {
            let actor = one.principal().actor();
            let small = one.name.to_lowercase();
            let words: Vec<&str> = small
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .filter(|word| !word.is_empty())
                .collect();
            let link = json!({ "actor": actor, "name": one.name });
            let also = vec![format!("@{}", words.join("-"))];
            all.push(named((actor, "person"), (None, one.name.clone()), (also, None), link));
        }
    }
    if asks("agent") && project.is_none() {
        for slot in app.agents.slots().await.unwrap() {
            let actor = format!("agent:{}", slot.name);
            let link = json!({ "actor": actor, "name": slot.name });
            let also = vec![format!("@{}", slot.name)];
            all.push(named((actor, "agent"), (None, slot.name.clone()), (also, None), link));
        }
    }
    if asks("run") {
        let mut called: HashMap<String, String> = HashMap::new();
        let filter = runner::ProcessFilter {
            roots_only: true,
            project: project.clone(),
            limit: 500,
            ..Default::default()
        };
        for one in app.engine.processes(filter).await.unwrap() {
            let name = kernel::text::unversioned(&one.behaviour);
            let title = match one.key.is_empty() || one.key == one.behaviour || one.key == name {
                true => name.to_string(),
                false => format!("{name} · {}", one.key),
            };
            called.insert(one.id.clone(), title.clone());
            let link = json!({ "instance": one.id });
            let reference = (format!("instance:{}", one.id), "run");
            all.push(named(
                reference,
                (one.project, title),
                (vec![one.id], Some("Applied".to_string())),
                link,
            ));
        }
        let mut runs = app.engine.recent_runs(200, project.clone()).await.unwrap();
        let whole = text.trim();
        let an_id = whole
            .strip_prefix("run_")
            .is_some_and(|rest| rest.len() == 16 && rest.chars().all(char::is_alphanumeric));
        if an_id && !runs.iter().any(|run| run.id == whole) {
            runs.extend(app.engine.run(whole).await.ok());
        }
        for run in runs {
            let of = called.get(&run.instance).unwrap_or(&run.instance);
            let place = Some(format!("Run of {of}"));
            let link = json!({ "run": run.id });
            all.push(named(
                (format!("run:{}", run.id), "run"),
                (None, run.id.clone()),
                (vec![], place),
                link,
            ));
        }
    }
    all
}

/// What is typed, made safe to send in a query.
fn sent(text: &str) -> String {
    text.replace(' ', "%20").replace(':', "%3A")
}

#[tokio::test]
async fn what_a_keystroke_finds_by_name_is_what_reading_every_process_and_run_whole_would_give() {
    let rig = Rig::new().await;
    let seed = seeded(&rig, 6, 30).await;
    more_runs(&rig, 40).await;
    // Somebody whose name is two words, found by both as they are typed.
    let invited = rig.send("/api/invites", json!({ "email": "nell@example.com" })).await;
    let body = json!({ "email": "nell@example.com", "name": "Nell Quarry", "password": "correct horse",
                       "invite": invited["code"] });
    let (status, made) = rig.call(Method::POST, "/api/auth/register", None, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let begun = &seed.run[..8];
    let typed = [
        "a",
        "nell qu",
        "nell quarry",
        "se",
        "search",
        "hello",
        "hello k1",
        "proj1",
        "helper",
        "counter",
        "r",
        "ru",
        "run",
        begun,
        &seed.run,
        &seed.instance,
        "project:proj1 hello",
        "project:proj0 r",
    ];
    let mut asked: Vec<(&str, Option<&str>)> = typed.iter().map(|text| (*text, None)).collect();
    asked.extend([
        ("r", Some("run")),
        ("hello", Some("run")),
        ("run", Some("run")),
        ("proj", Some("project")),
    ]);
    for (text, kind) in asked {
        let query = studio::search::query::read(text);
        let mut kinds = query.kinds.clone();
        kinds.extend(kind.map(studio::search::query::kind));
        let words = query.words.join(" ");
        let limit = if kinds.is_empty() { 10 } else { 30 };
        let whole =
            studio::search::found(&words, named_whole(&rig, &words, &kinds, &query.projects).await, limit);
        let expected: Vec<Value> = whole.iter().map(|hit| serde_json::to_value(hit).unwrap()).collect();
        let path =
            format!("q={}{}", sent(text), kind.map(|kind| format!("&kind={kind}")).unwrap_or_default());
        let answer = searched(&rig, &path).await;
        let hits = answer["hits"].as_array().unwrap();
        assert!(hits.len() >= expected.len(), "{text}: {answer}");
        assert_eq!(&hits[..expected.len()], &expected[..], "what `{text}` finds by name");
        if text.starts_with("nell") {
            assert_eq!(
                (&hits[0]["kind"], &hits[0]["title"]),
                (&json!("person"), &json!("Nell Quarry")),
                "`{text}` finds somebody by two words of their name: {answer}"
            );
        }
        if text == seed.run {
            assert_eq!(hits[0]["link"]["run"], json!(seed.run), "a run named whole is found: {answer}");
        }
    }
    // Among them runs, found by what begins their id.
    let answer = searched(&rig, "q=run&kind=run").await;
    let runs = answer["hits"].as_array().unwrap().iter();
    assert!(
        runs.filter(|hit| hit["reference"].as_str().unwrap().starts_with("run:")).count() > 0,
        "{answer}"
    );
}

/// What the journals' databases did for something: their pieces of work,
/// and their own steps (each thing SQLite's program does).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Asked {
    done: u64,
    steps: u64,
}

/// The steps each journal's database has taken, by the journal's name.
type Steps = BTreeMap<String, Arc<AtomicU64>>;

/// One asking, for whoever reads why two differ: what each journal's database
/// did for it, what was found, by its kind and by the table a row is of, and how
/// often a project's files were looked over meanwhile (`Studio::watch_runs`).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Once {
    did: BTreeMap<String, Asked>,
    found: BTreeMap<String, usize>,
    looks: usize,
}

/// Has every journal's database count its own steps from here on.
async fn stepping(rig: &Rig) -> Steps {
    let mut steps = Steps::new();
    for journal in rig.node().app.journal.every() {
        let counted = steps.entry(journal.name().to_string()).or_default().clone();
        let told = journal.db().call(move |connection| {
            connection.progress_handler(
                1,
                Some(move || {
                    counted.fetch_add(1, Ordering::Relaxed);
                    false
                }),
            )
        });
        told.await.unwrap();
    }
    steps
}

/// What a keystroke asked of the databases: the least of five, since what
/// the factory does beside it in that moment (a timer's write) only adds;
/// and each of the five.
async fn asked_of(rig: &Rig, steps: &Steps, asked: &str) -> (Asked, Vec<Once>) {
    let journals = rig.node().app.journal.every();
    let projects = &rig.node().app.studio.projects;
    let now = || -> BTreeMap<String, Asked> {
        let one = |journal: &journal::Journal| {
            let name = journal.name().to_string();
            let steps = steps[&name].load(Ordering::Relaxed);
            (name, Asked { done: journal.db().done(), steps })
        };
        journals.iter().map(one).collect()
    };
    let (mut least, mut all) = (Asked { done: u64::MAX, steps: u64::MAX }, Vec::new());
    for _ in 0..5 {
        let (was, looked) = (now(), projects.walks());
        let answer = searched(rig, asked).await;
        let did: BTreeMap<String, Asked> = now()
            .into_iter()
            .map(|(name, is)| {
                let Asked { done, steps } = was[&name];
                (name, Asked { done: is.done - done, steps: is.steps - steps })
            })
            .collect();
        least = Asked {
            done: least.done.min(did.values().map(|one| one.done).sum()),
            steps: least.steps.min(did.values().map(|one| one.steps).sum()),
        };
        let mut found = BTreeMap::new();
        for hit in answer["hits"].as_array().unwrap() {
            let said = |value: &Value| value.as_str().unwrap_or("-").to_string();
            let of = format!(
                "{} {}/{}",
                said(&hit["kind"]),
                said(&hit["link"]["at"]),
                said(&hit["link"]["table"])
            );
            *found.entry(of).or_default() += 1;
        }
        all.push(Once { did, found, looks: projects.walks() - looked });
    }
    (least, all)
}

/// What `[keystroke]` of `build-budget.toml` allows, by name.
fn budget() -> BTreeMap<String, u64> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build-budget.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut within = false;
    let mut allowed = BTreeMap::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('#') {
            continue;
        } else if line.starts_with('[') {
            within = line == "[keystroke]";
        } else if within && let Some((key, value)) = line.split_once('=') {
            let value = value.split('#').next().unwrap_or_default().trim();
            allowed.insert(key.trim().to_string(), value.parse().expect("a whole number in [keystroke]"));
        }
    }
    allowed
}

/// What is typed, by the name its figures have in `[keystroke]`.
const TYPED: [(&str, &str); 4] = [("a", "q=a"), ("se", "q=se"), ("search", "q=search"), ("name", "q=proj3")];

#[tokio::test]
async fn a_keystroke_asks_the_databases_no_more_beside_many_runs_than_beside_few_and_is_held_to_its_budget() {
    // Each project's conductor is asked once a keystroke: with one journal
    // there is one, and the figures are another factory's.
    if crate::one_journal() {
        return;
    }
    let rig = Rig::new().await;
    seeded(&rig, 8, 25).await;
    let steps = stepping(&rig).await;
    // Each run that ends has its project's files looked over (`Studio::watch_runs`), one after the other and after
    // the run has said all it says: on a busy machine those looks go on beside every one of the five askings.
    crate::simulation::rested(&rig).await;
    let mut few = BTreeMap::new();
    for (name, asked) in TYPED {
        few.insert(name, asked_of(&rig, &steps, asked).await);
    }
    more_runs(&rig, 300).await;
    crate::simulation::rested(&rig).await;
    let allowed = budget();
    let mut over = Vec::new();
    for (name, asked) in TYPED {
        let (many, each) = asked_of(&rig, &steps, asked).await;
        let (was, each_was) = &few[name];
        println!(
            "`{asked}`: {} pieces of work and {} steps beside few runs, {} and {} beside 300 more",
            was.done, was.steps, many.done, many.steps
        );
        // The pieces of work are held exactly; the steps within a few, since a way that gathers commits (JOURNAL_GATHERS=all)
        // moves a handful of SQLite steps between runs (8 of about 5,000 in train 191's ways), where reading the runs
        // would add thousands.
        if many.done != was.done {
            // Whether it was something passing is known by asking on: it comes back to what it was, or it never does.
            let (mut nth, mut later) = (0, many);
            while later.done != was.done && nth < 100 {
                nth += 1;
                later = asked_of(&rig, &steps, asked).await.0;
            }
            panic!(
                "`{asked}` asks the databases more the more runs there are: {many:?} against {was:?}\n\
                 beside few, each of the five: {each_was:#?}\n\
                 beside many, each of the five: {each:#?}\n\
                 asked on {nth} times five: {later:?}"
            );
        }
        assert!(
            many.steps.abs_diff(was.steps) <= was.steps / 100,
            "`{asked}` takes more steps the more runs there are: {many:?} against {was:?}"
        );
        for (figure, value) in [("done", many.done), ("steps", many.steps)] {
            let key = format!("{name}_{figure}");
            let ceiling = *allowed
                .get(&key)
                .unwrap_or_else(|| panic!("[keystroke] of build-budget.toml has no `{key}`"));
            if value > ceiling {
                over.push(format!("{key}: {value}, over its {ceiling}"));
            }
        }
    }
    assert!(
        over.is_empty(),
        "a keystroke of the search asks the databases more than `[keystroke]` of build-budget.toml allows: {}. \
         Find what reads more (a list read whole, a row read with all it holds, a conductor asked twice) before \
         raising a figure, and raise one only for something worth having, with the reason beside it.",
        over.join("; ")
    );
}

#[tokio::test]
async fn where_a_keystrokes_time_goes_is_measured_part_by_part() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    for asked in ["q=s", "q=sh", "q=shop", "q=shop&kind=project"] {
        searched(&rig, asked).await;
    }
    let read = rig.read("/api/metrics?name=search.answered&by=step").await;
    let counted: BTreeMap<String, u64> = read["series"]
        .as_array()
        .unwrap()
        .iter()
        .map(|series| {
            let part = series["labels"]["step"].as_str().unwrap().to_string();
            (part, series["total"]["count"].as_u64().unwrap())
        })
        .collect();
    // What is written in things is not asked where only what is called so is.
    let expected: BTreeMap<String, u64> = [("named", 4), ("status", 4), ("whole", 4), ("written", 3)]
        .map(|(part, n)| (part.to_string(), n))
        .into();
    assert_eq!(counted, expected, "{read}");
}

/// Every part of `search.answered` measured so far: how many, and their sum in ms.
async fn parts(rig: &Rig) -> BTreeMap<String, (u64, f64)> {
    let journal = &rig.node().app.journal;
    journal.flush_metrics().await.unwrap();
    let query = journal::MetricQuery {
        name: "search.answered".into(),
        group_by: vec!["step".into()],
        ..Default::default()
    };
    let mut by = BTreeMap::new();
    for series in journal.query_metrics(query).await.unwrap() {
        let part = series.labels.get("step").cloned().unwrap_or_default();
        by.insert(part, (series.total.count, series.total.sum));
    }
    by
}

/// The time of each keystroke by part, on a factory of a size like one in
/// use, said where `KEYSTROKE_COSTS` asks for it: forty projects of sixty
/// processes, 120 channels with their messages, twenty agents and some
/// 2,600 runs.
#[tokio::test]
async fn the_time_of_a_keystroke_is_said_part_by_part_where_asked() {
    if std::env::var("KEYSTROKE_COSTS").is_err() {
        return;
    }
    let rig = Rig::new().await;
    let started = Instant::now();
    let seed = seeded(&rig, 40, 60).await;
    println!("seeded in {:?}", started.elapsed());
    for text in ["a", "se", "search", "proj1", "hello", "run", &seed.run[..8]] {
        let before = parts(&rig).await;
        let mut whole = Vec::new();
        for _ in 0..7 {
            let at = Instant::now();
            searched(&rig, &format!("q={text}")).await;
            whole.push(at.elapsed().as_secs_f64() * 1000.0);
        }
        whole.sort_by(f64::total_cmp);
        let after = parts(&rig).await;
        let mean = |part: &str| {
            let (count, sum) = after.get(part).copied().unwrap_or_default();
            let (was, was_sum) = before.get(part).copied().unwrap_or_default();
            if count > was { (sum - was_sum) / (count - was) as f64 } else { 0.0 }
        };
        println!(
            "{text:>10}: over HTTP p50 {:.1} ms; whole {:.1}, named {:.1}, written {:.1}, status {:.1}",
            whole[whole.len() / 2],
            mean("whole"),
            mean("named"),
            mean("written"),
            mean("status")
        );
    }
}
