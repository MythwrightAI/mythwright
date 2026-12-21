//! The behaviours of plans, proposals, told lines, chains, bots, tables and
//! the rest that ship written as JavaScript (`behaviours/std/`): each
//! loads as the host loads any script, says the version it ships as, and
//! holds to every case its meta carries, which loading runs.

use std::sync::Arc;

use behaviours::SCRIPTS;

/// Each of them, and the version it ships as.
pub(crate) const OURS: &[(&str, &str)] = &[
    ("std/discuss", "2"),
    ("std/discussion", "2"),
    ("std/bot", "4"),
    ("std/council", "15"),
    ("std/council-session", "12"),
    ("std/watch", "4"),
    ("std/table", "2"),
    ("std/spaced", "1"),
    ("std/docs", "3"),
    ("std/mockups", "2"),
    ("std/design-library", "1"),
    ("std/topics", "3"),
    ("std/requests", "2"),
    ("std/told", "8"),
    ("std/chain", "3"),
    ("std/handbacks", "1"),
    ("std/chain-wait", "6"),
    ("std/plan", "7"),
    ("std/proposal", "7"),
    ("std/proposal-round", "9"),
    ("std/connect", "3"),
    ("std/synced", "3"),
    ("std/retain", "1"),
    ("std/tutorial", "1"),
    ("std/starter", "1"),
    ("std/agent-reactions", "3"),
    ("std/guided", "2"),
    ("std/guided-step", "2"),
    ("std/simulate", "2"),
    ("std/milestone", "2"),
];

#[test]
fn every_behaviour_that_ships_as_a_script_loads_and_answers_each_of_its_cases_as_it_says() {
    let scripts = modules::Scripts::new(SCRIPTS, Arc::new(modules::Loader::new()));
    for (name, version) in OURS {
        let found = scripts.compiled(name).unwrap_or_else(|why| panic!("{why}"));
        let meta = found.meta();
        assert_eq!(meta.version, *version, "`{name}`");
        assert!(!meta.cases.is_empty(), "`{name}` carries no cases");
    }
}

#[test]
fn every_blueprint_that_ships_says_what_it_is_for_in_one_sentence() {
    let scripts = modules::Scripts::new(SCRIPTS, Arc::new(modules::Loader::new()));
    let mut metas: Vec<behaviour::Meta> = SCRIPTS
        .iter()
        .map(|(name, _)| scripts.compiled(name).unwrap_or_else(|why| panic!("{why}")).meta().clone())
        .collect();
    metas.extend(behaviours::shipped().all().map(|one| one.meta().clone()));
    for meta in &metas {
        let said = meta.description.trim();
        assert!(!said.is_empty(), "`{}` {} says nothing of what it is for", meta.name, meta.version);
        assert!(
            said.ends_with('.') && said.matches(". ").count() == 0,
            "`{}` says more than a sentence: {said}",
            meta.name
        );
    }
}

/// What a blueprint that ships holds for what it calls or starts (`holds`), and what it requires of whoever applies
/// it, is what the factory's owner holds at rest: each a scope somebody can hold. `std/pipeline` held `secrets`, an
/// area nobody is given whole, so applying it again over one somebody else applied was refused even to the owner
/// (card 1570).
#[test]
fn everything_a_blueprint_that_ships_holds_or_requires_the_factorys_owner_holds() {
    let scripts = modules::Scripts::new(SCRIPTS, Arc::new(modules::Loader::new()));
    let mut metas: Vec<behaviour::Meta> = SCRIPTS
        .iter()
        .map(|(name, _)| scripts.compiled(name).unwrap_or_else(|why| panic!("{why}")).meta().clone())
        .collect();
    metas.extend(behaviours::shipped().all().map(|one| one.meta().clone()));
    let owner = people::identity::Account {
        id: "owner".into(),
        email: "owner@example.com".into(),
        name: "owner".into(),
        role: "owner".into(),
        created: 0,
        given: Vec::new(),
    }
    .principal()
    .for_later();
    let mut wanting = Vec::new();
    for meta in &metas {
        for scope in meta.holds.iter().chain(&meta.requires) {
            if !owner.can(scope) {
                wanting.push(format!("`{}` {} holds `{scope}`", meta.name, meta.version));
            }
        }
    }
    assert!(wanting.is_empty(), "the factory's owner does not hold: {}", wanting.join("; "));
}

/// Every topic a decision of `answer` says: an `emit`'s, of each of a list too, and what a `wait` says once it listens.
fn said_in(answer: &serde_json::Value, into: &mut std::collections::BTreeSet<String>) {
    for decision in answer["do"].as_array().into_iter().flatten() {
        let with = &decision["with"];
        let topics = match decision["do"].as_str() {
            Some("emit") => {
                let each = decision["each"].as_array().into_iter().flatten().map(|one| &one["topic"]);
                std::iter::once(&with["topic"]).chain(each).collect::<Vec<_>>()
            }
            Some("wait") => vec![&with["say"]["topic"]],
            _ => Vec::new(),
        };
        into.extend(topics.into_iter().filter_map(serde_json::Value::as_str).map(str::to_string));
    }
}

/// Every blueprint that ships as JavaScript, played as its own cases say, says nothing that a key holding just what
/// its meta says may not say (card 1573): each topic it emits is among what it `requires` of whoever applies it, so
/// that a key without it is refused as it is applied, by name, and one holding just that is let in. What a time of
/// day coming says is the factory's own (`triggers.due`), and asks nothing.
#[test]
fn every_topic_a_blueprint_that_ships_says_in_its_cases_is_what_it_requires_of_whoever_applies_it() {
    let scripts = modules::Scripts::new(SCRIPTS, Arc::new(modules::Loader::new()));
    let mut wanting = Vec::new();
    let mut emitting = 0;
    for (name, _) in SCRIPTS {
        let meta = scripts.compiled(name).unwrap_or_else(|why| panic!("{why}")).meta().clone();
        let mut said = std::collections::BTreeSet::new();
        for case in &meta.cases {
            said_in(&case.answer, &mut said);
        }
        for entry in meta.on_fail.iter().chain(&meta.on_success).chain(&meta.on_finish) {
            said_in(&serde_json::json!({ "do": [entry] }), &mut said);
        }
        emitting += usize::from(!said.is_empty());
        let held: Vec<String> = meta.requires.clone();
        for topic in said {
            if !kernel::principal::covers(&held, &format!("emit:{topic}")) {
                wanting.push(format!("`{name}` {} says `{topic}`", meta.version));
            }
        }
    }
    assert!(emitting >= 2, "the cases were not read for what they say: {emitting} said anything");
    assert!(
        wanting.is_empty(),
        "these say what they do not require of whoever applies them (`requires: [\"emit:<topic>\"]`), so a key \
         without it is let in and refused only as the topic is said:\n{}",
        wanting.join("\n")
    );
}

/// A council's settings say what a person reads each as, in the words its New council window asks them in, so its
/// Settings ask how many must approve and not `needed (number)` (card 1572); a setting that says none is read by its
/// name.
#[test]
fn a_councils_settings_say_in_words_what_each_is_read_as() {
    let scripts = modules::Scripts::new(SCRIPTS, Arc::new(modules::Loader::new()));
    let meta = scripts.compiled("std/council").unwrap_or_else(|why| panic!("{why}")).meta().clone();
    let label = |name: &str| meta.takes.iter().find(|one| one.name == name).map(|one| one.label.clone());
    assert_eq!(label("needed").as_deref(), Some("How many must approve"));
    assert_eq!(label("within").as_deref(), Some("How long each has to answer"));
    assert_eq!(label("mode").as_deref(), Some("How they answer"));
    assert!(meta.takes.iter().all(|one| !one.label.is_empty()), "every council setting says its words");
    let pipeline = scripts.compiled("std/pipeline").unwrap_or_else(|why| panic!("{why}")).meta().clone();
    assert!(pipeline.takes.iter().all(|one| one.label.is_empty()), "one that says none is read by its name");
}
