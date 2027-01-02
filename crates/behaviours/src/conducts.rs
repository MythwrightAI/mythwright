//! `std/conductor`: what looks after the processes of a project, or of
//! nobody's (the factory's conductor), decided in Rust.
//!
//! There is one for the factory, applied at every start, and one for each
//! project, applied by the factory's; each under the key `conductor`,
//! which nothing else may be applied under. What a conductor does is done
//! by actions only an installed conductor may call (`conducting`): it
//! reads what it owes (`process.owed`, which writes nothing), takes up
//! what nothing live looks after (`process.adopt`), and the factory's
//! gives each project its conductor (`conductor.ensure`) and stops the
//! conductor of a project that is gone (`conductor.stop`). It decides
//! nothing else: never `start`, `call`, `stop` or `emit` (its cases hold
//! it), so that whatever it is, it begins nothing that holds anything.
//!
//! Every decision is the same done twice, so a run taken up half way
//! goes on as it began: what was made is found, what was taken up is
//! looked after by it already. One project's conductor that cannot be
//! made leaves the others made: each is a decision of its own that may
//! fail, never one the run must do.

use behaviour::{Case, Meta, View};
use serde_json::{Value, json};

use crate::stage::{Handler, handler};
use crate::stepped::{Stands, Steps, ended, takes};

pub mod again;
pub mod fleets;
pub mod gated;
pub mod grouped;
pub mod owing;
pub mod paged;
pub mod policy;

pub use fleets::behaviour;

pub const NAME: &str = "std/conductor";
pub const VERSION: &str = fleets::VERSION;
/// Version 10, which checked gates but did not replace missing stages.
pub const TENTH: &str = gated::VERSION;
/// Version 9, which checked no project's gates.
pub const NINTH: &str = again::VERSION;
/// Version 8, which gave a project whose conductor failed while the daemon ran a conductor again only at the next start.
pub const EIGHTH: &str = paged::VERSION;
/// Version 7, which took up everything it owed in one run, past its ceiling of decisions where that was much.
pub const SEVENTH: &str = owing::VERSION;
/// Version 6, which marked a failure told whose word it could not say in its channel.
pub const SIXTH: &str = grouped::VERSION;
/// Version 5, which said nothing of an agent's long list of choices under no heading.
pub const FIFTH: &str = "5";
/// Version 4, which kept no place's runs: nothing packed them.
pub const FOURTH: &str = "4";
/// Version 3, which did not look again once it listened: what was made or
/// failed between its first reading of what it owes and its listening was
/// heard by nobody until the next start.
pub const THIRD: &str = "3";
/// Version 2, which said nothing once ever and offered nothing.
pub const BEFORE: &str = "2";
/// The first version, which took up what nothing looked after and decided nothing of a failure.
pub const WAS: &str = "1";
/// The words the factory's says once ever in its own channel: the greeting
/// on a new factory, and the note on one from before.
pub const GREETING: &str = "conductor/greeting.md";
pub const NOTE: &str = "conductor/note.md";
/// The key every conductor is applied under, and nothing else.
pub const KEY: &str = "conductor";

/// What it does: its own actions. (`wait` is the runner's and no action: it is
/// never named here, and nothing it does waits.)
pub const DOES: &[&str] = &[
    "process.owed",
    "process.adopt",
    "conductor.ensure",
    "conductor.stop",
    "process.decided",
    "conductor.say",
    "conductor.tell",
];

/// What version 5 does beside: keep its place's runs.
const KEEPS: &str = "runs.keep";

/// What version 1 did, which did not decide what failed.
const DID: &[&str] = &["process.owed", "process.adopt", "conductor.ensure", "conductor.stop"];

fn heard_by() -> Vec<Handler> {
    // A project's coming and going names the project, so it is that
    // project's: the factory's conductor, of none, hears it from every one.
    let fleet = |name, on| Handler { scope: Some("fleet"), ..handler(name, on, json!({})) };
    vec![
        handler("started", "system.started", json!({})),
        fleet("created", "project.created"),
        fleet("removed", "project.removed"),
    ]
}

/// What version 4 hears beside: its own becoming active. Its handlers
/// listen only from then, and its first run read what it owes before:
/// what was made or failed between the two (a project made while a new
/// factory's first runs, just after its door opens) is heard by nothing
/// but this.
fn heard_listening() -> Handler {
    handler("listening", "instance.active", json!({})).own()
}

/// What version 2 hears beside: the failure of what it looks after, as it
/// is over, addressed to it by the row's supervisor. From every journal,
/// since what the factory's looks after (each project's conductor) is in
/// each project's; what failed is all it hears, so what finished or was
/// stopped begins no run of it.
fn heard_failing() -> Handler {
    let addressed = json!({ "supervisor": "${instance.id}", "status": "failed" });
    Handler { scope: Some("fleet"), ..handler("failed", "instance.finished", addressed) }
}

/// What the factory's offers to begin where its settings say nothing else:
/// the tour, and a project begun with a board, a library and a fleet. In
/// what an offer is applied `with`, `{channel}`, `{message}` and `{taker}`
/// are the channel and message it was offered in and whoever takes it.
pub fn offers() -> Value {
    json!([
        {
            "key": "tutorial", "title": "Take the tour", "blueprint": "std/tutorial",
            "says": "Channels, pages, a table, a board and an agent, each done for real and checked off.",
            "with": { "channel": "{channel}", "thread": "{message}", "person": "{taker}" },
        },
        {
            "key": "template", "title": "Start a project", "blueprint": "std/starter",
            "says": "A project with a board, a library and a fleet, ready for a first card.",
            "with": { "set_up": ["board", "docs", "fleet"] },
        },
    ])
}

/// Version 5: as version 4, and each keeps its place's runs, as it first
/// runs, at each start and once it listens: the process that packs them
/// each night (`runs.keep`, which applies `std/runs-kept` as it and looked
/// after by it, or finds it there). Registered for as long as instances may
/// be on it.
pub fn fifth() -> Stands {
    let mut stands = fourth();
    stands.meta.version = FIFTH.into();
    // What 4 ended on as it first ran, at a start or once it listened, 5 ends on once it has kept its runs.
    // And what 4 did not say once it listened, 5 says.
    stands.meta.cases.retain(|case| {
        (case.answer.get("end").is_none()
            || !matches!(case.view["by"].as_str(), None | Some("started" | "listening")))
            && !case.name.ends_with("once it listens, and greets nobody")
    });
    stands.meta.does.push(KEEPS.into());
    stands.meta.cases.extend(cases_v5());
    stands.next = next;
    stands
}

/// Version 4: as version 3, and each looks again at what it owes once it
/// listens ([`heard_listening`]), as it does as the daemon starts but
/// for the greeting. Registered for as long as instances may be on it.
pub fn fourth() -> Stands {
    let mut stands = third();
    stands.meta.version = FOURTH.into();
    stands.meta.hears.push(heard_listening().hears());
    stands.meta.cases.extend(cases_v4());
    stands.next = next_fourth;
    stands
}

/// Version 3: as version 2, and the factory's says once ever in its own
/// channel what it is and what it offers to begin: the greeting on a new
/// factory, the note on one from before ([`greet`]). Registered for as
/// long as instances may be on it.
pub fn third() -> Stands {
    let mut stands = before();
    stands.meta.version = THIRD.into();
    stands.meta.takes.extend(takes(&[(
        "offers",
        "list",
        Some(offers()),
        "What the factory's conductor offers to begin, as it first speaks in its own channel: each a `key`, a \
         `title`, what it `says`, the `blueprint` it applies as whoever presses it, and what `with`.",
    )]));
    stands.meta.words = vec![GREETING.into(), NOTE.into()];
    stands.meta.cases.extend(cases_v3());
    stands.next = next_third;
    stands
}

/// Version 2: as version 1, and what it looks after that failed is decided
/// and, where it had stood, told ([`policy`]). Registered for as long as
/// instances may be on it.
pub fn before() -> Stands {
    let mut heard = heard_by();
    heard.push(heard_failing());
    let mut stands = was();
    stands.meta.version = BEFORE.into();
    stands.meta.hears = heard.iter().map(Handler::hears).collect();
    stands.meta.does = DOES.iter().map(|one| one.to_string()).collect();
    stands.meta.cases = cases_v2();
    stands.next = next_before;
    stands
}

/// Version 1, registered for as long as instances may be on it.
pub fn was() -> Stands {
    let takes = takes(&[(
        "project",
        "text",
        Some(json!("")),
        "The project it looks after what is applied for; empty for the factory's own, which looks after what is \
         nobody's and each project's conductor.",
    )]);
    let meta = Meta {
        name: NAME.into(),
        version: WAS.into(),
        description:
            "Looks after what is applied at the top of a project, or of nobody's: takes up what nothing \
                      live looks after, and, for the factory, gives each project its conductor."
                .into(),
        // What a person finds its processes by.
        labels: vec![KEY.into()],
        // And what each is called where a person sees it (card 901).
        process_name: "The conductor of ${params.project ? params.project : 'the factory'}".into(),
        takes,
        hears: heard_by().iter().map(Handler::hears).collect(),
        does: DID.iter().map(|one| one.to_string()).collect(),
        ends: vec!["on".into()],
        // Its runs take turns: what one read is not read again by another under way.
        one_at_a_time: true,
        // Taken up where it was: every decision is the same done twice.
        keeps_nothing: false,
        cases: cases(),
        ..Meta::default()
    };
    Stands { meta, next: next_was }
}

/// What is next for `view`, in version 5: as in version 4, and as it
/// first runs, at each start and once it listens, it keeps its place's
/// runs last, a decision that may fail: one not kept is kept at the next.
/// And the factory's says what it owes saying once ever once it listens
/// too: its first run, stopped before it had ended, is taken up with what
/// it read before the stop, when nothing was owed, and the start's own
/// `system.started` came before it listened.
pub fn next(view: &View) -> Value {
    next_then(view, |_, _| Some(()))
}

/// What is next for `view`, in version 5, with `then` asked last of what each run decides, by what it heard (a
/// later version's own step after what 5 does).
pub(crate) fn next_then(view: &View, then: impl Fn(&mut Steps, &str) -> Option<()>) -> Value {
    let mut steps = Steps::new(view);
    let factory = steps.text("project").is_empty();
    let came = match view.by.as_str() {
        "listening" => owed(&mut steps).and_then(|owed| {
            if factory {
                greet(&mut steps, &owed)?;
            }
            swept(&mut steps, &owed, factory)
        }),
        by => came_fourth(&mut steps, by),
    };
    let came = came.and_then(|()| match view.by.as_str() {
        "" | "started" | "listening" => steps.step("keep", KEEPS, json!({})).map(|_| ()),
        _ => Some(()),
    });
    let came = came.and_then(|()| then(&mut steps, view.by.as_str()));
    match came {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

/// What is next for `view`, in version 4: as in version 3, and once it
/// listens it reads what it owes again and does it, as at a start but for
/// the greeting.
pub fn next_fourth(view: &View) -> Value {
    let mut steps = Steps::new(view);
    match came_fourth(&mut steps, view.by.as_str()) {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

fn came_fourth(steps: &mut Steps, by: &str) -> Option<()> {
    let factory = steps.text("project").is_empty();
    match by {
        "listening" => owed(steps).and_then(|owed| swept(steps, &owed, factory)),
        _ => came_greeting(steps, by, true),
    }
}

/// What is next for `view`, in version 3: as in version 2, and the
/// factory's first says what it owes saying once ever, at its first run and
/// at each start (a factory from before is given its note at the first
/// start of this version, whose conductor was running already).
pub fn next_third(view: &View) -> Value {
    next_greeting(view, true)
}

/// What is next for `view`, in version 2: as in version 1, and what it
/// looks after that failed decided once it has swept.
pub fn next_before(view: &View) -> Value {
    next_greeting(view, false)
}

fn next_greeting(view: &View, greets: bool) -> Value {
    let mut steps = Steps::new(view);
    match came_greeting(&mut steps, view.by.as_str(), greets) {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

fn came_greeting(steps: &mut Steps, by: &str, greets: bool) -> Option<()> {
    let factory = steps.text("project").is_empty();
    match by {
        "" => owed(steps).and_then(|owed| {
            if factory && greets {
                greet(steps, &owed)?;
            }
            if factory {
                for_each(steps, &owed, "/projects", "ensure", "conductor.ensure", "project")?;
            }
            for_each(steps, &owed, "/adopt", "adopt", "process.adopt", "instance")?;
            decide(steps, &owed)
        }),
        "started" => owed(steps).and_then(|owed| {
            if factory && greets {
                greet(steps, &owed)?;
            }
            swept(steps, &owed, factory)
        }),
        // Heard failing: what it owes is read again, the row being the truth, and decided.
        "failed" => owed(steps).and_then(|owed| decide(steps, &owed)),
        "created" | "removed" if factory => owed(steps).and_then(|owed| reconciled(steps, &owed)),
        _ => Some(()),
    }
}

/// What it owes, done: the factory's reconciles, and each takes up what
/// nothing looks after and decides what failed.
fn swept(steps: &mut Steps, owed: &Value, factory: bool) -> Option<()> {
    if factory {
        reconciled(steps, owed)?;
    }
    for_each(steps, owed, "/adopt", "adopt", "process.adopt", "instance")?;
    decide(steps, owed)
}

/// What the factory's owes saying once ever, said: the greeting or the
/// note (`process.owed`'s `greet`), in its words, with what it offers. A
/// decision that may fail: one that cannot be said is owed again at the
/// next start, and keeps nothing else from being done.
fn greet(steps: &mut Steps, owed: &Value) -> Option<()> {
    let once = owed["greet"].as_str().unwrap_or_default().to_string();
    if once.is_empty() {
        return Some(());
    }
    let file = if once == "greeting" { GREETING } else { NOTE };
    let body = steps.view.words.get(file).and_then(Value::as_str).unwrap_or_default().to_string();
    let with = json!({ "once": once, "body": body, "offers": steps.about("offers") });
    steps.step("greet", "conductor.say", with)?;
    Some(())
}

/// Each failure it owes a decision, one after another: what had stood is
/// told in its project's channel (without why) and to whoever applied it
/// (with why, which the action reads), and then decided; anything else is
/// decided, and nothing is said. Each a decision that may fail: one that
/// cannot be told is decided all the same, and one not decided is read
/// again by the next sweep. Where it keeps a word it could not say as
/// owed (`keep_unsaid`, from version 7), such a failure is decided
/// `unsaid` instead, and what was kept so is said once it may be
/// ([`owing::said_owed`]).
fn decide(steps: &mut Steps, owed: &Value) -> Option<()> {
    let keeps = steps.flag(owing::KEEPS_UNSAID);
    let all = owed.pointer("/owed").and_then(Value::as_array).cloned().unwrap_or_default();
    for (nth, one) in all.iter().enumerate() {
        let (instance, name) = (&one["instance"], one["name"].as_str().unwrap_or_default());
        let mut decided = json!({ "instance": instance, "decided": policy::decided(one["stood"] == true, one["newer"] == true) });
        if decided["decided"] == policy::TOLD {
            let said =
                json!({ "instance": instance, "body": format!("`{name}` failed."), "about_run": one["run"] });
            let said = steps.step(&format!("say-{nth}"), "conductor.say", said)?;
            let told = format!("`{name}` failed.");
            steps.step(
                &format!("tell-{nth}"),
                "conductor.tell",
                json!({ "instance": instance, "body": told }),
            )?;
            if let Some(why) = owing::unsaid(&said).filter(|_| keeps) {
                decided = json!({ "instance": instance, "decided": policy::UNSAID, "why": why });
            }
        }
        steps.step(&format!("decided-{nth}"), "process.decided", decided)?;
    }
    if keeps {
        owing::said_owed(steps, owed)?;
    }
    // A page done and more owed: asked for, so the next page is a run of its own (version 8).
    if steps.int(paged::PAGE) > 0 && owed["more"] == true {
        steps.step("more", paged::MORE, json!({}))?;
    }
    Some(())
}

/// What is next for `view`, in version 1.
pub fn next_was(view: &View) -> Value {
    let mut steps = Steps::new(view);
    let factory = steps.text("project").is_empty();
    let came = match view.by.as_str() {
        // Its first run: the factory's gives each project its conductor, and each sweeps.
        "" => owed(&mut steps).and_then(|owed| {
            if factory {
                for_each(&mut steps, &owed, "/projects", "ensure", "conductor.ensure", "project")?;
            }
            for_each(&mut steps, &owed, "/adopt", "adopt", "process.adopt", "instance")
        }),
        // What the runner settled at a start, before any conductor ran, is swept; the factory's reconciles too.
        "started" => owed(&mut steps).and_then(|owed| {
            if factory {
                reconciled(&mut steps, &owed)?;
            }
            for_each(&mut steps, &owed, "/adopt", "adopt", "process.adopt", "instance")
        }),
        "created" | "removed" if factory => owed(&mut steps).and_then(|owed| reconciled(&mut steps, &owed)),
        // A project's own hears no project come or go.
        _ => Some(()),
    };
    match came {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

/// What it owes, read: what to take up, and for the factory's what each
/// project's conductor comes to. A page of it where it takes a page at a
/// time (`page`, from version 8).
fn owed(steps: &mut Steps) -> Option<Value> {
    let page = steps.int(paged::PAGE);
    let with = if page > 0 { json!({ "page": page }) } else { json!({}) };
    let did = steps.must("owed", "process.owed", with)?;
    Some(did.out)
}

/// A project with no live conductor is given one, and one whose project
/// is gone is stopped.
fn reconciled(steps: &mut Steps, owed: &Value) -> Option<()> {
    for_each(steps, owed, "/unconducted", "ensure", "conductor.ensure", "project")?;
    for_each(steps, owed, "/gone", "stop", "conductor.stop", "project")
}

/// `does` for each of the list at `at` of `owed`, one after another, each
/// a decision of its own that may fail: `<key>-<n>`, handed it as `arg`.
fn for_each(steps: &mut Steps, owed: &Value, at: &str, key: &str, does: &str, arg: &str) -> Option<()> {
    let all = owed.pointer(at).and_then(Value::as_array).cloned().unwrap_or_default();
    for (nth, one) in all.into_iter().enumerate() {
        steps.step(&format!("{key}-{nth}"), does, json!({ arg: one }))?;
    }
    Some(())
}

fn done(key: &str, does: &str, output: Value) -> Value {
    json!({ "key": key, "do": does, "status": "ended", "output": output })
}

fn case(name: &str, view: Value, answer: Value) -> Case {
    Case { name: name.into(), view, answer }
}

/// What it answers, which holds that it decides nothing but its own
/// actions: never `start`, `call`, `stop` or `emit`.
/// Version 2's: a failure that had stood told and decided, and one that
/// never stood decided and said nowhere.
fn cases_v2() -> Vec<Case> {
    let shop = json!({ "project": "shop" });
    let owing = json!({ "adopt": [], "owed": [
        { "instance": "in-a", "name": "std/board", "stood": true, "newer": false, "run": "run-a" },
        { "instance": "in-b", "name": "mine", "stood": false, "newer": false },
    ] });
    let owed = done("owed", "process.owed", owing);
    let read = json!({ "key": "owed", "do": "process.owed", "with": {}, "must": true });
    let mut cases = cases();
    cases.push(case(
        "a failure that had stood is said, told and decided, and one that never stood only decided",
        json!({ "about": shop, "by": "failed", "done": [
            owed, done("say-0", "conductor.say", json!({})), done("tell-0", "conductor.tell", json!({})),
            done("decided-0", "process.decided", json!({})),
        ] }),
        json!({ "do": [
            read,
            { "key": "say-0", "do": "conductor.say", "with": { "instance": "in-a", "body": "`std/board` failed.", "about_run": "run-a" } },
            { "key": "tell-0", "do": "conductor.tell", "with": { "instance": "in-a", "body": "`std/board` failed." } },
            { "key": "decided-0", "do": "process.decided", "with": { "instance": "in-a", "decided": "told" } },
            { "key": "decided-1", "do": "process.decided", "with": { "instance": "in-b", "decided": "nothing" } },
        ] }),
    ));
    cases
}

/// Version 3's: the factory's says the greeting or the note first, in its
/// words and with its offers, and nothing where neither is owed.
fn cases_v3() -> Vec<Case> {
    let factory = json!({ "project": "", "offers": [{ "key": "tutorial", "title": "Take the tour", "blueprint": "std/tutorial" }] });
    let greeting = json!({ "projects": [], "adopt": [], "owed": [], "unconducted": [], "gone": [], "greet": "greeting" });
    let note =
        json!({ "projects": [], "adopt": [], "owed": [], "unconducted": [], "gone": [], "greet": "note" });
    let read = json!({ "key": "owed", "do": "process.owed", "with": {}, "must": true });
    let words = json!({ GREETING: "Welcome, {owner}.", NOTE: "This is the factory's conductor." });
    let said = |once: &str, body: &str| {
        json!({ "key": "greet", "do": "conductor.say", "with": {
            "once": once, "body": body, "offers": [{ "key": "tutorial", "title": "Take the tour", "blueprint": "std/tutorial" }],
        } })
    };
    vec![
        case(
            "a new factory's first says its greeting, with what it offers, before anything else",
            json!({ "about": factory, "words": words, "done": [done("owed", "process.owed", greeting.clone())] }),
            json!({ "do": [read, said("greeting", "Welcome, {owner}.")] }),
        ),
        case(
            "a factory from before is given its note as it starts",
            json!({ "about": factory, "words": words, "by": "started", "done": [done("owed", "process.owed", note)] }),
            json!({ "do": [read, said("note", "This is the factory's conductor.")] }),
        ),
        case(
            "a greeting that cannot be said keeps nothing else from being done",
            json!({ "about": factory, "words": words, "done": [
                done("owed", "process.owed", greeting),
                { "key": "greet", "do": "conductor.say", "status": "failed", "why": "no channel" },
            ] }),
            json!({ "end": "on", "said": {} }),
        ),
    ]
}

/// Version 4's: once it listens each reads what it owes again and does
/// it, the factory's giving a project made meanwhile its conductor, and
/// greets nobody.
fn cases_v4() -> Vec<Case> {
    let read = json!({ "key": "owed", "do": "process.owed", "with": {}, "must": true });
    let factory = json!({ "project": "", "offers": [] });
    let words = json!({ GREETING: "Welcome, {owner}.", NOTE: "This is the factory's conductor." });
    let meanwhile = json!({ "projects": ["shop"], "adopt": [], "owed": [], "unconducted": ["shop"], "gone": [], "greet": "greeting" });
    let shop = json!({ "project": "shop" });
    let failed = json!({ "adopt": ["in-b"], "owed": [{ "instance": "in-a", "name": "mine", "stood": false, "newer": false }] });
    vec![
        case(
            "the factory's gives a project made before it listened its conductor once it listens, and greets nobody",
            json!({ "about": factory, "words": words, "by": "listening", "done": [done("owed", "process.owed", meanwhile)] }),
            json!({ "do": [read.clone(), { "key": "ensure-0", "do": "conductor.ensure", "with": { "project": "shop" } }] }),
        ),
        case(
            "a project's takes up and decides what came before it listened once it listens",
            json!({ "about": shop, "by": "listening", "done": [
                done("owed", "process.owed", failed), done("adopt-0", "process.adopt", json!({})),
            ] }),
            json!({ "do": [
                read,
                { "key": "adopt-0", "do": "process.adopt", "with": { "instance": "in-b" } },
                { "key": "decided-0", "do": "process.decided", "with": { "instance": "in-a", "decided": "nothing" } },
            ] }),
        ),
        case(
            "once it listens with nothing owed it is over",
            json!({ "about": shop, "by": "listening", "done": [done("owed", "process.owed", json!({ "adopt": [], "owed": [] }))] }),
            json!({ "end": "on", "said": {} }),
        ),
    ]
}

/// Version 5's: each keeps its place's runs last, as it first runs, at a
/// start and once it listens, and not as it hears a failure or a project
/// come.
fn cases_v5() -> Vec<Case> {
    let read = json!({ "key": "owed", "do": "process.owed", "with": {}, "must": true });
    let shop = json!({ "project": "shop" });
    let factory = json!({ "project": "", "offers": [] });
    let words = json!({ GREETING: "Welcome, {owner}.", NOTE: "This is the factory's conductor." });
    let nothing = json!({ "adopt": [], "owed": [] });
    let keep = json!({ "key": "keep", "do": "runs.keep", "with": {} });
    let all = json!({ "projects": [], "adopt": [], "owed": [], "unconducted": [], "gone": [], "greet": "" });
    vec![
        case(
            "a project's keeps its runs once it has done what it owes, as it first runs",
            json!({ "about": shop, "done": [done("owed", "process.owed", nothing.clone())] }),
            json!({ "do": [read.clone(), keep.clone()] }),
        ),
        case(
            "the factory's keeps the runs of nobody's at a start",
            json!({ "about": factory, "words": words, "by": "started", "done": [done("owed", "process.owed", all)] }),
            json!({ "do": [read.clone(), keep] }),
        ),
        case(
            "runs that cannot be kept keep nothing else from being done, and are kept at the next start",
            json!({ "about": shop, "by": "listening", "done": [
                done("owed", "process.owed", nothing.clone()),
                { "key": "keep", "do": "runs.keep", "status": "failed", "why": "no" },
            ] }),
            json!({ "end": "on", "said": {} }),
        ),
        case(
            "the factory's says its note once it listens where it was owed, and keeps its runs after",
            json!({ "about": factory.clone(), "words": words.clone(), "by": "listening", "done": [done("owed", "process.owed", json!({
                "projects": [], "adopt": [], "owed": [], "unconducted": [], "gone": [], "greet": "note" }))] }),
            json!({ "do": [read.clone(), { "key": "greet", "do": "conductor.say", "with": {
                "once": "note", "body": "This is the factory's conductor.", "offers": [] } }] }),
        ),
        case(
            "hearing a failure keeps no runs",
            json!({ "about": shop, "by": "failed", "done": [done("owed", "process.owed", nothing)] }),
            json!({ "end": "on", "said": {} }),
        ),
    ]
}

fn cases() -> Vec<Case> {
    let shop = json!({ "project": "shop" });
    let factory = json!({ "project": "" });
    let owing = json!({ "adopt": ["in-a", "in-b"], "projects": ["shop", "yard"], "unconducted": ["yard"], "gone": ["old"] });
    let owed = done("owed", "process.owed", owing.clone());
    let read = json!({ "do": [{ "key": "owed", "do": "process.owed", "with": {}, "must": true }] });
    vec![
        case("a project's first reads what it owes", json!({ "about": shop }), read.clone()),
        case(
            "a project's takes up what it owes, one after another",
            json!({ "about": shop, "done": [owed, done("adopt-0", "process.adopt", json!({}))] }),
            json!({ "do": [
                { "key": "owed", "do": "process.owed", "with": {}, "must": true },
                { "key": "adopt-0", "do": "process.adopt", "with": { "instance": "in-a" } },
                { "key": "adopt-1", "do": "process.adopt", "with": { "instance": "in-b" } },
            ] }),
        ),
        case(
            "the factory's gives each project its conductor first, one that fails leaving the rest",
            json!({ "about": factory, "done": [owed, { "key": "ensure-0", "do": "conductor.ensure", "status": "failed", "why": "no" }] }),
            json!({ "do": [
                { "key": "owed", "do": "process.owed", "with": {}, "must": true },
                { "key": "ensure-0", "do": "conductor.ensure", "with": { "project": "shop" } },
                { "key": "ensure-1", "do": "conductor.ensure", "with": { "project": "yard" } },
            ] }),
        ),
        case(
            "the factory's reconciles as a project comes: what has none is given one, what is gone is stopped",
            json!({ "about": factory, "by": "created", "done": [owed, done("ensure-0", "conductor.ensure", json!({}))] }),
            json!({ "do": [
                { "key": "owed", "do": "process.owed", "with": {}, "must": true },
                { "key": "ensure-0", "do": "conductor.ensure", "with": { "project": "yard" } },
                { "key": "stop-0", "do": "conductor.stop", "with": { "project": "old" } },
            ] }),
        ),
        case(
            "the factory's is over once everything it owed is done",
            json!({ "about": factory, "by": "removed", "done": [
                owed, done("ensure-0", "conductor.ensure", json!({})), done("stop-0", "conductor.stop", json!({})),
            ] }),
            json!({ "end": "on", "said": {} }),
        ),
        case(
            "a project's hears no project come",
            json!({ "about": shop, "by": "created" }),
            json!({ "end": "on", "said": {} }),
        ),
        case("a start is swept as a first run is", json!({ "about": shop, "by": "started" }), read),
    ]
}
