//! The events the studio emits: what happens to a project, its files, its
//! channels, its board and whatever else it keeps.

use behaviour::{EventSpec, ValueType::*};

/// That a record's model's keeper made it, or took it away, and holds it (a project's part's row, card 905): no
/// history tells it.
pub const HELD: &str = "held";
const HELD_IS: &str = "that the keeper of its model made or took away a row it holds, which no history tells";
const BATCH_IS: &str = "how many rows of its table were done to together with it, in the one write, as somebody chose them (card 1091)";

pub fn events() -> Vec<EventSpec> {
    let carried = "what the record holds of each field its table says is `said` with it, by the field's name: a text \
                   longer than a kilobyte cut there, and anything else that long left out; left out where its \
                   table carries none";
    let card = |topic: &str, summary: &str| {
        EventSpec::new(topic, summary)
            .field("id", String, "the card")
            .field("project", String, "the project whose board it is on")
            .maybe(crate::fieldsaid::KEY, Object, carried)
            // A row of the table `board`, read again by its id where a view of it is live (card 947, L1).
            .of_row()
    };
    let record = |topic: &str, summary: &str| {
        EventSpec::new(topic, summary)
            .field("id", String, "the record")
            .field("project", String, "the project it is kept for")
            .field("collection", String, "the collection it is a record of")
            .maybe("place", Object, "of a page, its place (`project` or `workspace`), by which it is told (decision 0012)")
            .maybe("through", String, "the blueprint that did it, when one did")
            .maybe(
                kernel::worded::CREDIT,
                String,
                "what the blueprint that did it did it for, as the factory's own doing (a pipeline's name, else                  the blueprint's of a table people do not write): the row's history says the factory's bot did it                  for that, and its stamps say `system:<this>`; left out where it is whoever's it is said to be",
            )
            .maybe(crate::fieldsaid::KEY, Object, carried)
            .of_row()
    };
    let automation = |topic: &str, summary: &str| {
        EventSpec::new(topic, summary)
            .field("automation", String, "the automation, by its row's id")
            .field("project", String, "the project")
            .field("collection", String, "the table")
            .field("record", String, "the row")
    };
    let doing = "which of the things done under the name of the blueprint's step that did it this was \
                 (its action, at which try, for which of a list), which the step looks for where it is done again \
                 after the daemon stopped in the middle of it; left out where no step did it";
    let wrote = "the agent whose work the blueprint that did it did it from, as an actor (`agent:<name>`), where the \
                 blueprint was told that";
    let through = "the blueprint that did it, when one did";
    let seen = "the commit of the card's branch that whoever did it had looked at, by its whole id, where they named \
                one: the branch was at it then, and what follows a pass merges that commit and nothing after it";
    let earlier = "the fields of words whose earlier text was kept with the change, by name: what each held before \
                   is read at the number of this event (`GET /api/records/<id>/earlier/<seq>`)";
    let chain =
        "the automations whose doing the change was, the first set off first, where one set the field";
    const WAS: &str = "what each changed field held before, by its name, of those whose value before and after is \
                       short (a choice, a number, a day, a person, a record named, a line of text of 80 characters \
                       or fewer, a list of 512 bytes or fewer; never a document or a record's `body`) and that an \
                       event may carry (not `quiet`, and saying nothing of what giving it a value takes); left out \
                       where none is";
    const NOW: &str = "what each field `was` says held before holds now, by its name";
    let all = vec![
        EventSpec::new(
            "collection.exported",
            "A library was written out as pages. It is said when something was written, not when what was there was already so.",
        )
        .field("project", String, "the project")
        .field("name", String, "the library")
        .field("to", String, "the folder it was written to, from the top of the project")
        .field("pages", Int, "how many pages")
        .field("files", Int, "how many other files")
        .field("left_out", Int, "how many links and pictures were written as their words"),
        EventSpec::new("workspace.created", "A workspace was made: a name for the projects that belong together.")
            .field("workspace", String, "the workspace's id")
            .field("name", String, "what it is called"),
        EventSpec::new("workspace.renamed", "A workspace is called something else. Its id is what it was.")
            .field("workspace", String, "the workspace's id")
            .field("name", String, "what it is called now")
            .field("was", String, "what it was called"),
        EventSpec::new(
            "workspace.removed",
            "A workspace was taken away. What was in it is in another, and is otherwise as it was.",
        )
        .field("workspace", String, "the workspace's id")
        .field("name", String, "what it was called")
        .field("projects", List, "the projects that were in it")
        .field("channels", List, "the channels that were its own")
        .maybe("to", String, "the workspace what was in it is in now, where it was said where that goes"),
        EventSpec::new(
            "project.placed",
            "A project was put in a workspace: as it was made, out of another, or out of none by a factory \
             that an earlier program made. It is always in one. Kept with its place, in the factory's own \
             journal, and heard as the project's.",
        )
        .field("project", String, "the project")
        .maybe("workspace", String, "the workspace it is in now")
        .maybe("was", String, "the workspace it was in, where it was in one"),
        EventSpec::new(
            "channel.placed",
            "What a channel belongs to was said: a project or a workspace, and never both. Said as one that \
             is no project's is made, as it is said to be another's, and as what it was of is taken away.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "what it is called")
        .maybe("project", String, "the project it belongs to now")
        .maybe("workspace", String, "the workspace it belongs to now"),
        EventSpec::new("board.columns", "A board's columns were set.")
            .field("project", String, "the project")
            .field("columns", List, "the columns, left to right"),
        card("board.item.decided", "Somebody chose or commented on a question in a card's details.")
            .field("block", String, "the question's id")
            .field("question", String, "what the card asked")
            .field("nth", Int, "which answer to this question, from 1")
            .maybe("choice", String, "the choices in order, separated by ` | `")
            .maybe("comment", String, "the answerer's words")
            .field("by", String, "who answered, as an actor")
            .field("by_name", String, "who answered, by name"),
        card("board.item.created", "A card was added to a board.")
            .field("title", String, "its title")
            .field("status", String, "the column it was put in")
            .maybe(
                "by",
                String,
                "who added it, as an actor: the key, where it was added with a key somebody made; not said of one \
                 said late, of which it is not known",
            )
            .maybe(
                "late",
                Bool,
                "that it is said now of a card added earlier: the daemon stopped between writing it down and \
                 saying it (`board.settle`)",
            )
            .maybe("restored", Bool, "that it was given back from the Trash, where it was in its column before")
            .maybe(
                "let_past",
                List,
                "the gates it went past because their rows let whoever moved it by (`who`), each its `row`, `title`, \
                 the entry that let it `by`, and the row's `because`",
            )
            .maybe("through", String, through)
            .maybe("wrote", String, wrote)
            .maybe("doing", String, doing),
        card("board.item.moved", "A card was moved to another column.")
            .field("title", String, "its title")
            .field("from", String, "the column it was in")
            .field("to", String, "the column it is in now")
            .field("by", String, "who moved it, as an actor")
            .maybe("note", String, "what was said as it was moved")
            .maybe("moves", Int, "which of its moves this is, by how many times it has been moved between columns, this one counted, where its row keeps that (`moved`): what tells a round begun before the move from one begun after it")
            .maybe("decided", String, "the agent whose decision the move was (`agent:<name>`), where a blueprint moved it as an agent decided")
            .maybe("uncounted", Bool, "that it was sent back for something other than a verdict on its work (by a blueprint, to be brought up to date; by an agent, before it was looked over), which is not counted among the times it was sent back")
            .maybe("commit", String, "the commit its work was at as the step that went through its stage's list handed it on (`listed`), for whatever checks that what passed is what went on")
            .maybe(
                "let_past",
                List,
                "the gates it went past because their rows let whoever moved it by (`who`), each its `row`, `title`, \
                 the entry that let it `by`, and the row's `because`",
            )
            .maybe("given", Int, "how many more times than its stage allows it may be sent back, given it with this move, which is not counted as one; `note`, where nothing was said with it, then says what it was last sent back with")
            .maybe("did", String, "what the move was where it was more than one: `approved`, a person passed it and it went where its stage or the message that asked hands what passes; `sent_back`, a person sent it back with Send back or Fail. Its history says that, and not that it was moved")
            .maybe(kernel::looked::SEEN, String, seen)
            .maybe("closed_as", String, "moved to the board's last column, why it was closed: `completed`, `not-planned` or `duplicate` (`typed::closing`), where the move said")
            .maybe("duplicate_of", String, "closed as a duplicate, the card it duplicates, where the move named one")
            .maybe("closed", String, "the same in words, as its history says it: `not planned`, `a duplicate of shop-3`")
            .maybe(
                "late",
                Bool,
                "that it is said now of a move made earlier: the daemon stopped between writing it down and \
                 saying it, and who made it is not known (`board.settle`)",
            )
            .maybe("through", String, through),
        card("board.item.updated", "Something on a card was changed, or its place in its column.")
            .maybe("title", String, "its title")
            .field("status", String, "the column it is in")
            .maybe("assignee", String, "who it is assigned to")
            .field("changed", List, "the names of what changed")
            .field("reworded", Bool, "whether its title or its body is among them: what the card asks")
            .maybe("was", Object, WAS)
            .maybe("now", Object, NOW)
            .maybe("worded", Object, "the words its Members said a change of who is on it in, by field")
            .maybe(typed::earlier::KEY, List, earlier)
            .maybe(typed::automations::CHAIN, List, chain)
            .maybe("member", String, "whom a change of its Members was of")
            .maybe("policy", List, "what of its review policy a change of its Members changed: `reviewers`")
            .field(
                "by",
                String,
                "who changed it, as an actor: the key, where it was changed with a key somebody made",
            )
            .maybe("through", String, through)
            .maybe("decided", String, "the agent whose decision it was (`agent:<name>`), where a blueprint moved it where it was as an agent decided")
            .maybe("approved_by", String, "who approved it, as an actor, where it was changed as whoever asked for it (`record.asked`)")
            .maybe("asked", String, "the ask it was approved by"),
        card("board.item.removed", "A card was taken off its board.").maybe("status", String, "the column it was in"),
        card("board.item.pressed", "Something a card's column offers was pressed on it, or a press was taken back.")
            .field("status", String, "the column it is in, whose row was pressed")
            .field("action", String, "what was pressed, by its name")
            .field("title", String, "what it is called")
            .field("by", String, "who pressed it, as an actor: the key, where it was pressed with a key somebody made")
            .field("name", String, "what whoever pressed it is called")
            .field("coming", Int, "which time the card came to the column it is in: the count of its moves")
            .field("back", Bool, "the press was taken back")
            .field("did", String, "what its history says was done")
            .field("released", Bool, "the card was held, and this was the last of what held it: it is due what its column does")
            .field("waits", List, "what still holds it, by what each is called")
            .maybe("through", String, through),
        EventSpec::new(
            "card.approved",
            "Somebody approved a card: a review that passed it, or a person who passed it where a told line lists \
             it, said then in the write of the move or the press the line says follows.",
        )
        .field("card", String, "the card")
        .field("project", String, "its project")
        .field("by", String, "who approved it, by name")
        .field("words", String, "what was said with it; nothing where nothing was")
        .maybe("stays", String, "the column it stays in, where the approval had nothing to follow it")
        .maybe(kernel::looked::SEEN, String, seen)
        .maybe(crate::fieldsaid::KEY, Object, carried),
        EventSpec::new(
            "card.failed",
            "Somebody failed a card where a told line lists it, and it stays where it stands: it was in the column \
             failed cards go to already, or before it. One that is moved by it says so in `board.item.moved`.",
        )
        .field("card", String, "the card")
        .field("project", String, "its project")
        .field("by", String, "who failed it, by name")
        .field("words", String, "what is wrong, as they said it; nothing where nothing was said")
        .field("stays", String, "the column it stands in")
        .maybe(kernel::looked::SEEN, String, seen)
        .maybe(crate::fieldsaid::KEY, Object, carried),
        card(
            "board.item.blocked",
            "A card was moved to where cards are begun while cards it waits on were not done, as its board allows: said in the write of the move.",
        )
        .field("title", String, "its title")
        .field("to", String, "the column it was moved to")
        .field("waits", String, "the cards it waits on that are not done, each by its id and title")
        .field("blockers", List, "those cards, by id")
        .maybe("through", String, through),
        card("board.item.stays", "The board left a card where it was after a blocker finished or a part returned.")
            .field("title", String, "its title")
            .field("status", String, "the column it stays in")
            .field("why", String, "why it was not moved")
            .field(kernel::became::CHANGES, String, "what its history says of it")
            .field("through", String, "which board rule left it there"),
        card("board.item.unringed", "A card given back from the Trash was given back no longer waiting on cards that would wait on it in a ring by now: said in the write that gives it back (card 1079).")
            .maybe("title", String, "its title")
            .field("dropped", List, "the cards it no longer waits on, by id")
            .field(kernel::became::CHANGES, String, "what its history says of it"),
        card("board.item.unparted", "A card given back from the Trash was given back part of nothing, as the card it was part of had come to be one of its parts while it was away: said in the write that gives it back (card 1355).")
            .maybe("title", String, "its title")
            .field("was", String, "the card it was part of, by id")
            .field("circle", List, "the circle being part of it would have closed, by id, from the card back to it")
            .field(kernel::became::CHANGES, String, "what its history says of it"),
        EventSpec::new(
            "after.again",
            "A card that waits on cards is to be looked at again: one it waits on, of another board, was moved or taken \
             away, said in the card's own project's journal after that was kept (card 1079); one it waits on, of any \
             board, was given back from the Trash (card 1342); or what it waits on was said again, or the board came \
             up, said by `std/cards`.",
        )
        .field("card", String, "the card to be looked at")
        .field("project", String, "its project"),
        EventSpec::new(
            "after.asked",
            "Whether a card may begin is asked, for the cards it waits on: `std/cards` answers, with what it waits for \
             or that it is free. Asked by the stage or the round that would begin it, and as the daemon starts of a \
             card of Ready that names cards and says nothing of waiting, since it may never have been told (card 1806).",
        )
        .field("card", String, "the card asked about")
        .field("project", String, "its project"),
        card("board.item.held", "A card waits where it is for something its column offers to be pressed: said once each time it comes there.")
            .field("card", String, "the card, as what waits for a person says it")
            .field("status", String, "the column it waits in")
            .field("coming", Int, "which time it came there: the count of its moves")
            .field("waits", List, "what is to be pressed, by what each is called")
            .field("who", List, "who may press each, in words")
            .field("says", String, "the sentence that says so")
            .maybe("through", String, through),
        record("record.created", "A record was added to a collection.")
            .maybe("restored", Bool, "that it was given back from the Trash")
            .maybe("carried", String, "the record it was before, of another table it was carried from, by its id (a council's own tables carried into its project's tables of councils, card 962)")
            .maybe("with", String, "the record it was given back with, which it went into the Trash with: the page it is under, at any depth, of a page given back with the pages under it")
            .maybe("wrote", String, wrote)
            .maybe("doing", String, doing)
            .maybe(typed::kept::MENDED, Bool, typed::kept::MENDED_IS)
            .maybe("form", String, "the form it was sent through, by its id, where somebody sent one (`forms`)")
            .maybe(HELD, Bool, HELD_IS),
        record("record.updated", "A record's fields were changed.")
            .field("changed", List, "the names of the fields that changed")
            .maybe("approved_by", String, "who approved it, as an actor, where it was changed as whoever asked for it once somebody who could make it approved (`record.asked`)")
            .maybe("asked", String, "the ask it was approved from, by its id")
            .maybe("worded", Object, "what the line of its history says of each changed field in place of what it changed from and to, by field, as whatever changed it said (`record.update`'s `worded`)")
            .maybe("chose", Object, "what each changed field that is a choice now says, by its name; left out where none of them is one")
            .maybe("flags", Object, "what each changed field that is a flag now says, by its name: `true`, `false`, or nothing where it was emptied; left out where none of them is one")
            .maybe("was", Object, WAS)
            .maybe("now", Object, NOW)
            .maybe(typed::earlier::KEY, List, earlier)
            .maybe(typed::automations::CHAIN, List, chain)
            .maybe(typed::button::PRESSED, String, "the column whose button was pressed, where a press made the change")
            .maybe(typed::kept::MENDED, Bool, typed::kept::MENDED_IS)
            .maybe(crate::batch::BATCH, Number, BATCH_IS)
            .maybe(typed::contract::INCOMPLETE, String, "of a pipeline turned on, where what was said while it was paused may not all be filled: what whoever turned it on was told, said with the switch (`settings::fills::incomplete`)"),
        record("record.removed", "A record was taken away.")
            .maybe("with", String, "the record it was taken away with, in the same write: the page it is under, at any depth, of a page deleted with the pages under it")
            .maybe("trash", String, "what the record it went with is in the Trash, or what it and the rows chosen with it are (`batch`), which gives it back with them; left out where it went at once")
            .maybe("into", String, "where it was moved, `the Trash`, for its history to say; left out where it went at once")
            .maybe("carried", String, "the record it is now, of the table it was carried into, by its id")
            .maybe(typed::kept::MENDED, Bool, typed::kept::MENDED_IS)
            .maybe(HELD, Bool, HELD_IS)
            .maybe(crate::batch::BATCH, Number, BATCH_IS),
        record("record.reworded", "A number a record held came to a word, as its field was declared a choice that says what nothing stands for: once, as the table is declared so.")
            .field("field", String, "the field, which was a number and is a choice")
            .field("was", Number, "the number it held")
            .field("now", String, "the word it holds now: as many places above the one nothing stands for as the number was above nought, below it for less, and the first or the last where it went past them"),
        record("record.commented", "Something was said on a record.")
            .field("body", String, "what was said")
            .field("by", String, "who said it, as an actor: the key, where it was said with a key somebody made")
            .maybe(
                "public",
                Bool,
                "that whoever said it marked it public; left out, it is private, and goes nowhere outside the factory",
            )
            .maybe(
                "anchor",
                Object,
                "the line of an attachment (`part` is log:key:line) or words of a document it is about (`quote`, with `before`, `after` and `under`, the headings over them); left out, it is about the whole record",
            )
            .maybe(
                "decided",
                String,
                "the agent whose words a blueprint said (`agent:<name>`): a question it asked, which the record's history says is that agent's",
            )
            .maybe("once", String, "which saying a blueprint's step says it is, which the step done again looks for")
            .maybe("doing", String, doing)
            .maybe("asker", String, "who asked a question a blueprint said: an agent's name, or a record that asks, which the bot speaks for")
            .maybe(
                "naming",
                List,
                "the agents a blueprint named, saying it for the agent whose words it is, to ask them (`record.ask` with `naming`): on a card each is asked there, as a person naming it would",
            )
            .maybe(
                "parent",
                Int,
                "what it answers: the number something said on the same record was said at, a reply being put beside the one it answers where replies would go deeper than eight; left out, it answers nothing",
            )
            .maybe(
                "resolved",
                Bool,
                "that it marks what was said on its words resolved (`true`) or open again (`false`), the last that says either being how they stand; left out, it does neither",
            ),
        record("record.attached", "Something was attached to a record: a file kept beside it, read by whoever may read the record.")
            .field("attachment", String, "what is attached, by its id")
            .field("name", String, "what it is called")
            .field("media", String, "what kind of thing it is, as a media type: `image/png`")
            .field("size", Int, "how big it is, in bytes")
            .field("by", String, "who attached it, as an actor: the key, where it was attached with a key somebody made")
            .maybe("restored", Bool, "that it was given back from the Trash, and not attached anew"),
        record("record.marked", "A line or range of an attached log was marked.")
            .field("attachment", String, "the attached file")
            .field("by", String, "who attached the file")
            .field("media", String, "the media type of the attachment")
            .field("size", Int, "the size of the attachment in bytes")
            .field("name", String, "the file name")
            .field("action", String, "what changed")
            .field("lines", String, "the line or inclusive range")
            .field("why", String, "why these lines matter"),
        record("record.unmarked", "A line or range of an attached log was unmarked.")
            .field("attachment", String, "the attached file")
            .field("by", String, "who attached the file")
            .field("media", String, "the media type of the attachment")
            .field("size", Int, "the size of the attachment in bytes")
            .field("name", String, "the file name")
            .field("action", String, "what changed")
            .field("lines", String, "the line or inclusive range")
            .field("why", String, "why these lines matter"),
        record("record.detached", "Something attached to a record was taken away, and its file with it.")
            .field("attachment", String, "what was attached, by its id")
            .field("name", String, "what it was called")
            .field("media", String, "what kind of thing it was")
            .field("size", Int, "how big it was, in bytes")
            .field("by", String, "who attached it, as an actor")
            .maybe("trash", String, "what it is in the Trash, where it was moved to be given back from; left out where the factory keeps nothing that is deleted, and it went at once")
            .maybe("into", String, "where it was moved, `the Trash`, for its record's history to say; left out where it went at once"),
        EventSpec::new("collection.ensured", "A collection was declared, or declared again.")
            .field("project", String, "the project")
            .field("name", String, "the collection")
            .field("store", String, "where its records are kept: `local`, `files` or `service`")
            .maybe("at", String, "the address of its store service")
            .maybe("owner", String, "the instance whose blueprint declared it, or `type:<name>` of a table a type owns")
            .field("made", Bool, "it was not there before")
            .maybe("type", String, "the resource type it is of, where one made it (`type use`)")
            .maybe("type_version", Int, "the version of that type it was declared at")
            // What its rows are, or what a view shows of them, changed with no event of a row: read again whole (L1).
            .of_table(),
        EventSpec::new(
            "collection.grown",
            "A table made by an earlier version was given, as the daemon started, the fields what declares it now \
             says and it had none of, and the words of its history it now says and it had none of for their \
             event, and a list of words it had that is now declared to name records was made to name them: \
             nothing it had was changed or taken away, not a row, a value, a view, a column somebody added or \
             words of its history somebody wrote. Said once for each table, with the fields; and said too \
             where a blueprint had a table keep the history of events it kept none of (`collection.history`), \
             with no field.",
        )
        .field("project", String, "the project")
        .field("name", String, "the collection")
        .field("fields", List, "the fields it was given, by name")
        .field("retyped", List, "the lists it had that now name records, by name: every word its rows held of each is the id of one")
        .field("worded", List, "the rules of its history it was given, by the event (or the field of one) each says: `board.item.updated.after.added`")
        .maybe("paired", List, "the relations it had that are now named back by another of its fields (a card's `after`, by `blocking`), by name: each row was named back as it named")
        .maybe("coloured", List, "the choices it had that said no colour of their options and are now declared to say some (a board's columns), by name: each was given those of what it offers, under whatever somebody chose")
        .field("by", String, "what declares it: the blueprint, by name")
        .of_table(),
        EventSpec::new("collection.views", "The views kept of a collection changed.")
            .field("project", String, "the project")
            .field("name", String, "the collection")
            .field("view", String, "the view that was saved or taken away")
            // What its rows are, or what a view shows of them, changed with no event of a row: read again whole (L1).
            .of_table(),
        EventSpec::new("collection.icon", "Somebody chose the icon a field's column is drawn with, or took their choice away.")
            .field("project", String, "the project")
            .field("name", String, "the collection")
            .field("field", String, "the field")
            .maybe("icon", String, "the icon's name; left out where the choice was taken away"),
        EventSpec::new(
            "collection.titled",
            "Somebody called a table something else for people, or took that away: its name, which everything else \
             knows it by, is as it was.",
        )
        .field("project", String, "the project")
        .field("name", String, "the collection, by its name")
        .maybe("title", String, "what it is called now; left out where it is called by its name again")
        .field("by", String, "who called it so, as an actor"),
        EventSpec::new(
            "collection.by_hand",
            "Somebody who may change a table's columns said its rows are written by what keeps it, and the client \
             offers nothing that writes one, or said people write them again. Heard by whoever may read the table.",
        )
        .field("project", String, "the project")
        .field("name", String, "the collection, by its name")
        .field("by_hand", Bool, "whether people write its rows now")
        .field("by", String, "who said so, as an actor"),
        EventSpec::new(
            "collection.fields",
            "Somebody who looks at a collection changed its columns: added one, called one something else, changed what one holds or offers, put one somewhere else among them, or took one away.",
        )
        .field("project", String, "the project")
        .field("name", String, "the collection")
        .field("field", String, "the field, by the name records keep it under")
        .field("did", String, "what was done: `added`, `called`, `retyped`, `options`, `filed` (whether its words name a file), `shown` (whether the rows it names show the rows that name them), `button` (what a press of it does), `coloured` (the colours of its options), `described` (what it and its options say of themselves), `started` (what moving a blocked card does), `freed` (what becomes of a card whose last blocker is done), `placed` (where it stands among the table's columns, the table's order then chosen: card 1138), `removed`, or `renamed` (an added column called the next free name to make room for a field its table's model came to have, its label kept)")
        .maybe("was", String, "for `renamed`: the name it was kept under before")
        .of_table(),
        EventSpec::new(
            "collection.indexed",
            "A column of a table was kept in order by an index from here on, so that a table of many rows is read a \
             window at a time by it: as it was first sorted or held by it, or as the table was declared.",
        )
        .field("project", String, "the project")
        .field("name", String, "the collection")
        .field("field", String, "the field, by its name"),
        automation("automation.due", "A row a table's automation acts on was written, and the automation is due.")
            .field("act", String, "which acting it is: done by this, it is done once"),
        automation("automation.held", "An automation was due and held back, the first time in an hour.")
            .field("why", String, "`limit`, past how often it acts in an hour; `chain`, set off by automations set off by others"),
        EventSpec::new("collection.history", "A line was written in a record's history.")
            .field("project", String, "the project")
            .field("name", String, "the collection")
            .field("record", String, "the record")
            .field("seq", Int, "which line of its history this is")
            .field("topic", String, "the event the line is about")
            .field("who", String, "who the line says did it")
            .field("said", String, "the line")
            .maybe("place", Object, "of a page, its place (`project` or `workspace`), by which it is told (decision 0012)"),
        EventSpec::new(
            "collection.forgotten",
            "A project's table was taken away, with its records and what was said of each, as the project was \
             deleted for good.",
        )
        .field("project", String, "the project")
        .field("name", String, "the collection")
        .field("store", String, "where its records were kept: `local`, `files` or `service`; files and a service keep theirs")
        .of_table(),
    ];
    // Who may be told of each: whoever may read what it is about.
    let mut all = behaviour::events::heard(
        all,
        &[
            ("project", "projects:read"),
            ("workspace", "projects:read"),
            ("channel", "channels:read"),
            ("board", "board:read"),
            ("card", "board:read"),
            ("after", "board:read"),
            // Heard by whom it was before it was described.
            ("after.asked", "blueprints:read"),
            ("record", "records:read"),
            ("automation", "records:read"),
            ("collection", "records:read"),
        ],
    );
    // And what the search says, described where it is said (`search`).
    all.extend(search::events::events());
    // And what is said of the factory's own emoji (`emojis`).
    all.extend(emojis::events::events());
    // What is said of accounts and keys, and of channels, is described
    // where each is said (`people`, `talk`), and is handed out with these
    // where it always was.
    put_before(&mut all, "search.indexed", people::events::events());
    let (made, rest): (Vec<_>, Vec<_>) =
        talk::events::events().into_iter().partition(|spec| spec.topic == "channel.created");
    put_before(&mut all, "workspace.created", made);
    put_before(&mut all, "board.columns", rest);
    // And what is said of projects, their files and the Trash's rows, by
    // what came out of here (`projects`).
    let (trash, project): (Vec<_>, Vec<_>) =
        projects::events::events().into_iter().partition(|spec| spec.topic.starts_with("trash."));
    put_before(&mut all, "collection.exported", project);
    put_before(&mut all, "collection.ensured", trash);
    all
}

/// Puts `events` among `all` just before the one called `topic`, so that
/// what another crate describes is listed where it was when it was
/// described here.
fn put_before(all: &mut Vec<EventSpec>, topic: &str, events: Vec<EventSpec>) {
    let at = all.iter().position(|spec| spec.topic == topic).unwrap_or(all.len());
    all.splice(at..at, events);
}
