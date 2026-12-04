//! Every place that reads what kind an actor is from what stands before
//! its `:`, listed with what it makes of a conductor.
//!
//! A conductor's actor is `conductor:<project>`, or `conductor:@` for the
//! factory's: a kind no reader written before it knew. Each reader sends
//! a kind it does not know down some arm of its own, and a conductor is
//! neither a person nor an agent, so each was read for which arm that is.
//! Those where it is right say why; those where it is not say "changed in
//! C4" and what is wrong. The source is read, so a reader written later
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
//!   ships): `actorKind(` but its `function`, `startsWith` of the same
//!   prefixes, and `kind === 'bot'`, `kind !== 'bot'`
//!   (which `author_kind` and `one.kind` are counted under too).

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
const MEMBERED_C4: &str = "changed in C4: `kind` of anything but an agent, a bot or a council falls \
                           to `person`, so a conductor on a card is said to be a person and offered \
                           a person's notify";
const HEARD_C4: &str = "changed in C4: what names a bot or a council of the channel is matched by \
                        kind `bot` or `council` and the actor's tail, so a conductor in a channel \
                        that is named is not heard as one that answers by itself";
const CLIENT_KIND_C4: &str = "changed in C4: `actorKind` reads `conductor:<project>` as `system`, \
                              the factory's own, and its callers key on `bot`";
const CLIENT_PERSON_C4: &str = "changed in C4: anything that is not an agent or a bot (here a \
                                conductor, read as `system` or as the daemon's `person`) is said, \
                                sorted or offered as a person";

/// Each file with readers of an actor's kind (its path from the top of
/// the repository), how many lines read one, and what they make of a
/// conductor.
const READERS: &[(&str, usize, &str)] = &[
    ("crates/agents/src/actions.rs", 1, NO_AGENT),
    ("crates/agents/src/assigned.rs", 1, NO_AGENT),
    (
        "crates/agents/src/carded.rs",
        2,
        "an agent's word is its asking; anybody else is read by `talked::Speaker::of` (a conductor: \
         the factory), and named by the tail where nobody holds it",
    ),
    (
        "crates/agents/src/discussing.rs",
        3,
        "changed in C4: `may_start` counts every kind but a person, a bot, a council and `system` \
         as an agent, so a conductor's messages take the agents' turns an hour; the `user:` filters \
         are right",
    ),
    ("crates/agents/src/door.rs", 1, NO_AGENT),
    ("crates/agents/src/heard.rs", 5, HEARD_C4),
    ("crates/agents/src/holding.rs", 2, NOT_AN_ACTOR),
    ("crates/agents/src/kept.rs", 1, NO_AGENT),
    ("crates/agents/src/lead.rs", 1, NO_AGENT),
    ("crates/agents/src/lib.rs", 2, NO_AGENT),
    ("crates/agents/src/present.rs", 1, NO_AGENT),
    ("crates/agents/src/removed.rs", 1, NO_AGENT),
    (
        "crates/agents/src/topical.rs",
        2,
        "a person's words ask the agent that spoke last, an agent's ask nobody; anybody else's ask \
         only the agents they name",
    ),
    ("crates/api/src/routes/conversed.rs", 2, PERSON_OR_AGENT),
    ("crates/api/src/routes/grouped.rs", 1, NO_AGENT),
    ("crates/api/src/routes/kept.rs", 1, PERSON_OR_AGENT),
    ("crates/api/src/routes/membered.rs", 9, MEMBERED_C4),
    (
        "crates/api/src/routes/outside.rs",
        1,
        "a device's actor says which device said it; anybody else's says none",
    ),
    ("crates/api/src/routes/rows.rs", 1, NOT_AN_ACTOR),
    ("crates/api/src/routes/talk.rs", 1, PERSON_OR_AGENT),
    ("crates/behaviour/src/at.rs", 1, NOT_AN_ACTOR),
    ("crates/behaviour/src/topics.rs", 1, NOT_AN_ACTOR),
    (
        "crates/blocks/src/council.rs",
        2,
        "a council's seat as its settings write it (`agent:`, `person:`, `bot:`) and a `label: word` \
         line; a seat of any other kind is refused, and a conductor is no seat",
    ),
    ("crates/cli/src/compare.rs", 1, NOT_AN_ACTOR),
    ("crates/cli/src/credential.rs", 1, NOT_AN_ACTOR),
    ("crates/cli/src/followed.rs", 1, TAIL_AS_NAME),
    ("crates/cli/src/follows.rs", 1, NOT_AN_ACTOR),
    ("crates/cli/src/outlined.rs", 2, NOT_AN_ACTOR),
    ("crates/deciding/src/chain.rs", 2, NO_AGENT),
    ("crates/deciding/src/chosen.rs", 1, NOT_AN_ACTOR),
    ("crates/deciding/src/contested/scores.rs", 1, NOT_AN_ACTOR),
    ("crates/deciding/src/finished.rs", 2, NOT_AN_ACTOR),
    ("crates/deciding/src/path/been.rs", 1, NO_AGENT),
    (
        "crates/deciding/src/rules.rs",
        5,
        "changed in C4: `a_person` is any assignee but an agent, and a card may be given \
         `conductor:<project>` (`handle::assignee` passes any `kind:name` on), which then counts as \
         a person's; `an_agent`, `Driver::of` and the rule lines are right",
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
    ("crates/gateway/src/invited.rs", 1, NOT_AN_ACTOR),
    ("crates/journal/src/metrics.rs", 2, NOT_AN_ACTOR),
    ("crates/kernel/src/addressed.rs", 1, NOT_AN_ACTOR),
    ("crates/kernel/src/contents.rs", 2, NOT_AN_ACTOR),
    (
        "crates/kernel/src/discussed.rs",
        3,
        "a discussion is begun by a person and carried by agents; any other author begins and \
         carries none (the third line splits a form's `name: what for`)",
    ),
    ("crates/kernel/src/following.rs", 2, NOT_AN_ACTOR),
    ("crates/kernel/src/members.rs", 2, NO_AGENT),
    ("crates/kernel/src/parts.rs", 1, AS_THE_FACTORY),
    ("crates/kernel/src/pinned.rs", 1, NOT_AN_ACTOR),
    ("crates/kernel/src/principal.rs", 6, NOT_AN_ACTOR),
    ("crates/kernel/src/talked.rs", 1, AS_THE_FACTORY),
    ("crates/kernel/src/topics.rs", 1, NOT_AN_ACTOR),
    ("crates/kernel/src/topics/cover.rs", 1, NOT_AN_ACTOR),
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
    ("crates/people/src/identity.rs", 1, HOLDS_NOTHING),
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
        "crates/studio/src/actions.rs",
        3,
        "only an agent's work is said to be an agent's; asked what somebody holds, any kind but an \
         agent asked of as a person is looked up, and a conductor is found holding nothing",
    ),
    ("crates/studio/src/board/moving.rs", 1, KEPT_AS_SAID),
    ("crates/studio/src/documents.rs", 1, NOT_AN_ACTOR),
    ("crates/studio/src/history.rs", 1, TAIL_AS_NAME),
    ("crates/studio/src/mockups.rs", 1, NOT_AN_ACTOR),
    ("crates/studio/src/pressed.rs", 1, AS_THE_FACTORY),
    (
        "crates/studio/src/questioned.rs",
        2,
        "a person or an agent has a handle and an agent asks; anybody else has none, and what they \
         ask the factory's bot says",
    ),
    ("crates/talk/src/actions.rs", 1, "the tail of a `bot:` or `council:` actor it has just made itself"),
    (
        "crates/talk/src/bots.rs",
        2,
        "changed in C4: a channel's bots are its members of kind `bot` or `council`, each read by \
         its kind and tail, so a conductor in a channel is listed as no bot",
    ),
    (
        "crates/talk/src/channels.rs",
        4,
        "`kind_of` itself, which reads a conductor as `conductor`; said as `author_kind` as it is, \
         and only a person manages or comes in under the turn",
    ),
    ("crates/talk/src/conversed.rs", 2, PERSON_OR_AGENT),
    ("crates/talk/src/discussed.rs", 2, NO_PERSON),
    ("crates/talk/src/door.rs", 4, PERSON_OR_AGENT),
    ("crates/talk/src/inbox.rs", 1, PERSON_OR_AGENT),
    ("crates/talk/src/inboxed.rs", 2, PERSON_OR_AGENT),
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
    ("crates/typed/src/contract.rs", 1, NOT_AN_ACTOR),
    ("crates/typed/src/declared.rs", 1, NOT_AN_ACTOR),
    ("crates/typed/src/documents.rs", 2, NOT_AN_ACTOR),
    ("crates/typed/src/mockups.rs", 1, NOT_AN_ACTOR),
    ("crates/windowed/src/files.rs", 1, NOT_AN_ACTOR),
    (
        "ui/src/analytics.ts",
        1,
        "changed in C4: a conductor is given no word, as a person is, where the factory's own is \
         shown as its bot",
    ),
    (
        "ui/src/app.tsx",
        3,
        "changed in C4: a channel's members are shown in groups by `actorKind`, and a conductor \
         (`system`) is in none",
    ),
    ("ui/src/assigned.ts", 1, "an assignee of a kind it does not know is shown by its actor, as nobody's"),
    ("ui/src/cardmembers.ts", 1, CLIENT_PERSON_C4),
    ("ui/src/changed.ts", 1, "only an agent signed in is refused; a conductor never signs in to the client"),
    ("ui/src/conversed.ts", 2, "a conversation is of people and agents only, as the daemon holds it"),
    ("ui/src/council.ts", 1, "a council's seat as written (`person:`, `bot:`); a conductor is no seat"),
    ("ui/src/direct.ts", 3, "lists people by `user` and counts a conversation's people and agents"),
    (
        "ui/src/envmembers.ts",
        1,
        "an environment's members are people and agents only (`environments::members::named`)",
    ),
    ("ui/src/envrules.ts", 1, NO_PERSON),
    ("ui/src/external.ts", 1, CLIENT_PERSON_C4),
    ("ui/src/journey.ts", 2, NO_AGENT),
    ("ui/src/kept.ts", 1, NO_PERSON),
    ("ui/src/managed.ts", 2, NO_PERSON),
    ("ui/src/members.ts", 1, "takes `system` for nobody: neither a person nor an agent"),
    ("ui/src/mentions.ts", 5, CLIENT_KIND_C4),
    ("ui/src/peopletyping.ts", 1, NO_PERSON),
    ("ui/src/present.ts", 1, CLIENT_PERSON_C4),
    (
        "ui/src/store.ts",
        1,
        "asks for the speaker again only where a bot joined; a conductor is not the speaker",
    ),
    ("ui/src/util.ts", 4, CLIENT_KIND_C4),
    (
        "ui/src/views/addcouncil.tsx",
        2,
        "seats agents, and holds a name taken by anybody but a person, a conductor's tail too",
    ),
    ("ui/src/views/anchored.tsx", 1, NO_PERSON),
    (
        "ui/src/views/botdone.tsx",
        1,
        "reads again what the factory's bot did on the bot's own messages; a conductor's \
         (`author_kind` `conductor`) are not the bot's",
    ),
    ("ui/src/views/cardmembers.tsx", 1, CLIENT_PERSON_C4),
    ("ui/src/views/channel.tsx", 9, CLIENT_KIND_C4),
    ("ui/src/views/context.tsx", 5, CLIENT_KIND_C4),
    ("ui/src/views/conversed.tsx", 1, "a conversation is of people and agents only, as the daemon holds it"),
    ("ui/src/views/inboxpage.tsx", 1, CLIENT_KIND_C4),
    (
        "ui/src/views/journey.tsx",
        2,
        "a face of the kind `actorKind` says (`system`, the factory's) and a person's last words",
    ),
    ("ui/src/views/keptdoor.tsx", 1, CLIENT_PERSON_C4),
    ("ui/src/views/mentioned.tsx", 1, "says only of a bot that it takes commands"),
    ("ui/src/views/participants.tsx", 4, CLIENT_PERSON_C4),
    ("ui/src/views/present.tsx", 2, CLIENT_PERSON_C4),
    ("ui/src/views/replies.tsx", 1, NO_PERSON),
    ("ui/src/views/rowsource.tsx", 1, NO_AGENT),
    (
        "ui/src/views/seen.tsx",
        3,
        "reads about nobody of kind `system`, which a conductor is read as, so the person's page \
         after it is never reached for one",
    ),
    (
        "ui/src/views/table.tsx",
        2,
        "a face of the kind `actorKind` says (`system`, the factory's), and an agent's mark",
    ),
    (
        "ui/src/views/topicdrawer.tsx",
        1,
        "changed in C4: anybody not known and no agent is `somebody no longer here`, which a \
         conductor that replied is not",
    ),
    (
        "ui/src/views/who.tsx",
        6,
        "changed in C4: a conductor (`system`) in a channel is shown as a notice posted by \
         something running, with nothing to press, where a bot is read about",
    ),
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

/// How many lines of a file of the client read an actor's kind.
fn client_readers(text: &str) -> usize {
    let mut said: Vec<String> = vec!["actorKind(".into()];
    for kind in KINDS {
        said.extend([format!("startsWith('{kind}:')"), format!("startsWith(\"{kind}:\")")]);
    }
    said.extend(
        ["kind === 'bot'", "kind !== 'bot'", "kind === \"bot\"", "kind !== \"bot\""].map(String::from),
    );
    let reads = |line: &str| {
        !line.contains("function actorKind(") && said.iter().any(|one| line.contains(one.as_str()))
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
