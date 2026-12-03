//! The events the search emits: how far reading for it has got, that it
//! was brought up to date, that each search was answered (and how), that
//! its settings changed, and what a blueprint put in and took out.

use behaviour::{EventSpec, ValueType::*};

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new("search.indexed", "What can be searched was brought up to date.")
            .field("docs", Int, "how many things can be searched")
            .field("written", Int, "how many were read again")
            .field("took_ms", Int, "how long it took"),
        EventSpec::new("search.progress", "How far reading for the search has got.")
            .field("phase", String, "`idle`, `scanning` or `indexing`")
            .field("done", Int, "how many are read")
            .field("total", Int, "how many there are to read")
            .field("docs", Int, "how many things can be searched")
            .passing(),
        EventSpec::new("search.searched", "A search was answered: how long it took and what came of it, said as it is answered and not kept (it is measured as `search.searched` too).")
            .field("took_ms", Int, "how long it took to answer")
            .field("found", Int, "how many of what is written in things it handed back")
            .field("near", Bool, "whether words that found nothing were tried as words of the index near them")
            .field("words", Int, "how many words and phrases it asked for")
            .passing(),
        EventSpec::new("search.tuned", "The search's settings were changed.")
            .field("changed", Object, "each setting changed, by its name, with what it is now (nothing: its default)")
            .field("by", String, "who changed them"),
        EventSpec::new("search.put", "A blueprint put something of its own in the search, or put it again as it is now.")
            .maybe("project", String, "the project it is of: nothing for the factory's own")
            .field("kind", String, "its kind, of the blueprint's own")
            .field("id", String, "what it is known by among its kind")
            .field("reference", String, "what the search knows it by"),
        EventSpec::new("search.dropped", "What a blueprint had put in the search was taken out.")
            .maybe("project", String, "the project it was of: nothing for the factory's own")
            .field("kind", String, "its kind")
            .field("id", String, "what it was known by; empty where every one of its kind in the project went")
            .field("reference", String, "what the search knew it by, or how all that went begins")
            .field("went", Int, "how many went"),
    ];
    // How far the index has come counts everything there is, whoever may read it: whoever manages the factory's (card 781).
    behaviour::events::heard(
        all,
        &[("search", "search"), ("search.progress", "admin"), ("search.indexed", "admin")],
    )
}
