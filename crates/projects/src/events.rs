//! The events said of a project, its files and the Trash's rows, where
//! they are said. The studio hands them out among its own where they
//! always were (`studio::events`).

use behaviour::{EventSpec, ValueType::*};

pub fn events() -> Vec<EventSpec> {
    let trashed = |topic: &str, summary: &str| {
        EventSpec::new(topic, summary)
            .field("id", String, "what it is in the Trash")
            .field(
                "kind",
                String,
                "`record`, a row of a table or a card; `file`, a file or a folder of a project; or `project`",
            )
            .field(
                "thing",
                String,
                "what it is known by: a record's id, a file's path in its project, a project's id",
            )
            .maybe(
                "project",
                String,
                "the project it is of; not said of a project, which is the factory's, nor of a channel",
            )
            .maybe(
                "channel",
                String,
                "the channel it is, or whose message it was taken off, by its id: told as the channel is",
            )
            .maybe("workspace", String, "the workspace a channel was the own of")
    };
    let all = vec![
        EventSpec::new("project.created", "A project was made, or a folder was taken up as one.")
            .field("project", String, "the project's id")
            .field("name", String, "what it is called")
            .field("path", String, "where its files are")
            .field("brownfield", Bool, "the folder was there before, with files in it")
            .maybe("committed", String, "its first commit, short: the files the factory started it with, committed as it was made")
            .maybe("by", String, "who made it, as an actor: a person, an agent, a key by its id (`key:…`) or a conductor")
            .maybe("through", String, "through which door it was made: `the client`, `the command line`, `the API`, `the bot` or `blueprint <name>`")
            .maybe("restored", Bool, "that it was given back from the Trash, where it was forgotten"),
        EventSpec::new("project.removed", "A project was taken away.").field("project", String, "its id"),
        EventSpec::new(
            "project.renamed",
            "A project was called something else: what people read it as. Its id, which everything knows it by, is \
             as it was. Kept with its row, in the factory's own journal.",
        )
        .field("project", String, "its id")
        .field("name", String, "what it is called now")
        .field("was", String, "what it was called")
        .field("by", String, "who called it so, as an actor"),
        EventSpec::new(
            "project.drawn",
            "Where a project is drawn in the side panel was changed, for everybody: under another project, in a \
             group, or at the top. Its folder is where it was. Which project or group is read with the project, by \
             whoever opens both. Kept with its row, in the factory's own journal.",
        )
        .field("project", String, "its id")
        .field("to", String, "`under` another project, in a `group`, or at the `top`")
        .field("was", String, "the same, of where it was")
        .field("by", String, "who put it there, as an actor"),
        EventSpec::new(
            "project.id.changing",
            "A project is to be known by another id from the factory's next start, which carries everything that \
             names it: asked by the factory's owner, and written down before anything is changed. Kept with its \
             row, in the factory's own journal.",
        )
        .field("project", String, "its id, as it is until then")
        .field("to", String, "the id it is to have")
        .field("by", String, "who asked, as an actor"),
        EventSpec::new(
            "project.id.changed",
            "A project is known by another id: everything that named it was carried as the factory started, and \
             the id it had answers for it as an alias until `until`. Kept with its row.",
        )
        .field("project", String, "its id now")
        .field("was", String, "the id it had")
        .field("until", Int, "until when the id it had answers for it, in milliseconds since 1970")
        .field("by", String, "who asked, as an actor")
        .field("carried", Object, "what was carried, counted: rows by file, keys, files, and whether its channel was renamed"),
        EventSpec::new(
            "project.aliases.kept",
            "The factory's owner said how many days the id a project had answers for it once its id is changed.",
        )
        .field("days", Int, "how many days")
        .field("by", String, "who said so, as an actor"),
        EventSpec::new(
            "project.moving",
            "A project's folder is to be moved, and nothing is yet: written down before anything is done, so that \
             a daemon stopped in the middle finishes the move as it starts. Kept with its row, in the factory's own \
             journal.",
        )
        .field("project", String, "its id")
        .field("path", String, "where its folder is to go")
        .field("was", String, "where its folder is")
        .field("by", String, "who asked, as an actor"),
        EventSpec::new(
            "project.moved",
            "A project's folder was moved, and its row says where it is now: everything that asks where the \
             project is goes there from now on, and what follows the folder follows it there. Kept with its row.",
        )
        .field("project", String, "its id")
        .field("path", String, "where its folder is now")
        .field("was", String, "where it was")
        .field("copied", Bool, "it went to another disk, and was copied there and the old folder removed")
        .field("by", String, "who asked, as an actor")
        .maybe("finished", Bool, "that a daemon stopped in the middle of the move finished it as it started"),
        EventSpec::new(
            "project.unmoved",
            "A move of a project's folder that was begun could not be made: the folder is where it was, and its \
             row says so. Kept with its row.",
        )
        .field("project", String, "its id")
        .field("path", String, "where its folder is, as it was")
        .field("why", String, "what stopped it"),
        EventSpec::new(
            "project.trusted",
            "A project made of a folder that was there before it was trusted: its factory's owner said so.",
        )
        .field("project", String, "its id"),
        EventSpec::new("project.untrusted", "That was taken back.")
            .field("project", String, "its id"),
        EventSpec::new("project.file.changed", "A file of a project was added, changed or removed.")
            .field("project", String, "the project")
            .field("path", String, "the file, from the top of the project")
            .field("folders", List, "every folder it is in, the outermost first, each from the top of the project")
            .field("kind", String, "what kind of file it is by its name: what follows the last dot of it, and nothing where there is none")
            .field("change", String, "`added`, `modified` or `removed`")
            .maybe("size", Int, "how large it is now, in bytes; not said where it was removed. A program writing a large file is heard of as it writes, each time with how much is there, so what was read of a file is the whole of what was said where it is this large; the last change is said once the writing is done")
            .maybe("modified", Int, "when it was last written, in milliseconds since 1970, as the system says; not said where it was removed"),
        EventSpec::new("project.folder.made", "A folder was made in a project, empty, through the factory.")
            .field("project", String, "the project")
            .field("path", String, "the folder, from the top of the project")
            .field("folders", List, "every folder it is in, the outermost first, each from the top of the project"),
        EventSpec::new(
            "project.rescanned",
            "So many files of a project changed that they are not each said.",
        )
        .field("project", String, "the project")
        .field("changed", Int, "how many"),
        trashed("trash.put", "Something was deleted, and is kept in the Trash until it is given back or goes for good."),
        trashed("trash.restored", "Something was given back from the Trash, where it was.")
            .maybe("to", String, "where a file is now, which is where it was unless it was given back beside what is there")
            .maybe("with", Int, "how many records came back with it, which went into the Trash with it: the pages under a page")
            .maybe("said", String, "where it came to be, where that is not where it was: a page whose page above it is gone, given back as a wiki of its own"),
        trashed("trash.gone", "Something in the Trash was deleted for good.")
            .field("why", String, "`asked`, where somebody deleted it for good; `days`, where it had been there as long as the factory keeps what is deleted; `settled`, where a daemon finished what one stopped in the middle of; `project`, where its project was deleted for good"),
        EventSpec::new(
            "agent.root.ended",
            "A project's root agent, let in by a person's Allow, is its root no longer: it left, was stopped, removed \
             or invited again, was moved to another project or to none, or what it was let in to was deleted for \
             good. Kept in the factory's own journal, in the write that ended its place; the project's channel is \
             told from it, once.",
        )
        .field("slot", String, "the agent's name")
        .field("project", String, "the project it was the root of")
        .maybe("channel", String, "the channel it answered in, by its id")
        .field("revision", Int, "the team's revision after it"),
    ];
    // Who may be told of each: whoever may read what it is about.
    behaviour::events::heard(
        all,
        &[("project", "projects:read"), ("trash", "projects:read"), ("agent", "agents:read")],
    )
}
