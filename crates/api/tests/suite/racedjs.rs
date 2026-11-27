//! Each behaviour that took the place of a shipped blueprint, raced
//! against the text it replaces on the same work, where it decides
//! something: a comparison whose ways are the text and the behaviour,
//! each thing given one way (`per`), on stand-ins that make each thing's
//! outcome known. The two ways must come to the same: the figures are
//! counted and printed (`--nocapture`), and nothing is scored.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::Rig;

/// The text of a stretch of a discussion, as it shipped before its behaviour.
const DISCUSSION: &str = include_str!("../../../../blueprints/std/discussion.bp");

/// A stand-in that does the first of `cases` whose words are in what it
/// read, and `otherwise` where none are: each a list of lines it says.
fn answering(cases: &[(&str, &[&str])], otherwise: &[&str]) -> Vec<String> {
    let mut does: Vec<String> = vec!["read".into()];
    for (when, then) in cases {
        does.extend(["where".into(), when.to_string(), "(".into()]);
        for line in *then {
            does.extend(["say".into(), line.to_string()]);
        }
        does.extend(["exit".into(), "0".into(), ")".into()]);
    }
    for line in otherwise {
        does.extend(["say".into(), line.to_string()]);
    }
    does
}

/// What one way came to of the things it was given, kind by kind: each
/// thing's outcome, in the order the things were done.
type Came = BTreeMap<String, Vec<Value>>;

/// The figures of one way.
#[derive(Default, Debug)]
struct Figures {
    things: usize,
    by_came: BTreeMap<String, usize>,
    turns: i64,
    lines: usize,
    told: usize,
    took_ms: i64,
}

fn printed(what: &str, ways: &BTreeMap<String, Figures>) {
    eprintln!("raced {what}:");
    for (way, figures) in ways {
        let mut said = format!("{} things, {} lines said", figures.things, figures.lines);
        if !figures.by_came.is_empty() {
            said.push_str(&format!(
                ", came {:?}, {} turns, {} told",
                figures.by_came, figures.turns, figures.told
            ));
        }
        if figures.took_ms > 0 {
            said.push_str(&format!(", {} ms from begun to ended", figures.took_ms));
        }
        eprintln!("  {way:>5}: {said}");
    }
}

#[tokio::test]
async fn a_stretch_of_a_discussion_comes_to_the_same_as_the_behaviour_as_it_did_as_the_text_on_the_same_kinds_of_discussion()
 {
    let writer = answering(
        &[
            ("kind-a?", &["One table, kind-a. @critic, is that right?"]),
            ("kind-b?", &["One table, kind-b. @critic, is that right?"]),
            ("kind-c?", &["One table, kind-c. @critic, is that right?"]),
        ],
        &["No, tables.", "DECISION: reply"],
    );
    let critic = answering(
        &[
            ("kind-a.", &["Yes, one table.", "DECISION: agree"]),
            ("kind-b.", &["Ada must choose.", "DECISION: needs"]),
        ],
        &["No, files.", "DECISION: reply"],
    );
    let rig = Rig::with("api-raced-discussion", move |config, _| {
        for (name, does) in [("writer", &writer), ("critic", &critic)] {
            let does: Vec<&str> = does.iter().map(String::as_str).collect();
            config.adapters.push((name.to_string(), crate::standin::argv(&does)));
        }
    })
    .await;
    let rig = Rig::owned(rig).await;
    // A channel for each kind, so that what an agent is shown of one
    // kind's discussions says nothing of another's.
    let mut channels = BTreeMap::new();
    for kind in ["kind-a", "kind-b", "kind-c"] {
        let name = format!("design-{kind}");
        let made = rig.send("/api/channels", json!({ "name": name })).await;
        channels.insert(kind, made["id"].as_str().unwrap().to_string());
        for agent in ["writer", "critic"] {
            match kind {
                "kind-a" => drop(
                    rig.send("/api/agents", json!({ "name": agent, "adapter": agent, "channel": name }))
                        .await,
                ),
                _ => drop(
                    rig.send(
                        &format!("/api/channels/{name}/members"),
                        json!({ "actor": format!("agent:{agent}") }),
                    )
                    .await,
                ),
            }
        }
        let params = json!({ "channel": name, "agents": ["writer", "critic"], "turns": 3 });
        let key = format!("discuss-{kind}");
        rig.send(
            "/api/apply",
            json!({ "blueprint": "std/discuss", "key": key, "params": params, "wait": true }),
        )
        .await;
    }
    // mw compare start discussions --of std/discussion --per root \
    //     --way text --source blueprints/std/discussion.bp --way js --source behaviour:std/discussion@2
    let asked = json!({
        "name": "discussions", "of": "std/discussion", "per": "root",
        "ways": [
            { "name": "text", "source": DISCUSSION },
            { "name": "js", "source": "behaviour:std/discussion@2" },
        ],
    });
    rig.send("/api/comparisons", asked).await;

    let mut came: BTreeMap<String, Came> = BTreeMap::new();
    let mut ways: BTreeMap<String, Figures> = BTreeMap::new();
    for nth in 0..12 {
        let kind = ["kind-a", "kind-b", "kind-c"][nth % 3];
        let after = rig.mark();
        let body = format!("@writer {kind}? how do we keep sessions, {nth}");
        let channel = &channels[kind];
        rig.send(&format!("/api/channels/{channel}/messages"), json!({ "body": body })).await;
        let begun = rig.event("channel.discussion.begun", move |event| event.seq > after).await;
        let root = begun.data["root"].as_str().unwrap().to_string();
        let ended = rig.event("channel.discussion.ended", move |event| event.seq > after).await;
        let key = format!("discussion-{root}-1");
        let over = key.clone();
        rig.event("instance.finished", move |event| event.data["key"] == over).await;
        let instances = rig.read("/api/instances?limit=1000").await;
        let held_by = instances["instances"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["key"] == key)
            .map(|one| one["blueprint"].as_str().unwrap_or_default().to_string())
            .unwrap_or_default();
        let way = if held_by.contains('@') { "js" } else { "text" };
        let thread = rig.read(&format!("/api/channels/{channel}/messages?thread={root}")).await;
        let lines: Vec<Value> =
            thread["messages"].as_array().into_iter().flatten().map(|one| one["body"].clone()).collect();
        let told = rig
            .said(journal::EventQuery { topics: "inbox.told".into(), limit: 10_000, ..Default::default() })
            .await
            .iter()
            .filter(|event| event.seq > after)
            .count();
        let outcome = ended.data["came"].as_str().unwrap_or_default().to_string();
        let turns = ended.data["turns"].as_i64().unwrap_or_default();
        // What each kind came to, with the thing's own words taken out.
        let said: Vec<Value> = lines.iter().map(|line| json!(line.as_str().unwrap_or_default())).collect();
        let one = json!({ "came": outcome, "turns": turns, "thread": said, "told": told });
        came.entry(way.to_string()).or_default().entry(kind.to_string()).or_default().push(one);
        let figures = ways.entry(way.to_string()).or_default();
        figures.things += 1;
        *figures.by_came.entry(outcome).or_default() += 1;
        figures.turns += turns;
        figures.lines += lines.len();
        figures.told += told;
        figures.took_ms += ended.ts - begun.ts;
    }
    printed("std/discussion (text and behaviour, per root)", &ways);
    let shown = rig.read("/api/comparisons/discussions").await;
    let went: Vec<(String, u64)> = shown["comparison"]["ways"]
        .as_array()
        .unwrap()
        .iter()
        .map(|way| (way["name"].as_str().unwrap().to_string(), way["went"].as_u64().unwrap()))
        .collect();
    eprintln!("  went: {went:?}");
    assert_eq!(went, [("text".to_string(), 6), ("js".to_string(), 6)]);
    // Every kind came to the same each way, thing for thing: how it
    // ended, after how many turns, every line of its thread, who was told.
    let (text, js) = (&came["text"], &came["js"]);
    assert_eq!(text, js);
    let outcomes: Vec<&str> =
        ["kind-a", "kind-b", "kind-c"].iter().map(|kind| text[*kind][0]["came"].as_str().unwrap()).collect();
    assert_eq!(outcomes, ["agreed", "needs", "capped"]);
}

/// The text of a bot, as it shipped before its behaviour.
const BOT: &str = include_str!("../../../../blueprints/std/bot.bp");

/// Starts a comparison of `of` whose ways are the text `text` and the
/// behaviour `behaviour`, one thing to each way by `per`, and then a text
/// of the test's own that starts each of `started` (its key and what it
/// is handed), in order: so the things go one way and the other in turn.
async fn raced(rig: &Rig, of: &str, per: &str, text: &str, behaviour: &str, started: &[(String, Value)]) {
    raced_in(rig, None, of, per, text, behaviour, started).await
}

/// [`raced`], the comparison and the text that starts them in `project`.
async fn raced_in(
    rig: &Rig,
    project: Option<&str>,
    of: &str,
    per: &str,
    text: &str,
    behaviour: &str,
    started: &[(String, Value)],
) {
    let asked = json!({
        "name": "raced", "of": of, "per": per, "project": project,
        "ways": [{ "name": "text", "source": text }, { "name": "js", "source": format!("behaviour:{behaviour}") }],
    });
    rig.send("/api/comparisons", asked).await;
    let mut steps = String::new();
    let mut params = serde_json::Map::new();
    for (nth, (key, with)) in started.iter().enumerate() {
        let handed: Vec<String> = with
            .as_object()
            .unwrap()
            .keys()
            .map(|name| {
                params.insert(format!("p{nth}_{name}"), with[name].clone());
                format!("{name}: \"${{params.p{nth}_{name}}}\"")
            })
            .collect();
        steps.push_str(&format!(
            "  s{nth}:\n    spawn: {of}\n    as: {key}\n    with: {{ {} }}\n",
            handed.join(", ")
        ));
    }
    let declared: Vec<String> = params.keys().map(|name| format!("  {name}: {{ type: any }}")).collect();
    let text = format!(
        "blueprint: raced\npermissions: [blueprints:run, channels, shell, projects, board, records]\nparams:\n{}\nsteps:\n{steps}",
        declared.join("\n")
    );
    let applied = json!({ "source": text, "blueprint": "raced", "key": "raced", "params": params, "wait": true, "project": project });
    let applied = rig.send("/api/apply", applied).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
}

/// Which way each instance started under the comparison went, by its key:
/// the behaviour's are named with its version.
async fn ways_of(rig: &Rig, project: Option<&str>, keys: &[String]) -> BTreeMap<String, &'static str> {
    let of_project = project.map(|project| format!("&project={project}")).unwrap_or_default();
    let instances = rig.read(&format!("/api/instances?limit=1000{of_project}")).await;
    let all = instances["instances"].as_array().cloned().unwrap_or_default();
    keys.iter()
        .map(|key| {
            let of = all.iter().find(|one| one["key"] == json!(key)).map(|one| one["blueprint"].clone());
            let way = if of.and_then(|of| of.as_str().map(|of| of.contains('@'))).unwrap_or(false) {
                "js"
            } else {
                "text"
            };
            (key.clone(), way)
        })
        .collect()
}

#[tokio::test]
async fn a_bot_answers_the_same_as_the_behaviour_as_it_did_as_the_text_whether_it_runs_a_command_fails_or_says_back()
 {
    let rig = Rig::new().await;
    let channel =
        rig.send("/api/channels", json!({ "name": "general" })).await["id"].as_str().unwrap().to_string();
    let parrot = crate::standin::line(&["put", "heard ", "var", "MESSAGE", "put", " from ", "var", "AUTHOR"]);
    let broken = crate::standin::line(&["err", "no such thing", "exit", "3"]);
    let kinds = [("parrot", parrot), ("broken", broken), ("echo", String::new())];
    let mut started = Vec::new();
    for (kind, run) in &kinds {
        for nth in 1..=2 {
            let name = format!("{kind}-{nth}");
            started.push((format!("bot-{name}"), json!({ "channel": "general", "name": name, "run": run })));
        }
    }
    raced(&rig, "std/bot", "name", BOT, "std/bot@4", &started).await;
    let keys: Vec<String> = started.iter().map(|(key, _)| key.clone()).collect();
    let went = ways_of(&rig, None, &keys).await;

    let mut came: BTreeMap<&str, Came> = BTreeMap::new();
    let mut ways: BTreeMap<String, Figures> = BTreeMap::new();
    for (key, with) in &started {
        let name = with["name"].as_str().unwrap();
        let kind = name.split('-').next().unwrap();
        let after = rig.mark();
        // Said to nobody, to it, under a message, and by another bot naming it.
        rig.send("/api/channels/general/messages", json!({ "body": format!("morning all, {name}") })).await;
        let asked = rig
            .send("/api/channels/general/messages", json!({ "body": format!("@{name} how are we?") }))
            .await;
        let root = asked["id"].as_str().unwrap().to_string();
        rig.send(
            "/api/channels/general/messages",
            json!({ "body": format!("@{name} and here?"), "thread": root }),
        )
        .await;
        let author = format!("bot:{name}");
        let answered = rig
            .event("channel.message", {
                let author = author.clone();
                move |event| {
                    event.seq > after && event.data["author"] == author && !event.data["thread"].is_null()
                }
            })
            .await;
        let first = rig
            .said(journal::EventQuery {
                topics: "channel.message".into(),
                limit: 10_000,
                ..Default::default()
            })
            .await;
        let answers: Vec<Value> = first
            .iter()
            .filter(|event| event.seq > after && event.data["author"] == json!(author))
            .map(|event| {
                let body = event.data["body"].as_str().unwrap_or_default().replace(name, "<name>");
                json!({ "body": body, "in_thread": !event.data["thread"].is_null(), "answers": !event.data["reply_to"].is_null() })
            })
            .collect();
        let _ = (answered, &channel);
        let way = went[key];
        came.entry(way).or_default().entry(kind.to_string()).or_default().push(json!(answers));
        let figures = ways.entry(way.to_string()).or_default();
        figures.things += 1;
        figures.lines += answers.len();
    }
    printed("std/bot (text and behaviour, per name)", &ways);
    assert_eq!(came["text"], came["js"]);
    assert_eq!(came["text"].len(), 3, "{came:?}");
    for kind in ["parrot", "broken", "echo"] {
        assert_eq!(came["text"][kind][0].as_array().map(Vec::len), Some(2), "{kind}: {came:?}");
    }
}

/// The text of a watch, as it shipped before its behaviour.
const WATCH: &str = include_str!("../../../../blueprints/std/watch.bp");

#[tokio::test]
async fn a_watch_says_the_same_as_the_behaviour_as_it_did_as_the_text_of_one_thing_of_a_kind_and_of_everything()
 {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    rig.board("shop").await;
    let added = |title: &'static str| {
        let rig = &rig;
        async move {
            rig.send("/api/board/shop/items", json!({ "title": title })).await["id"]
                .as_str()
                .unwrap()
                .to_string()
        }
    };
    let (cart, till) = (added("Add a cart").await, added("Add a till").await);
    for id in [&cart, &till] {
        crate::lanes::history(&rig, id, "Ada added it to draft").await;
    }
    let kinds = [
        ("one", json!({ "record": cart })),
        ("kind", json!({ "collection": "board" })),
        ("all", json!({})),
        ("other", json!({ "collection": "notes" })),
    ];
    let mut started = Vec::new();
    for (kind, with) in &kinds {
        for nth in 1..=2 {
            let name = format!("{kind}-{nth}");
            let mut with = with.clone();
            with["channel"] = json!("general");
            with["name"] = json!(name);
            started.push((format!("watch-{name}"), with));
        }
    }
    raced_in(&rig, Some("shop"), "std/watch", "name", WATCH, "std/watch@4", &started).await;
    let keys: Vec<String> = started.iter().map(|(key, _)| key.clone()).collect();
    let went = ways_of(&rig, Some("shop"), &keys).await;

    // What happens to the two cards: moved, commented on, moved again.
    for (id, column) in [(&cart, "doing"), (&till, "doing"), (&cart, "review")] {
        let change = json!({ "status": column });
        rig.call(reqwest::Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(change))
            .await;
    }
    rig.send(&format!("/api/records/{cart}/comments"), json!({ "body": "With tax, please." })).await;
    crate::lanes::history(&rig, &cart, "Ada moved it from doing to review").await;
    crate::simulation::rested(&rig).await;

    let messages = rig.read("/api/channels/general/messages").await;
    let mut came: BTreeMap<&str, Came> = BTreeMap::new();
    let mut ways: BTreeMap<String, Figures> = BTreeMap::new();
    for (key, with) in &started {
        let name = with["name"].as_str().unwrap();
        let kind = name.split('-').next().unwrap();
        let lines: Vec<Value> = messages["messages"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|one| one["author"] == json!(format!("bot:{name}")))
            .map(|one| one["body"].clone())
            .collect();
        let way = went[key];
        let figures = ways.entry(way.to_string()).or_default();
        figures.things += 1;
        figures.lines += lines.len();
        came.entry(way).or_default().entry(kind.to_string()).or_default().push(json!(lines));
    }
    printed("std/watch (text and behaviour, per name)", &ways);
    assert_eq!(came["text"], came["js"]);
    let said = |kind: &str| came["text"][kind][0].as_array().map_or(0, Vec::len);
    assert_eq!((said("one"), said("kind"), said("other")), (3, 4, 0), "{came:?}");
    assert!(said("all") >= said("kind"), "{came:?}");
}

/// The text of a channel's discussions, as it shipped before its behaviour.
const DISCUSS: &str = include_str!("../../../../blueprints/std/discuss.bp");

#[tokio::test]
async fn a_channel_offers_its_discussions_the_same_as_the_behaviour_as_it_did_as_the_text_and_they_come_to_the_same()
 {
    let writer = answering(&[("kind-a?", &["One table, kind-a. @critic, is that right?"])], &["Fine."]);
    let critic =
        answering(&[("kind-a.", &["Yes, one table.", "DECISION: agree"])], &["No.", "DECISION: needs"]);
    let rig = Rig::with("api-raced-discuss", move |config, _| {
        for (name, does) in [("writer", &writer), ("critic", &critic)] {
            let does: Vec<&str> = does.iter().map(String::as_str).collect();
            config.adapters.push((name.to_string(), crate::standin::argv(&does)));
        }
    })
    .await;
    let rig = Rig::owned(rig).await;
    let mut started = Vec::new();
    for nth in 1..=4 {
        let name = format!("design-{nth}");
        rig.send("/api/channels", json!({ "name": name })).await;
        for agent in ["writer", "critic"] {
            match nth {
                1 => drop(
                    rig.send("/api/agents", json!({ "name": agent, "adapter": agent, "channel": name }))
                        .await,
                ),
                _ => {
                    let actor = json!({ "actor": format!("agent:{agent}") });
                    drop(rig.send(&format!("/api/channels/{name}/members"), actor).await)
                }
            }
        }
        let with = json!({ "channel": name, "agents": ["writer", "critic"], "turns": 3 });
        started.push((format!("discuss-{name}"), with));
    }
    raced(&rig, "std/discuss", "channel", DISCUSS, "std/discuss@2", &started).await;
    let keys: Vec<String> = started.iter().map(|(key, _)| key.clone()).collect();
    let went = ways_of(&rig, None, &keys).await;

    let mut came: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
    let mut ways: BTreeMap<String, Figures> = BTreeMap::new();
    for (key, with) in &started {
        let name = with["channel"].as_str().unwrap();
        let after = rig.mark();
        rig.send(
            &format!("/api/channels/{name}/messages"),
            json!({ "body": "@writer kind-a? how do we keep sessions" }),
        )
        .await;
        let begun = rig.event("channel.discussion.begun", move |event| event.seq > after).await;
        let root = begun.data["root"].as_str().unwrap().to_string();
        let ended = rig.event("channel.discussion.ended", move |event| event.seq > after).await;
        let over = format!("discussion-{root}-1");
        rig.event("instance.finished", move |event| event.data["key"] == over).await;
        let thread = rig.read(&format!("/api/channels/{name}/messages?thread={root}")).await;
        let lines: Vec<Value> = thread["messages"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|one| json!(one["body"].as_str().unwrap_or_default().replace(name, "<channel>")))
            .collect();
        let outcome = ended.data["came"].as_str().unwrap_or_default().to_string();
        let way = went[key];
        let figures = ways.entry(way.to_string()).or_default();
        figures.things += 1;
        figures.lines += lines.len();
        *figures.by_came.entry(outcome.clone()).or_default() += 1;
        figures.turns += ended.data["turns"].as_i64().unwrap_or_default();
        figures.took_ms += ended.ts - begun.ts;
        came.entry(way)
            .or_default()
            .push(json!({ "came": outcome, "thread": lines, "why": begun.data["why"] }));
    }
    printed("std/discuss (text and behaviour, per channel)", &ways);
    assert_eq!(came["text"].len(), 2, "{came:?}");
    assert_eq!(came["text"], came["js"]);
    assert_eq!(came["text"][0]["came"], "agreed", "{came:?}");
}

/// What a project's tables are declared as, by name, with what is the
/// project's own taken out: so two projects' are the same where their
/// tables were declared the same.
async fn declared(rig: &Rig, project: &str) -> BTreeMap<String, Value> {
    let tables = rig.read(&format!("/api/collections?project={project}")).await;
    tables["collections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            let mut one = one.clone();
            for own in ["project", "owner", "id", "created", "updated", "records", "count"] {
                one.as_object_mut().unwrap().remove(own);
            }
            let said = one.to_string().replace(project, "<project>");
            (one["name"].as_str().unwrap_or_default().to_string(), serde_json::from_str(&said).unwrap())
        })
        .collect()
}

#[tokio::test]
async fn a_table_a_library_mockups_and_the_topics_are_declared_the_same_by_the_behaviours_as_by_their_texts()
{
    let rig = Rig::new().await;
    for name in ["Sent", "Named"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": [] })).await;
    }
    let texts: [(&str, &str, Value); 3] = [
        (
            "std/table",
            include_str!("../../../../blueprints/std/table.bp"),
            json!({ "name": "reading", "layout": "list" }),
        ),
        ("std/docs", include_str!("../../../../blueprints/std/docs.bp"), json!({ "folder": "notes" })),
        ("std/mockups", include_str!("../../../../blueprints/std/mockups.bp"), json!({})),
    ];
    let mut outputs = BTreeMap::new();
    for (name, text, params) in &texts {
        // The text sent as it shipped for one project; the name alone, the behaviour, for the other.
        for project in ["sent", "named"] {
            let mut asked = json!({ "blueprint": name, "project": project, "params": params, "wait": true });
            if project == "sent" {
                asked["source"] = json!(text);
            }
            let applied = rig.send("/api/apply", asked).await;
            assert_eq!(applied["finished"]["status"], "ok", "{applied}");
            let said = applied["finished"]["outputs"].to_string().replace(project, "<project>");
            outputs.entry(*name).or_insert_with(Vec::new).push(said);
        }
    }
    let (text, behaviour) = (declared(&rig, "sent").await, declared(&rig, "named").await);
    assert_eq!(text.keys().collect::<Vec<_>>(), ["docs", "mockups", "reading"]);
    assert_eq!(text, behaviour);
    // And what each gave out is the same.
    for (name, said) in &outputs {
        assert_eq!(said[0], said[1], "{name}");
    }

    // The topics: the factory's own tables, declared in a factory each way.
    let mut topics = Vec::new();
    for text in [Some(include_str!("../../../../blueprints/std/topics.bp")), None] {
        let rig = Rig::new().await;
        let mut asked = json!({ "blueprint": "std/topics", "wait": true });
        if let Some(text) = text {
            asked["source"] = json!(text);
        }
        let applied = rig.send("/api/apply", asked).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
        topics.push(declared(&rig, "@").await);
    }
    assert_eq!(topics[0].keys().collect::<Vec<_>>(), ["categories", "topics"]);
    assert_eq!(topics[0], topics[1]);
}

/// The text of how long each card took, as it shipped before its behaviour.
const TIMED: &str = include_str!("../../../../blueprints/std/timed.bp");

/// The rows of how long each card took in `project`, oldest first, with
/// the card said by its number and every whole number said as one.
async fn timed_rows(rig: &Rig, project: &str) -> Vec<Value> {
    let read = rig.read(&format!("/api/collections/{project}/timed/records")).await;
    let whole = |value: &Value| match value.as_f64() {
        Some(number) if value.is_number() && number.fract() == 0.0 => json!(number as i64),
        _ => value.clone(),
    };
    read["records"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| {
            let data = row["data"].as_object().cloned().unwrap_or_default();
            let mut said: serde_json::Map<String, Value> =
                data.iter().map(|(name, value)| (name.clone(), whole(value))).collect();
            said.insert("card".into(), json!(row["number"]));
            Value::Object(said)
        })
        .collect()
}

#[tokio::test]
async fn how_long_each_card_took_is_kept_the_same_by_the_behaviour_as_by_the_text_on_the_same_cards() {
    // Its table is a project's, so the race is two projects worked the
    // same way at the same times, one given the text and one the behaviour.
    let clock = kernel::ManualClock::new();
    let moved = clock.clone();
    let rig =
        Rig::with("api-raced-timed", move |config, _| config.clock = Some(std::sync::Arc::new(moved))).await;
    let rig = Rig::owned(rig).await;
    let projects = ["sent", "named"];
    for name in ["Sent", "Named"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": ["board"] })).await;
    }
    let minute = std::time::Duration::from_secs(60);
    let add = |title: &'static str| {
        let rig = &rig;
        async move {
            let mut ids = Vec::new();
            for project in projects {
                let added = rig.send(&format!("/api/board/{project}/items"), json!({ "title": title })).await;
                ids.push(added["id"].as_str().unwrap().to_string());
            }
            ids
        }
    };
    let after = |minutes: u32, ids: Vec<String>, column: &'static str| {
        let (rig, clock) = (&rig, &clock);
        async move {
            clock.advance(minute * minutes);
            for id in &ids {
                crate::lanes::move_card(rig, id, column, None).await;
            }
        }
    };
    // A card done before either had its table.
    let early = add("Sell the first loaf").await;
    after(30, early.clone(), "doing").await;
    after(45, early, "done").await;
    let begun = std::time::Instant::now();
    let mut instances = Vec::new();
    for project in projects {
        let mut asked = json!({ "blueprint": "std/timed", "project": project, "params": { "project": project }, "wait": true });
        if project == "sent" {
            asked["source"] = json!(TIMED);
        }
        let applied = rig.send("/api/apply", asked).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
        instances.push(applied["instance"].as_str().unwrap().to_string());
    }
    // Worked by hand, sent back once, done, and done again; and one added done.
    let card = add("Bake the bread").await;
    for (minutes, column) in
        [(10, "ready"), (5, "doing"), (20, "review"), (5, "doing"), (10, "review"), (15, "done")]
    {
        after(minutes, card.clone(), column).await;
    }
    after(60, card.clone(), "review").await;
    after(5, card, "done").await;
    clock.advance(minute * 3);
    for project in projects {
        rig.send(
            &format!("/api/board/{project}/items"),
            json!({ "title": "Found in the oven", "status": "done" }),
        )
        .await;
    }
    crate::simulation::rested(&rig).await;
    let took = begun.elapsed();

    let (text, behaviour) = (timed_rows(&rig, "sent").await, timed_rows(&rig, "named").await);
    eprintln!("raced std/timed (text and behaviour, a project each, the same cards at the same times):");
    for ((way, rows), instance) in [("text", &text), ("js", &behaviour)].into_iter().zip(&instances) {
        let runs = rig.read(&format!("/api/runs?instance={instance}&limit=1000")).await;
        let runs = runs["runs"].as_array().map_or(0, Vec::len);
        let children = rig.read(&format!("/api/instances?parent={instance}&limit=1000")).await;
        let children = children["instances"].as_array().map_or(0, Vec::len);
        eprintln!("  {way:>5}: {} rows, {runs} runs of its own, {children} instances under it", rows.len());
    }
    eprintln!("  both: {} ms from applied to at rest", took.as_millis());
    assert_eq!(text.len(), 3, "{text:?}");
    assert_eq!(text, behaviour);
}
