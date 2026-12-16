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
    ("std/council", "13"),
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
    ("std/chain-wait", "6"),
    ("std/plan", "7"),
    ("std/proposal", "7"),
    ("std/proposal-round", "8"),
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
