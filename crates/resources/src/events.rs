//! What is said of a workspace's tree (`crate::tree`): that it was changed, said in the write that keeps it, and heard
//! by whoever may read projects. It carries no tree: what it names may be kept from some who hear it, who read it again
//! as they may see it. And of the resource types (`crate::types`): one saved or taken away, said in the write that
//! keeps it, and a type's file that does not read, said once; each heard by whoever may read projects. And what a page
//! measured of its own frames, a minute at a time (`crate::frames`), heard so too.

use behaviour::EventSpec;
use behaviour::ValueType::*;

/// Said in the write that changes a workspace's tree.
pub const ARRANGED: &str = "workspace.arranged";
/// Said in the write that keeps a type.
pub const TYPE_SAVED: &str = "type.saved";
/// Said in the write that takes a type away.
pub const TYPE_REMOVED: &str = "type.removed";
/// Said once of a type's file that does not read, by what it says.
pub const TYPE_REFUSED: &str = "type.refused";
/// Said of a minute a page measured its own frames, with the frame meter on (`crate::frames`).
/// Not under `client.`, which only the program says: a pipeline hears only what may be said from outside.
pub const FRAMES: &str = "frames.measured";
/// Said once a project's captured exports were read again (`crate::captured`): what it read, never what any held.
pub const CAPTURED_READ: &str = "otlp.captured.read";

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            ARRANGED,
            "How a workspace's projects, pages, channels, folders and links are arranged in the side panel \
             was changed: a folder made or renamed, something moved, a link put in or taken out.",
        )
        .field("workspace", String, "the workspace")
        .field("nth", Int, "how many times its tree has been written, this time among them")
        .field("by", String, "who changed it, as an actor"),
        EventSpec::new(TYPE_SAVED, "A resource type was saved: made, or a new version of it kept.")
            .field("name", String, "the type")
            .field("version", Int, "the version kept")
            .field("by", String, "who saved it, as an actor"),
        EventSpec::new(
            TYPE_REMOVED,
            "A resource type was taken away. Its tables stay, owned by it, and are taken up again by Update where a \
             type of the name is saved again.",
        )
        .field("name", String, "the type")
        .field("by", String, "who took it away, as an actor"),
        EventSpec::new(
            TYPE_REFUSED,
            "A type's file in the application project does not read, or is not what the kept type may become: it is \
             left, and the kept type stands. Said once of what the file says.",
        )
        .field("name", String, "the type the file is called after")
        .field("path", String, "the file, from the top of the application project")
        .field("why", String, "what is wrong, beginning with the line it is on"),
        EventSpec::new(
            FRAMES,
            "A page with the client's frame meter on said what it measured of its own frames for the minute just \
             gone: how far apart they came while the pointer moved over a table and while nothing happened, and its \
             longest drawing with what set it off. Kept as a row of Client frames where the person keeps it so.",
        )
        .field("date", String, "the day it was said")
        .field("at", String, "when it was said, to the millisecond")
        .field("engine", String, "the engine the page ran in, as it says itself")
        .field("window", String, "`desktop` for the desktop window, `tab` for a browser's")
        .maybe("pointer_frames", Number, "how many frames were drawn while the pointer moved over a table")
        .maybe("pointer_middle", Number, "the middle gap between them, in ms")
        .maybe("pointer_p95", Number, "the gap 95 in a hundred came within, in ms")
        .maybe("pointer_slowest", Number, "the slowest gap, in ms")
        .maybe("rest_frames", Number, "how many frames were drawn while nothing happened")
        .maybe("rest_middle", Number, "the middle gap between them, in ms")
        .maybe("rest_p95", Number, "the gap 95 in a hundred came within, in ms")
        .maybe("rest_slowest", Number, "the slowest gap, in ms")
        .maybe("other_frames", Number, "how many frames were drawn otherwise")
        .maybe("renders", Number, "how many times the page drew itself again")
        .maybe("render_longest", Number, "the longest of those, in ms")
        .maybe("renders_over_16", Number, "how many took longer than a frame")
        .maybe("cause", String, "what set the longest off: an event's topic, or what was pressed")
        .field("by", String, "who had the page, as an actor"),
        EventSpec::new(
            CAPTURED_READ,
            "A window of a project's captured exports was read again: each request made into items again by the \
             project's setting as it is now, and said again on its signal's topic for its pipelines to make rows of \
             by their contracts as they are now. Says how much, never what.",
        )
        .field("project", String, "the project")
        .field("from", Int, "the window's start, in milliseconds")
        .field("to", Int, "the window's end, in milliseconds, not in it")
        .field("requests", Int, "the requests read")
        .field("events", Int, "the events said of them, a round of each pipeline that hears them each")
        .field("items", Int, "the items those carried")
        .field("unread", Int, "the requests that could not be read again, passed over")
        .maybe("why", String, "why it stopped before the window's end, where it did")
        .field("by", String, "who asked, as an actor"),
    ];
    behaviour::events::heard(
        all,
        &[
            (ARRANGED, "projects:read"),
            (TYPE_SAVED, "projects:read"),
            (TYPE_REMOVED, "projects:read"),
            (TYPE_REFUSED, "projects:read"),
            (FRAMES, "projects:read"),
            // Read again by whoever may write the project's records, and told to whoever may read them.
            (CAPTURED_READ, "records:read"),
        ],
    )
}
