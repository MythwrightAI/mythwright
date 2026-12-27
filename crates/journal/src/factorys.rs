//! What is the factory's own though it says neither a project, a channel
//! nor a workspace, each with why it is everybody's who may hear its topic.
//!
//! An event that says nothing of what it is of is told to somebody who
//! does not open everything only where it is here
//! ([`crate::Journal::whose`]). One that is not is kept back from them: an
//! event that forgot to say its channel is then heard by too few, which
//! is seen and mended, and never by people it was kept from, which nobody
//! sees. Whatever its topic takes is asked beside this, as ever.
//!
//! What one process said is that process's project's to hear, and what is
//! said to somebody alone (`member:own:`) is theirs: neither is listed. A
//! test of the API suite holds every event that is described to this list.

/// Each topic, or family of topics (one ending in a `.`), and why.
pub const FACTORYS: &[(&str, &str)] = &[
    (
        "agent.",
        "an agent of no project is the factory's: asked from anywhere, and listed to whoever may read the agents; what it does in a channel says the channel",
    ),
    ("blueprint.", "a blueprint of no project is the factory's text, which any project may run"),
    (
        "bookmark.",
        "what a linked page says of itself is kept once for every page that links it: its address, and no page",
    ),
    ("caller.", "a service outside that signs its calls is described for the whole factory"),
    ("channel.limits", "with no channel it is the factory's usual for all of them"),
    ("channel.speaker_held", "what the factory's one bot may ask, wherever it is said"),
    ("client.", "the client is one, and every page of it hears that it was replaced"),
    ("code.ran", "a block of a page of no project was run: the page's id and how it went, and no word of it"),
    (
        "code.tests",
        "a page of no project has hidden tests or no longer: the page's id and their name, and no word of them",
    ),
    ("decide.tuned", "how every question is drawn, for whoever is signed in"),
    ("device.", "a device is the factory's"),
    ("emoji.", "the factory's own emoji, kept for everybody"),
    ("frames.measured", "how quickly the client drew, and nothing of what it drew"),
    ("identity.", "accounts, groups and keys are the factory's; one of a project or a workspace says which"),
    ("inbox.kind", "the kinds of notice are the factory's"),
    ("memory.", "a limit on what the machine holds, or a program of no project ended for it"),
    ("package.", "a package is installed for the whole factory"),
    ("part.", "the factory's own parts, which every page of the client is made of"),
    ("process.", "a process of no project is the factory's"),
    (
        "project.approval.",
        "a run of no project waits to be let go on: it is read by whoever may read blueprints, as a process of none is",
    ),
    ("project.aliases.kept", "for how many days any project's earlier id answers"),
    ("project.setup.", "what any new project may be set up with"),
    (
        "search.",
        "the search is one for the factory: how much it holds and how it is set, and no word of what it found",
    ),
    ("secret.", "a secret of the factory, by its name alone"),
    ("site.icon.", "the icon of a site linked to, kept once for every page"),
    ("storage.", "what the whole factory takes on disk"),
    ("system.", "the daemon and its machine; a comparison of no project's is the factory's"),
    ("terminal.", "a terminal opened in no project is one of the machine's"),
    ("theme.", "a theme offered to everybody; somebody's own is said to them alone"),
    (
        "trash.",
        "a project or an emoji deleted or given back, by its id alone; what is of a project or a channel says which",
    ),
    ("type.", "resource types are the factory's, for any workspace to use"),
];

/// Whether an event on `topic` that says nothing of what it is of is the factory's own.
pub fn factorys(topic: &str) -> bool {
    FACTORYS.iter().any(|(listed, _)| match listed.ends_with('.') {
        true => topic.starts_with(listed),
        false => topic == *listed,
    })
}
