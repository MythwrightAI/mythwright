//! Every place that reads what kind an actor is from what stands before
//! its `:`, listed with what it makes of a conductor.
//!
//! A conductor's actor is `conductor:<project>`, or `conductor:@` for the
//! factory's: a kind no reader written before it knew. Each reader sends
//! a kind it does not know down some arm of its own, and a conductor is
//! neither a person nor an agent, so each was read for which arm that is,
//! and each says why that is right, those that were not having been
//! changed to know it (card 859, C4). The source is read, so a reader written later
//! fails here until somebody has decided what it makes of a conductor and
//! said so in [`READERS`].
//!
//! What is counted, a line at a time, comments left out:
//!
//! - Rust under `crates/*/src`: `strip_prefix` and `starts_with` of
//!   `agent:`, `user:`, `bot:`, `device:` and `council:`; every
//!   `split_once(':')` and `split(':')`; and a call of `talk`'s
//!   `channels::kind_of`, by that path or in a file that brings it in by
//!   a `use` (other crates have a `kind_of` of their own that reads no
//!   actor, and its `fn` is not a call). A split is counted wherever it
//!   is, actor or not: which it splits is decided by reading it, so a
//!   file whose splits read no actor is listed as [`NOT_AN_ACTOR`] rather
//!   than the pattern being narrowed, which would pass by a new reader
//!   whose actor is in a variable of another name.
//! - TypeScript under `ui/src` (tests left out, which read nothing that
//!   ships): `actorKind(` and `isBot(` but their `function`s, `startsWith`
//!   of the same prefixes and of `conductor:`, `kind === 'bot'`,
//!   `kind !== 'bot'` (which `author_kind` and `one.kind` are counted under
//!   too), and every `indexOf(':')` and `split(':')`, which the client
//!   reads an actor's kind or its tail by as often as by a prefix. Those
//!   are counted wherever they are, as a split in Rust is, and a file
//!   whose splits read no actor is listed as [`NOT_AN_ACTOR`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The prefixes an actor's kind is read by.
const KINDS: [&str; 5] = ["agent", "user", "bot", "device", "council"];

// What a reader does with a kind it does not know, where that is right
// for a conductor.

const NOT_AN_ACTOR: &str = "splits something that is no actor (a scope's area, a time of day, an \
                            address, a thread's or a key's `kind:thing`, a `name: value` line): no \
                            actor is read";
const NO_AGENT: &str = "asks for an agent by `agent:` and passes over anybody else, or names them as \
                        they are said: a conductor is no agent";
const NO_PERSON: &str = "asks for a person by `user:` and passes over or refuses anybody else: a \
                         conductor is no person";
const PERSON_OR_AGENT: &str = "takes a person or an agent and refuses or passes over any other kind \
                               (a box, a conversation, a channel's managers, who comes in by what \
                               they say): a conductor is neither";
const TAIL_AS_NAME: &str = "names somebody nobody holds by what follows the `:`: a conductor is \
                            called by its project's id (`@`, the factory's), shown and never given \
                            or refused anything";
const AS_THE_FACTORY: &str = "refuses or counts only an agent (and a person where asked) and takes \
                              any other kind as the factory's own doing, as `system` is: a conductor \
                              is a program of the factory's, holding no board scope of its own";
const KEPT_AS_SAID: &str = "keeps the kind as the actor says it (`conductor`), and nothing reads it \
                            as a person or an agent";
const HOLDS_NOTHING: &str = "looks up a person, a key or an agent and answers nobody, holding \
                             nothing, for any other kind: a conductor holds only what it runs with";
const MEMBERED: &str = "a conductor on a card is said as `conductor`, with the bots, and is offered \
                           no person's notify; the factory's bot on a card it moved is its project's \
                           conductor";
const HEARD_BY_HANDLE: &str = "what names a bot, a council or a conductor of the channel is matched by the \
                        handle its name makes, so a conductor named (`@shop-conductor`) answers by \
                        itself and no agent takes it up; only a person's reply asks or tells \
                        whoever said what it answers, and none where a conductor said it; and a council \
                        that does not run is said so under what a person or an agent said, never under \
                        what a conductor said, which is the factory's own note";
const CLIENT_AS_A_BOT: &str = "reads `actorKind` (or the daemon's `kind`) and takes a conductor \
                               (`conductor`) as a bot by `isBot`: shown, sorted, grouped and counted \
                               with the bots, said as `conductor` where a kind is said, never as a \
                               person";
const CLIENT_NO_BOT_COUNTED: &str = "counts who is in a channel or a conversation but its bots, and \
                                     leaves a conductor out with them (`isBot`)";
const CLIENT_FACE: &str = "a face in the colour of the kind `actorKind` says, a conductor's as a \
                           bot's (`.avatar.conductor`), and pressed, read about as the bot \
                           (`readAbout`)";

/// Each file with readers of an actor's kind (its path from the top of
/// the repository), how many lines read one, and what they make of a
/// conductor.
const READERS: &[(&str, usize, &str)] = &[
    (
        "crates/conducting/src/answer.rs",
        1,
        "who else is told when the factory's own conductor fails (its setting `told_also`): only a person (`user:<id>`) \
         or an agent (`agent:<name>`) is kept; anything else, a conductor (`conductor:<project>`) among it, is no one \
         to tell and is dropped",
    ),
    (
        "crates/conducting/src/told.rs",
        1,
        "a conductor answers under a message an agent said (card 1480): a message said by anybody else, a conductor \
         (`conductor:<project>`) among them, is refused",
    ),
    (
        "ui/src/projectmade.ts",
        1,
        "who made a project, said on its page: an agent by its name and a key by its id; anything else, a conductor \
         (`conductor:<project>`) among it, is said as it is written, and a person as `you` or `somebody else`",
    ),
    (
        "crates/folders/src/renamed.rs",
        1,
        "a project's own conductor (`conductor:<project>`) is named by the project's id, so a change of the id \
         carries it, as an instance's principal, a member and an actor who applied; no other kind is read",
    ),
    (
        "crates/agents/src/askedby.rs",
        2,
        "a person or an agent asking is held to what it opens; the factory, a conductor and whatever asks for nobody in particular are not",
    ),
    (
        "crates/agents/src/away.rs",
        1,
        "the away note is said only to a person or another agent who named it; a conductor (the channel's \
         speaker answering an ask, or a blueprint's step said as it) waits on no answer, and says nothing that \
         is noted",
    ),
    (
        "crates/agents/src/carded.rs",
        3,
        "an agent's word is its asking; anybody else is read by `talked::Speaker::of` (a conductor: \
         the factory where it says something itself, and the conductor asking on its own leave where a \
         blueprint it applied says it), and named by the tail where nobody holds it; a person's reply \
         asks the agent whose comment it answers, a conductor's comment answered asks nobody",
    ),
    (
        "crates/agents/src/chosen.rs",
        2,
        "whose work a seat looks at is an agent named, or a card's assignee where it names one (`agent:`); a \
         conductor, a person or anybody else named there worked nothing a program did, so no program is kept out",
    ),
    (
        "crates/agents/src/discussing.rs",
        3,
        "`may_start` counts a conductor's messages with the bots', never the agents' turns an hour; \
         the `user:` filters are right",
    ),
    ("crates/agents/src/door.rs", 1, NO_AGENT),
    (
        "crates/agents/src/reacting.rs",
        2,
        "reads which agent an instance brings up from what it holds (`agent:<name>`), a slot's name and no \
         actor's, both where it gives an agent what it activates and where it lists that; a conductor holds no \
         agent",
    ),
    (
        "crates/agents/src/given.rs",
        1,
        "tells a card's assignee only where the keeper holds it external, by `agent:`; a conductor given a \
         card is no agent and is told nothing, and a conductor giving one is named as the history names it",
    ),
    ("crates/agents/src/heard.rs", 8, HEARD_BY_HANDLE),
    (
        "crates/agents/src/unheard.rs",
        2,
        "a council of the channel is found by its own kind (`council:<name>`) and its seats are said by name \
         (`agent:` or `person:`): a conductor is none of these, and is never taken for a council or a seat",
    ),
    ("crates/agents/src/holding.rs", 2, NOT_AN_ACTOR),
    (
        "crates/agents/src/named.rs",
        1,
        "only a person's comment on a row of a table that asks nobody is said to have named an agent that was not \
         asked (card 1245): a conductor's, as an agent's or a bot's, is said of nobody",
    ),
    ("crates/agents/src/kept.rs", 1, NO_AGENT),
    ("crates/agents/src/lead.rs", 1, NO_AGENT),
    ("crates/agents/src/lib.rs", 2, NO_AGENT),
    ("crates/agents/src/present.rs", 1, NO_AGENT),
    ("crates/agents/src/projectheld.rs", 1, NO_PERSON),
    ("crates/agents/src/removed.rs", 1, NO_AGENT),
    (
        "crates/agents/src/topical.rs",
        4,
        "a person's words ask the agent that spoke last, or whose reply they answer, an agent's ask \
         nobody; anybody else's ask only the agents they name; only a person's naming one that is not up is said \
         not to have asked it (card 1245), so a conductor's is said of nobody",
    ),
    ("crates/channelled/src/conversed.rs", 2, PERSON_OR_AGENT),
    (
        "crates/api/src/granted.rs",
        1,
        "a grant's giver is a person (`user:`), whose account is asked after; a conductor gives none, and a giver that is \
         no account is gone",
    ),
    (
        "crates/api/src/routes/granted.rs",
        1,
        "the member a grant addresses: a person by their handle, any other (an agent, a council, a conductor) by what \
         follows its kind",
    ),
    ("crates/api/src/routes/grouped.rs", 1, NO_AGENT),
    ("crates/channelled/src/kept.rs", 1, PERSON_OR_AGENT),
    ("crates/api/src/routes/membered.rs", 9, MEMBERED),
    ("crates/api/src/routes/members.rs", 1, NO_AGENT),
    // A private note is on a person or an agent, and on nothing else (card 1279).
    ("crates/api/src/routes/noted.rs", 1, PERSON_OR_AGENT),
    (
        "crates/api/src/routes/fleetheld.rs",
        4,
        "the board's work is held for a person and for an agent; a conductor is neither, and is held to nothing here. An agent \
         a conductor brought in is left out of those that open more than their maker (card 1517): a conductor is nobody \
         whose reach says who asked for it",
    ),
    (
        "crates/api/src/routes/outside.rs",
        1,
        "a device's actor says which device said it; anybody else's says none",
    ),
    ("crates/api/src/routes/rows.rs", 1, NOT_AN_ACTOR),
    ("crates/channelled/src/channels.rs", 1, PERSON_OR_AGENT),
    ("crates/behaviour/src/at.rs", 1, NOT_AN_ACTOR),
    ("crates/behaviour/src/topics.rs", 1, NOT_AN_ACTOR),
    (
        "crates/blocks/src/council.rs",
        3,
        "a council's seat as its settings write it (`agent:`, `person:`, `bot:`), an asker (`agent:` only) \
         and a `label: word` line; a seat or an asker of any other kind is refused, and a conductor is \
         neither",
    ),
    ("crates/commanded/src/compare.rs", 1, NOT_AN_ACTOR),
    ("crates/commanded/src/followed.rs", 1, TAIL_AS_NAME),
    ("crates/commanded/src/follows.rs", 1, NOT_AN_ACTOR),
    ("crates/commanded/src/topics.rs", 1, NO_AGENT),
    ("crates/cli/src/outlined.rs", 2, NOT_AN_ACTOR),
    ("crates/deciding/src/chain.rs", 2, NO_AGENT),
    ("crates/deciding/src/chosen.rs", 1, NOT_AN_ACTOR),
    ("crates/deciding/src/contested/scores.rs", 1, NOT_AN_ACTOR),
    ("crates/deciding/src/finished.rs", 2, NOT_AN_ACTOR),
    ("crates/deciding/src/path/been.rs", 1, NO_AGENT),
    (
        "crates/deciding/src/rules.rs",
        5,
        "`a_person` is a `user:` assignee and no program: an agent, a bot, a council or a conductor \
         given a card does not make it a person's; `an_agent`, `Driver::of` and the rule lines are \
         right",
    ),
    ("crates/deciding/src/spent.rs", 4, NOT_AN_ACTOR),
    ("crates/deciding/src/timed.rs", 1, AS_THE_FACTORY),
    ("crates/design/src/merged.rs", 1, NOT_AN_ACTOR),
    ("crates/design/src/site.rs", 1, NOT_AN_ACTOR),
    (
        "crates/environments/src/members.rs",
        2,
        "a word is an agent or a person found by id, name or email, and anything else is refused as \
         nobody",
    ),
    ("crates/environments/src/project.rs", 1, NO_PERSON),
    ("crates/forms/src/lib.rs", 1, NO_PERSON),
    ("crates/gateway/src/invited.rs", 1, NOT_AN_ACTOR),
    ("crates/journal/src/metrics.rs", 2, NOT_AN_ACTOR),
    ("crates/kernel/src/addressed.rs", 1, NOT_AN_ACTOR),
    ("crates/kernel/src/bookmarks.rs", 1, NOT_AN_ACTOR),
    ("crates/kernel/src/contents.rs", 2, NOT_AN_ACTOR),
    ("crates/kernel/src/following.rs", 2, NOT_AN_ACTOR),
    ("crates/kernel/src/git.rs", 1, NOT_AN_ACTOR),
    ("crates/kernel/src/members.rs", 2, NO_AGENT),
    ("crates/kernel/src/parts.rs", 1, AS_THE_FACTORY),
    ("crates/kernel/src/pinned.rs", 1, NOT_AN_ACTOR),
    ("crates/kernel/src/principal.rs", 6, NOT_AN_ACTOR),
    (
        "crates/kernel/src/talked.rs",
        1,
        "a person, a key or a conductor running a blueprint's step is the conductor asking, any other \
         kind as the factory's own doing, as `system` is; a conductor saying something itself is the factory",
    ),
    ("crates/paged/src/topics.rs", 1, NOT_AN_ACTOR),
    ("crates/paged/src/topics/cover.rs", 1, NOT_AN_ACTOR),
    ("crates/kernel/src/worded.rs", 2, NO_AGENT),
    ("crates/manual/src/guides.rs", 1, NOT_AN_ACTOR),
    ("crates/manual/src/routes.rs", 2, NOT_AN_ACTOR),
    ("crates/pages/src/document.rs", 2, NOT_AN_ACTOR),
    ("crates/people/src/clocked.rs", 1, NO_PERSON),
    (
        "crates/people/src/groups.rs",
        4,
        "a group's member is a person or an agent and any other is refused; one line splits a \
         scope's area",
    ),
    ("crates/people/src/handle.rs", 1, HOLDS_NOTHING),
    ("crates/people/src/noted.rs", 1, PERSON_OR_AGENT),
    (
        "crates/people/src/membered.rs",
        5,
        "a member is a person, an agent or a group, and any other is refused; a project made by a conductor \
         names nobody on it, and an event a conductor said opens nothing by it, since a conductor is no member \
         of anything (decision 0012)",
    ),
    (
        "crates/people/src/holders.rs",
        2,
        "looks up a person, a key or an agent and answers nobody, holding nothing, for any other kind: a \
         conductor holds only what it runs with; and who did something, by name (`who`, out of \
         `studio::history`), names somebody nobody holds by what follows the `:`: a conductor is called by \
         its project's id (`@`, the factory's), shown and never given or refused anything",
    ),
    ("crates/places/src/commit.rs", 2, NOT_AN_ACTOR),
    ("crates/places/src/merged.rs", 1, NOT_AN_ACTOR),
    ("crates/ran/src/pages.rs", 1, NOT_AN_ACTOR),
    ("crates/requests/src/written.rs", 1, NOT_AN_ACTOR),
    // An address's type before its `:` (`agent:<name>` names a slot by its name); a conductor has no address of its own.
    ("crates/resources/src/addresses.rs", 1, NOT_AN_ACTOR),
    ("crates/search/src/files.rs", 1, NOT_AN_ACTOR),
    ("crates/search/src/sources.rs", 1, TAIL_AS_NAME),
    ("crates/served/src/guard.rs", 1, NOT_AN_ACTOR),
    ("crates/served/src/removed.rs", 1, NO_AGENT),
    ("crates/served/src/sitetopics.rs", 1, NOT_AN_ACTOR),
    (
        "crates/served/src/told.rs",
        2,
        "whether a box's owner may be told takes any kind but an agent for a person, and is asked \
         only of an owner, a person or an agent (`inbox::owns`), never a conductor; a name is the \
         tail where nobody holds it",
    ),
    ("crates/settings/src/followed.rs", 2, NOT_AN_ACTOR),
    ("crates/setup/src/fenced.rs", 1, NO_PERSON),
    ("crates/setup/src/followed.rs", 1, NO_AGENT),
    ("crates/shaped/src/sheet.rs", 1, NOT_AN_ACTOR),
    (
        "crates/acting/src/actions.rs",
        3,
        "only an agent's work is said to be an agent's; asked what somebody holds, any kind but an \
         agent asked of as a person is looked up, and a conductor is found holding nothing",
    ),
    ("crates/studio/src/assigned.rs", 1, NO_AGENT),
    ("crates/studio/src/board/moving.rs", 1, KEPT_AS_SAID),
    ("crates/studio/src/documents.rs", 1, NOT_AN_ACTOR),
    ("crates/studio/src/mockups.rs", 1, NOT_AN_ACTOR),
    ("crates/studio/src/pressed.rs", 1, AS_THE_FACTORY),
    (
        "crates/acting/src/questioned.rs",
        2,
        "a person or an agent has a handle and an agent asks; anybody else has none, and what they \
         ask the factory's bot says",
    ),
    (
        "crates/talk/src/invited.rs",
        2,
        "only a person is invited to a channel or told they were added, in their box; a conductor, as a bot, is \
         added as one always was, and an agent brought in by its own door",
    ),
    ("crates/talk/src/actions.rs", 1, "the tail of a `bot:` or `council:` actor it has just made itself"),
    (
        "crates/talk/src/bots.rs",
        3,
        "a channel's bots are its members of kind `bot`, `council` or `conductor`, each read by its \
         kind, a conductor named by its name and run by its project's live `std/conductor`, and \
         listed first",
    ),
    (
        "crates/talk/src/channels.rs",
        5,
        "`kind_of` itself, which reads a conductor as `conductor`; said as `author_kind` as it is, \
         only a person manages, and a project's conductor is renamed with the bot, by the project its \
         tail names",
    ),
    (
        "crates/talk/src/said.rs",
        1,
        "only a person comes into a channel by what they say under the membership turn; a conductor, \
         as a bot, is in it already or brought in as the bot is",
    ),
    (
        "crates/talk/src/commented.rs",
        2,
        "only a person's reply (a key's maker's) tells whoever said what it answers, and only a person or an \
         agent the factory does not start, who have a box: a conductor is neither",
    ),
    ("crates/talk/src/conversed.rs", 2, PERSON_OR_AGENT),
    (
        "crates/talk/src/reading.rs",
        1,
        "what the factory's bot said lately: under each name it had, and as each project's conductor \
         (`conductor:`), which it is in that project's channels",
    ),
    ("crates/talk/src/discussed.rs", 2, NO_PERSON),
    ("crates/talk/src/door.rs", 4, PERSON_OR_AGENT),
    ("crates/talk/src/inbox.rs", 1, PERSON_OR_AGENT),
    ("crates/talk/src/inboxed.rs", 4, PERSON_OR_AGENT),
    ("crates/talk/src/joined.rs", 3, PERSON_OR_AGENT),
    ("crates/talk/src/kept.rs", 2, NO_AGENT),
    ("crates/talk/src/managed.rs", 3, PERSON_OR_AGENT),
    (
        "crates/talk/src/notices.rs",
        3,
        "only a person's box is shelved as a person's; two lines split a notice's `what:field`",
    ),
    ("crates/talk/src/noticing.rs", 1, NOT_AN_ACTOR),
    ("crates/talk/src/saved.rs", 1, NO_PERSON),
    ("crates/talk/src/telling.rs", 3, PERSON_OR_AGENT),
    ("crates/told/src/printed.rs", 1, TAIL_AS_NAME),
    ("crates/topics/src/followed.rs", 1, NO_AGENT),
    ("crates/topics/src/lib.rs", 1, TAIL_AS_NAME),
    ("crates/topics/src/picked.rs", 1, NO_AGENT),
    ("crates/topics/src/shelf.rs", 1, NOT_AN_ACTOR),
    ("crates/typed/src/contract/changing.rs", 1, NOT_AN_ACTOR),
    ("crates/typed/src/declared.rs", 1, NOT_AN_ACTOR),
    ("crates/typed/src/documents.rs", 2, NOT_AN_ACTOR),
    ("crates/typed/src/mockups.rs", 1, NOT_AN_ACTOR),
    ("crates/windowed/src/files.rs", 1, NOT_AN_ACTOR),
    (
        "crates/work/src/guarded.rs",
        2,
        "a gate's `who` names movers by kind: `person`, `agent` and `key` are a person, an agent or a key moving a \
         card themselves, so a conductor is none of them and passes a gate only where the row names it whole \
         (`conductor:<project>`)",
    ),
    ("crates/work/src/named.rs", 1, NO_AGENT),
    (
        "ui/src/actornamed.ts",
        1,
        "names a project's conductor (`conductor:`) by its project and the bot, \"Shop conductor\", where a page \
         holds only its actor; any other kind is left to whoever asks",
    ),
    (
        "ui/src/analytics.ts",
        1,
        "the factory's own (`system`) is shown as its bot, and a conductor by its face and the word \
         `conductor`, an agent as one, anybody else as a person",
    ),
    (
        "ui/src/app.tsx",
        3,
        "a channel's members are shown in groups by `actorKind`, a conductor among the bots \
         (`isBot`) with the bots' mark",
    ),
    (
        "ui/src/assigned.ts",
        2,
        "an assignee by the kind before its `:`: a conductor said by its project's name and \
         `conductor`, one of a kind it does not know by its actor, as nobody's",
    ),
    (
        "ui/src/cardactions.ts",
        1,
        "who pressed by the name the press was kept with, the tail of the actor only where none was",
    ),
    ("ui/src/cardmembers.ts", 1, CLIENT_AS_A_BOT),
    ("ui/src/changed.ts", 1, "only an agent signed in is refused; a conductor never signs in to the client"),
    ("ui/src/compare.ts", 1, NOT_AN_ACTOR),
    ("ui/src/compared.ts", 1, NOT_AN_ACTOR),
    (
        "ui/src/conductors.ts",
        1,
        "the place a conductor's actor is of, `conductor:<project>` or `conductor:@`, and nothing of any other",
    ),
    ("ui/src/conversed.ts", 2, CLIENT_NO_BOT_COUNTED),
    (
        "ui/src/council.ts",
        5,
        "a council's seat as written (`person:`, `bot:`) by its kind and tail, the agents among a channel's \
         members that sit on its council, its captain as its `reporter` says it (`agent:<name>`), and whether a \
         seat's agent is a member of the asking channel (card 1334); a conductor is no seat and no captain",
    ),
    ("ui/src/decided.ts", 1, NO_AGENT),
    ("ui/src/designsite.ts", 1, NOT_AN_ACTOR),
    ("ui/src/direct.ts", 3, CLIENT_NO_BOT_COUNTED),
    ("ui/src/elevate.ts", 1, NOT_AN_ACTOR),
    (
        "ui/src/envmembers.ts",
        1,
        "an environment's members are people and agents only (`environments::members::named`)",
    ),
    ("ui/src/envrules.ts", 1, NO_PERSON),
    (
        "ui/src/following.ts",
        2,
        "a followed line's place `kind:thing`, and who changed what is followed named by the tail of \
         their actor, a conductor by its project's id",
    ),
    ("ui/src/heldin.ts", 1, NOT_AN_ACTOR),
    ("ui/src/holds.ts", 2, NOT_AN_ACTOR),
    (
        "ui/src/inbox.ts",
        1,
        "who a line is from by the name its message says (a conductor's `Shop conductor`), the tail \
         of the actor only where none is said",
    ),
    ("ui/src/journey.ts", 2, NO_AGENT),
    ("ui/src/kept.ts", 1, NO_PERSON),
    ("ui/src/keymoves.ts", 1, NOT_AN_ACTOR),
    ("ui/src/library.ts", 2, NOT_AN_ACTOR),
    ("ui/src/linemarks.ts", 1, NOT_AN_ACTOR),
    ("ui/src/managed.ts", 2, NO_PERSON),
    (
        "ui/src/members.ts",
        1,
        "keeps the kind `actorKind` says, a conductor listed as `conductor` before the bots, and takes \
         `system` for nobody",
    ),
    (
        "ui/src/mentions.ts",
        6,
        "a conductor is offered with the bots, written to by the word its name is written as \
         (`@shop-conductor`, `handleOfMember`), and said to take the bot's commands; the `user` \
         filters are right",
    ),
    ("ui/src/mockups.ts", 1, NOT_AN_ACTOR),
    ("ui/src/namedhere.ts", 1, NOT_AN_ACTOR),
    ("ui/src/noticeof.ts", 1, NOT_AN_ACTOR),
    (
        "ui/src/ordered.ts",
        1,
        "groups rows by an actor field and names a group by the tail of its actor: a conductor by its \
         project's id, as a key's or a bot's is by theirs",
    ),
    ("ui/src/outline.ts", 3, NOT_AN_ACTOR),
    ("ui/src/pagecover.ts", 1, NOT_AN_ACTOR),
    ("ui/src/pageicon.ts", 1, NOT_AN_ACTOR),
    (
        "ui/src/peoplegroups.ts",
        1,
        "a group's member is a person or an agent (`people::groups` refuses any other), shown by its \
         actor where it is not known",
    ),
    ("ui/src/peopletyping.ts", 1, NO_PERSON),
    ("ui/src/present.ts", 1, "people first: an agent, a bot and a conductor (`isBot`) after them"),
    ("ui/src/queried.ts", 1, NOT_AN_ACTOR),
    (
        "ui/src/seatchannels.ts",
        1,
        "the councils among a channel's members (`council:<name>`), whose seat channels are drawn under them; a \
         conductor is no council",
    ),
    (
        "ui/src/stamps.ts",
        2,
        "a conductor by its project's name and the bot's (`conductorName`), anybody else nobody names \
         by what follows the `:`",
    ),
    (
        "ui/src/store.ts",
        1,
        "asks for the speaker again only where a bot joined; a conductor is not the speaker",
    ),
    ("ui/src/tryroute.ts", 1, NOT_AN_ACTOR),
    (
        "ui/src/unreadkinds.ts",
        2,
        "counts a conductor among the factory's tools beside its bot and what the factory wrote (`isBot`), never \
         among people and agents (card 1478)",
    ),
    (
        "ui/src/util.ts",
        7,
        "`actorKind` itself, which reads `conductor:` as `conductor`; `isBot`, which takes it as a \
         bot; `conductorName`, which names it by its project",
    ),
    (
        "ui/src/views/activity.tsx",
        1,
        "who did something to a process by the name `actorNamed` knows (a conductor's `Shop conductor`), the tail \
         of the actor only where none is known",
    ),
    ("ui/src/views/addcouncil.tsx", 1, "holds a name taken by anybody but a person, a conductor's tail too"),
    ("ui/src/views/anchored.tsx", 1, NO_PERSON),
    (
        "ui/src/views/botdone.tsx",
        1,
        "reads again what the factory's bot did on what a bot or a conductor (`isBot`) says, the bot \
         speaking as its project's conductor in a project's channels",
    ),
    ("ui/src/views/cardactions.tsx", 1, "the kind of whoever is signed in, which a conductor never is"),
    (
        "ui/src/views/cardform.tsx",
        1,
        "who added a card, where its history does not say, as the kind its creator's actor says \
         (`conductor`)",
    ),
    (
        "ui/src/views/cardmembers.tsx",
        2,
        "a card's bot or conductor (`isBot`) is offered no role or Settings; the other line splits a \
         thread's `kind:card`",
    ),
    ("ui/src/views/channel.tsx", 8, CLIENT_AS_A_BOT),
    // The composer that came out of the channel's view (card 1168): who is offered after `@`, and who the agents pill
    // lists, a project's conductor among the bots, as the channel's view did before.
    ("ui/src/views/composer.tsx", 2, CLIENT_AS_A_BOT),
    ("ui/src/views/context.tsx", 6, CLIENT_AS_A_BOT),
    ("ui/src/views/conversed.tsx", 1, CLIENT_NO_BOT_COUNTED),
    (
        "ui/src/views/inboxpage.tsx",
        3,
        "a line from a conductor is said by the name its message says and marked the project's \
         conductor, one from the bot marked the factory's bot",
    ),
    ("ui/src/views/journey.tsx", 2, CLIENT_FACE),
    ("ui/src/views/keptdoor.tsx", 1, CLIENT_NO_BOT_COUNTED),
    ("ui/src/views/mentioned.tsx", 1, "says only of a bot that it takes commands"),
    ("ui/src/views/outline.tsx", 1, NOT_AN_ACTOR),
    ("ui/src/views/participants.tsx", 4, CLIENT_AS_A_BOT),
    ("ui/src/views/present.tsx", 2, CLIENT_AS_A_BOT),
    ("ui/src/views/projecttree.tsx", 2, NOT_AN_ACTOR),
    ("ui/src/views/replies.tsx", 1, NO_PERSON),
    (
        "ui/src/views/seen.tsx",
        4,
        "reads about nobody of kind `system`; a conductor is read about as the factory's bot \
         (`BotSeen`), said to be its project's and written to by its name now",
    ),
    ("ui/src/views/table.tsx", 2, CLIENT_FACE),
    (
        "ui/src/views/toolsback.tsx",
        1,
        "a member by the name the channel has them under, the tail of the actor only where it has none",
    ),
    (
        "ui/src/views/topicdrawer.tsx",
        2,
        "somebody by the name the people read give them, an agent by its, a conductor by its \
         project's and the bot's (`conductorName`); only anybody else is `somebody no longer here`",
    ),
    (
        "ui/src/views/who.tsx",
        6,
        "a conductor is pressed to be read about as a bot is (`isBot`), and shown pointed at as the \
         factory's own voice in its project's channels, written to by its name now",
    ),
    (
        "crates/work/src/discussed.rs",
        3,
        "a discussion is begun by a person and carried by agents; any other author begins and \
         carries none (the third line splits a form's `name: what for`)",
    ),
    ("crates/requested/src/rows.rs", 3, NOT_AN_ACTOR),
];

fn top() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file under `dir` whose name ends in one of `ends`.
fn files(dir: &Path, ends: &[&str], found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, ends, found);
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| ends.iter().any(|end| name.ends_with(end)))
        {
            found.push(path);
        }
    }
}

/// A path as [`READERS`] says it, the same on every system.
fn as_listed(path: &Path) -> String {
    let within = path.strip_prefix(top()).unwrap();
    within.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

fn comment(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("//") || line.starts_with("/*") || line.starts_with('*')
}

/// Whether a file of Rust calls `talk`'s `kind_of` by its bare name: it
/// is `channels.rs`, where it is written, or it brings it in by a `use`.
fn takes_kind_of(path: &str, text: &str) -> bool {
    path == "crates/talk/src/channels.rs"
        || ["use crate::channels::", "use talk::channels::"].iter().any(|used| {
            text.match_indices(used)
                .any(|(at, _)| text[at..].split(';').next().is_some_and(|said| said.contains("kind_of")))
        })
}

/// How many lines of a file of Rust read an actor's kind.
fn rust_readers(path: &str, text: &str) -> usize {
    let prefixed: Vec<String> = KINDS
        .iter()
        .flat_map(|kind| [format!("strip_prefix(\"{kind}:\")"), format!("starts_with(\"{kind}:\")")])
        .chain(["split_once(':')".to_string(), "split(':')".to_string()])
        .collect();
    let bare = takes_kind_of(path, text);
    let reads = |line: &str| {
        prefixed.iter().any(|one| line.contains(one.as_str()))
            || (line.contains("kind_of(")
                && !line.contains("fn kind_of")
                && (bare || line.contains("channels::kind_of(")))
    };
    text.lines().filter(|line| !comment(line) && reads(line)).count()
}

/// How many lines of a file of the client read an actor's kind, or what
/// follows its `:`.
fn client_readers(text: &str) -> usize {
    let mut said: Vec<String> = vec!["actorKind(".into(), "isBot(".into()];
    for kind in KINDS.iter().chain(&["conductor"]) {
        said.extend([format!("startsWith('{kind}:')"), format!("startsWith(\"{kind}:\")")]);
    }
    said.extend(
        [
            "kind === 'bot'",
            "kind !== 'bot'",
            "kind === \"bot\"",
            "kind !== \"bot\"",
            "indexOf(':')",
            "split(':')",
            "indexOf(\":\")",
            "split(\":\")",
        ]
        .map(String::from),
    );
    let written = ["function actorKind(", "function isBot("];
    let reads = |line: &str| {
        !written.iter().any(|one| line.contains(one)) && said.iter().any(|one| line.contains(one.as_str()))
    };
    text.lines().filter(|line| !comment(line) && reads(line)).count()
}

/// Every file that reads an actor's kind, by its path, and on how many lines.
fn found() -> BTreeMap<String, usize> {
    let top = top();
    let mut found = BTreeMap::new();
    let mut rust = Vec::new();
    for member in std::fs::read_dir(top.join("crates")).unwrap().flatten() {
        let src = member.path().join("src");
        if src.is_dir() {
            files(&src, &[".rs"], &mut rust);
        }
    }
    for path in rust {
        let (said, text) = (as_listed(&path), std::fs::read_to_string(&path).unwrap());
        let count = rust_readers(&said, &text);
        if count > 0 {
            found.insert(said, count);
        }
    }
    let mut client = Vec::new();
    files(&top.join("ui/src"), &[".ts", ".tsx"], &mut client);
    for path in client.iter().filter(|path| !path.to_string_lossy().ends_with(".test.ts")) {
        let count = client_readers(&std::fs::read_to_string(path).unwrap());
        if count > 0 {
            found.insert(as_listed(path), count);
        }
    }
    found
}

#[test]
fn every_reader_of_an_actors_kind_is_listed_with_what_it_makes_of_a_conductor() {
    let found = found();
    let listed: BTreeMap<&str, (usize, &str)> =
        READERS.iter().map(|(path, count, why)| (*path, (*count, *why))).collect();
    assert_eq!(listed.len(), READERS.len(), "a file is listed twice in READERS: list each once");
    let mut wrong = Vec::new();
    for (path, count) in &found {
        match listed.get(path.as_str()) {
            None => wrong.push(format!(
                "{path} reads what kind an actor is on {count} line(s) and is not listed: read each, \
                 decide what it makes of a conductor (`conductor:<project>`, neither a person nor an \
                 agent), and list it in READERS with why"
            )),
            Some((listed, _)) if listed != count => wrong.push(format!(
                "{path} reads what kind an actor is on {count} line(s), and READERS says {listed}: \
                 read what changed, say in its reason what a conductor comes to there, and make the \
                 count {count}"
            )),
            Some(_) => {}
        }
    }
    for path in listed.keys().filter(|path| !found.contains_key(**path)) {
        wrong.push(format!(
            "{path} is listed in READERS and reads no actor's kind any more (or is gone): take it off"
        ));
    }
    for (path, (_, why)) in &listed {
        if why.trim().is_empty() {
            wrong.push(format!("{path} is listed with no reason: say what it makes of a conductor"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
