//! The events the node itself emits: its own starting and stopping, and
//! who is let in from outside. What is said of its data folder (a copy,
//! an arrival, a move, a repack), and that a step asked for it to be
//! started again, is `folders`'; that the client it serves was replaced,
//! the names it answers to, and that it drains, `served`'s.

use behaviour::events::ANYONE;
use behaviour::{EventSpec, ValueType::*};

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "system.started",
            "The daemon started, and took up what it was doing: it answered what was read from before, and what \
             changes anything from here.",
        )
            .field("address", String, "where it answers")
            .field("version", String, "its version")
            .field("resumed", Int, "how many instances it took up again")
            .maybe("note", String, "why it was started, when it was said")
            .maybe("profile", String, "the profile this factory is")
            .field("runs_from", String, "`installed`, or `checkout` for one run from where it was built")
            .maybe(
                "phases",
                Object,
                "where its start's time went: `answered_ms`, `taken_up_ms`, each phase in order (`phase`, `ms`, \
                 whether it was before it `answering`) and a sentence that `says` so; nothing from a program before \
                 a start said it",
            ),
        EventSpec::new(
            "card.routed",
            "A card is sent to another stage than its router sent it: by somebody (`board route`), or because the \
             routing rule of the stage that sent it changed and was asked again (its row's `reroute`). One riding a \
             train whose gates are running is kept by the train, and goes there once it lands.",
        )
        .field("card", String, "the card")
        .field("project", String, "its project")
        .field("train", String, "the train it rides or waits in, `train-<column>`; empty where it is in none")
        .field("to", String, "the column of the stage it goes to")
        .field("stage", String, "that stage, by its title")
        .maybe("why", String, "why, as whoever routed it said; `rule changed` where its stage's routing rule did")
        .maybe(
            "rule",
            String,
            "the column of the stage whose routing rule changed, where that is why: its rule is asked again once \
             the train lands, in place of the train's own",
        )
        .maybe(
            studio::fieldsaid::KEY,
            Object,
            "where an agent sends the card back, which its row keeps in the same write: what the card holds of each \
             field its board says is `said` with it, by the field's name",
        ),
        EventSpec::new(
            "card.branched",
            "A card's own branch was made in its project's repository. Said once, as the repository says its branches \
             moved, by whatever made it.",
        )
        .field("card", String, "the card")
        .field("project", String, "its project")
        .field("branch", String, "the branch, as `lane/shop-4`"),
        coded(
            "card.committed",
            "A commit was made on a card's own branch: one event for each, the oldest first, said once as the branch \
             moved. Work replayed onto something newer is not said again.",
        )
        .maybe("more", Int, "how many more were made before it in the same move, which are not said one by one"),
        coded(
            "card.landed",
            "The project's own branch, the one its folder is on, came to have commits whose words name a card: one \
             event for a card each time the branch moves, of the newest of them.",
        )
        .maybe("count", String, "how many commits name it, in words, where more than one does")
        .maybe("commits", List, "each of them, the newest first, twenty at most, where more than one does"),
        EventSpec::new(
            "train.cancel",
            "Somebody cancelled a stage's train while its gates ran (`board train cancel`): the gates are cut off, \
             and the train sends its cards back to gathering, telling each (`train.back`).",
        )
        .field("project", String, "its project")
        .field("train", String, "the train, `train-<column>`")
        .field("stage", String, "its stage, by its title")
        .field("by", String, "who cancelled it, as an actor")
        .field("gates", String, "the instance of the gates it cuts off: a cancel is said once for them")
        .maybe("why", String, "why, as they said"),
        EventSpec::new("system.stopping", "The daemon was asked to stop.")
            .maybe(
                "at",
                String,
                "the step it is to stop at as that step begins, where it was asked to stop at one",
            )
            .maybe("of", String, "the blueprint that step is a step of, where one was named")
            .maybe("drained", Bool, "where it drained first: whether everything in hand had ended")
            .maybe("cut", List, "where it drained first: what was still in hand at the bound, with what becomes of each"),
        EventSpec::new(
            "system.across",
            "What every page says across its top changed: whoever manages the factory said it may stop, or what it is to say.",
        )
        .maybe("across", Object, "what it says now: its `kind`, its `words` and what they are made of; nothing where it says nothing")
        .field("quiet", Bool, "whether it was told it may stop"),
        EventSpec::new("system.stopped", "The daemon stopped."),
        EventSpec::new(
            "system.experiment",
            "Something of the program's that is not yet whole was turned on or off for this factory, in Settings, \
             Experiments.",
        )
        .field("name", String, "the experiment")
        .field("on", Bool, "whether it is on now")
        .field("by", String, "who turned it, as an actor")
        .field("by_name", String, "who turned it, by name"),
        EventSpec::new(
            "caller.set",
            "A caller was described, or described again: a service outside that signs what it sends.",
        )
        .field("name", String, "the caller's name, which its address ends in")
        .field("topic", String, "the topic its calls are said as")
        .field("by_name", String, "who described it"),
        EventSpec::new(
            "otlp.set",
            "A project's setting for the OpenTelemetry it receives was set (`PUT /api/otlp/{project}`): the bytes a \
             minute each signal may write and may send, the events a minute it may say, the least severity a log \
             is kept at, what is redacted of what they send (the patterns on, the keys kept and those hashed), and \
             whether what is received is captured, for how many days and how many bytes a day.",
        )
        .field("project", String, "the project")
        .field("setting", Object, "the setting now: `written_per_minute`, `received_per_minute`, `events_per_minute`, `level`, `redaction` and `capture`")
        .field("was", Object, "the setting before, in the same form")
        .field("by", String, "who set it, as an actor"),
        EventSpec::new("caller.removed", "A caller was taken away, and its address answers nobody.")
            .field("name", String, "the caller's name")
            .field("topic", String, "the topic its calls were said as")
            .field("by_name", String, "who took it away"),
        EventSpec::new(
            "project.branch.moved",
            "A branch of a project's repository moved, was made or was taken away, as its repository says: said \
             only for a project something asked to have its branches followed (`branches.follow`), and a move \
             made while the daemon was away is said once it is back.",
        )
        .field("project", String, "the project")
        .field("branch", String, "the branch, by its short name (`main`, `lane/shop-4`)")
        .field("from", String, "the commit it was at; empty where it was made")
        .field("to", String, "the commit it is at now; empty where it was taken away"),
        EventSpec::new(
            "project.git.changed",
            "Something of a project's repository may have changed: a commit, a branch made, moved or switched to, \
             a file staged, a fetch. Said as the system says its files changed.",
        )
        .field("project", String, "the project")
        .passing(),
    ];
    // Who may be told of each. That the daemon started or stopped is for
    // anyone who is signed in: every page goes by it.
    behaviour::events::heard(
        all,
        &[
            ("system.started", ANYONE),
            ("system.stopping", ANYONE),
            ("system.across", ANYONE),
            ("system.stopped", ANYONE),
            ("system.experiment", ANYONE),
            // Who is let in from outside is the owner's to say and to see.
            ("caller", "admin"),
            // A project's setting is read by whoever may read the project (`GET /api/otlp/{project}`).
            ("otlp.set", "projects:read"),
            ("project.git", "projects:read"),
            ("project.branch.moved", "projects:read"),
            ("card.routed", "board:read"),
            ("card.branched", "board:read"),
            ("card.committed", "board:read"),
            ("card.landed", "board:read"),
            ("train.cancel", "board:read"),
        ],
    )
}

/// An event that says a commit of a card.
fn coded(topic: &'static str, says: &'static str) -> EventSpec {
    EventSpec::new(topic, says)
        .field("card", String, "the card")
        .field("project", String, "its project")
        .field("branch", String, "the branch it is on")
        .field("commit", String, "the commit, whole")
        .field("short", String, "its first seven letters")
        .field("subject", String, "its first line")
        .field("by", String, "who made it, as git says: whoever commits writes that")
        .field("at", Int, "when it was made, as git says, in milliseconds")
}
