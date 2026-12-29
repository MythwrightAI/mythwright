//! The events said of channels: one made or taken away, kept to its
//! members or opened again, archived or given back, called something
//! else, what it says it is for, who manages it and how its invitations go, who was invited and what came of it, an invitation to register that names one, what documents it keeps to hand, something attached there made a
//! file of a project, who joined and left, and what was said; and of somebody's inbox:
//! a line told, read and put away, what somebody follows, and a message they saved.
//!
//! That a channel was said to belong to something else (`channel.placed`)
//! is not here: whatever groups channels says it (`studio::workspaces`),
//! and describes it.

use behaviour::{EventSpec, ValueType::*};

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new("channel.created", "A channel was made, or given back from the Trash.")
            .field("channel", String, "the channel's id")
            .field("name", String, "what it is called")
            .maybe("project", String, "the project it belongs to")
            .maybe("restored", Bool, "that it was given back from the Trash, with everything said there")
            .maybe("conversation", Bool, "that it is a conversation: its people's, wherever it is listed"),
        EventSpec::new(
            "channel.speaker_held",
            "What the factory's bot may ask was narrowed, or given back to everything its commands reach.",
        )
        .field("name", String, "what the bot is called")
        .maybe("holds", List, "the most it may ask, as scopes; nothing for everything its commands reach"),
        EventSpec::new(
            "channel.speaker_switched",
            "A command the factory's bot may be said in a channel was switched off in a workspace's channels, or on \
             again.",
        )
        .field("name", String, "what the bot is called")
        .field("workspace", String, "the workspace's id")
        .field("command", String, "the command, by the words it is written with (`trash restore`)")
        .field("on", Bool, "whether it is on now"),
        EventSpec::new("channel.removed", "A channel was taken away, with what was said in it.")
            .field("channel", String, "the channel's id")
            .field("name", String, "what it was called")
            .maybe("project", String, "the project it belonged to")
            .maybe("workspace", String, "the workspace it was the own of, where it was no project's")
            .field("messages", Int, "how many messages went with it")
            .field("attachments", Int, "how many things attached to them went with it")
            .maybe("trash", String, "where it went into the Trash, what it is called there"),
        EventSpec::new(
            "channel.kept",
            "A channel was kept to its members or opened again, says another thing of whether its agents are \
             asked nowhere else, or was a conversation and is opened as a channel.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name now: its own id while it is kept")
        .field("kept", Bool, "whether it is kept to its members now")
        .field("alone", Bool, "whether its agents are asked nowhere else")
        .maybe("title", String, "what it is called while it is kept")
        .maybe("was", String, "the name it had until this kept it, or what a conversation was about")
        .maybe("conversation", Bool, "not so, where it was a conversation and is opened as a channel")
        .maybe("project", String, "the project it belongs to"),
        EventSpec::new(
            "channel.archived",
            "A channel was archived: read by whoever read it, and written in by nobody until it is given back.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("by", String, "who archived it, as an actor")
        .field("by_name", String, "who archived it, by name")
        .field("at", Int, "when, in milliseconds")
        .maybe("title", String, "what it is called, where it is kept to its members")
        .maybe("project", String, "the project it belongs to"),
        EventSpec::new("channel.unarchived", "An archived channel was given back, as it was.")
            .field("channel", String, "the channel's id")
            .field("name", String, "its name: for one kept to its members, its own id")
            .field("by", String, "who gave it back, as an actor")
            .maybe("title", String, "what it is called, where it is kept to its members")
            .maybe("project", String, "the project it belongs to"),
        EventSpec::new(
            "channel.renamed",
            "A channel was called something else: an open one by its name, the one it had free from then, and one \
             kept to its members by its title. Its id is as it was.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name now: for one kept to its members, its own id, which is as it was")
        .field("was", String, "what it was called: its name, or of one kept to its members its title")
        .field("kept", Bool, "whether it is kept to its members, which is what says whether it is its title")
        .field("by", String, "who renamed it, as an actor")
        .field("by_name", String, "who renamed it, by name")
        .maybe("title", String, "what it is called now, where it is kept to its members")
        .maybe("project", String, "the project it belongs to"),
        EventSpec::new(
            "channel.described",
            "What a channel says it is for, shown under its head, was changed by one of its managers.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("topic", String, "what it says it is for now: one line, or nothing")
        .field("was", String, "what it said before")
        .field("by", String, "who changed it, as an actor")
        .field("by_name", String, "who changed it, by name")
        .maybe("title", String, "what it is called, where it is kept to its members")
        .maybe("project", String, "the project it belongs to"),
        EventSpec::new(
            "channel.managers",
            "Somebody in a channel was made one of its managers, who change what it is called and says it is for, \
             or was made no longer one.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("member", String, "who was made a manager or no longer one, as an actor")
        .field("manages", Bool, "whether they manage it now")
        .field("managers", List, "everybody who manages it now, as actors")
        .field("by", String, "who did it, as an actor")
        .field("by_name", String, "who did it, by name")
        .maybe("title", String, "what it is called, where it is kept to its members")
        .maybe("project", String, "the project it belongs to"),
        EventSpec::new(
            "channel.docs",
            "A document was added to what a channel keeps to hand, or taken from it: a library's record or a \
             project's file, the same for everybody in the channel. Which it was is not said: whoever reads the \
             channel reads its documents again, each as they may read it.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("did", String, "`added` or `removed`")
        .field("by", String, "who did it, as an actor")
        .field("by_name", String, "who did it, by name")
        .maybe("title", String, "what the channel is called, where it is kept to its members")
        .maybe("project", String, "the project the channel belongs to"),
        EventSpec::new(
            "channel.limits",
            "What a channel's agents are held to was changed: how many turns their messages, and its bots', may \
             start in an hour, and how many of its messages an agent is shown with a new one. Said of a channel \
             by one of its managers, or of the factory's usual by whoever manages the factory.",
        )
        .maybe("channel", String, "the channel's id; not said where it is the factory's usual")
        .maybe("name", String, "its name: for one kept to its members, its own id")
        .maybe("turns_an_hour", Int, "what it says now of turns an hour; not said where it says nothing")
        .maybe("shown", Int, "what it says now of messages shown; not said where it says nothing")
        .field("by", String, "who changed it, as an actor")
        .field("by_name", String, "who changed it, by name"),
        EventSpec::new(
            "channel.pins",
            "A tab or a message was pinned to a channel's Tools panel for everybody in it, or unpinned, by one of \
             its managers. What a tab shows is not said: whoever reads the channel reads its pins again, each as \
             they may read it.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("did", String, "`pinned` or `unpinned`")
        .maybe("message", String, "the message pinned or unpinned, where it is one: what it says is not said")
        .field("by", String, "who did it, as an actor")
        .field("by_name", String, "who did it, by name")
        .maybe("title", String, "what the channel is called, where it is kept to its members")
        .maybe("project", String, "the project the channel belongs to"),
        EventSpec::new(
            "channel.typing",
            "A person is writing in a channel just now, something in the box and not yet sent: said every few \
             seconds while they are, and forgotten by whoever hears it a moment after it was last said. Kept nowhere.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("by", String, "who is writing, as an actor")
        .field("by_name", String, "who is writing, by name")
        .maybe("thread", String, "the message whose thread they write in, where they write in one")
        .maybe("title", String, "what the channel is called, where it is kept to its members")
        .maybe("project", String, "the project the channel belongs to")
        .passing(),
        EventSpec::new(
            "channel.attachment.placed",
            "Something attached to a message as a copy was written among a project's files, and the message names \
             that file from then on. Which project's, and where, is not said: whoever opens the project reads it \
             in the message.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("message", String, "the message that carries it")
        .field("attachment", String, "what is attached")
        .field("file_name", String, "what the file is called")
        .field("by", String, "who did it, as an actor")
        .field("by_name", String, "who did it, by name")
        .maybe("title", String, "what the channel is called, where it is kept to its members"),
        EventSpec::new(
            "channel.attachment.removed",
            "Something attached to a message was taken off it by whoever may change the message: a file of a \
             project stays where it is, a copy goes into the Trash, and the message says it was taken off.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("message", String, "the message it was taken off")
        .field("attachment", String, "what was attached")
        .field("file_name", String, "what it is called")
        .field("by", String, "who took it off, as an actor")
        .field("by_name", String, "who took it off, by name")
        .maybe("trash", String, "for a copy kept in the Trash, what it is there")
        .maybe("title", String, "what the channel is called, where it is kept to its members"),
        EventSpec::new(
            "channel.attachment.restored",
            "A copy taken off a message was given back from the Trash, and the message carries it again.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("message", String, "the message that carries it again")
        .field("attachment", String, "what is attached")
        .field("file_name", String, "what it is called")
        .field("by", String, "who gave it back, as an actor")
        .field("by_name", String, "who gave it back, by name")
        .maybe("title", String, "what the channel is called, where it is kept to its members"),
        EventSpec::new("channel.joined", "Someone or something joined a channel.")
            .field("channel", String, "the channel's id")
            .field("name", String, "what the channel is called")
            .field("member", String, "who joined, as an actor")
            .field("member_name", String, "who joined, by name")
            .maybe("project", String, "the project the channel belongs to, where it belongs to one"),
        EventSpec::new(
            "channel.invitations",
            "How a channel's invitations go was changed by one of its managers: a person added to it is added straight \
             away, or asked first and in it once they accept.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("asks_first", Bool, "whether a person added to it is asked first now")
        .field("by", String, "who changed it, as an actor")
        .field("by_name", String, "who changed it, by name")
        .maybe("project", String, "the project the channel belongs to, where it belongs to one"),
        EventSpec::new(
            "channel.invited",
            "Somebody was invited to a channel that asks first: they join it once they accept, from their inbox. Heard \
             by the channel's members and by them.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("invitation", String, "the invitation's id")
        .field("invitee", String, "who is invited, as an actor")
        .field("invitee_name", String, "who is invited, by name")
        .field("by", String, "who invited them, as an actor")
        .field("by_name", String, "who invited them, by name")
        .field("expires", Int, "when it stops waiting, in milliseconds")
        .maybe("project", String, "the project the channel belongs to, where it belongs to one"),
        EventSpec::new(
            "channel.invitation",
            "An invitation to a channel was accepted (and its invitee joined it), declined, or withdrawn by whoever \
             made it or manages the channel. Heard by the channel's members and by the invitee.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("invitation", String, "the invitation's id")
        .field("invitee", String, "who was invited, as an actor")
        .field("invitee_name", String, "who was invited, by name")
        .field("status", String, "what it came to: `accepted`, `declined` or `withdrawn`")
        .field("by", String, "who decided it, as an actor")
        .field("by_name", String, "who decided it, by name")
        .maybe("project", String, "the project the channel belongs to, where it belongs to one"),
        EventSpec::new(
            "channel.registering",
            "An invitation to register that names a channel was made, had the channel taken from it, or was withdrawn \
             where that left it naming nothing (card 1349). Heard by whoever may hear of the channel; its email and \
             code are said to nobody.",
        )
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("invitation", String, "the invitation's id, which is not its code")
        .field("status", String, "what became of it: `made`, `taken` or `withdrawn`")
        .field("by", String, "who made it or took the channel from it, as an actor")
        .field("by_name", String, "who did, by name")
        .maybe("project", String, "the project the channel belongs to, where it belongs to one"),
        EventSpec::new("channel.left", "A member left a channel.")
            .field("channel", String, "the channel's id")
            .field("member", String, "who left, as an actor")
            .maybe("project", String, "the project the channel belongs to, where it belongs to one"),
        EventSpec::new("channel.message", "Something was said in a channel.")
            .field("id", String, "the message")
            .field("channel", String, "the channel's id")
            .field("channel_name", String, "what the channel is called")
            .maybe("project", String, "the project the channel belongs to")
            .field("author", String, "who said it, as an actor")
            .field("author_kind", String, "what kind of actor that is: `user`, `agent`, `bot`, `council` or `system`")
            .field("author_name", String, "who said it, by name")
            .field("body", String, "what was said")
            .maybe("reply_to", String, "the message it answers")
            .maybe("thread", String, "the message whose thread it is in")
            .maybe("model", String, "the model that wrote it, for an agent's")
            .maybe(
                "attachments",
                List,
                "the files that came with it: each `id`, `name`, `media` and `size`, and `of_project` for one that is \
                 a project's file, read by its id as whoever asks may read it",
            )
            .field("mentions", List, "who it names with `@`")
            .maybe("for", String, "whom an agent said it for under a grant (decision 0029), as an actor: the person who gave it")
            .maybe("for_name", String, "that person, by name")
            .maybe("grant", String, "the grant it was said under")
            .maybe("naming", String, "the one member a message under a grant addresses: the word after its `@`")
            .maybe("mark", String, "what its author marked it as: `plan`, or `discuss` for its agents to talk over")
            .maybe(
                "about",
                String,
                "the project it is about, where whoever said it works for one: a project's blueprint, or one of its agents",
            )
            .maybe(
                "said_by",
                Object,
                "for one a blueprint's step said: its `blueprint`, `instance`, `run` and `step`, and any `detail`",
            )
            .maybe(
                "offers",
                List,
                "for a conductor's message, what it offers to begin: each `key`, `title`, `says`, the `blueprint` it \
                 applies as whoever presses it and its `with`",
            ),
        EventSpec::new(
            "channel.reaction",
            "An emoji was put on a message by somebody who may read it, or taken back by them (card 1168): heard as \
             the message is, by whoever reads the channel. What the message says is not said.",
        )
        .field("id", String, "the message")
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("emoji", String, "the emoji, as itself")
        .field("did", String, "`added` or `removed`")
        .field("by", String, "who reacted, as an actor")
        .field("by_name", String, "who reacted, by name")
        .maybe("thread", String, "the message whose thread it is in")
        .maybe("title", String, "what the channel is called, where it is kept to its members")
        .maybe("project", String, "the project the channel belongs to"),
        EventSpec::new(
            "decide.tuned",
            "The factory's settings of its questions were changed (card 1479): the most choices a `decide` block \
             offers, and past how many its choices are drawn with a box to find one. Heard by anybody signed in, whose \
             client draws every question by them.",
        )
        .field("changed", Object, "each setting changed, by its name, with what it is now (nothing: its default)")
        .field("most", Int, "the most choices a block offers now (`decide.most`)")
        .field("find_after", Int, "past how many choices a block is drawn with a box to find one (`decide.find_after`)")
        .field("group_after", Int, "past how many choices under no heading the conductor suggests headings (`decide.group_after`)")
        .field("by", String, "who changed them"),
        EventSpec::new(
            "channel.decided",
            "A question asked in a message (a `decide` block) was answered, with a choice, words of the answerer's own, \
             or both, by somebody who may write in its channel (card 1372): heard as the message is, by whoever reads \
             the channel.",
        )
        .field("id", String, "the message")
        .field("channel", String, "the channel's id")
        .field("name", String, "its name: for one kept to its members, its own id")
        .field("block", String, "the question's block, by its id")
        .field("question", String, "the question as it was asked: empty where nothing stood above the block")
        .field("nth", Int, "which answer of the block this is, from 1")
        .maybe("choice", String, "what was chosen: several, where the block takes many, between ` | `")
        .maybe("comment", String, "the answerer's own words")
        .field("by", String, "who answered, as an actor")
        .field("by_name", String, "who answered, by name")
        .maybe("thread", String, "the message whose thread it is in")
        .maybe("title", String, "what the channel is called, where it is kept to its members")
        .maybe("project", String, "the project the channel belongs to"),
        EventSpec::new(
            "inbox.told",
            "Something was put in somebody's inbox, or a line there was told again: heard by its owner alone.",
        )
        .field("owner", String, "whose inbox, as an actor")
        .field("line", String, "the line")
        .field(
            "kind",
            String,
            "what kind of line: `named`, `message`, `told`, `commented`, `followed`, `following`, or `notice`, said \
             from an event",
        )
        .field("place", String, "what opens it: a channel's id, the record something was said on, or what a blueprint that told it said opens it")
        .field(
            "about",
            String,
            "what it is about: for somebody named, the message; for somebody named on a record, the comment by \
             its number in the journal; for what a blueprint told, the id it said, or nothing",
        )
        .maybe("channel", String, "the channel it was said in, for a line of what was said in one: heard while its owner opens it")
        .field("count", Int, "how many times the line has been told")
        .field("unread", Int, "how many lines now wait unread in that inbox"),
        EventSpec::new("channel.discussion.offered", "A channel came to offer its agents discussions, or said them otherwise.")
            .field("channel", String, "the channel's id")
            .field("settings", Object, "what it offers: who takes part, what begins one, the turns, how it is agreed and told")
            .field("instance", String, "what offers them"),
        EventSpec::new("channel.discussion.withdrawn", "A channel offers its agents discussions no longer.")
            .field("channel", String, "the channel's id"),
        EventSpec::new("channel.discussion.begun", "Agents of a channel began talking something over in a thread.")
            .field("channel", String, "the channel's id")
            .field("channel_name", String, "what it is called")
            .maybe("project", String, "the project it belongs to")
            .field("root", String, "the message the thread hangs from")
            .field("message", String, "the message that began it")
            .field("why", String, "what began it: tagged, plans or asked")
            .field("agents", List, "who take part, whoever speaks first first")
            .field("spoken", List, "who has said something in it")
            .maybe("asker", String, "the person whose message it grew from")
            .field("stretch", Int, "which stretch of it this is")
            .field("first", String, "who speaks first"),
        EventSpec::new("channel.discussion.resumed", "A person answered a discussion that waited for them, which goes on.")
            .field("channel", String, "the channel's id")
            .field("channel_name", String, "what it is called")
            .maybe("project", String, "the project it belongs to")
            .field("root", String, "the message the thread hangs from")
            .field("message", String, "the person's answer")
            .field("why", String, "what began it")
            .field("agents", List, "who take part")
            .field("spoken", List, "who has said something in it")
            .maybe("asker", String, "the person whose message it grew from")
            .field("stretch", Int, "which stretch of it this is")
            .field("first", String, "who speaks first: whoever spoke last"),
        EventSpec::new("channel.discussion.turned", "An agent took a turn in a discussion.")
            .field("channel", String, "the channel's id")
            .field("root", String, "the message the thread hangs from")
            .field("stretch", Int, "which stretch")
            .field("nth", Int, "which turn of it")
            .field("slot", String, "whose turn it was")
            .field("word", String, "what it ended with: reply, agree or needs")
            .field("turns", Int, "how many it has had"),
        EventSpec::new("channel.discussion.ended", "A stretch of a discussion ended: agreed, needing a person, at its cap, or ended by a person.")
            .field("channel", String, "the channel's id")
            .field("root", String, "the message the thread hangs from")
            .field("stretch", Int, "which stretch")
            .field("came", String, "agreed, needs, capped, or stopped where a person ended it")
            .field("status", String, "what it is left as: agreed, waiting for a person, or ended by one")
            .field("turns", Int, "how many turns it has had")
            .field("agents", List, "who took part")
            .maybe("by", String, "who ended it, where a person did, as an actor")
            .maybe("by_name", String, "who that is, by name"),
        EventSpec::new(
            "inbox.follows",
            "Somebody follows something now, or follows it otherwise (how often they are told, a page with its \
             pages or alone), or follows it no longer: heard by them alone.",
        )
        .field("owner", String, "who follows it, as an actor")
        .field("kind", String, "what it is: `page`, `board`, `table`, `library`, `channel` or `project`")
        .field("thing", String, "which: a page by its id, a table as `<project>/<name>`, a channel or a project by its id")
        .field("follows", Bool, "whether they follow it now")
        .maybe("pages", Bool, "for a page, whether every page under it is followed with it")
        .maybe("often", String, "how often they are told: `once`, `hourly`, `daily` or `off`")
        .maybe("at", String, "the time of day a daily digest comes at, in their zone"),
        EventSpec::new(
            "inbox.kind",
            "A kind of notice was made, changed or taken away (`mw inbox kind`): what reaches somebody's inbox \
             as news, said from which event, to whom and in what words.",
        )
        .field("kind", String, "the kind, by its name")
        .field("topic", String, "the event it is said from; nothing for one of the inbox's own lines")
        .field("told", Bool, "whether it is told where nobody chose otherwise")
        .field("gone", Bool, "whether it was taken away"),
        EventSpec::new(
            "inbox.chosen",
            "Somebody chose whether they are told notices of a kind, everywhere or in one project, or whoever \
             manages a project chose it for everybody of it: a person's own choice heard by them alone.",
        )
        .field("kind", String, "the kind, by its name")
        .maybe("owner", String, "whose choice, as an actor; nothing for a project's")
        .field("project", String, "the project it is of; nothing for everywhere")
        .maybe("told", Bool, "whether they are told; nothing where the choice was taken back"),
        EventSpec::new(
            "inbox.saved",
            "Somebody saved a message or a line of their inbox to come back to, or took it off what they saved: heard by them alone.",
        )
        .field("owner", String, "whose list it is, as an actor")
        .maybe("message", String, "the message's id, where a message was saved")
        .maybe("channel", String, "the id of the channel it was said in, where a message was saved")
        .maybe("line", String, "the inbox line's id, where a line was saved as itself")
        .field("saved", Bool, "whether it is saved now"),
        EventSpec::new("inbox.tab", "Somebody chose a tab for one kind of inbox line. Only they hear it.")
            .field("owner", String, "whose inbox, as an actor")
            .field("kind", String, "the kind of line")
            .field("tab", String, "messages or notifications"),
        EventSpec::new("inbox.replied", "A notice received a reply. Only its owner hears it.")
            .field("owner", String, "whose inbox, as an actor")
            .field("lines", List, "the notice that received a reply")
            .maybe("place", String, "what opens them, where they are all of one place")
            .field("unread", Int, "how many lines now wait unread in that inbox"),
        EventSpec::new("inbox.read", "Lines of somebody's inbox were read by their owner, who alone hears it.")
            .field("owner", String, "whose inbox, as an actor")
            .field("lines", List, "the lines that were read")
            .maybe("place", String, "what opens them, where they are all of one place")
            .maybe("channel", String, "the channel of an invitation that was read, where that is what was")
            .field("unread", Int, "how many lines now wait unread in that inbox"),
        EventSpec::new(
            "inbox.unread",
            "A line of somebody's inbox that was read was made to wait unread again by its owner, who alone hears it.",
        )
        .field("owner", String, "whose inbox, as an actor")
        .field("lines", List, "the lines that wait unread again")
        .maybe("place", String, "what opens them, where they are all of one place")
        .field("unread", Int, "how many lines now wait unread in that inbox"),
        EventSpec::new(
            "inbox.away",
            "Lines of somebody's inbox were put away by their owner, or went with what they opened: heard by \
             their owner alone.",
        )
        .field("owner", String, "whose inbox, as an actor")
        .field("lines", List, "the lines that went")
        .maybe("place", String, "what opened them, where they were all of one place")
        .maybe("channel", String, "the channel that went, where all of them are of what was said in it: heard while their owner opens it")
        .field("unread", Int, "how many lines now wait unread in that inbox"),
    ];
    // Who may be told of each: whoever may read channels, and of an
    // inbox whoever may read their own, which each event then holds to
    // its owner by what it takes (`crate::inbox`).
    behaviour::events::heard(
        all,
        &[("channel", "channels:read"), ("inbox", "inbox:read"), ("decide", behaviour::events::ANYONE)],
    )
}
