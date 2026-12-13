//! The tables of channels, as each step of them was laid: `channels`,
//! `channel_members`, `messages`, the documents a channel keeps to
//! hand, `channel_docs`, the tabs and messages it pins for everybody in
//! it, `channel_pins`, and what each person saved of what was said,
//! `saved_messages` ([`crate::channels`] says who writes what). A
//! step is only ever added at the end.

pub(crate) const SCHEMA: &[&str] = &[
    "
    CREATE TABLE channels (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL UNIQUE,
        project TEXT,
        topic TEXT NOT NULL,
        created INTEGER NOT NULL
    );

    CREATE TABLE channel_members (
        channel TEXT NOT NULL,
        member TEXT NOT NULL,
        name TEXT NOT NULL,
        joined INTEGER NOT NULL,
        PRIMARY KEY (channel, member)
    );

    CREATE TABLE messages (
        id TEXT PRIMARY KEY,
        channel TEXT NOT NULL,
        author TEXT NOT NULL,
        author_name TEXT NOT NULL,
        body TEXT NOT NULL,
        reply_to TEXT,
        created INTEGER NOT NULL
    );
    CREATE INDEX messages_channel ON messages (channel, created);
",
    "
    ALTER TABLE messages ADD COLUMN model TEXT;
",
    "
    ALTER TABLE messages ADD COLUMN thread TEXT;
    CREATE INDEX messages_thread ON messages (thread);
",
    "
    ALTER TABLE messages ADD COLUMN said_by TEXT;
",
    // Kept to its members, and what such a channel is called: its `name`
    // is then its own id, so that what it is called is not among the
    // names every channel shares, where making a channel would say that
    // one of that name is there.
    "
    ALTER TABLE channels ADD COLUMN kept INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE channels ADD COLUMN title TEXT;
",
    // Whether a kept channel's agents are asked nowhere else: for what
    // is most closely held, an agent that has read it is given no work
    // anywhere a word of it could follow. Not so unless said.
    "
    ALTER TABLE channels ADD COLUMN alone INTEGER NOT NULL DEFAULT 0;
",
    // Whether a kept channel is a conversation: a message written to
    // its members, listed in each one's inbox and not among the channels
    // ([`crate::conversed`]).
    "
    ALTER TABLE channels ADD COLUMN conversation INTEGER NOT NULL DEFAULT 0;
",
    // Archived, and when and by whom: read by whoever read it, written in
    // by nobody, until it is given back ([`crate::archived`]). Nothing
    // where it is not.
    "
    ALTER TABLE channels ADD COLUMN archived TEXT;
",
    // The documents a channel keeps to hand, the same for everybody in
    // it: a library's record or a project's file an entry, by what it
    // is said as ([`crate::docs`]).
    "
    CREATE TABLE channel_docs (
        channel TEXT NOT NULL,
        doc TEXT NOT NULL,
        by TEXT NOT NULL,
        added INTEGER NOT NULL,
        PRIMARY KEY (channel, doc)
    );
",
    // A message's mark, and the discussions of a channel's agents ([`crate::discussed`]).
    "
    ALTER TABLE messages ADD COLUMN mark TEXT;
    CREATE TABLE discussing (
        channel TEXT PRIMARY KEY,
        settings TEXT NOT NULL,
        by TEXT NOT NULL,
        instance TEXT NOT NULL,
        written INTEGER NOT NULL
    );
    CREATE TABLE discussions (
        root TEXT PRIMARY KEY,
        channel TEXT NOT NULL,
        status TEXT NOT NULL,
        why TEXT NOT NULL,
        agents TEXT NOT NULL,
        spoken TEXT NOT NULL,
        asker TEXT,
        began TEXT NOT NULL,
        stretch INTEGER NOT NULL,
        turns INTEGER NOT NULL,
        last TEXT NOT NULL,
        created INTEGER NOT NULL,
        updated INTEGER NOT NULL
    );
    CREATE INDEX discussions_channel ON discussions (channel);
",
    // Whether a member is asked by what is said there naming nobody:
    // everybody is, but an agent that is there to say what it is asked
    // there, which is asked only by its name ([`Member::listens`]).
    "
    ALTER TABLE channel_members ADD COLUMN listens INTEGER NOT NULL DEFAULT 1;
",
    // Whether a member manages the channel: changes what it is called and
    // what it says it is for, and who else manages it ([`crate::managed`]).
    // Whoever makes one is from here; of one made before, nobody is, and
    // whoever manages the factory is all that may.
    "
    ALTER TABLE channel_members ADD COLUMN manages INTEGER NOT NULL DEFAULT 0;
",
    "
    -- What a program from before said names its behaviour `behaviour`.
    UPDATE messages SET said_by = replace(said_by, '\"blueprint\":', '\"behaviour\":')
    WHERE said_by LIKE '%\"blueprint\":%';
",
    // What a program from before said names its blueprint `behaviour`: it is `blueprint` again.
    "UPDATE messages SET said_by = replace(said_by, '\"behaviour\":', '\"blueprint\":') WHERE said_by LIKE '%\"behaviour\":%';",
    // The project a message is about, where whoever said it works for one: a
    // fleet's bot and its agents, in a channel several projects' fleets
    // share, are told apart by it ([`crate::channels::Message::about`]).
    "ALTER TABLE messages ADD COLUMN about TEXT;",
    // The tabs a channel pins to its Tools panel for everybody in it, each
    // by what it is known by, with what it shows ([`crate::pins`]).
    "
    CREATE TABLE channel_pins (
        channel TEXT NOT NULL,
        key TEXT NOT NULL,
        tab TEXT NOT NULL,
        by TEXT NOT NULL,
        by_name TEXT NOT NULL,
        added INTEGER NOT NULL,
        PRIMARY KEY (channel, key)
    );
",
    // What a channel's agents are held to, where it says other than the
    // factory's usual ([`crate::limited`]): how many turns its agents', and
    // apart from them its bots', messages may start in an hour, and how
    // many of its messages an agent is shown with a new one. Nothing
    // where it says nothing.
    "
    ALTER TABLE channels ADD COLUMN turns_an_hour INTEGER;
    ALTER TABLE channels ADD COLUMN shown INTEGER;
",
    // A project's page run live was a tab of the kind `page` until the word was a page's alone (card 734): a tab
    // pinned so before is read as the `livepage` it is, once, here.
    "
    UPDATE channel_pins SET key = 'livepage:' || substr(key, 6), tab = json_set(tab, '$.kind', 'livepage')
    WHERE key LIKE 'page:%' AND json_valid(tab) AND json_extract(tab, '$.kind') = 'page'
        AND NOT EXISTS (SELECT 1 FROM channel_pins AS kept WHERE kept.channel = channel_pins.channel
            AND kept.key = 'livepage:' || substr(channel_pins.key, 6));
",
    // What somebody saved of what was said, to come back to: a message a
    // row, by whose list it is on, with the channel it was said in, which
    // it goes into the Trash and back with ([`crate::saved`]).
    "
    CREATE TABLE saved_messages (
        owner TEXT NOT NULL,
        message TEXT NOT NULL,
        channel TEXT NOT NULL,
        added INTEGER NOT NULL,
        PRIMARY KEY (owner, message)
    );
    CREATE INDEX saved_messages_channel ON saved_messages (channel);
",
    // What a conductor's message offers to begin (`conductor.say`'s
    // `offers`, as JSON): each a button that applies a blueprint as whoever
    // presses it. Nothing on any other message.
    "
    ALTER TABLE messages ADD COLUMN offers TEXT;
",
    // Reactions on messages (card 1168): a row each, by the message, the
    // emoji and who reacted, with the channel it goes into the Trash and
    // back with ([`crate::reacted`]); found by who reacted with what, for
    // whatever looks for the messages it marked (card 1177).
    "
    CREATE TABLE message_reactions (
        message TEXT NOT NULL,
        emoji TEXT NOT NULL,
        actor TEXT NOT NULL,
        name TEXT NOT NULL,
        channel TEXT NOT NULL,
        at INTEGER NOT NULL,
        PRIMARY KEY (message, emoji, actor)
    );
    CREATE INDEX message_reactions_channel ON message_reactions (channel);
    CREATE INDEX message_reactions_actor ON message_reactions (actor, emoji);
",
    // Whom an agent said a message for, under which grant (decision 0029): `{ "for", "for_name", "grant" }`.
    "ALTER TABLE messages ADD COLUMN vouched TEXT;",
    // How a channel's invitations go, and those that wait (card 278, `crate::invited`).
    crate::invited::STEP,
    // A question asked in a message, answered beside it (card 1372, `crate::decided`).
    crate::decided::STEP,
];
