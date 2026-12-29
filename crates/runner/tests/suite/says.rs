//! What a part that ships may say by its own word (decision 0060, card 1806): the topics it declares, of its
//! own project, where another that ships and declares it started it, with that one's settings. A table of cases, each
//! leaving out one of what has to hold, so that an answer of yes to everything fails here.

use std::sync::Arc;

use behaviour::{Hears, Shipped, View};
use kernel::{Error, Fields, Principal};
use runner::{Apply, Engine, ProcessFilter, RunStatus};
use serde_json::{Value, json};

use crate::Rig;
use crate::behaved::{add, gave, meta, over, setting};

/// Says one event, as it is told, and ends with why it could not.
fn voice(view: &View) -> Value {
    if over(view, "word") {
        let why = view.done("word").and_then(|done| done.why.clone());
        return json!({ "end": "done", "said": { "why": why } });
    }
    let mut said = view.about["data"].as_object().cloned().unwrap_or_default();
    said.insert("topic".into(), view.about["topic"].clone());
    json!({ "do": [{ "key": "word", "do": "emit", "with": said }] })
}

/// Calls what it is told, handing it what it is told, and ends with what that ended with.
fn heads(view: &View) -> Value {
    match gave(view, "kid") {
        Some(out) => json!({ "end": "done", "said": { "why": out["why"] } }),
        None => {
            let with = json!({ "topic": view.about["topic"], "data": view.about["data"] });
            let with = json!({ "blueprint": view.about["named"], "as": "kid", "with": with });
            json!({ "do": [{ "key": "kid", "do": "call", "with": with, "must": true }] })
        }
    }
}

/// Those that ship are `test/…`, and what is called `own/…` somebody loaded ([`crate::ownstep::loaded`]), whatever it
/// declares.
pub fn behaviours(shipped: &mut Shipped) {
    let told = || vec![setting("topic", "text", json!("voice.said")), setting("data", "table", json!({}))];
    for (name, says) in [("test/voice", true), ("own/voice", true), ("test/voice-mute", false)] {
        let mut it = meta(name, &[], &["done"]);
        it.takes = told();
        // It stands, so that it is there to be applied again.
        it.hears = vec![Hears { on: "never.said".into(), ..Hears::default() }];
        it.says = if says { vec!["voice.said".into()] } else { Vec::new() };
        add(shipped, it, voice);
    }
    let starts = || ["test/voice", "own/voice", "test/voice-mute"].map(str::to_string).to_vec();
    for (name, starts) in
        [("test/heads", starts()), ("own/heads", starts()), ("test/heads-undeclared", Vec::new())]
    {
        let mut it = meta(name, &[], &["done"]);
        it.takes = told();
        it.takes.push(setting("named", "text", json!("test/voice")));
        it.hears = vec![Hears { on: "never.said".into(), ..Hears::default() }];
        it.starts = starts;
        add(shipped, it, heads);
    }
    // What starts one of them as its own part, under the very key it has where nothing does.
    let mut above = meta("test/heads-above", &[], &["done"]);
    above.takes = told();
    add(shipped, above, |view| match gave(view, "test/heads") {
        Some(out) => json!({ "end": "done", "said": { "why": out["why"] } }),
        None => {
            let with = json!({ "blueprint": "test/heads", "as": "test/heads" });
            json!({ "do": [{ "key": "test/heads", "do": "call", "with": with, "must": true }] })
        }
    });
}

/// Names a comparison starts a way of in their place: `test/voice` as it is told, and told otherwise.
pub const WAYS: [&str; 2] = ["test/voice-way", "test/voice-way-told"];

/// What is started in place of `name`, one of [`WAYS`], which is told `args`.
pub fn way(name: &str, args: &Fields) -> (String, Fields) {
    let mut args = args.clone();
    if name == WAYS[1] {
        args.insert("data".into(), json!({ "way": "b" }));
    }
    ("test/voice".into(), args)
}

/// Whose a `thing` is, as what keeps things answers it: `yard-1` is the yard's, `nobodys` is not there any more, and
/// of `unread` it cannot say.
fn answers(engine: &Engine) {
    engine.set_whose_named(Arc::new(|said: Fields| {
        Box::pin(async move {
            match said.get("thing").and_then(Value::as_str) {
                None | Some("nobodys") => Ok(Vec::new()),
                Some("unread") => Err(Error::unavailable("the things cannot be read")),
                Some(thing) => Ok(vec![thing.split('-').next().unwrap_or_default().to_string()]),
            }
        })
    }));
}

/// Somebody who may apply anything, and say nothing.
fn small() -> Principal {
    let scopes = vec!["blueprints:run".into()];
    Principal { id: "small".into(), name: "small".into(), scopes, ..crate::user() }
}

/// `name` as `who` applies it for `project`, told `params`: why what it says was refused, or nothing.
async fn told(rig: &Rig, name: &str, project: Option<&str>, who: Principal, params: Value) -> Option<String> {
    told_under(rig, (name, None), project, who, params).await
}

/// The same, under `key` where one is said.
async fn told_under(
    rig: &Rig,
    (name, key): (&str, Option<&str>),
    project: Option<&str>,
    who: Principal,
    params: Value,
) -> Option<String> {
    let request = Apply {
        params: kernel::fields(params),
        project: project.map(str::to_string),
        key: key.map(str::to_string),
        ..Apply::new(name, who)
    };
    let applied = rig.engine.apply(request).await.unwrap();
    let run = rig.finished(&applied).await;
    assert_eq!(run.status, RunStatus::Ok, "{name}: {:?}", run.error);
    run.outputs["why"].as_str().map(str::to_string)
}

/// How many times a part was heard.
async fn heard(rig: &Rig) -> usize {
    rig.events("voice.said").await.len() + rig.events("voice.other").await.len()
}

const NO: &str = "small may not say `";
/// How a part of a second one beside the project's own is refused.
const LEFT: &str = "is left to the `test/voice` of the project's own";

/// What is so of it, what is applied, for which project and told what, and why it is refused, where it is.
type Case = (&'static str, &'static str, Option<&'static str>, Value, Option<&'static str>);

#[tokio::test]
async fn a_part_that_ships_says_its_own_word_only_where_everything_that_makes_it_its_own_holds() {
    let shop = Some("shop");
    let cases: [Case; 19] = [
        ("all of it holds", "test/heads", shop, json!({}), None),
        ("a comparison's way of it", "test/heads", shop, json!({ "named": WAYS[0] }), None),
        ("one a comparison told otherwise", "test/heads", shop, json!({ "named": WAYS[1] }), Some(NO)),
        ("it names its own project", "test/heads", shop, json!({ "data": { "project": "shop" } }), None),
        ("it names a thing of its own", "test/heads", shop, json!({ "data": { "thing": "shop-1" } }), None),
        ("a thing that is gone", "test/heads", shop, json!({ "data": { "thing": "nobodys" } }), None),
        ("a topic it does not declare", "test/heads", shop, json!({ "topic": "voice.other" }), Some(NO)),
        ("one somebody loaded", "test/heads", shop, json!({ "named": "own/voice" }), Some(NO)),
        ("one that declares nothing", "test/heads", shop, json!({ "named": "test/voice-mute" }), Some(NO)),
        ("started by one that does not say so", "test/heads-undeclared", shop, json!({}), Some(NO)),
        ("started by one somebody loaded", "own/heads", shop, json!({}), Some(NO)),
        ("another project", "test/heads", shop, json!({ "data": { "project": "yard" } }), Some(NO)),
        ("several projects", "test/heads", shop, json!({ "data": { "project": ["shop"] } }), Some(NO)),
        ("another project's thing", "test/heads", shop, json!({ "data": { "thing": "yard-1" } }), Some(NO)),
        (
            "another project's thing, as its own",
            "test/heads",
            shop,
            json!({ "data": { "project": "shop", "thing": "yard-1" } }),
            Some(NO),
        ),
        (
            "a thing nobody can say the project of",
            "test/heads",
            shop,
            json!({ "data": { "thing": "unread" } }),
            Some("the things cannot be read"),
        ),
        ("of no project", "test/heads", None, json!({}), Some(NO)),
        ("applied by itself", "test/voice", shop, json!({}), Some(LEFT)),
        ("started by one that something started", "test/heads-above", shop, json!({}), Some(LEFT)),
    ];
    // Every case that comes out otherwise is said, and not the first alone.
    let mut otherwise = Vec::new();
    for (what, name, project, params, refused) in cases {
        let rig = Rig::new().await;
        answers(&rig.engine);
        let why = told(&rig, name, project, small(), params.clone()).await;
        let as_said = match (&why, refused) {
            (None, None) => true,
            (Some(why), Some(refused)) => why.contains(refused),
            _ => false,
        };
        if !as_said || heard(&rig).await != usize::from(refused.is_none()) {
            otherwise.push(format!("{what}: {}", why.unwrap_or_else(|| "it was let say it".into())));
        }
        // And whoever may say it says it through any of them, as before.
        let rig = Rig::new().await;
        answers(&rig.engine);
        assert_eq!(told(&rig, name, project, crate::user(), params).await, None, "{what}, as the owner");
    }
    assert!(otherwise.is_empty(), "{}", otherwise.join("\n"));
}

#[tokio::test]
async fn a_second_one_beside_the_projects_own_leaves_every_word_to_it() {
    let rig = Rig::new().await;
    answers(&rig.engine);
    let shop = Some("shop");
    assert_eq!(told(&rig, "test/heads", shop, small(), json!({})).await, None);
    // Under another key, and as a part of something else under the usual one.
    for (name, key) in [("test/heads", Some("mine")), ("test/heads-above", None)] {
        let why = told_under(&rig, (name, key), shop, small(), json!({})).await.expect(name);
        assert!(why.contains(LEFT) && !behaviour::topics::is_unsaid(&why), "{name}: {why}");
    }
    assert_eq!(heard(&rig).await, 1, "said once, however many there are");
    // Another project's is its own, and whoever may say it has two that speak, as before.
    assert_eq!(told(&rig, "test/heads", Some("yard"), small(), json!({})).await, None);
    let two = told_under(&rig, ("test/heads", Some("mine too")), shop, crate::user(), json!({})).await;
    assert_eq!((two, heard(&rig).await), (None, 3));
}

#[tokio::test]
async fn with_nothing_to_say_whose_a_thing_is_a_part_says_only_what_its_applier_may() {
    let rig = Rig::new().await;
    let why = told(&rig, "test/heads", Some("shop"), small(), json!({})).await;
    assert!(why.is_some_and(|why| why.contains(NO)));
}

#[tokio::test]
async fn a_part_whose_settings_somebody_changed_has_no_word_of_its_own_until_it_is_started_again() {
    let rig = Rig::new().await;
    answers(&rig.engine);
    assert_eq!(told(&rig, "test/heads", Some("shop"), small(), json!({})).await, None);
    let all = ProcessFilter { live_only: true, limit: 10, ..Default::default() };
    let all = rig.engine.processes(all).await.unwrap();
    let id = |key: &str| all.iter().find(|one| one.key == key).unwrap().id.clone();
    let (parent, kid) = (id("test/heads"), id("kid"));

    // Applied again as it is, it is still what it was told.
    let again = |id: String, force: bool, changed: Value| {
        let engine = rig.engine.clone();
        async move {
            let changed = kernel::fields(changed);
            engine.apply_again_by_caller(&id, small(), (force, false), changed).await.unwrap()
        }
    };
    let same = again(kid.clone(), true, json!({ "data": {} })).await;
    assert_eq!(rig.finished(&same).await.outputs["why"], Value::Null);

    let changed = again(kid.clone(), false, json!({ "data": { "word": "mine" } })).await;
    let why = rig.finished(&changed).await.outputs["why"].clone();
    assert!(why.as_str().is_some_and(|why| why.contains(NO)), "{why}");
    // And as long as it is applied again by hand, whatever it is told then.
    let forced = again(kid.clone(), true, json!({})).await;
    assert!(rig.finished(&forced).await.outputs["why"].as_str().is_some_and(|why| why.contains(NO)));
    let before = heard(&rig).await;

    // Started again by what ships, it is told by that one, and speaks.
    let put_right = again(parent, true, json!({})).await;
    assert_eq!(rig.finished(&put_right).await.outputs["why"], Value::Null);
    assert_eq!(heard(&rig).await, before + 1);
}
