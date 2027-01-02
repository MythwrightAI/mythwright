//! What a loaded behaviour's meta must be, read with a sentence for each
//! way it is wrong, and the words a kind of kept text goes by.

use behaviour::{Kind, Loads, Meta};
use modules::Loader;
use serde_json::{Value, json};

#[test]
fn a_meta_is_read_with_its_settings_what_it_hears_and_its_cases_and_written_back_the_same() {
    let said = json!({
        "name": "council",
        "version": 12,
        "takes": [
            { "name": "seats", "kind": "number", "default": 3, "says": "how many review it" },
            { "name": "prompt", "default": "review.md" },
            { "name": "quiet", "kind": "flag", "default": false },
            { "name": "roles", "kind": "list", "default": ["reviewer"] },
            { "name": "into", "kind": "table" },
            { "name": "begins", "kind": "list", "default": [], "offers": "blueprints" },
            { "name": "plain", "offers": null },
            { "name": "rows", "kind": "list", "default": [], "offers_in": ["does", "review"], "words": { "does": ["work"] } },
        ],
        "hears": [
            { "name": "moved", "on": "card.moved", "where": { "to": "review" }, "turn": "card" },
            { "at": "${params.at}" },
            { "on": "run.asked", "outside": true, "scope": "target" },
        ],
        "does": ["agent.task"],
        "ends": ["passed", "failed"],
        "words": ["review-seat.md"],
        "cases": [{ "name": "empty", "view": {}, "answer": { "end": "passed" } }],
        "holds": ["shell", "fleet"],
        "one_at_a_time": true,
        "keeps_nothing": true,
    });
    let meta = modules::said::meta(&said).unwrap();
    assert_eq!(meta.version, "12");
    assert_eq!(meta.takes[0].sentence, "how many review it");
    assert_eq!(meta.takes[1].kind, "text");
    assert_eq!(meta.takes[4].default, None);
    // One that says it names blueprints has the versions in it asked of whoever hands it (card 1865).
    let named: Vec<bool> = meta.takes.iter().map(|setting| setting.names_blueprints()).collect();
    assert_eq!(named, [false, false, false, false, false, true, false, false]);
    // And one that is handed rows whole, in those of their cells it says (card 1892).
    assert_eq!(meta.takes[7].offers_in, ["does", "review"]);
    assert_eq!(meta.takes[7].words["does"], ["work"]);
    assert_eq!(meta.hears[0].matches["to"], json!("review"));
    assert_eq!(meta.hears[0].turn.as_deref(), Some("card"));
    // Its handler is called what it says, and the rest by their places.
    assert_eq!((meta.hears[0].name.as_deref(), meta.hears[1].name.as_deref()), (Some("moved"), None));
    assert_eq!(meta.cases[0].name, "empty");
    // What is heard at a time of day says no topic; what is heard from outside says so.
    assert_eq!((meta.hears[1].at.as_deref(), meta.hears[1].on.as_str()), (Some("${params.at}"), ""));
    assert_eq!((meta.hears[2].outside, meta.hears[2].scope.as_deref()), (true, Some("target")));
    assert_eq!(
        (meta.holds.as_slice(), meta.one_at_a_time, meta.keeps_nothing),
        (&["shell".to_string(), "fleet".to_string()][..], true, true)
    );
    assert_eq!(modules::said::meta(&modules::said::meta_json(&meta)).unwrap(), meta);
}

#[test]
fn a_meta_may_name_its_handlers_hear_by_asking_on_a_timer_say_what_its_steps_are_run_with_and_what_is_attached()
 {
    let said = json!({
        "name": "reach/open",
        "version": "2",
        "hears": [
            { "name": "look", "on": "reach.look" },
            { "name": "asked", "poll": { "every": "1m", "do": "reach.changed", "with": { "site": "${params.site}" } } },
        ],
        "does": ["reach.changed"],
        "env": { "REACH_KEY": { "secret": "${params.key}" }, "REACH_SITE": "${params.site}" },
        "uses": [{ "key": "logs", "blueprint": "std/log-feed", "with": { "to": "${params.to}" } }],
    });
    let meta = modules::said::meta(&said).unwrap();
    assert_eq!(meta.hears[0].name.as_deref(), Some("look"));
    let poll = meta.hears[1].poll.as_ref().unwrap();
    assert_eq!(
        (meta.hears[1].on.as_str(), poll.every.as_str(), poll.does.as_str()),
        ("poll.changed", "1m", "reach.changed")
    );
    assert_eq!(poll.with["site"], json!("${params.site}"));
    assert_eq!(meta.env["REACH_KEY"], json!({ "secret": "${params.key}" }));
    assert_eq!((meta.uses[0].key.as_str(), meta.uses[0].behaviour.as_str()), ("logs", "std/log-feed"));
    assert_eq!(modules::said::meta(&modules::said::meta_json(&meta)).unwrap(), meta);
}

#[test]
fn a_meta_may_say_what_is_done_as_a_run_of_it_fails_and_that_it_takes_settings_it_does_not_name() {
    let said = json!({
        "name": "entry",
        "version": "5",
        "takes": [{ "name": "item" }],
        "takes_more": true,
        "does": ["record.update"],
        "on_fail": [
            { "do": "record.update", "with": { "id": "${state.row}", "fields": { "state": "failed" } } },
            { "do": "emit", "with": { "topic": "entry.failed", "why": "${run.error}" } },
        ],
    });
    let meta = modules::said::meta(&said).unwrap();
    assert!(meta.takes_more);
    assert_eq!(
        meta.on_fail[0],
        json!({ "do": "record.update", "with": { "id": "${state.row}", "fields": { "state": "failed" } } })
    );
    assert_eq!(meta.on_fail[1]["do"], "emit", "the runner's own may be done without being named");
    assert_eq!(modules::said::meta(&modules::said::meta_json(&meta)).unwrap(), meta);
    // Where it says neither, it takes only what it names, and does nothing as it fails.
    let plain = modules::said::meta(&json!({ "name": "plain" })).unwrap();
    assert!(!plain.takes_more && plain.on_fail.is_empty());
}

#[test]
fn a_meta_that_is_not_one_is_refused_with_what_is_wrong_in_it() {
    let cases: &[(Value, &str)] = &[
        (json!([]), "where it is an object that says its name"),
        (json!({}), "its name is null, where it is a name"),
        (json!({ "name": "two words" }), "is not a name"),
        (json!({ "name": "x", "colour": "red" }), "its meta says `colour`, which a meta does not"),
        (json!({ "name": "x", "says": ["after.*"] }), "it says the topic `after.*`"),
        (json!({ "name": "x", "says": ["board.item.moved"] }), "it says the topic `board.item.moved`"),
        (json!({ "name": "x", "starts": ["std/cards@10"] }), "it starts `std/cards@10`"),
        (json!({ "name": "x", "takes": { "a": 1 } }), "its `takes` is"),
        (
            json!({ "name": "x", "takes": [{ "name": "a", "kind": "colour" }] }),
            "of the kind `colour`, which is none",
        ),
        (
            json!({ "name": "x", "takes": [{ "name": "a", "kind": "number", "default": "3" }] }),
            "is a number and its default \"3\" is not one",
        ),
        (json!({ "name": "x", "takes": [{ "name": "a" }, { "name": "a" }] }), "names the setting `a` twice"),
        (
            json!({ "name": "x", "takes": [{ "name": "a", "offers": "models" }] }),
            "its setting `a` offers \"models\", which is none; one is blueprints",
        ),
        (
            json!({ "name": "x", "takes": [{ "name": "a", "offers_in": "does" }] }),
            "its setting `a` offers in \"does\", where that is a list of a row's cells, by name",
        ),
        (
            json!({ "name": "x", "takes": [{ "name": "a", "words": ["work"] }] }),
            "its setting `a` has the words [\"work\"], where those are a list for itself or for a row's cell",
        ),
        (
            json!({ "name": "x", "hears": [{ "on": "card.moved", "where": { "to": { "in": [1] } } }] }),
            "a field is held only equal to one plain value",
        ),
        (
            json!({ "name": "x", "hears": [{ "on": "card.moved", "where": 3 }] }),
            "where that is fields and values",
        ),
        (json!({ "name": "x", "hears": [{}] }), "its topic heard is null"),
        (
            json!({ "name": "x", "hears": [{ "name": "a", "on": "b.c" }, { "name": "a", "on": "d.e" }] }),
            "it calls two of what it hears `a`",
        ),
        (
            json!({ "name": "x", "hears": [{ "name": "two words", "on": "b.c" }] }),
            "its handler's name `two words`",
        ),
        (json!({ "name": "x", "hears": [{ "at": 9 }] }), "where that is a time of day with its zone"),
        (json!({ "name": "x", "holds": "shell" }), "its permissions are \"shell\", where they are a list"),
        (json!({ "name": "x", "does": "agent.task" }), "where they are a list of names"),
        (json!({ "name": "x", "ends": ["passed", "passed"] }), "it names `passed` twice in its outcomes"),
        (json!({ "name": "x", "ends": ["sent back"] }), "its outcome `sent back` is not a name"),
        (json!({ "name": "x", "cases": [{ "view": {} }] }), "its case 1 has no `view` and `answer`"),
        (
            json!({ "name": "x", "hears": [{ "poll": { "every": "often", "do": "a.b" } }] }),
            "where that is how often",
        ),
        (json!({ "name": "x", "hears": [{ "on": "a.b", "name": "two words" }] }), "is not a name"),
        (json!({ "name": "x", "env": { "KEY": 3 } }), "a text or a secret named as"),
        (json!({ "name": "x", "on_fail": { "do": "a.b" } }), "its `on_fail` is"),
        (
            json!({ "name": "x", "on_fail": [{ "do": "record.update" }] }),
            "it is to `record.update` as a run of it fails, which is not among what it may decide",
        ),
        (
            json!({ "name": "x", "does": ["a.b"], "on_fail": [{ "do": "a.b", "with": 3 }] }),
            "as a run of it fails is done with 3, where that is fields and values",
        ),
        (
            json!({ "name": "x", "uses": [{ "key": "a", "blueprint": "b" }, { "key": "a", "blueprint": "c" }] }),
            "two things under the key `a`",
        ),
        (
            json!({ "name": "x", "uses": [{ "key": "a", "blueprint": "b", "with": 3 }] }),
            "where it is settings",
        ),
    ];
    for (said, says) in cases {
        let refused = modules::said::meta(said).unwrap_err();
        assert!(refused.contains(says), "{said}: {refused}");
    }
}

#[test]
fn whatever_ships_in_rust_can_be_loaded_as_a_projects_own_with_all_it_says_of_itself() {
    // A project's own is begun from what the one that ships says: a field only the program's could say would
    // leave a project unable to have its own copy.
    let mut wrong = Vec::new();
    for one in behaviours::shipped().all() {
        let meta = one.meta();
        let named = behaviour::named(&meta.name, &meta.version);
        match Loader::new().load(Kind::Script, &modules::forked::start(meta, "mw")) {
            Ok(own) => {
                let (own, ships) = (told_of(own.meta()), told_of(meta));
                for (field, says) in ships.as_object().unwrap() {
                    if own[field] != *says {
                        wrong.push(format!("{named}: `{field}` is {says}, and its copy's is {}", own[field]));
                    }
                }
            }
            Err(why) => wrong.push(format!("{named}: {why}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What a meta says that a copy of it is to say too: all of it, but for what a text of one's own says for itself,
/// and `when` of what it hears, which a script cannot say yet.
fn told_of(meta: &Meta) -> Value {
    let mut meta = Meta { version: String::new(), cases: Vec::new(), ..meta.clone() };
    for heard in &mut meta.hears {
        heard.when = None;
    }
    modules::said::meta_json(&meta)
}

#[test]
fn whether_it_is_asked_as_it_is_given_its_settings_anew_is_true_or_false_and_nothing_else() {
    let said = |asked: Value| {
        modules::said::meta(&json!({ "name": "stage", "carried": true, "asked_as_carried": asked }))
    };
    assert!(said(json!(true)).unwrap().asked_as_carried);
    assert!(!said(json!(false)).unwrap().asked_as_carried);
    assert!(!modules::said::meta(&json!({ "name": "stage" })).unwrap().asked_as_carried);
    let why = said(json!("yes")).unwrap_err();
    assert_eq!(why, "its `asked_as_carried` is \"yes\", where it is `true` or `false`");
}

#[test]
fn a_refusal_of_a_field_names_the_fields_there_are() {
    let why = modules::said::meta(&json!({ "name": "x", "colour": "red" })).unwrap_err();
    for field in ["name", "process_name", "steps", "carried", "asked_as_carried", "labels"] {
        assert!(why.contains(field), "`{field}` is not in: {why}");
    }
}

#[test]
fn a_kind_is_said_by_a_word_or_by_a_files_ending() {
    for (word, kind) in
        [("script", Kind::Script), ("js", Kind::Script), ("ts", Kind::TypeScript), ("wat", Kind::Module)]
    {
        assert_eq!(modules::kind_of(word).unwrap(), kind);
        assert_eq!(modules::kind_of(modules::kind_word(kind)).unwrap(), kind);
    }
    assert!(modules::kind_of("python").unwrap_err().contains("`python` is no kind of blueprint"));
    let files = [
        ("council.js", Some(Kind::Script)),
        ("a/b.TS", Some(Kind::TypeScript)),
        ("m.wat", Some(Kind::Module)),
        ("README", None),
        ("x.py", None),
    ];
    for (file, kind) in files {
        assert_eq!(modules::kind_of_file(file), kind, "{file}");
    }
}

#[test]
fn what_is_heard_may_be_its_own_trees_alone_and_never_that_and_from_outside_at_once() {
    // A word another part of what it was started with tells it: taken from its tree, and from nobody else who may
    // say the topic (card 1645).
    let heard =
        |entry: Value| modules::said::meta(&json!({ "name": "stage", "version": "1", "hears": [entry] }));
    let meta = heard(json!({ "name": "go", "on": "place.given", "scope": "tree" })).unwrap();
    assert_eq!((meta.hears[0].scope.as_deref(), meta.hears[0].outside), (Some("tree"), false));
    assert_eq!(modules::said::meta(&modules::said::meta_json(&meta)).unwrap(), meta);
    // Nothing said from outside is of its tree: said both, it would hear nothing and tell nobody.
    let why = heard(json!({ "on": "place.given", "scope": "tree", "outside": true })).unwrap_err();
    assert!(why.contains("`place.given`") && why.contains("say one of the two"), "{why}");
    // A scope that is none is still refused, and the refusal names this one among those there are.
    let why = heard(json!({ "on": "place.given", "scope": "kin" })).unwrap_err();
    assert!(why.ends_with("one is project, fleet, own, target, tree"), "{why}");
}
