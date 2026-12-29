//! `std/arrangement`: a project's fleet brought to what its settings say,
//! as the shipped blueprint of the same name does it
//! (`blueprints/std/arrangement.bp`, version 21), decided in Rust.
//!
//! The settings are rows: the team (`agents`, a row so many agents of one
//! role) and the board (`stages`, `segments`, `actions`), as the
//! settings files mirror them. Each row is read with what it leaves
//! unsaid filled in (`rows.read`, whose `fill`, `giving`, `counting` and
//! `gathering` are the defaults below, plain values), and made so: each
//! row of `agents` a role (`std/role`), each row of `stages` a stage
//! (`std/working`, `std/reviewing`, `std/planning`) with a pool
//! (`std/pool`) that lets as many of its cards go at once as its role has
//! agents for. What is taken away is stopped. Then it says so
//! (`fleet.arranged`).
//!
//! It is what section 5 of `docs/working/behaviours.md` calls the
//! behaviour that brings a project to its definitions (`std/arrange`),
//! under the name of the text it stands in for, so that a fleet the text
//! arranged is taken up where it is: the same instance, its kept rows and
//! its children's keys.

use behaviour::{Meta, View};
use serde_json::{Value, json};

use crate::stage::{Handler, handler, heard};
use crate::stepped::{Did, Stands, Steps, answered, ended, naming, number, shown, takes};

pub const NAME: &str = "std/arrangement";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "Brings a project's fleet to what its settings say: its roles, its stages and what each does with a card.";
pub const VERSION: &str = "24";

/// What an agent that plans is told beside what its row says: how a plan
/// is written so that its tickets become cards (`std/plan`).
pub const PLAN_TOLD: &str = "When you are asked for the plan of a change, write it as a document in the project, `docs/plans/<a-few-words>.md`: what is to change and why, how, and what could go wrong. End it with its tickets, as a block of exactly this form:

```tickets
[
  { \"title\": \"Lay the floor\", \"body\": \"What is wanted, and how one would know it is done.\" },
  { \"title\": \"Put the shelves up\", \"body\": \"...\", \"after\": [1] }
]
```

Each ticket becomes a card on the board: they are added for you when the document is written, and you add none yourself. `after` lists the tickets, by their place in the list counted from 1, that have to be done before this one is begun. Where the project gives its cards by label or kind, a ticket may also say its card's `labels` (a list of words, such as `[\"ui\"]`), its `kind` (one of the board's kinds, by what it is called) and its `priority` (`urgent`, `high`, `normal` or `low`). Tickets that wait on nothing of each other are worked side by side, each from the project as it is when its turn comes: name only what truly has to come first, and keep a ticket to what one agent can do in one sitting.

When the document is written, say in the channel where it is and what its tickets are, in a few lines.
";

/// The fleet's own settings, which every stage is handed beside its row.
pub fn fleet_settings() -> Vec<(&'static str, &'static str, Option<Value>, &'static str)> {
    vec![
        ("review", "text", Some(json!("std/review")), "What reviews one card."),
        ("proposal", "text", Some(json!("std/proposal")), "What plans one card."),
        ("push", "flag", Some(json!(false)), "The fleet's `push`."),
        ("fetch", "flag", Some(json!(false)), "The fleet's `fetch`."),
        ("base", "text", Some(json!("")), "The fleet's `base`."),
        ("remote", "text", Some(json!("origin")), "The fleet's `remote`."),
        ("key", "text", Some(json!("")), "The fleet's `key`."),
    ]
}

fn heard_by() -> Vec<Handler> {
    vec![handler("held", "pool.paused", json!({})).own(), handler("going", "pool.open", json!({})).own()]
}

pub fn behaviour() -> Stands {
    let mut all = vec![
        ("project", "text", None, "The project it works in."),
        (
            "channel",
            "text",
            Some(json!("")),
            "Where the fleet reports, and where those agents listen whose row says they do.",
        ),
        ("asked", "text", Some(json!("")), "What asked for this: the change it follows."),
    ];
    all.extend(fleet_settings());
    all.push((
        "plan_told",
        "text",
        Some(json!(PLAN_TOLD)),
        "What an agent that plans is told beside what its row says.",
    ));
    let does = ["rows.read", "agent.outside", "channel.post"];
    let holds = ["fleet", "channels", "board", "agents", "blueprints", "shell", "records", "projects"];
    let meta = Meta {
        name: NAME.into(),
        requires: vec!["agents:write".into()],
        version: VERSION.into(),
        description: DESCRIPTION.into(),
        takes: naming(naming(takes(&all), "review"), "proposal"),
        hears: heard_by().iter().map(Handler::hears).collect(),
        does: does.iter().map(|one| one.to_string()).collect(),
        holds: holds.iter().map(|one| one.to_string()).collect(),
        ends: vec!["on".into()],
        ..Meta::default()
    };
    Stands { meta, next }
}

/// The same under the version before it counted the external agents of a review's role among those who look (22):
/// a fleet arranged under it goes on under what it is now, and counts them the next time it is arranged.
pub fn was() -> [Stands; 2] {
    ["22", "23"].map(|version| {
        let mut was = behaviour();
        was.meta.version = version.into();
        was
    })
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    let came = match view.by.as_str() {
        "" => arranged(&mut steps),
        "held" | "going" => paced(&mut steps).map(|()| json!({})),
        _ => Some(json!({})),
    };
    match came {
        Some(said) => ended(said),
        None => steps.answer(),
    }
}

/// What it keeps under `name`, or `empty` where it keeps nothing.
fn kept_or(steps: &Steps, name: &str, empty: Value) -> Value {
    match steps.view.kept.get(name) {
        None | Some(Value::Null) => empty,
        Some(kept) => kept.clone(),
    }
}

/// Who is in the fleet, as the project's `agents` says now, each row with
/// what it leaves unsaid filled in.
fn agents_asked(steps: &Steps) -> Value {
    json!({
        "project": steps.about("project"),
        "collection": "agents",
        "written_with": "agents:write",
        "had": kept_or(steps, "groups", json!([])),
        "once": "title",
        "adding": "count",
        "fill": {
            "role": { "slug_of": "title" }, "count": 1, "rank": 0, "permission": "edit", "wall": "on",
            "git": "read", "outlives": "off", "web": "off", "steps": "off", "on_stop": "fail",
            "order": "oldest", "prompt": "", "activates": [], "signins": [], "environment": "",
        },
        "giving": {
            "known": { "by": "again", "true": { "like": "id" }, "otherwise": { "like": "title" } },
            "brings": { "by": "again", "true": 0, "otherwise": { "like": "count" } },
            "hears": { "by": "listens", "true": steps.about("channel"), "otherwise": "" },
            "also": { "by": "plans", "true": steps.about("plan_told"), "otherwise": "" },
        },
        "gathering": { "planning": { "of": "role", "saying": { "plans": true } } },
    })
}

/// Who of the fleet's agents is counted for a stage of each role: each row of `agents`, and each external agent
/// listed with the project that sits in a role (`agent.outside`), as one more of that role for a stage that reviews
/// (version 23, card 1345): a seat of a review may be given one, and its work never.
fn counted(agents: &Did, outside: &Did) -> Value {
    let mut all = list(agents, "/rows");
    let seated = list(outside, "/agents");
    all.extend(seated.iter().map(|one| json!({ "role": one["role"], "count": 1, "does": "review" })));
    json!(all)
}

/// What is done with a card, as the project's `stages` says now, each row
/// with what it leaves unsaid filled in and how many agents its role has.
fn stages_asked(steps: &Steps, agents: &Value, actions: &Did) -> Value {
    let a = |name: &str| steps.about(name);
    json!({
        "project": a("project"),
        "collection": "stages",
        "had": kept_or(steps, "stages", json!([])),
        "once": "column",
        "fill": {
            "column": { "like": "title" }, "role": { "slug_of": "title" }, "does": "review", "picks": "first",
            "seats": 0, "needed": 0, "pass": "", "fail": "doing", "merge": false, "next": "first",
            "review": a("review"), "proposal": a("proposal"), "push": a("push"), "fetch": a("fetch"),
            "base": a("base"), "remote": a("remote"), "key": a("key"),
            "rounds": { "by": "does", "plan": 8, "otherwise": 2 },
            "most": { "by": "does", "work": 6, "otherwise": 5 },
            "in_flight": "finish",
            "by_hand": { "by": "merge", "true": "merge", "otherwise": "leave" },
            "merges": "std/merge-each",
            "hands": { "by": "merges", "std/merge": "std/pass-by-hand", "otherwise": { "like": "merges" } },
            "reports": "trouble", "after_restart": "again", "restarts": 3, "refused_means": "note",
            "moved_away": "stop", "next_after": "handed", "finish": [], "later": [], "lasts": "",
            "driven": "bot", "paused": false, "gives": "role", "gives_to": [], "only": [], "skip": [],
            "actions": actions.at("/rows"),
        },
        "counting": { "agents": { "of": agents, "by": "role", "sum": "count", "unless": "again", "for": "does" } },
        "giving": {
            "at_once": { "least": [
                { "like": "at_once" },
                { "share": { "like": "agents" }, "each": { "by": "does", "work": 1, "otherwise": { "like": "seats" } } },
                { "by": "next_after", "merged": 1, "otherwise": 0 },
            ] },
            "seats": { "like": "seats", "else": { "like": "agents" } },
            "runs": { "by": "does", "work": "std/working", "review": "std/reviewing", "otherwise": "std/planning" },
            "called": { "by": "does", "work": "working", "review": "reviewing", "otherwise": "planning" },
            "not": { "by": "does", "work": "reviewing", "otherwise": "working" },
            "nor": { "by": "does", "review": "planning", "work": "planning", "otherwise": "reviewing" },
            "hands_to": { "like": "pass", "else": "review" },
            "restarting": { "by": "review", "std/review": true, "std/review@12": true, "std/review@13": true, "otherwise": false },
            "begins": { "by": "does", "plan": { "like": "proposal" }, "otherwise": { "like": "does" } },
        },
        "gathering": {
            "merged_by_hand": { "of": "column", "saying": { "by_hand": "merge" } },
            "working": { "of": "role", "saying": { "does": "work" } },
        },
        "saying": { "agents_rows": 0 },
    })
}

fn list(did: &Did, path: &str) -> Vec<Value> {
    did.or(path, json!([])).as_array().cloned().unwrap_or_default()
}

/// Posts each of `bodies` where the fleet reports, one after another.
fn posts(steps: &mut Steps, key: &str, bodies: &[String]) -> Option<()> {
    let channel = steps.about("channel");
    if shown(&channel).is_empty() {
        return Some(());
    }
    for (nth, body) in bodies.iter().enumerate() {
        steps.must(&format!("{key}-{nth}"), "channel.post", json!({ "channel": channel, "body": body }))?;
    }
    Some(())
}

/// Stops `instance` of each of `ids`, as the text's `stop` steps did: what
/// is not there is no failure where `missing_ok`.
fn stops(steps: &mut Steps, key: &str, named: &[String], missing_ok: bool) -> Option<()> {
    steps.in_turn(named.len(), |steps, nth| {
        let mut with = json!({ "instance": named[nth] });
        if missing_ok {
            with["missing_ok"] = json!(true);
        }
        steps.step(&format!("{key}-{nth}"), "stop", with)
    })?;
    Some(())
}

fn arranged(steps: &mut Steps) -> Option<Value> {
    let project = shown(&steps.about("project"));
    let agents = steps.must("agents", "rows.read", agents_asked(steps))?;
    let actions =
        steps.must("actions", "rows.read", json!({ "project": project, "collection": "actions" }))?;
    let outside = steps.must("outside", "agent.outside", json!({ "project": project }))?;
    let stages =
        steps.must("stages", "rows.read", stages_asked(steps, &counted(&agents, &outside), &actions))?;
    let rows = list(&agents, "/rows");
    // Each row is so many agents of one role.
    steps.in_turn(rows.len(), |steps, nth| {
        let item = &rows[nth];
        // A table keeps choices as slugs. The agent's settings use underscores.
        let queue_word = |field: &str| shown(&item[field]).replace('-', "_");
        let instructions = format!("{}\n\n{}\n", shown(&item["told"]), shown(&item["also"]));
        let with = json!({
            "role": item["role"], "name": format!("{project}-{}", shown(&item["known"])),
            "count": item["brings"], "rank": item["rank"], "adapter": item["adapter"], "model": item["model"],
            "permission": item["permission"], "holds": item["holds"], "wall": item["wall"],
            "reads": item["reads"], "changes": item["changes"], "git": item["git"],
            "secrets": item["secrets"], "outlives": item["outlives"], "web": item["web"],
            "signins": item["signins"], "environment": item["environment"],
            "commands": item["commands"], "steps": item["steps"], "on_stop": queue_word("on_stop"), "order": queue_word("order"),
            "activates": item["activates"], "channel": item["hears"], "reports": steps.about("channel"), "instructions": instructions,
            "prompt": item["prompt"],
        });
        let called = json!({ "blueprint": crate::role::NAME, "as": format!("role-{}", shown(&item["id"])), "with": with });
        steps.must(&format!("roles-{nth}"), "call", called)
    })?;
    let again: Vec<String> = list(&agents, "/again")
        .iter()
        .map(|item| {
            format!(
                "Two rows of the fleet's agents are called {}. The later one ({}) brings up nobody until it is \
                 called something else: an agent is known by what its row is called.",
                shown(&item["title"]),
                shown(&item["id"])
            )
        })
        .collect();
    posts(steps, "same", &again)?;
    // The agents of a row taken away leave when they have finished.
    let gone = list(&agents, "/gone");
    steps.in_turn(gone.len(), |steps, nth| {
        let with = json!({ "role": "gone", "count": 0 });
        let called = json!({ "blueprint": crate::role::NAME, "as": format!("role-{}", shown(&gone[nth])), "with": with });
        steps.step(&format!("gone-{nth}"), "call", called)
    })?;
    let segments =
        steps.must("segments", "rows.read", json!({ "project": project, "collection": "segments" }))?;
    let staged = list(&stages, "/rows");
    steps.in_turn(staged.len(), |steps, nth| {
        let item = &staged[nth];
        let with = json!({
            "name": format!("{project}/{}", shown(&item["column"])), "project": project,
            "limit": item["at_once"], "order": item["next"],
        });
        let spawned = json!({ "blueprint": crate::pool::NAME, "as": format!("pool-{}", shown(&item["id"])), "with": with });
        steps.must(&format!("pools-{nth}"), "start", spawned)
    })?;
    let named = |cell: &str| -> Vec<String> {
        staged.iter().map(|item| format!("{}-{}", shown(&item[cell]), shown(&item["id"]))).collect()
    };
    stops(steps, "other", &named("not"), true)?;
    stops(steps, "another", &named("nor"), true)?;
    let channel = steps.about("channel");
    let by_hand = stages.or("/gathered/merged_by_hand", Value::Null);
    // The board alone reads finish_parts and unsaid. Carrying even their empty defaults
    // through every step of every round costs a copy for each (cards 1661, 1669).
    let mut laid = list(&segments, "/rows");
    laid.retain_mut(|row| {
        let cells = row.as_object_mut();
        let finish = cells.and_then(|cells| {
            cells.remove("unsaid");
            cells.remove("finish_parts")
        });
        finish.is_none_or(|kind| shown(&kind).is_empty()) || !shown(&row["stage"]).is_empty()
    });
    steps.in_turn(staged.len(), |steps, nth| {
        let item = &staged[nth];
        let with = json!({
            "project": project, "channel": channel, "row": item,
            "pool": format!("{project}/{}", shown(&item["column"])), "segments": laid,
            "merged_by_hand": by_hand,
        });
        let as_ = format!("{}-{}", shown(&item["called"]), shown(&item["id"]));
        let spawned = json!({ "blueprint": item["runs"], "as": as_, "with": with });
        steps.must(&format!("staged-{nth}"), "start", spawned)
    })?;
    let unstaffed: Vec<String> = list(&stages, "/chosen")
        .iter()
        .map(|item| {
            format!(
                "The stage {} is for the role {}, and no row of the fleet's agents has that role: a card there waits \
                 for a person. Give a row of agents the role, or say the stage's role.",
                shown(&item["title"]),
                shown(&item["role"])
            )
        })
        .collect();
    posts(steps, "unstaffed", &unstaffed)?;
    let doubled: Vec<String> = list(&stages, "/again")
        .iter()
        .map(|item| {
            format!(
                "Two stages of the fleet have the column {}: {} and {}. Each does what it does with every card that \
                 arrives there; give one of them another column.",
                shown(&item["column"]),
                shown(&item["first"]["title"]),
                shown(&item["title"])
            )
        })
        .collect();
    posts(steps, "doubled", &doubled)?;
    // A stage whose row was taken away is stopped, and its pool with it.
    let dropped: Vec<String> = list(&stages, "/gone").iter().map(shown).collect();
    for (key, kind) in [("dropped", "working"), ("dropped_too", "reviewing"), ("dropped_also", "planning")] {
        let named: Vec<String> = dropped.iter().map(|id| format!("{kind}-{id}")).collect();
        stops(steps, key, &named, true)?;
    }
    let pools: Vec<String> = dropped.iter().map(|id| format!("pool-{id}")).collect();
    stops(steps, "drained", &pools, false)?;
    let went = number(stages.at("/went"));
    let taken = match went {
        1 => vec!["A stage of the fleet was taken away, and was stopped with what was under way there. A card that \
                   was being worked or reviewed there stays in its column."
            .to_string()],
        more if more > 1 => vec![format!(
            "{more} stages of the fleet were taken away, and were stopped with what was under way there. A card \
             that was being worked or reviewed there stays in its column."
        )],
        _ => Vec::new(),
    };
    posts(steps, "taken_away", &taken)?;
    let said = json!({
        "topic": "fleet.arranged", "project": project, "agents": agents.at("/sum"),
        "stages": stages.at("/count"), "asked": steps.about("asked"),
    });
    steps.must("said", "emit", said)?;
    let kept = json!({ "groups": agents.at("/ids"), "stages": stages.at("/ids") });
    steps.must("kept", "set", kept)?;
    Some(json!({
        "agents": agents.at("/sum"), "stages": stages.at("/count"),
        "planning": agents.at("/gathered/planning"), "working": stages.at("/gathered/working"),
    }))
}

/// A pool was told to start nothing new for now, or gives places again or
/// another number of them: said where the fleet reports, of the column
/// whose cards take their turns there.
fn paced(steps: &mut Steps) -> Option<()> {
    let channel = steps.about("channel");
    if shown(&channel).is_empty() {
        return Some(());
    }
    let asked = json!({
        "project": steps.about("project"), "collection": "stages",
        "fill": { "column": { "like": "title" }, "does": "review" },
        "gathering": {
            "columns": { "of": "column", "saying": { "column": { "said": true } } },
            "looked": { "of": "column", "saying": { "does": "review" } },
        },
    });
    let stages = steps.must("stages", "rows.read", asked)?;
    let asked = json!({
        "topic": heard(steps, "/topic"), "said": heard(steps, "/data"), "under": steps.about("project"),
        "columns": stages.at("/gathered/columns"), "looked": stages.at("/gathered/looked"),
    });
    let says = answered("column.paced", asked);
    if says.failed {
        steps.fail("says", says.error_or(""));
        return None;
    }
    let body = says.text_or("/says", "");
    if !body.is_empty() {
        steps.must("said", "channel.post", json!({ "channel": channel, "body": body }))?;
    }
    Some(())
}
