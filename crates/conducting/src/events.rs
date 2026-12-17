//! What the conductors say.

use behaviour::EventSpec;
use behaviour::ValueType::*;

/// Said in the write that has a conductor look after a process.
pub const ADOPTED: &str = "process.adopted";
/// Said in the write that decides a failure told.
pub const TOLD: &str = "process.told";
/// Said in the write that keeps a failure's word as owed: it is to be told, and could not be said in its channel.
pub const UNSAID: &str = "process.unsaid";
/// Said by a conductor that has done a page of what it owes while more is owed: it hears it, and takes the next page.
pub const OWING: &str = "process.owing";
/// Said in the write that decides a failure is let be: it never stood, or a newer one stands in its place.
pub const LET_BE: &str = "process.let_be";
/// Said in the write in which a conductor takes over a failure nothing live looked after.
pub const TAKEN_OVER: &str = "process.taken_over";
/// Said once a project's night deleted its captured exports past their days (card 1120, O6).
pub const CAPTURED_TRIMMED: &str = "otlp.captured.trimmed";
/// Said as somebody takes what a conductor's message offers (`offered`).
pub const OFFER_TAKEN: &str = "message.offer.taken";

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(ADOPTED, "A conductor took up a process that nothing live looked after.")
            .field("process", String, "the process, by its instance's id")
            .field("conductor", String, "the conductor that looks after it now, by its instance's id")
            .maybe("project", String, "the process's project; none for what is nobody's"),
        EventSpec::new(TOLD, "A conductor decided that a process it looks after, which had stood and then failed, is told.")
            .field("process", String, "the process, by its instance's id")
            .field("conductor", String, "the conductor that decided it")
            .maybe("project", String, "the process's project; none for what is nobody's"),
        EventSpec::new(UNSAID, "A conductor could not say in its project's channel that a process it looks after, which had stood, failed: the word is kept as owed, and said once it can be, and the failure is not told until then.")
            .field("process", String, "the process, by its instance's id")
            .field("conductor", String, "the conductor that keeps it owed")
            .field("why", String, "why it could not be said, and what would let it be")
            .maybe("project", String, "the process's project; none for what is nobody's"),
        EventSpec::new(OWING, "A conductor did a page of the failures it owes, and more are owed: it takes the next page up in a run of its own, so that no run of it goes past its ceiling of decisions.")
            .field("conductor", String, "the conductor, by its instance's id")
            .maybe("project", String, "its project; none for the factory's"),
        EventSpec::new(LET_BE, "A conductor decided that a process it looks after that failed is let be: it never stood, or a newer one stands in its place.")
            .field("process", String, "the process, by its instance's id")
            .field("conductor", String, "the conductor that decided it")
            .maybe("project", String, "the process's project; none for what is nobody's"),
        EventSpec::new(TAKEN_OVER, "A conductor took over a failure that nothing live looked after, as it decided it.")
            .field("process", String, "the process, by its instance's id")
            .field("conductor", String, "the conductor that looks after it now")
            .maybe("was", String, "the conductor that looked after it before, no longer live; none where nothing did")
            .maybe("project", String, "the process's project; none for what is nobody's"),
        EventSpec::new(runs::archive::PACKED, "A part of a project's archive of runs was written and named: the steps and the event's data of the runs in it are read from it from now.")
            .field("project", String, "the project, by its id; `@` for the runs of no project")
            .field("day", String, "the day its runs ended")
            .field("part", String, "the part, as its file is named without `.gz`")
            .field("runs", Number, "the runs packed")
            .field("steps", Number, "their steps")
            .field("before", Number, "the bytes of what was packed, as lines")
            .field("after", Number, "the bytes of the part"),
        EventSpec::new(crate::kept::KEPT, "A night of a project's process that keeps its runs packed what was due, or as much as its minutes let it: what it packed in all.")
            .field("project", String, "the project, by its id; `@` for the runs of no project")
            .field("days", Number, "for how many days its runs are kept whole")
            .field("cut", Number, "the moment, in milliseconds since 1970, before which a run that ended was due: the start of a day of its zone")
            .field("parts", Number, "the parts written")
            .field("runs", Number, "the runs packed")
            .field("steps", Number, "their steps")
            .field("before", Number, "the bytes of what was packed, as lines")
            .field("after", Number, "the bytes of the parts")
            .field("swept", Number, "files no row named, removed first")
            .field("longest_write_ms", Number, "the longest a write that named a part took, in milliseconds")
            .maybe("stopped", String, "why it stopped before it had packed everything due, where it did"),
        EventSpec::new(runs::archive::UNREAD, "A part of a project's archive of runs that a row names could not be read: said once a day at most for each.")
            .field("project", String, "the project, by its id; `@` for the runs of no project")
            .field("part", String, "the part's file")
            .maybe("run", String, "the run that was asked for, where one was")
            .field("reason", String, "why, and what follows"),
        EventSpec::new(runs::archive::deleted::DELETED, "A batch of a project's packed runs was deleted after the days it keeps them, into the Trash: their rows are gone, and each is kept whole in the batch's deletions file until the Trash is emptied.")
            .field("project", String, "the project, by its id; `@` for the runs of no project")
            .field("night", String, "the night it was deleted on, which the Trash lists it by")
            .field("batch", Number, "the batch, counted in the night")
            .field("runs", Number, "the runs deleted")
            .field("parts", Number, "the parts written again without them, or removed")
            .field("bytes", Number, "the bytes of the deletions file"),
        EventSpec::new(runs::archive::deleted::GIVEN_BACK, "Runs deleted on a night were given back from the Trash: each is a run again, its steps in a new part of its project's archive, with its logs.")
            .field("project", String, "the project, by its id; `@` for the runs of no project")
            .field("night", String, "the night they were deleted on")
            .field("runs", Number, "the runs given back")
            .field("left", Number, "those left in the Trash, which the spans said now would delete again"),
        EventSpec::new(runs::archive::deleted::ERASED, "Runs deleted on a night were let go for good, as the Trash was emptied or its owner said.")
            .field("project", String, "the project, by its id; `@` for the runs of no project")
            .field("night", String, "the night they were deleted on")
            .field("runs", Number, "the runs let go"),
        EventSpec::new(CAPTURED_TRIMMED, "A project's night deleted its captured exports past the days its telemetry keeps them, a day's file at a time: how many and their bytes, never what they held.")
            .field("project", String, "the project, by its id")
            .field("days", Number, "for how many days its captures are kept")
            .field("files", Number, "the day's files deleted")
            .field("bytes", Number, "their bytes, compressed as kept"),
        EventSpec::new(OFFER_TAKEN, "Somebody took what a conductor's message offers: what it began, or found begun by them already.")
            .field("message", String, "the conductor's message")
            .field("channel", String, "the channel it was said in")
            .field("key", String, "which of its offers")
            .field("blueprint", String, "the blueprint it begins")
            .field("process", String, "the process it began, or found")
            .field("found", Bool, "whether it was begun by them already, and nothing more was")
            .field("by", String, "who took it, as an actor"),
    ];
    behaviour::events::heard(
        all,
        &[
            ("process", "blueprints:read"),
            ("runs", "blueprints:read"),
            ("message", "channels:read"),
            // Told to whoever may read the project's records, as its captures are.
            (CAPTURED_TRIMMED, "records:read"),
        ],
    )
}
