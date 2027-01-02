//! The events the agents crate emits: what becomes of a slot, a turn, a
//! sign-in and a package.

use behaviour::{EventSpec, ValueType::*};

pub fn events() -> Vec<EventSpec> {
    let slot =
        |topic: &str, summary: &str| EventSpec::new(topic, summary).field("slot", String, "the agent's name");
    let membership = |topic: &str, summary: &str| {
        slot(topic, summary)
            .maybe("action", String, "a local join, promotion or departure")
            .maybe("channel", String, "the approved channel")
            .maybe("card", String, "the approved card")
            .maybe("root", String, "the project's root agent after the change")
            .maybe("revision", Int, "the team's revision after the change")
    };
    let turn = |topic: &str, summary: &str| slot(topic, summary).field("turn", String, "the turn");
    let signin = |topic: &str, summary: &str| {
        EventSpec::new(topic, summary).field("signin", String, "the sign-in's name")
    };
    let all = vec![
        membership("agent.slot.created", "An agent was brought into the fleet.")
            .field("adapter", String, "what runs it")
            .maybe("project", String, "the project it works in")
            .maybe("role", String, "the role it was brought up in")
            .maybe("wall", Bool, "whether its program works behind a wall")
            .maybe("program", String, "of an external agent, the program its invitation says it works with"),
        membership("agent.slot.updated", "An agent's slot was changed, or its program said which model it is.")
            .maybe("adapter", String, "what runs it")
            .maybe("project", String, "the project it works in")
            .maybe("role", String, "the role it is in")
            .maybe("wall", Bool, "whether its program works behind a wall")
            .maybe("changed", List, "which program settings changed, by name")
            .maybe("instance", String, "the instance that set the slot, where a blueprint did")
            .maybe("model", String, "the model its program says it runs on")
            .maybe("hears", List, "of an external agent, the kinds of line of its inbox it is now delivered; none is every kind")
            .maybe("program", String, "of an external agent, the program it works with, as a word the person gave or it said as it joined; empty for none known")
            .maybe("grace", Int, "of an external agent, how long it stays connected after its last stream closes, in milliseconds; null for the usual"),
        slot("agent.slot.stopped", "An agent was stopped taking work.")
            .maybe("project", String, "the project its agent is in, where it is in one")
            .maybe("adapter", String, "what ran it"),
        slot("agent.slot.removed", "An agent was taken away for good, by a person: its slot, its credential and its place in every channel. What it said and did stays.")
            .field("turns", Int, "how many pieces of work it was asked, which stay as they are")
            .field("channels", List, "the channels it was in, by name")
            .maybe("project", String, "the project it worked in, where it worked in one")
            .maybe("adapter", String, "what ran it"),
        slot(
            "agent.slot.invited",
            "An invitation was made for an agent this factory does not start to join by. The invitation is in no event.",
        )
        .field("expires", Int, "when the invitation stops working, in milliseconds since 1970")
        .maybe("project", String, "the project the agent is listed with, where it is with one"),
        slot("agent.slot.joined", "An agent this factory does not start handed its invitation over, and has its credential.")
            .maybe("project", String, "the project the agent is listed with, where it is with one"),
        slot("agent.slot.unjoined", "An agent this factory does not start gave its credential up, or it went with the key its invitation was made with: it is let in again by an invitation.")
            .maybe("project", String, "the project the agent is listed with, where it is with one"),
        slot(
            "agent.slot.connected",
            "An agent this factory does not start is connected: the first event stream under its own credential was \
             opened. Said once, however many it opens.",
        )
        .field("since", Int, "when it connected, in milliseconds since 1970")
        .maybe("project", String, "the project the agent is listed with, where it is with one"),
        slot(
            "agent.slot.closed",
            "The last event stream under the credential of an agent this factory does not start closed, and it is \
             said away unless one opens again within its grace. Kept nowhere; heard by whoever follows as it is said.",
        )
        .field("since", Int, "when it connected, in milliseconds since 1970")
        .field("closed", Int, "when its last stream closed, in milliseconds since 1970: when it left, if it is said away")
        .field("until", Int, "when its grace runs out, in milliseconds since 1970"),
        slot(
            "agent.slot.working",
            "An agent this factory does not start is working with no event stream open (card 1490): it asked \
             something under its own credential while it was away, or its last stream closed and its grace ran out \
             within `agent.active_for` of its last request. Said once, however many requests it makes; it is said \
             away once `agent.active_for` goes by with none.",
        )
        .field("since", Int, "when it began working, in milliseconds since 1970")
        .maybe("left", Int, "where it was connected until then, when its last stream closed, in milliseconds since 1970")
        .maybe("project", String, "the project the agent is listed with, where it is with one"),
        slot(
            "agent.slot.away",
            "An agent this factory does not start is away: the last event stream under its own credential closed and \
             none opened again within its grace, or it was working and `agent.active_for` went by with no request, \
             or the daemon stopped in order with one open or with it working.",
        )
        .field("since", Int, "when it connected, or began working, in milliseconds since 1970")
        .field("left", Int, "when it left, in milliseconds since 1970: when its last stream closed, or its last request where it was working")
        .maybe("project", String, "the project the agent is listed with, where it is with one")
        .maybe("worked", Bool, "true where it was working with no stream open, not connected")
        .maybe("stopping", Bool, "true where the daemon said it as it stopped, with the stream still open or it working"),
        EventSpec::new(
            "agent.active_for.set",
            "How long after its last request an agent this factory does not start reads as working, with no event \
             stream open, was said (`agent.active_for`, card 1490).",
        )
        .field("active_for", Int, "how long, in milliseconds; 0 for never, connected only by a stream"),
        slot(
            "agent.slot.leaving",
            "An agent is given no more work, and is stopped when it has finished what it has.",
        )
        .field("in_hand", Int, "how many turns it has yet to finish")
        .maybe("project", String, "the project its agent is in, where it is in one"),
        slot(
            "agent.named",
            "A name said in words was taken to be an agent's (card 1245): in a channel's message, a page's or a \
             document's reply or comment, or on a card. It says whether the agent was asked, with the turn it was \
             given, which is said in the same write, or that it was not, and why. A name of an agent whoever said it \
             is not shown is nobody's, and nothing is said of it. Heard by whoever may read the agents and open both \
             where it was said and the agent's own project; of a channel kept to its members, by its members alone.",
        )
        .field("by", String, "who said it, as an actor")
        .field("from", String, "where it was said: `channel`, `reply` (one that named nobody and asked the agent it replied to), `card`, `page`, `document`, `article` (a comment on words of an article read beside the page that links it, kept on that page) or `row` (a comment on a row of another table, which asks nobody)")
        .field("place", String, "what it was said on, as a resource's address (`record:shop/board/shop-3`)")
        .field("at", String, "the message or comment that said it: its id, or `<record>#<number>`")
        .maybe("article", String, "the address of the article whose words it was said on, as the page links it, where it was said on one")
        .field("said", Int, "the event that said it, by its number: what was said is read from there, and carried by nothing said of it")
        .maybe("said_in", String, "the project whose journal keeps that event, where it is not the factory's")
        .field("asked", Bool, "whether the agent was asked")
        .maybe("turn", String, "the turn it was given, where it was asked")
        .maybe("why", String, "why it was not asked, where it was not")
        .maybe("project", String, "the project of where it was said, where it is a project's")
        .maybe("workspace", String, "the workspace of where it was said, where it is a workspace's own")
        .maybe("agent_project", String, "the project of the agent named, where it is in one"),
        turn("agent.turn.queued", "A turn was put in an agent's queue.")
            .maybe("project", String, "the project its agent is in, where it is in one")
            .maybe("kind", String, "what kind of turn: a message, a task, a consultation")
            .maybe("asking", String, "what the asking is, in a word of the asker's own, where it says one (a council's seat is `<word>:<seat>`)")
            .maybe("thread", String, "the conversation it is part of, as `agent.turn.started` says it")
            .maybe("card", String, "the card it is a turn on, as `agent.turn.started` says it")
            .maybe("channel", String, "the channel it answers in")
            .maybe("reply_to", String, "the message it answers, where a message asked for it")
            .maybe("blueprint", String, "the blueprint whose step gave it, where one did")
            .maybe("about", String, "the first line of what its agent is told, cut to 120 letters: what it was asked"),
        turn(
            "agent.turn.handed",
            "A turn waiting for an agent that was stopped was given to another of its role, as stopping it said \
             (`hand_on`): it is now in that agent's queue.",
        )
        .field("from", String, "the agent that was stopped, whose turn it was")
        .field("kind", String, "what kind of turn it is")
        .maybe("reply_to", String, "what it answers: a message, or a comment as `<record>#<number>`, where something asked for it")
        .maybe("project", String, "the project its agents are in, where they are in one"),
        turn(
            "agent.turn.called_off",
            "Somebody called off a turn an agent had in hand, which ends where it is; the agent goes on to what waits.",
        )
        .field("by", String, "who called it off")
        .maybe("project", String, "the project its agent is in, where it is in one"),
        turn(
            "agent.turn.held",
            "A turn an agent had in hand was ended as its project's work was stopped, and waits to be begun again as that \
             goes on.",
        )
        .maybe("project", String, "the project its agent is in, where it is in one"),
        turn("agent.turn.started", "An agent began a turn.")
            .maybe("model", String, "the model selected for this turn")
            .maybe("project", String, "the project its agent is in, where it is in one")
            .field("kind", String, "what kind of turn: a message, a task, a consultation")
            .maybe("channel", String, "the channel it answers in")
            .maybe("reply_to", String, "the message it answers, where a message asked for it")
            .maybe("thread", String, "the conversation it is part of: for a card, `lane:<card>`, `plan:<card>` or `review:<card>:<seat>`")
            .maybe("card", String, "the card it is a turn on, by its conversation: one that works, plans or looks over the card, or answers what was said on it. Left out of a turn about no card")
            .maybe("permission", String, "how much its program is let do unasked, as its slot says: `read`, `edit` or `full`")
            // Said again of a turn a daemon was started and found in hand.
            .maybe("again", Int, "how many times a daemon has now been started and found it in hand")
            .maybe("taken_up", Bool, "of one found in hand: whether its program had gone on without the daemon and was taken up where it was, and not begun again")
            .maybe("external", Bool, "of a seat an external agent answered through the command line: nothing was started for it"),
        turn("agent.turn.finished", "An agent's turn ended.")
            .maybe("model", String, "the model reported or selected for this turn")
            .maybe("project", String, "the project its agent is in, where it is in one")
            .maybe("card", String, "the card it was a turn on, as `agent.turn.started` says it, so that what it cost is that card's")
            .field("kind", String, "what kind of turn it was")
            .maybe("channel", String, "the channel it answered in")
            .maybe("reply_to", String, "what it answered, as its beginning said it, where something asked for it")
            .field("ok", Bool, "whether it ended well")
            .maybe("error", String, "why it did not")
            .maybe("called_off", Bool, "that it did not because somebody called it off, which is not the agent failing at it")
            .field("duration_ms", Int, "how long it took")
            .maybe("cost_usd", Number, "what its program says it cost")
            .maybe("input_tokens", Int, "what it read")
            .maybe("output_tokens", Int, "what it wrote")
            .maybe("decision", String, "what it chose, where it was given a choice")
            .maybe("refused", List, "what its program said it was refused as it went, each by a word, where its package says how it tells")
            .maybe("helpers", List, "the helpers its program said it started, each with what it was given to do (`words`) and what it took (`tokens`, `cost_usd`) where its program said, where its package says how it tells"),
        slot(
            "agent.refused",
            "An agent was refused something, counted by where the refusal came from (`agents::refusals`): \
             also counted as the measurement `agent.refused`, by agent, program, project, source and kind.",
        )
        .field("program", String, "the package its program runs on (empty for an agent of none)")
        .field("source", String, "where it came from: `asked`, its program would have asked leave and nobody was there to give it; `scopes`, the daemon refused what its key asked; `person`, it asked a person for a change it may not make")
        .field("kind", String, "what kind of thing was refused: a tool, by the name its program gives it; a route of the API, by its method and pattern; or `record`, a change of one. Never what it was asked with")
        .field("count", Int, "how many times, in what this says")
        .maybe("project", String, "the project its agent is in, where it is in one")
        .maybe("turn", String, "the turn it was refused in, where that is known"),
        turn(
            "agent.turn.again",
            "The program could not read a file at startup or renew its sign-in, and its package asks for one retry. \
             Or its wall refused the start for something taken away just then: it never began, and is started again.",
        )
        .maybe("project", String, "the project its agent is in, where it is in one")
        .maybe("thread", String, "the conversation it is part of, as `agent.turn.started` says it")
        .maybe("card", String, "the card the conversation is about, where it is one of a card's")
        .maybe("renewal", Bool, "whether the program failed to renew its sign-in")
        .maybe("gone", Bool, "whether `file` was taken away as the program was being started, which so never began")
        .maybe("raced", Bool, "whether another program was changing something in a folder that is shown to it as its wall was made, so that the program never began")
        .field("file", String, "the file named by the package, its shared sign-in for a renewal failure, what was taken away, or that it was a folder shown to it")
        .field("after_ms", Int, "how long it waits before it is tried again")
        .field("error", String, "what the try that failed said"),
        turn("agent.output", "Something an agent's program printed as it worked.")
            .maybe("project", String, "the project its agent is in, where it is in one")
            .maybe("thread", String, "the conversation it is part of, as `agent.turn.started` says it")
            .maybe("channel", String, "the channel its turn answers in, whose people alone hear it")
            .field("text", String, "what it printed")
            .passing(),
        EventSpec::new("agent.working_after.set", "The time after which agents are asked to list their work changed.")
            .field("working_after", Int, "the duration in milliseconds"),
        slot("agent.planned", "The latest list for this work, empty when cleared.")
            .maybe("turn", String, "the turn, where one was queued")
            .maybe("card", String, "the card being worked")
            .maybe("stay", Int, "the move or assignment of an outside worker")
            .maybe("channel", String, "where the turn answers")
            .maybe("reply_to", String, "the question being answered")
            .field("source", String, "agent or package")
            .field("since", Int, "when the current line changed, in milliseconds since 1970")
            .maybe("project", String, "the project its agent is in, where it is in one")
            .maybe("thread", String, "the conversation it is part of, as `agent.turn.started` says it")
            .field("tasks", List, "each task in order: its `words`, and its `state`, `pending`, `doing` or `done`")
            .passing(),
        signin("agent.signin.added", "A sign-in was given to the factory to hold.")
            .field("kind", String, "`subscription` or `key`")
            .field("for", String, "the package whose program signs in with it")
            .field("at_once", Int, "how many turns may hold it at once"),
        signin("agent.signin.removed", "A sign-in was taken away."),
        signin("agent.signin.restored", "A sign-in that was set aside can be handed out again."),
        signin("agent.signin.held", "A sign-in was handed to an agent for a turn.")
            .field("kind", String, "`subscription` or `key`")
            .field("slot", String, "the agent's name")
            .field("turn", String, "the turn"),
        signin("agent.signin.released", "A sign-in was handed back at the end of a turn.")
            .field("slot", String, "the agent's name")
            .field("turn", String, "the turn"),
        signin("agent.signin.set_aside", "A sign-in that was refused is not handed out for a while.")
            .field("slot", String, "the agent whose turn it was refused in")
            .field("turn", String, "the turn")
            .field("until", Int, "when it may be handed out again, in milliseconds since 1970")
            .field("why", String, "what its program said"),
        turn("agent.signin.waiting", "A turn is waiting for a sign-in to be free.").field(
            "until",
            Int,
            "when one is next expected, in milliseconds since 1970",
        ),
        EventSpec::new("package.added", "A package was installed.")
            .field("package", String, "the package's name")
            .maybe("program", String, "the program it runs")
            .field("actions", List, "the actions it brings")
            .maybe("blueprints", List, "the blueprints it brings, written as JavaScript")
            .maybe("version", String, "its version, as its manifest says it")
            .field("from", String, "where it came from: program, folder, file, archive or text")
            .field("sha256", String, "its SHA-256: its archive's, or its files' hashed as one")
            .maybe(
                "together",
                List,
                "every package installed in the same step, itself among them, where it was installed with others: \
                 all of them were put in place, or none",
            )
            .maybe(
                "finished",
                Bool,
                "the step was cut off part-way after it was decided, and was finished as the daemon started",
            ),
        EventSpec::new(
            "package.retired",
            "A package's manifest still says texts in the language of 0.1.0's blueprints, which are no longer \
             run: they are passed over, and its blueprints in JavaScript and its actions are what it brings. \
             Said once, as the daemon starts with it or as it is installed.",
        )
        .field("package", String, "the package's name")
        .field("retired", List, "what is passed over: each text by its name, and each file they linked"),
        EventSpec::new("package.changed","An extension setting changed.")
            .field("package",String,"the extension")
            .field("setting",String,"what changed")
            .field("on",Bool,"whether it was switched on")
            .maybe("project",String,"where it changed"),
        EventSpec::new("package.removed", "A package was taken away.").field(
            "package",
            String,
            "the package's name",
        ),
        EventSpec::new("package.broken", "A package that is installed could not be read.").field(
            "problem",
            String,
            "what is wrong with it",
        ).field("package",String,"the package folder, or installation for a batch"),
        // Said by `places`, whose actions are registered with the agents'.
        EventSpec::new(
            "place.unlinked",
            "A link was where git keeps a file of its own, in the repository of a piece of work, and was taken away \
             before git was asked to write there: git makes none, so a program that worked there had left it.",
        )
        .field("card", String, "the piece of work git was being asked for, a card's id where it is a card")
        .maybe("project", String, "its project")
        .field("at", String, "where each was, from the top of the project")
        .field("count", Int, "how many"),
    ];
    // Who may be told of each: whoever may see the agents, what they run on
    // and what they sign in with (never the sign-in itself, which no event
    // carries). What was found in a card's repository is the board's.
    behaviour::events::heard(
        all,
        &[("agent", "agents:read"), ("package", "agents:read"), ("place", "board:read")],
    )
}
