//! `std/work`: a card given to an agent, as the shipped blueprint of the
//! same name does it (`blueprints/std/work.bp`, version 11), decided in
//! Rust: one of the things done with a card where it is worked.
//!
//! The card's place to work in is made, the first time, or found; an
//! agent of the role is given the card for a turn (`std/turn`), asked to
//! do what the card says and told why it comes to it; and the card's
//! place in the fleet's pool is given back as soon as the agent has
//! finished. It ends in the word its turn came to. Each decision's key is
//! the text's step's name.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{Did, Stands, Steps, ended, meta, one_of, takes};

pub const NAME: &str = "std/work";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "Gives a card to an agent to work on, where the card is worked.";
pub const VERSION: &str = "13";

pub fn behaviour() -> Stands {
    let (text, int, flag) = (
        |default: &str| Some(json!(default)),
        |default: i64| Some(json!(default)),
        |on: bool| Some(json!(on)),
    );
    let list = || Some(json!([]));
    let takes = takes(&[
        ("project", "text", None, "The project it works in."),
        ("item", "text", None, "The card."),
        ("channel", "text", text(""), "Where it reports; nowhere if empty."),
        (
            "posts",
            "text",
            text("turn"),
            "Who says what its agent ends with: `turn`, its turn posts it in `channel`, as always; `card` or \
             `channel`, whatever asked for the round says it, on the card first or in the channel first, and \
             its turn posts it nowhere.",
        ),
        ("agent", "text", text(""), "Which agent; whoever the card's conversation was held with, if empty."),
        ("role", "text", text(""), "The role the card is worked by."),
        ("picks", "text", text("first"), "Which of the role's agents takes a card the first time."),
        (
            "after_restart",
            "text",
            text("again"),
            "What becomes of the turn at a restart: `again` or `leave`.",
        ),
        ("restarts", "int", int(3), "How often at most the daemon may be started again in the same work."),
        ("fetch", "flag", flag(false), "Ask the remote first when the card's place is made."),
        ("remote", "text", text("origin"), "The remote that is asked."),
        ("base", "text", text(""), "With `fetch`: the remote's branch new work is cut from."),
        ("key", "text", text(""), "The secret the remote is asked with."),
        ("worktree", "flag", flag(true), "Work in a git worktree of the card's own."),
        ("dir", "text", text(""), "A place the card already has: it is used, and none is made."),
        ("back", "flag", flag(false), "The card was worked before and comes again."),
        ("resumed", "flag", flag(false), "The card was taken out of its agent's hands before it was done."),
        ("note", "text", text(""), "What was said as it came, the answer, or why work could not be kept."),
        ("answer", "flag", flag(false), "What was said is the answer to what the agent asked."),
        ("unkept", "flag", flag(false), "It comes again because what was changed could not be committed."),
        ("place", "text", text(""), "The pool in which a place was taken for the card by its id."),
        ("asking", "text", text(""), "Which asking of the card this is."),
        (
            "refused_means",
            "text",
            text("note"),
            "Where its agent was refused something: `note` or `blocked`.",
        ),
        ("thread", "text", text("lane"), "What the card's conversation is called, before the card's id."),
        ("way", "text", text(""), "Which of several pieces of work on the card at once this is."),
        ("compared", "text", text(""), "The comparison it is started under, where it is one of several."),
        (
            "entry",
            "text",
            text(""),
            "What the piece of work it is is known by among those of the comparison.",
        ),
        ("hidden", "list", list(), "Folders of the project its agent is not shown."),
        (
            "ends",
            "list",
            Some(json!(["done=on", "ask=asks", "blocked=left"])),
            "The words its agent may end with, each as `word=what it comes to`.",
        ),
        ("finish", "list", list(), "How a card is finished here: each step its agent sees to first."),
        ("later", "list", list(), "With `finish`: what somebody else checks after its agent."),
        ("lasts", "text", text(""), "How long its agent's turn may take, as `45m`; no bound, if empty."),
        (
            "again_most",
            "int",
            int(1),
            "How often at most its agent is given it again for being nearly done, or for its time running out.",
        ),
        (
            "branch",
            "text",
            text(""),
            "What its branch is called as its place is made, a template of `${item}` and `${title}`; `lane/${item}`, if empty.",
        ),
    ]);
    let takes = crate::turn::agent_choices(takes);
    let takes = one_of(takes, "refused_means", &["note", "blocked"]);
    let takes = one_of(takes, "posts", &["turn", "card", "channel"]);
    let does = ["board.get", "place.make", "channel.post", "record.said", "text.put"];
    let meta = meta(
        NAME,
        VERSION,
        DESCRIPTION,
        takes,
        &does,
        &["board", "channels", "agents", "shell", "projects", "secrets:use", "blueprints", "records:read"],
    );
    Stands { meta, next }
}

/// The same under the version before whatever asks for a round could say
/// what its agent ends with itself (12): asked for under it, it is as now.
pub fn was() -> Stands {
    let mut was = behaviour();
    was.meta.version = "12".into();
    was
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    match worked(&mut steps) {
        Some(said) => ended(said),
        None => steps.answer(),
    }
}

fn worked(steps: &mut Steps) -> Option<Value> {
    let (item, project, channel) = (steps.text("item"), steps.text("project"), steps.text("channel"));
    let card = steps.must("card", "board.get", json!({ "id": item }))?;
    // A place of its own to work in, made now that its turn has come and
    // not before. The key the remote is asked with, where one was said,
    // is handed to what speaks to the remote and to nothing else.
    let mut place = json!({
        "item": item, "worktree": steps.about("worktree"), "dir": steps.text("dir"),
        "fetch": steps.about("fetch"), "remote": steps.text("remote"), "base": steps.text("base"),
    });
    // Called as the stage's row says, where it says other than always.
    if let Some(branch) =
        deciding::templated::branch(&steps.text("branch"), &item, &card.text_or("/title", ""))
    {
        place["branch"] = json!(branch);
    }
    let made = steps.step_with(
        "made",
        "place.make",
        place,
        json!({ "FACTORY_REMOTE_KEY": { "secret": steps.text("key") } }),
        Value::Null,
    )?;
    if made.failed {
        let message = format!(
            "{item} was not worked: {}. It stays in doing. Put that right and move the card to ready again",
            made.error_or("its place could not be made")
        );
        // The card is not worked in the project's own folder instead: the
        // run fails, as the text's `unplaced` fails it.
        steps.step("unplaced", "fail", json!({ "message": message }))?;
        return None;
    }
    let unasked = made.text_or("/unasked", "");
    if !channel.is_empty() && made.ok && !unasked.is_empty() {
        let body = format!(
            "{item}: {} could not be asked what it has ({unasked}); the card is begun from what is here",
            steps.text("remote")
        );
        steps.must("unasked", "channel.post", json!({ "channel": channel, "body": body }))?;
    }
    let since = json!({ "id": item, "since": ["card.worked", "card.asked"], "leaving": steps.text("note") });
    let discussed = steps.step("discussed", "record.said", since)?;
    let asks = steps.must("asks", "text.put", asked(steps, &card, &made, &discussed))?;
    // Where whatever asked for the round says what its agent ends with, its
    // turn posts it nowhere.
    let posted = match steps.text("posts").as_str() {
        "card" | "channel" => String::new(),
        _ => channel.clone(),
    };
    let with = json!({
        "project": project,
        "item": item,
        "channel": posted,
        "agent": steps.text("agent"),
        "role": steps.text("role"),
        "picks": steps.text("picks"),
        "after_restart": steps.text("after_restart"),
        "restarts": steps.about("restarts"),
        "asking": steps.text("asking"),
        "thread": steps.text("thread"),
        "way": steps.text("way"),
        "hidden": steps.about("hidden"),
        "dir": made.text_or("/dir", ""),
        "ends": steps.about("ends"),
        "refused_means": steps.text("refused_means"),
        "finish": steps.about("finish"),
        "later": steps.about("later"),
        "lasts": steps.text("lasts"),
        "again_most": steps.about("again_most"),
        "prompt": asks.at("/text"),
        "stays": "in doing",
    });
    let turn = json!({ "blueprint": crate::turn::NAME,
        "as": format!("turn-{item}"), "with": with });
    let work = steps.must("work", "call", turn)?;
    // The place that was taken for the card by its id is given back as
    // soon as the agent has finished.
    let place = steps.text("place");
    if !place.is_empty() {
        steps.must("given_back", "emit", json!({ "topic": "pool.released", "pool": place, "as": item }))?;
    }
    let refused = refused(&work);
    if work.at("/came").as_str() == Some("on") {
        let mut said = json!({
            "topic": "card.worked", "card": item, "project": project, "agent": work.at("/slot"),
        });
        // What its program was refused is said on the card as the turn
        // ends, with how freely it was started and what would let it,
        // so that it is seen before the next card is given the same way.
        if let Some(refused) = &refused {
            said["refused"] = json!(refused.tools);
            for (field, value) in [("permission", &refused.permission), ("change", &refused.change)] {
                if !value.is_empty() {
                    said[field] = json!(value);
                }
            }
        }
        steps.must("worked", "emit", said)?;
    }
    // Said on the card first by whatever asked for the round, it goes with
    // what its agent reports; else where the work is reported, as always.
    let on_card = steps.text("posts") == "card";
    let mut refused_said = String::new();
    if let Some(refused) = refused.filter(|_| !channel.is_empty() || on_card) {
        let started = match refused.permission.as_str() {
            "" => String::new(),
            permission => format!(", started as `{permission}`. {}", refused.change),
        };
        let body = format!(
            "{item}: {agent}'s program was refused {tools} as it worked on it{started}",
            agent = work.text_or("/slot", ""),
            tools = refused.tools,
        );
        match on_card {
            true => refused_said = body,
            false => {
                steps.must("refused", "channel.post", json!({ "channel": channel, "body": body }))?;
            }
        }
    }
    if work.holds("/there") && crate::stepped::number(work.at("/restarted")) > 0 {
        let said = json!({
            "topic": "card.went_on", "card": item, "project": project, "agent": work.at("/slot"),
            "times": work.at("/restarted"),
        });
        steps.must("went_on", "emit", said)?;
    }
    Some(json!({
        "came": work.text_or("/came", "nothing"),
        "says": work.text_or("/says", ""),
        "why": work.text_or("/why", ""),
        "asker": work.text_or("/asker", ""),
        "question": work.text_or("/question", ""),
        "left_as": work.text_or("/left_as", ""),
        // Handed on to what is done next: who worked it, that it was got as
        // far as giving the card's place back, and where it was worked.
        "by": work.text_or("/slot", ""),
        "available": work.at("/there"),
        "reply": work.text_or("/reply", ""),
        // What its agent ended with, for whatever says it for a person:
        // its own, which a turn after it in the round does not hand on.
        "report": match refused_said.is_empty() {
            true => work.text_or("/reply", ""),
            false => format!("{}\n\n{refused_said}", work.text_or("/reply", "")).trim().to_string(),
        },
        "unhidden": work.or("/unhidden", json!(false)),
        "dir": made.text_or("/dir", ""),
    }))
}

/// What its agent is asked, which is `prompts/lane-round.md`: why the card
/// is given to it and what was said; what was said on the card since it
/// last had it; the card, and how it was planned; where it is to work; and
/// where what it says is posted.
fn asked(steps: &Steps, card: &Did, made: &Did, discussed: &Did) -> Value {
    let (back, resumed, unkept, answer) =
        (steps.flag("back"), steps.flag("resumed"), steps.flag("unkept"), steps.flag("answer"));
    let (note, item, channel) = (steps.text("note"), steps.text("item"), steps.text("channel"));
    let posts = steps.text("posts");
    let said = !note.is_empty();
    let talk = discussed.or("/text", json!(""));
    let plan = card.at("/more/plan").clone();
    let dir = made.at("/dir").clone();
    let ends = steps.about("ends");
    let blocks = ends.as_array().is_some_and(|ends| ends.iter().any(|end| end == "blocked=left"));
    json!({ "parts": [
        {
            "from": "lane-round.md",
            "with": {
                "why": [
                    { "if": resumed && !said, "from": "lane-round/resumed.md" },
                    { "if": resumed && said, "from": "lane-round/resumed-said.md" },
                    { "if": !back && !resumed && said, "from": "lane-round/new-said.md" },
                    { "if": !back && !resumed && !said, "from": "lane-round/new.md" },
                    { "if": back && unkept, "from": "lane-round/unkept.md" },
                    { "if": back && !unkept && answer, "from": "lane-round/answered.md" },
                    {
                        "if": back && !unkept && !answer,
                        "say": [
                            { "if": said, "from": "lane-round/back-said.md" },
                            { "if": !said, "from": "lane-round/back.md" },
                        ],
                    },
                ],
                "note": [
                    note,
                    {
                        "if": talk,
                        "say": ["\n\n", { "from": "lane-round/discussed.md", "with": { "said": discussed.at("/text") } }],
                    },
                ],
                "item": item,
                "title": card.at("/title"),
                "body": card.at("/body"),
                "planned": [{ "if": plan, "from": "lane-round/planned.md" }],
                "plan": card.or("/more/plan", json!("")),
                "where": [
                    { "if": dir, "from": "lane-round/in-worktree.md", "with": { "dir": dir } },
                    { "if": made.text_or("/dir", "").is_empty(), "from": "lane-round/in-project.md" },
                ],
                "posted": [
                    {
                        "if": !channel.is_empty() && posts != "card",
                        "say": [" ", { "from": "lane-round/posted.md", "with": { "channel": channel, "item": item } }],
                    },
                    {
                        "if": posts == "card",
                        "say": [" ", { "from": "lane-round/on-card.md", "with": { "item": item } }],
                    },
                ],
            },
        },
        // What it may say where something it needed was refused it.
        { "if": blocks, "from": "lane-round/blocked.md" },
        "\n",
    ] })
}

/// What a turn whose program was refused something says of it: each
/// tool by its name, with how often where it was more than once; how
/// freely the program was started (`read`, `edit`, `full`); and what
/// would let it.
struct Refused {
    tools: String,
    permission: String,
    change: String,
}

fn refused(work: &Did) -> Option<Refused> {
    let said: Vec<String> =
        work.or("/refused", json!([])).as_array()?.iter().map(crate::stepped::shown).collect();
    if said.is_empty() {
        return None;
    }
    let mut counted: Vec<(String, usize)> = Vec::new();
    for tool in said {
        match counted.iter_mut().find(|(name, _)| *name == tool) {
            Some((_, times)) => *times += 1,
            None => counted.push((tool, 1)),
        }
    }
    let tools: Vec<String> = counted
        .iter()
        .map(|(tool, times)| match times {
            1 => tool.clone(),
            times => format!("{tool} {times} times"),
        })
        .collect();
    let permission = work.text_or("/permission", "");
    let change = match permission.as_str() {
        "full" => "Its program was let do anything unasked, so its permission is not what refused it: what its \
                   row of the fleet's `agents` says in `reads`, `changes`, `git` and `web` is what its wall lets \
                   it reach"
            .to_string(),
        "" => String::new(),
        _ => format!(
            "What its program may do unasked is its row of the fleet's `agents`, whose `permission` is \
             `{permission}`: its `commands` name those it may run unasked on `edit` (`npm test`), `full` has it \
             run any with nobody asked (setting either takes `shell`), and \
             `refused_means: blocked` on the stage's row leaves such a card for a person"
        ),
    };
    Some(Refused { tools: tools.join(", "), permission, change })
}
