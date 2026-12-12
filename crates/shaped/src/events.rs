//! The events said of a factory's own parts: its workspace given, offered
//! and turned down, parts written again from what ships as it starts, a
//! changed part waiting on somebody's word and how it was settled, and a
//! part that could not be read. Each is the factory's, said with what is
//! kept of the parts in one write, for whoever may manage the factory; and
//! its own stylesheet and start screen changed, for everybody whose client
//! wears or shows them.

use behaviour::EventSpec;
use behaviour::ValueType::*;

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "part.given",
            "The factory was given its workspace: the application project, holding the parts it runs as files, \
             and the internal project.",
        )
        .field("workspace", String, "the workspace, by its id")
        .field("application", String, "the application project")
        .field("internal", String, "the internal project")
        .field("parts", Int, "how many parts were written")
        .field("by", String, "whom it was given for, as an actor"),
        EventSpec::new("part.offered", "A factory from before was offered its workspace, once.")
            .field("to", String, "whom, as an actor"),
        EventSpec::new("part.declined", "The workspace offered was turned down; it is offered no more.")
            .field("by", String, "who said so, as an actor"),
        EventSpec::new(
            "part.updated",
            "Parts the factory had not changed were written again as this program ships them, as it started.",
        )
        .field("paths", List, "each, by where it is in the application project")
        .field("count", Int, "how many"),
        EventSpec::new(
            "part.waiting",
            "A part the factory changed ships changed too: it is left as it is, and waits on somebody's word.",
        )
        .field("path", String, "where it is in the application project")
        .maybe("card", String, "the card that says so")
        .field("conflicts", Int, "how many places both changed differently"),
        EventSpec::new("part.settled", "Somebody said what becomes of a changed part whose new version waited.")
            .field("path", String, "where it is in the application project")
            .field(
                "how",
                String,
                "`take` (the two put together), `keep` (theirs), `leave` (theirs, offered no more) or `hand` (to an \
                 agent)",
            )
            .field("conflicts", Int, "how many places both changed differently that the file marks")
            .field("by", String, "who, as an actor"),
        EventSpec::new(
            "part.refused",
            "A part the factory changed could not be used as it is; what ran before runs still.",
        )
        .field("path", String, "where it is in the application project")
        .field("why", String, "why, in a sentence"),
        EventSpec::new(
            "part.vouched",
            "Somebody vouched for what an agent template of the factory's own says (card 870): agents are made \
             from it as it says from now on.",
        )
        .field("path", String, "where it is in the application project")
        .field("by", String, "who, as an actor"),
        EventSpec::new(
            "part.style",
            "The factory's own stylesheet (`styles/custom.css` of the application project) was saved, made or \
             taken away, or switched on or off for everybody: heard by whoever reads the client's themes, whose \
             pages take it up.",
        )
        .field("path", String, "where it is in the application project")
        .maybe("project", String, "the application project, where there is one")
        .field("there", Bool, "whether there is such a file")
        .field("on", Bool, "whether it is switched on")
        .maybe("version", String, "a hash of its text, where there is one")
        .maybe("by", String, "who switched it, as an actor"),
        EventSpec::new(
            "part.start",
            "The start screen (`start/screen.toml` of the application project), what a window shows where no tab \
             is open, was saved, made or taken away: heard by whoever reads the client's themes, whose windows \
             show it at once.",
        )
        .field("path", String, "where it is in the application project")
        .maybe("project", String, "the application project, where there is one")
        .field("standing", String, "`shipped`, `own`, or `refused` where it cannot be read and is shown as it ships")
        .maybe("why", String, "why it is not shown, a sentence, where it is not")
        .field("version", String, "what its file is known by, a hash of its text"),
        EventSpec::new(
            "part.tools",
            "The tabs every channel's Tools panel comes with (`channels/tools.toml` of the application project) were \
             saved, made or taken away: heard by whoever reads the client's themes, whose windows take them up at once.",
        )
        .field("path", String, "where it is in the application project")
        .maybe("project", String, "the application project, where there is one")
        .field("standing", String, "`shipped`, `own`, or `refused` where it cannot be read and the tabs are as they ship")
        .maybe("why", String, "why it is not used, a sentence, where it is not")
        .field("version", String, "what its file is known by, a hash of its text"),
    ];
    behaviour::events::heard(
        all,
        &[
            ("part.given", "admin"),
            ("part.offered", "admin"),
            ("part.declined", "admin"),
            ("part.updated", "admin"),
            ("part.waiting", "admin"),
            ("part.settled", "admin"),
            ("part.refused", "admin"),
            ("part.vouched", "agents:read"),
            ("part.style", people::themes::READ),
            ("part.start", people::themes::READ),
            ("part.tools", people::themes::READ),
        ],
    )
}
