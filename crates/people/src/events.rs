//! The events said of accounts and keys.

use behaviour::{EventSpec, ValueType::*};

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new("identity.registered", "An account was made.")
            .field("account", String, "the account's id")
            .field("role", String, "`owner` or `member`")
            .maybe("made", Bool, "made by the factory as it first started, with no email and no password"),
        EventSpec::new("identity.renamed", "Somebody called themselves something else.")
            .field("account", String, "whose account")
            .field("name", String, "what they are called now")
            .field("was", String, "what they were called"),
        EventSpec::new(
            "identity.password",
            "An account that had no password was given one, with an email to sign in by where it had none, to \
             sign in another way than by a link.",
        )
        .field("account", String, "whose account"),
        EventSpec::new("identity.tier", "The plan this installation is on was set.")
            .field("tier", String, "the plan"),
        EventSpec::new(
            "identity.signed_out",
            "Somebody ended every session they had, wherever each was begun.",
        )
        .field("account", String, "whose sessions they were")
        .field("sessions", Int, "how many there were"),
        EventSpec::new(
            "identity.issuer.set",
            "An issuer was named, by its keys, to say who somebody is, or said again: whom it may vouch for and how \
             long a session it opens lasts. A key taken from it, or whom it may vouch for narrowed, ended the \
             sessions of the accounts that reaches and withdrew their keys (decision 0038).",
        )
        .field("issuer", String, "the issuer's name")
        .field("made", Bool, "it was named now, and was not before")
        .field("keys", Int, "how many keys it holds")
        .field("vouches", List, "whom it may vouch for: `any`, `@example.com`, addresses")
        .field("session", Int, "how long a session it opens lasts, in milliseconds")
        .field("sessions", Int, "how many sessions it ended")
        .field("withdrawn", Int, "how many keys its accounts made it withdrew, each said too"),
        EventSpec::new(
            "identity.issuer.removed",
            "An issuer was taken away: nobody is signed in by its word, every session its accounts had ended and \
             every key they made was withdrawn. The accounts stay.",
        )
        .field("issuer", String, "the issuer's name")
        .field("sessions", Int, "how many sessions it ended")
        .field("withdrawn", Int, "how many keys it withdrew, each said too"),
        EventSpec::new(
            "identity.issuer.cut",
            "One account an issuer vouches for was cut off from signing in by its word, every session it had \
             ending and every key it made withdrawn; or let back.",
        )
        .field("issuer", String, "the issuer's name")
        .field("account", String, "the account's id")
        .field("subject", String, "whom the issuer calls it")
        .field("cut", Bool, "cut off; false where it was let back")
        .field("sessions", Int, "how many sessions it ended")
        .field("withdrawn", Int, "how many keys it withdrew, each said too"),
        EventSpec::new(
            "identity.issued",
            "Somebody signed in by a statement an issuer named here signed, made their account where it was the \
             first time.",
        )
        .field("account", String, "the account's id")
        .field("issuer", String, "the issuer's name")
        .field("subject", String, "whom the issuer calls them")
        .field("made", Bool, "their account was made by it"),
        EventSpec::new("identity.key.made", "A key was made: a credential for a script.")
            .field("key", String, "the key's id, which is what withdraws it")
            .field("name", String, "what its maker called it")
            .field("account", String, "whose it is")
            .field("scopes", List, "what it holds")
            .maybe("with", String, "the key it was made with, which withdraws it with itself"),
        EventSpec::new(
            "identity.key.revoked",
            "A key was withdrawn, and is nobody's credential any more; so is every key made with it, each said \
             too. What it applied is stopped unless whoever withdrew it said to leave it running.",
        )
        .field("key", String, "the key's id")
        .field("name", String, "what its maker called it")
        .field("account", String, "whose it was")
        .maybe("with", String, "the key whose withdrawing withdrew it: the one it was made with, or that one's maker, all the way up")
        .maybe("leave", Bool, "what it applied was left running, as whoever withdrew it said to (`--leave`)")
        .maybe("agents", List, "the agents let in by an invitation made with it, by name: the credential of each went with it")
        .maybe("invited", List, "the agents an invitation made with it still waited for, by name: none of those lets anybody in now"),
        EventSpec::new(
            "identity.key.rolled",
            "A key was given another secret: the one it had is refused from then, and it is the same key, \
             holding what it held, so what it applied goes on.",
        )
        .field("key", String, "the key's id")
        .field("name", String, "what its maker called it")
        .field("account", String, "whose it is"),
        EventSpec::new(
            "identity.given",
            "A person was given a scope beyond what their role holds, by somebody who holds it and `admin`.",
        )
        .field("account", String, "whose account")
        .field("scope", String, "what was given")
        .field("given", List, "everything they are given now"),
        EventSpec::new(
            "identity.taken",
            "A scope a person was given was taken away from them, and from the keys they made.",
        )
        .field("account", String, "whose account")
        .field("scope", String, "what was taken away")
        .field("given", List, "everything they are given now")
        .field("keys", Int, "how many of their keys held it, and hold it no longer"),
        EventSpec::new(
            "identity.elevation.began",
            "Somebody confirmed again who they are, and holds what is held only while elevated until it ends: \
             heard by them alone. Kept in the record of elevated access too.",
        )
        .field("elevation", String, "the elevation's id, which what was done in it is written down under")
        .field("account", String, "whose account")
        .field("proved", String, "how: `password`, `data folder`, or `data folder, for a page`")
        .field("until", Int, "when it ends by itself, in milliseconds since the epoch")
        .maybe("once", Bool, "it was for one request alone, from a terminal on this machine"),
        EventSpec::new(
            "identity.elevation.ended",
            "Somebody's elevated access ended, and their session holds what it holds at rest again: heard by them \
             alone.",
        )
        .field("elevation", String, "the elevation's id")
        .field("account", String, "whose account")
        .field(
            "how",
            String,
            "`expired`, `ended` (by them), `signed out`, `elevated again`, or `stopped` (the daemon stopped while it \
             lasted)",
        ),
        EventSpec::new(
            "identity.elevation.did",
            "Somebody elevated changed something: every change made with elevated access, the dangerous acts \
             among them, is said and kept in the record. Heard by whoever manages the factory.",
        )
        .field("elevation", String, "the elevation it was made under")
        .field("account", String, "whose account")
        .field("method", String, "how it was asked: `POST`, `PUT`, `PATCH` or `DELETE`")
        .field("route", String, "the route it was asked at, as it is written (`/api/groups/{group}`): the address is kept in the record, read by the route")
        .field("status", Int, "how the daemon answered"),
        EventSpec::new("identity.elevation.minutes", "How many minutes elevated access lasts was said.")
            .field("minutes", Int, "how many, from the next elevation on"),
        EventSpec::new("identity.group.made", "A group of people and agents was made, by whoever manages the factory.")
            .field("group", String, "the group's id")
            .field("name", String, "what it is called"),
        EventSpec::new("identity.group.renamed", "A group was called something else.")
            .field("group", String, "the group's id")
            .field("name", String, "what it is called now")
            .field("was", String, "what it was called"),
        EventSpec::new(
            "identity.group.held",
            "What a group's members may ask of the factory beside what each holds itself was said: heard by \
             whoever manages the factory.",
        )
        .field("group", String, "the group's id")
        .field("name", String, "what it is called")
        .field("holds", List, "the scopes its members hold by it now")
        .field("keys", Int, "how many keys of its people were narrowed to what they hold now"),
        EventSpec::new("identity.group.joined", "A person or an agent was put in a group.")
            .field("group", String, "the group's id")
            .field("name", String, "what it is called")
            .field("member", String, "who, as an actor"),
        EventSpec::new("identity.group.left", "A person or an agent was taken out of a group.")
            .field("group", String, "the group's id")
            .field("name", String, "what it is called")
            .field("member", String, "who, as an actor")
            .field("keys", Int, "how many of their keys were narrowed to what they hold now"),
        EventSpec::new(
            "identity.group.passed",
            "A group an invitation named was not joined as it was accepted: taken away since, or holding more than \
             when the invitation was made, which is all whoever made it was asked to hold.",
        )
        .field("group", String, "the group's id")
        .field("name", String, "what it is called, or was")
        .field("member", String, "who accepted the invitation, as an actor")
        .field("why", String, "why it was not joined"),
        EventSpec::new("identity.group.removed", "A group was taken away, with everybody's place in it.")
            .field("group", String, "the group's id")
            .field("name", String, "what it was called")
            .field("members", List, "who was in it, as actors")
            .field("keys", Int, "how many keys of its people were narrowed to what they hold now"),
        EventSpec::new("identity.member.named", "Somebody was named on a project, and opens it (decision 0012).")
            .field("project", String, "the project's id")
            .field("member", String, "who: `user:<id>`, `agent:<name>` or `group:<id>`"),
        EventSpec::new("identity.member.taken_off", "Somebody was taken off a project they were named on.")
            .field("project", String, "the project's id")
            .field("member", String, "who: `user:<id>`, `agent:<name>` or `group:<id>`"),
        EventSpec::new("identity.member.put", "Somebody was made a member of a workspace, or their reach in it changed.")
            .field("workspace", String, "the workspace's id")
            .field("member", String, "who: `user:<id>`, `agent:<name>` or `group:<id>`")
            .field("reach", String, "`whole` (every project of it open to it) or `named` (only those named on)"),
        EventSpec::new("identity.member.taken_out", "Somebody was taken out of a workspace.")
            .field("workspace", String, "the workspace's id")
            .field("member", String, "who: `user:<id>`, `agent:<name>` or `group:<id>`"),
        EventSpec::new(
            "identity.member.open",
            "Whether a project is open to its workspace's members whose reach is `whole` was said.",
        )
        .field("project", String, "the project's id")
        .field("open_to_workspace", Bool, "whether it is"),
        EventSpec::new("identity.member.new_projects", "Whether a workspace's new projects are made open to it was said.")
            .field("workspace", String, "the workspace's id")
            .field("new_projects_open", Bool, "whether they are"),
        EventSpec::new(
            "identity.member.new_workspaces",
            "Whether a workspace made from now takes in everybody whose reach is `whole` somewhere was said.",
        )
        .field("new_workspaces_open", Bool, "whether it does"),
        EventSpec::new(
            "identity.member.moved",
            "A project was moved to another workspace: who opens it by being in one and not the other.",
        )
        .field("project", String, "the project's id")
        .maybe("was", String, "the workspace it was in")
        .field("workspace", String, "the workspace it is in now")
        .field("gains", List, "who opens it now and did not, by the workspace it went to")
        .field("loses", List, "who opened it and does not now, by the workspace it left"),
        EventSpec::new(
            "theme.kept",
            "A theme somebody made was made or changed: heard by them alone, and by whoever may read themes \
             while it is offered to everybody.",
        )
        .field("owner", String, "whose theme it is, as an actor")
        .field(
            "theme",
            Object,
            "the theme as it now is: its id, its name, its eight colours, its light version where it has one, its \
             look (what it says of letters, size, density and corners), and who offered it",
        ),
        EventSpec::new(
            "theme.gone",
            "A theme somebody made was taken away: heard by them alone, and by whoever may read themes where it \
             was offered to everybody.",
        )
        .field("owner", String, "whose theme it was, as an actor")
        .field("theme", String, "the theme's id")
        .field("offered", Bool, "whether it was offered to everybody"),
        EventSpec::new("theme.chosen", "Somebody chose another theme: heard by them alone.")
            .field("owner", String, "who chose, as an actor")
            .field("theme", Any, "the theme's id, or nothing for the usual one"),
        EventSpec::new("theme.offered", "A theme was offered to everybody, beside the ones that ship.")
            .field("owner", String, "whose theme it is, as an actor")
            .field("theme", Object, "the theme as it now is")
            .field("by", String, "who offered it, as an actor"),
        EventSpec::new(
            "theme.withdrawn",
            "A theme offered to everybody was withdrawn, and is its owner's alone again.",
        )
        .field("owner", String, "whose theme it is, as an actor")
        .field("theme", String, "the theme's id")
        .field("by", String, "who withdrew it, as an actor"),
        EventSpec::new(
            "arranged.kept",
            "Somebody changed how they arranged the side panel (their groups of channels, the channels pinned to \
             the top, what is pinned in Resources) or a channel's Tools panel (its own tabs they keep, the tabs \
             they pinned there, a channel's they hid), or a project's new channel was put at the end of the group \
             where they keep that project's other channels: heard by them alone.",
        )
        .field("owner", String, "whose arrangement it is, as an actor")
        .field(
            "arrangement",
            Object,
            "the arrangement as it now is: its groups, each an id, a name and its channels; the channels pinned; \
             the addresses of the things pinned; and, where said, the Tools panel's tabs kept, pinned and hidden",
        )
        .field("nth", Int, "how many times it has been written, which grows with each write"),
        EventSpec::new(
            "drafted.kept",
            "Somebody changed a view of a table everybody sees and kept the change to themselves until it is saved, \
             or it was saved, reset, or its view renamed or taken away: heard by them alone.",
        )
        .field("owner", String, "whose draft it is, as an actor")
        .field("project", String, "the project of the table")
        .field("name", String, "the table")
        .field("view", String, "the view it is a draft of, by its name")
        .field("kept", Bool, "a draft is kept of it now; false where none is"),
        EventSpec::new(
            "clock.kept",
            "Somebody changed how a time is written for them (the zone and whether on a clock of twelve hours or \
             twenty-four): heard by them alone.",
        )
        .field("owner", String, "whose setting it is, as an actor")
        .field("clock", Object, "the setting as it now is: the zone by its name, and `12h` or `24h`")
        .field("nth", Int, "how many times it has been written, which grows with each write"),
        EventSpec::new(
            "appearance.kept",
            "Somebody changed how what they read looks for them (the size of its text, its width, and light or \
             dark): heard by them alone.",
        )
        .field("owner", String, "whose setting it is, as an actor")
        .field("appearance", Object, "the setting as it now is: `text`, `width`, `colour`, `contents`, `typeface`, `folds`, `page`, `rows`, `writing`, `links` and `attaching`, each a word")
        .field("nth", Int, "how many times it has been written, which grows with each write"),
        EventSpec::new(
            "grant.given",
            "A person gave an agent leave to post words in one channel, addressed to one member there, for them \
             (decision 0029): heard by them, the agent and whoever manages the factory.",
        )
        .field("grant", String, "the grant's id")
        .field("giver", String, "who gave it, as an actor")
        .field("giver_name", String, "what they were called")
        .field("agent", String, "the agent it was given to, by its name")
        .field("channel", String, "the channel it is for, by its id")
        .field("channel_name", String, "what that channel was called")
        .field("naming", String, "whom a message under it addresses: the word after the `@`")
        .field("why", String, "why it was given, as its giver said; empty where they said nothing")
        .maybe("until", Int, "when it ends by itself, in milliseconds since the epoch; never, where there is none")
        .maybe("uses", Int, "how many uses it holds; any number, where there is none")
        .maybe("ends_when", Object, "a card or a record, and a field's value it ends at once that is reached"),
        EventSpec::new(
            "grant.withdrawn",
            "A grant was withdrawn by its giver or by whoever manages the factory, and is used no more: heard by \
             its giver, its agent and whoever manages the factory.",
        )
        .field("grant", String, "the grant's id")
        .field("giver", String, "who gave it, as an actor")
        .field("giver_name", String, "what they were called")
        .field("agent", String, "the agent it was given to")
        .field("channel", String, "the channel it was for")
        .field("channel_name", String, "what that channel was called")
        .field("naming", String, "whom it addressed")
        .field("by", String, "who withdrew it, as an actor"),
        EventSpec::new(
            "grant.ended",
            "A grant ended by itself, worked out where it was read: at its date, after its uses, at its \
             condition, or because its giver, its agent or its channel went. Heard as a grant given is.",
        )
        .field("grant", String, "the grant's id")
        .field("giver", String, "who gave it, as an actor")
        .field("giver_name", String, "what they were called")
        .field("agent", String, "the agent it was given to")
        .field("channel", String, "the channel it was for")
        .field("channel_name", String, "what that channel was called")
        .field("naming", String, "whom it addressed")
        .field("why", String, "why: `its date`, `its uses`, `its condition`, or what went"),
        EventSpec::new(
            "grant.used",
            "An agent used a grant: a message it posts under it was let through and counted, before it is \
             written. Heard as a grant given is.",
        )
        .field("grant", String, "the grant's id")
        .field("giver", String, "who gave it, as an actor")
        .field("giver_name", String, "what they were called")
        .field("agent", String, "the agent that used it")
        .field("channel", String, "the channel it is for")
        .field("channel_name", String, "what that channel was called")
        .field("naming", String, "whom the message addresses")
        .field("use", String, "the use's id, which the grant's uses list")
        .field("used", Int, "how many uses it has had, this one among them"),
        EventSpec::new(
            "keymap.kept",
            "Somebody changed the keys they bound to the client's commands themselves, or turned Vim mode on or \
             off: heard by them alone.",
        )
        .field("owner", String, "whose keymap it is, as an actor")
        .field("keymap", List, "the keymap as it now is: sections, each a `context` and its `bindings` of keys to a command, or to null")
        .field("vim", Bool, "whether Vim mode is on")
        .field("nth", Int, "how many times it has been written, which grows with each write"),
        EventSpec::new(
            "note.kept",
            "Somebody kept, changed or cleared their private note on a member, or it went with the member: heard by \
             its writer alone, and never with its words.",
        )
        .field("owner", String, "whose note it is, as an actor: its writer")
        .field("member", String, "whom it is about, as an actor")
        .field("kept", Bool, "a note is kept now; false where it was cleared")
        .field("nth", Int, "how many times it has been written, which grows with each write"),
    ];
    // What is said of an account is the owner's to hear; what is said of
    // themes is for whoever may read their own, and each event of one
    // that is somebody's alone is held to them by what it takes
    // (`crate::themes`).
    behaviour::events::heard(
        all,
        &[
            ("identity", "admin"),
            // Who is in a group is read as who has an account here is
            // (`/people`); what a group holds is the factory's manager's.
            ("identity.group", "channels:read"),
            ("identity.group.held", "admin"),
            // One's own elevation is heard by oneself alone, by what each
            // event takes (`member:own:<actor>`), as anybody signed in;
            // the record of everybody's is read by `admin`.
            ("identity.elevation", "inbox:read"),
            ("identity.elevation.minutes", "admin"),
            ("identity.elevation.did", "admin"),
            ("theme", crate::themes::READ),
            ("arranged", crate::arranged::READ),
            // One's own draft of a view is heard as the tables it is of are listed.
            ("drafted", "projects:read"),
            ("clock", crate::clocked::READ),
            ("appearance", crate::appearance::READ),
            ("keymap", crate::keymap::READ),
            // A grant's is heard by its giver, its agent and `admin` alone, by what each event takes.
            ("grant", crate::granted::HEARS),
            ("note", crate::noted::READ),
        ],
    )
}
