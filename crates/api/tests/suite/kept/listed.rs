//! Where the daemon reads a channel for itself, and where the node reads
//! or follows what was said, each place with why nothing kept to a
//! channel's members leaves by it: the lists the two tests of `kept.rs`
//! hold the source to, apart from them so that each file stays short.

/// Where the daemon reads a channel for itself, asking nobody: the
/// file, the words of the line, how many such lines the file has, and
/// why nothing of a channel kept to its members leaves the daemon by it,
/// or which piece of this work is to close it.
pub(super) const READS_AS_THE_DAEMON: &[(&str, &str, usize, &str)] = &[
    (
        "crates/agents/src/paired.rs",
        "studio::Channels::daemon(\"check the exact open channel of a local place\")",
        1,
        "whether the channel a local agent's key is for is still there, open and of its project, asked each time the \
         key is used: a kept one ends the key in the words every other ended key gets, and nothing of the channel is \
         handed on",
    ),
    (
        "crates/api/src/handed.rs",
        "let own = studio::Channels::daemon(",
        1,
        "which channel a message a run's step went on with the conversation of was said in, read to say whether the \
         run acted in a kept channel, and so is handed whole only to its members (card 1076): only the channel's \
         id is read, and it is handed to nobody",
    ),
    (
        "crates/api/src/granted.rs",
        "studio::Channels::daemon(\"whether the channel a grant is for is there\")",
        1,
        "whether the channel a grant names is still there, to end the grant if it went: nothing of the channel is \
         read or handed to anybody, and a grant is read only by its giver, its agent and `admin`",
    ),
    (
        "crates/agents/src/discussing.rs",
        "studio::Channels::daemon(\"who a message said in a discussion's channel answers\")",
        1,
        "what a message comes to in a channel that offers discussions: the author of the message it answers, read \
         to say whose the discussion's asker is, and handed to nobody",
    ),
    (
        "crates/agents/src/discussing.rs",
        "studio::Channels::daemon(\"who was last talking in a channel whose agents wait for a person\")",
        1,
        "who is told that a channel's agents wait for a person: the last person who spoke there, who reads it, \
         told in their own inbox; the bot's line is said there to whoever reads the channel",
    ),
    (
        "crates/agents/src/discussing.rs",
        "studio::Channels::daemon(\"what an agent asked in a thread is shown of it\")",
        1,
        "what an agent asked in a channel's thread is shown of it, as dispatch shows a thread: the agent's turn \
         is of that channel, and whoever asked for it reads the channel (`may_go_on`)",
    ),
    (
        "crates/talk/src/discussed.rs",
        "Channels::daemon(\"which channel a text that offered discussions stops offering them in\")",
        1,
        "which channel a text that stops stops offering discussions in: its id, and nothing of what was said",
    ),
    (
        "crates/talk/src/kept.rs",
        "pub fn daemon(why: &'static str) -> Reader {",
        1,
        "where such leave is made: it reads nothing",
    ),
    (
        "crates/conducting/src/told.rs",
        "talk::Channels::daemon(\"a conductor says in its project's channel, or its own, what failed\");",
        1,
        "a conductor saying a failure of its own in its project's channel, or the factory's in its own: it finds \
         the channel named after the project where the conductor is a member, or the factory's conductor's own \
         by the id kept for it, and says there its name and that it failed, never why; nothing of any channel is \
         handed to whoever asked",
    ),
    (
        "crates/conducting/src/told.rs",
        "talk::Channels::daemon(\"a conductor answers an agent's message of its own place under it\");",
        1,
        "a conductor answering an agent's message under it (card 1480): it reads the message and its channel to \
         hold the answer to a message an agent said in a channel of the conductor's own place, and says its words \
         there, under that message; it answers only what it heard, which a channel kept to its members does not \
         tell it, and hands nothing of the channel to whoever asked but the id of what it said",
    ),
    (
        "crates/conducting/src/fleets.rs",
        "let own = talk::Channels::daemon(\"a conductor reports a missing part in its project's channel\");",
        1,
        "the installed conductor posts only in its own project's channel where it is a member and returns no channel data",
    ),
    (
        "crates/conducting/src/unsaid.rs",
        "talk::Channels::daemon(\"a conductor finds the channel it says what failed in\");",
        1,
        "a conductor finding where it says what failed: the channel named after its project, and whether it is a \
         member there, so that a word it cannot say is kept as owed; it reads the channels' names, projects and \
         members, and hands nothing of any channel to whoever asked but why a word was not said, which names the \
         channel",
    ),
    (
        "crates/agents/src/unheard.rs",
        "let own = studio::Channels::daemon(",
        1,
        "the factory saying under a message that a council it names does not run: it reads the channel the \
         message was said in, which the message's event names, to find the council among its members, and says \
         its note there, under that message; nothing of the channel is handed to anybody",
    ),
    (
        "crates/conducting/src/greeted.rs",
        "talk::Channels::daemon(\"the factory's conductor says once what it offers, in its own channel\");",
        1,
        "the factory's conductor saying once what it offers in its own channel, which the daemon made as the \
         owner with the two of them in it: the channel's id is kept by the daemon, what is said is the words that \
         ship or the factory's own, and nothing of the channel is handed to anybody",
    ),
    (
        "crates/talk/src/channels.rs",
        "Channels::daemon(\"the factory's bot hands its place in a project's channels to its conductor\")",
        1,
        "the bot's place in a project's channels handed to its conductor, kept ones too, as a project's \
         conductor starts: it leaves and the conductor joins only where it was a member, each said to that \
         channel's members; whoever asked is handed how many, and nothing of any channel",
    ),
    (
        "crates/talk/src/channels.rs",
        "Channels::daemon(\"the factory's bot is called something else in every channel it is in\")",
        1,
        "the bot renamed (the plan's row 25): it leaves and joins each channel it is in, and each is said to \
         that channel's members; whoever renamed it is handed its new name and nothing of any channel",
    ),
    (
        "crates/talk/src/channels.rs",
        "let own = Channels::daemon(\"an agent's answer to what it was asked in a channel, said there for it\");",
        1,
        "an agent's answer said where it was asked (`post_answer`), on the leave of whoever asked it there: it \
         reads nothing, and writes only the answer, as the agent, in that channel, to its members; in one kept \
         to its members only an agent that is in it says anything (`joined::comes_in`)",
    ),
    (
        "crates/search/src/said.rs",
        "Channels::daemon(INDEXING)",
        2,
        "the search index (row 45): everything said is read into it, and what a search finds there is held to \
         what its asker reads as it is answered (the messages' `Source::readable`, row 18). Not held: the index is a file",
    ),
    (
        "crates/agents/src/away.rs",
        "studio::Channels::daemon(\"whether the factory said in a thread",
        1,
        "the away note (card 1156): whether one was said in a thread already, and the note said there by the \
         channel's speaker, only where the agent it is about was just told it was named, so may read the channel. \
         It reads nothing said and hands nothing of the channel to anybody: its words are how the agent stands",
    ),
    (
        "crates/agents/src/vacated.rs",
        "studio::Channels::daemon(\"that a project's root agent has gone",
        1,
        "the line that says a project's root agent has gone (card 1804), said once by the channel's speaker in the \
         channel it answered in, to that channel's members: only who is in the channel to listen is read, and \
         nothing said there",
    ),
    (
        "crates/agents/src/heard.rs",
        "let own = &studio::Channels::daemon(",
        1,
        "which agents a message is for (row 43): the channel, its thread and its last messages are read to \
         choose them and are put into what each is asked. The agents asked are members of that channel, and \
         what such a turn says and shows of it is its members' alone (`agents::kept`: rows 16, 29, 30)",
    ),
    (
        "crates/agents/src/together.rs",
        "let own = &studio::Channels::daemon(",
        2,
        "an agent's answer said where it was asked, and whether it was said already (row 44): the message it \
         answers is read for its thread, and what is said is said in that channel, to its members",
    ),
    (
        "crates/agents/src/kept.rs",
        "let own = studio::Channels::daemon(",
        3,
        "which channel a conversation named by the message it hangs from is held in (row 39), read to say \
         whether a turn is of a kept channel and handed to nobody; an agent told to work with no wall \
         leaving each kept channel it is in (row 48), where its leaving and the factory's word of it are said \
         in that channel, to its members; and who is in a channel given back from the Trash, read to take an \
         agent taken away meanwhile out of it, which is said to its members",
    ),
    (
        "crates/agents/src/removed.rs",
        "let own = studio::Channels::daemon(",
        1,
        "which channels an agent is in, for whoever asks what taking it away comes to (row 17): only those \
         that are open are named",
    ),
    (
        "crates/outline/src/gone.rs",
        "studio::Channels::daemon(\"whether a channel a project links to is there at all\")",
        1,
        "whether a project's link names a channel deleted for good: read to say only whether there is such a \
         channel, private or not, and handed to nobody; a link to one that is there stays hidden from whoever \
         may not read it",
    ),
    (
        "crates/agents/src/picking.rs",
        "let own = studio::Channels::daemon(",
        1,
        "an agent that stops leaving each channel it was in to say what it was asked there: which those are \
         is read and handed to nobody, and its leaving is said in each, to that channel's members",
    ),
];

/// Where this crate reads or follows what was said, and why nothing
/// said of a kept channel is handed to anybody by it unasked.
pub(super) const READS_WHAT_WAS_SAID: &[(&str, &str, usize, &str)] = &[
    (
        "crates/api/src/routes/fleetheld.rs",
        "for event in app.journal.read_every(asked).await? {",
        1,
        "which agents open more than whoever made them (card 1517): asked by `admin` alone, it reads that an agent was \
         brought in (`agent.slot.created`), takes the agent's name and who brought it in, and hands on no event",
    ),
    (
        "crates/told/src/waiting.rs",
        "let mut heard = self.journal.follow_every(self.journal.now(), TOPICS);",
        1,
        "only a wake-up for pending approvals (card 1811). No event is handed on. A decision takes the table's read scope and the asker is told through the usual inbox or thread.",
    ),
    (
        "crates/api/src/granted.rs",
        "let mut heard = app.journal.follow_every(app.journal.now(), topics);",
        1,
        "what ends a grant whose card or record reached a value (decision 0029): it hears only which record changed \
         and which record a grant given names, reads the record as the daemon, and hands nothing on: the grant's end \
         is said to its giver, its agent and `admin`, and never what the record holds",
    ),
    (
        "crates/paging/src/iconed.rs",
        "let mut heard = app.journal.follow_every(app.journal.now(), crate::fetched::WRITTEN);",
        1,
        "what fetches a site's icon once a link to it is written into a page or a library's document (cards 963, \
         1018): it hears only that a page was revised or a project's file written, reads the page or the document \
         as the daemon, and hands nothing on but whether a site gave an icon, said to whoever manages the factory",
    ),
    (
        "crates/paging/src/bookmarked.rs",
        "let mut heard = app.journal.follow_every(app.journal.now(), crate::fetched::WRITTEN);",
        1,
        "what fetches a bookmarked page once its bookmark is written into a page or a library's document (cards 967, \
         1018): it hears only that a page was revised or a project's file written, reads the page or the document as \
         the daemon, and hands nothing on but whether the page said anything of itself, said as taking what the \
         revision or the file took, so that only whoever may read the page or the file is told",
    ),
    (
        "crates/served/src/removed.rs",
        "let mut follow = self.journal.follow_every(self.journal.now(), topics);",
        1,
        "what does what is owed of a comment whose words were removed (`served::removed`): it hears only that a \
         comment was changed, a run ended or a turn ended, to look again at what it owes, and hands nothing on",
    ),
    (
        "crates/served/src/removed.rs",
        "let said = journal.read(query).await?.into_iter().find(|event| event.seq == seq);",
        1,
        "what does what is owed of a comment whose words were removed (`served::removed`): it reads the events \
         that carried them, already cleared, to wait until the handlers that hear them are past them, and hands \
         nothing on",
    ),
    (
        "crates/api/src/filed.rs",
        "app.journal.follow_every(app.journal.now(), \"project.file.changed,settings.followed,project.moved\");",
        1,
        "what loads a project's own blueprint saved in its folder (`api::filed`): it reads only which project \
         and which file, to look at that project's files, and hands no event on",
    ),
    (
        "crates/api/src/taken.rs",
        "let written = journal.read(query).await.ok()?;",
        1,
        "what a write of a row that steers waits for (`api::taken`): rows of tables that steer or are steered, \
         of the project just written to, read to wait for their hearers; nothing is handed on but, where the \
         wait runs out, the id of the row still waited for and who had not taken it",
    ),
    (
        "crates/api/src/taken.rs",
        "let arranged = journal.read(query).await.is_ok_and(|events| {",
        1,
        "After a row of `agents` changes, the node compares the project and row change number in `fleet.arranged` \
         to decide whether to check the slots or warn the writer. No event or field from it is handed on.",
    ),
    (
        "crates/talk/src/followers.rs",
        "let mut heard = journal.follow_every(from, HEARD);",
        1,
        "what tells whoever follows something (`talk::followers::tell`): it hands no event on, and tells a \
         follower of a change only where `Told::may` in `served::told` (`Journal::may_tell_as` and \
         `Engine::may_hear`) says they may hear it, as they hold things then",
    ),
    (
        "crates/talk/src/noticing.rs",
        "let mut heard = journal.follow_every(from, topics.into_iter().collect::<Vec<_>>().join(\",\"));",
        1,
        "what rings each person's bell (`talk::noticing::tell`): it hands no event on, and tells somebody a notice of \
         one only where `Told::may` in `served::told` (`Journal::may_tell_as` and `Engine::may_hear`) says they may \
         hear it, as they hold things then; the notice keeps its own words and what the event took, and is asked again \
         as it is read",
    ),
    (
        "crates/served/src/ran.rs",
        "let last = journal.read(query).await.ok()?.into_iter().next()?;",
        1,
        "which version the factory last ran, where it kept none (`served::ran`): the last `system.started`, \
         which anybody signed in hears; only its version is read, and nothing is handed on",
    ),
    (
        "crates/api/src/routes/mod.rs",
        "let follow = app.journal.follow_every(since.clone(), named);",
        1,
        "the stream (row 20): each event is handed on only where `App::may_hear` says so",
    ),
    (
        "crates/api/src/routes/live.rs",
        "let follow = app.journal.follow_every(since, topics.clone());",
        1,
        "the live table (card 947, L1): each event is acted on only where `App::may_hear` says so (`Live::heard`), \
         and a row only as its table's window hands it to whoever asks",
    ),
    (
        "crates/api/src/routes/live.rs",
        "self.follow = self.app.journal.follow_every(since, self.topics.clone());",
        1,
        "the live table followed on from where it read its view again: as above",
    ),
    (
        "crates/api/src/routes/mod.rs",
        "let page = one.read(EventQuery { after: start, before, limit, ..asked.clone() }).await?;",
        1,
        "what was said lately (row 21), read a page at a time from the factory's journal and those of projects the \
         reader opens: each event is handed on only where `App::may_hear` says so, in the lines after",
    ),
    (
        "crates/places/src/seen.rs",
        "let mut heard = journal.follow_every(journal.now(), \"project.created,project.removed,project.moved\");",
        1,
        "which projects' repositories are followed, and where (`places::seen::follow`): three topics, none a \
         channel's, and nothing handed on",
    ),
    (
        "crates/served/src/drain.rs",
        "let mut ended = app.journal().follow_every(app.journal().now(), ENDINGS);",
        1,
        "a daemon draining to stop: that a run or a turn ended, as a sign to look again at what is in hand, and \
         nothing handed on",
    ),
    (
        "crates/served/src/library.rs",
        "let mut declared = journal.follow_every(journal.now(), LIBRARY_CHANGES);",
        1,
        "table and project changes tell the daemon which document and mockup folders to watch. \
         It uses the project and store to refresh those watches and hands no event to anyone",
    ),
    (
        "crates/deployed/src/secrets.rs",
        "for event in app.journal.read_every(query).await.unwrap_or_default() {",
        1,
        "when a secret was set and by whom: one topic, `secret.set`",
    ),
    (
        "crates/folders/src/restarting.rs",
        "\"run.finished,instance",
        1,
        "why to look again; nothing handed on",
    ),
];
