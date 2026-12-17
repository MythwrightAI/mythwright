//! What is said of a topic (a page) beyond what is said of any record: that
//! what it says was revised, what its status came to, that its discussion
//! was switched on or off, that it was put somewhere
//! else or moved in its wiki's tree, and who follows it. Each is said in the write that keeps the topic's row, in
//! the factory's own journal whatever it names (`journal::HERE`), and
//! carries `project` where the topic is a project's, so that it is heard
//! by project; one that is a workspace's is nobody's to whatever hears by
//! project. Each is heard by whoever may read records, and takes what
//! reading the topic's table takes.

use behaviour::EventSpec;
use behaviour::ValueType::*;

fn topic(name: &str, says: &str) -> EventSpec {
    EventSpec::new(name, says)
        .field("record", String, "the page, by its id")
        .field("title", String, "what it is called")
        .maybe("project", String, "the project it is of, where it is a project's")
        .maybe("workspace", String, "the workspace it is the own of, where it is a workspace's")
        .maybe(
            "library",
            String,
            "the library it is a document of, where it is one: a page in its project's journal",
        )
        .maybe("table", String, "the table it is a row of, where it is a row's page (card 1114)")
        .maybe("by", String, "who did it, as an actor")
}

/// What is said of a comment changed after it was said: none of its words.
fn comment(name: &str, says: &str) -> EventSpec {
    EventSpec::new(name, says)
        .field("record", String, "the record it was said on")
        .field("project", String, "the project of that record")
        .field("collection", String, "the table the record is of")
        .field("comment", Int, "the number it was said at, its place in the record's history")
        .maybe("author", String, "who said it, as an actor")
        .field("by", String, "who changed it, as an actor")
        .maybe(
            "place",
            Object,
            "of a page, its place (`project` or `workspace`), by which it is told (decision 0012)",
        )
}

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        comment("comment.edited", "A comment was edited by whoever said it: the line of it says what it says now."),
        comment(
            "comment.redacted",
            "A comment was written again by a person who manages the factory, and what it said before is removed.",
        )
        .maybe("note", String, "why, as they said it"),
        comment(
            "comment.deleted",
            "A comment was deleted by a person who manages the factory: its place stays, and its words are removed.",
        )
        .maybe("note", String, "why, as they said it"),
        comment(
            "comment.reacted",
            "An emoji was put on a comment by somebody who may read its record, or taken back by them (card 1168): \
             the line of it says who put each now.",
        )
        .field("by_name", String, "who reacted, by name")
        .field("emoji", String, "the emoji, as itself")
        .field("did", String, "`added` or `removed`"),
        EventSpec::new(
            "comment.settled",
            "Nothing more is owed of a comment whose words were removed: they are gone from everything the factory \
             holds and can change, and nothing at work holds them.",
        )
        .field("record", String, "the record it was said on")
        .field("project", String, "the project of that record")
        .field("collection", String, "the table the record is of")
        .field("comment", Int, "the number it was said at")
        .maybe("place", Object, "of a page, its place (`project` or `workspace`), by which it is told (decision 0012)"),
        topic(
            "topic.revised",
            "What a page says was changed (its title, its body or its summary): a revision of it, kept whole, \
             numbered from its first, which was its making.",
        )
        .field("nth", Int, "which revision it is, the first being the page as it was made")
        .maybe("branch", Object, "the branch it was chosen from (`id`, `name`), where a branch was chosen"),
        topic(
            "topic.branched",
            "A branch of a page was made (card 1221): a concept of it, a page beside it with a name, a copy of what \
             the page (or another of its branches) says and how it is drawn. Said of the page.",
        )
        .field("branch", String, "the branch made, by its id")
        .field("name", String, "its name")
        .field("from", String, "what it is a copy of: the page, or one of its branches, by its id"),
        topic(
            "topic.chosen",
            "A branch of a page was chosen: its text and settings are the page's now, as the revision `nth`, which \
             names it. Said of the page.",
        )
        .field("nth", Int, "the revision of the page it made")
        .field("branch", Object, "the branch chosen: `id` and `name`"),
        topic("topic.answered", "A page was answered: a reply was marked as what answered it, or its status said so.")
            .maybe("answer", String, "the reply that answered it, by the number it was said at"),
        topic("topic.closed", "A page's discussion was closed."),
        topic(
            "topic.opened",
            "A page's discussion is open: made so, opened again once it was answered, closed or standing, or given a \
             status where it had none.",
        ),
        topic("topic.standing", "A page is standing: it is never answered, and is kept up to date."),
        topic(
            "topic.untracked",
            "A page's status was taken away: it is not tracked as a question, and stands nowhere until it is \
             given one again.",
        ),
        topic("topic.placed", "A page was put somewhere else: in a workspace of its own, or in a project.")
            .maybe("was", String, "where it was, as `workspace:<id>` or `project:<id>`; nothing where it was nowhere"),
        topic(
            "topic.moved",
            "A page of a wiki was moved: under another page of its own owner, or to the top, where it is a wiki of \
             its own, or to another place among the pages beside it. Every page under it went with it. A page cut \
             loose as it was put with another owner, or found under a page of another owner as the daemon started, \
             is moved to the top so.",
        )
        .maybe("parent", String, "the page it is under now, by its id; nothing where it is a wiki")
        .field("position", Number, "where it stands among the pages beside it now")
        .field("was", Object, "where it was: `parent`, the page it was under, and `position`")
        .maybe(
            "placed",
            Bool,
            "true where the same write put it with another owner, which its `topic.placed` says: its followers are \
             told of that one alone",
        ),
        topic(
            "topic.library.placed",
            "A project's library was placed among the pages (card 1474): under the page this is said of, or moved \
             among the pages there, or taken from under it, back with the libraries or under another page. Nothing \
             of the library moved: the page keeps where it stands, and it is listed there from now on.",
        )
        .field("placed", String, "the library, by its page's id (`shop-docs`)")
        .field("holds", Bool, "whether the page holds it now")
        .maybe("position", Number, "where it stands among the pages under the page now; nothing where it holds it no longer"),
        topic(
            "topic.blocks.kept",
            "What a change of a page's sub-pages left was taken up by the keeper of their places, and nothing of the \
             page's body, nor of where its sub-pages stand, needed changing (card 905, B1). It tells nobody.",
        ),
        topic(
            "topic.unplaced",
            "A sub-page's block was taken out of the body of the page it is under, and it is listed after the body \
             now (card 905, B1); or that mark was cleared, by a block typed back or the note's ×. It tells nobody.",
        )
        .field("parent", String, "the page it is under, by its id")
        .field("cleared", Bool, "true where the mark was cleared, false where it was marked"),
        topic(
            "topic.discussion.on",
            "A page's discussion was switched on: its replies, its answer, where it stands and who follows it, as \
             they were when it was switched off.",
        ),
        topic(
            "topic.discussion.off",
            "A page's discussion was switched off: what was said is kept, and nothing more is said, answered or \
             followed there until it is switched on again.",
        ),
        topic(
            "topic.decided",
            "A question of a page was answered where it is written, in a `decide` block (card 1237): a choice, a \
             comment or both, kept beside the page and written into nothing of it.",
        )
        .field("block", String, "the block, by its id on the page: its `name`, or its question written small")
        .field("question", String, "the question it stands under, as the page reads it")
        .maybe("choice", String, "what was chosen, as the block writes it; nothing where only a comment was said")
        .maybe("comment", String, "what was said with it")
        .field("nth", Int, "the how-manyth answer of the block this is: an answer changed keeps those before it"),
        topic("topic.followed", "Somebody follows a page now, or follows it no longer.")
            .field("follows", Bool, "whether they follow it now"),
        topic(
            "topic.live.steps",
            "Steps a page writing it with others sent, taken by the daemon at the version they come to: passed on \
             to whoever reads the page, and never kept (`live`).",
        )
        .field("field", String, "the document they are of: `body` or `summary`, or a row's `page` (card 1114)")
        .field("from", Int, "the version they were taken at")
        .field("version", Int, "the version they come to")
        .field("steps", List, "the steps, as the page that sent them wrote them")
        .field("client", String, "the page that sent them")
        .field("room", String, "the room they were taken in, as the page joined it"),
        topic(
            "topic.live.here",
            "Somebody with a page open said where they are in it (the document, their cursor and selection), or \
             that the page went: passed on to whoever reads it, and never kept.",
        )
        .field("client", String, "their page")
        .field("gone", Bool, "whether the page went")
        .maybe("name", String, "what they are called")
        .maybe("field", String, "the document their cursor is in")
        .maybe("anchor", Int, "where the other end of their selection is, at `version`")
        .maybe("head", Int, "where their cursor is, at `version`")
        .maybe("version", Int, "the version of the document the places are at")
        .maybe("agent", Bool, "whether they are an agent")
        .maybe("writes", Bool, "whether they may write it"),
        topic(
            "topic.visual",
            "A visual of a page (a moving picture an agent makes of a passage, or a simulation of a section's ideas) was \
             asked for, came out, or was taken away (`kernel::topics::visual`).",
        )
        .field("visual", String, "which of the page's visuals, by its id (`v1`, …)")
        .field("status", String, "how it stands now: `making`, `made`, `failed`, or `removed`")
        .field("kind", String, "what it is of: a `passage`, or a `simulation`")
        .field("file", String, "its file, from the top of its project"),
        topic(
            "document.moved",
            "A library's document was moved in the tree of pages: its file was moved to the folder of the page it \
             is under now, and what was the old id's (what was said on it, what it has of a page) is its new id's.",
        )
        .field("was", String, "the id it had, by where it was")
        .field("from", String, "where its file was, from the top of its project")
        .field("file", String, "where its file is now"),
        design(
            "design.live.here",
            "Somebody with a project's design canvas open said where they are on it (its page, their pointer in the \
             board's coordinates, what they have selected, where they look and whom they follow), or that the page \
             went: passed on to whoever may read the design, and never kept (`designs`).",
        )
        .field("client", String, "their page")
        .field("gone", Bool, "whether the page went")
        .maybe("name", String, "what they are called")
        .maybe("agent", Bool, "whether they are an agent")
        .maybe("writes", Bool, "whether they may change the design")
        .maybe("canvas", Object, "where they are: `page`, `pointer` (`x`, `y` on the board, and the `frame` it is over), `selection` (`screen` and its `nodes`), `view` (`x`, `y` and `zoom` of the middle of what they see) and `following` (the page they follow)"),
        design(
            "design.versioned",
            "A project's design was named a version: every file of it kept whole as it is, to be opened, compared and \
             restored by its name.",
        )
        .field("name", String, "what the version is called")
        .field("files", Int, "how many files it keeps")
        .maybe("restored", String, "the version it is the design restored from, where it is one a restore made"),
        design(
            "design.restored",
            "A project's design was put back as one of its versions had it: what it was before named a version first, \
             and what it came to named a version of its own, so that nothing is lost.",
        )
        .field("name", String, "the version restored")
        .field("before", String, "the version the design as it was before is kept as")
        .field("version", String, "the version the design restored is kept as")
        .field("written", List, "the files written back, each from the top of the project")
        .field("removed", List, "the files the version had not, put into the Trash"),
    ];
    behaviour::events::heard(
        all,
        &[
            ("topic", "records:read"),
            ("document", "records:read"),
            ("design", "projects:read"),
            ("comment", "records:read"),
        ],
    )
}

fn design(name: &str, says: &str) -> EventSpec {
    EventSpec::new(name, says).field("project", String, "the project whose design it is").maybe(
        "by",
        String,
        "who did it, as an actor",
    )
}
