//! `std/conductor`: its cases, and that it can decide nothing that
//! begins, stops or says anything beside its own actions.

use behaviour::Behaviour;
use behaviours::conducts;

#[test]
fn a_conductor_answers_each_of_its_cases_as_it_says() {
    let conductor = conducts::behaviour();
    assert!(conductor.meta().cases.len() >= 5);
    conductor.meta().check_cases(&conductor).unwrap();
}

#[test]
fn a_conductor_decides_none_of_what_begins_stops_or_says_anything_but_its_own_actions() {
    let conductor = conducts::behaviour();
    let does = &conductor.meta().does;
    for never in ["start", "call", "stop", "emit"] {
        assert!(!does.iter().any(|one| one == never), "{never}");
    }
    // And no case of it answers one.
    for case in &conductor.meta().cases {
        for decided in case.answer["do"].as_array().into_iter().flatten() {
            assert!(does.contains(&decided["do"].as_str().unwrap_or_default().to_string()), "{decided}");
        }
    }
}

#[test]
fn a_conductor_of_the_version_before_answers_its_own_cases_and_decides_no_failure() {
    let was = conducts::was();
    assert_eq!(was.meta().version, conducts::WAS);
    was.meta().check_cases(&was).unwrap();
    for never in ["process.decided", "conductor.say", "conductor.tell"] {
        assert!(!was.meta().does.iter().any(|one| one == never), "{never}");
    }
}

#[test]
fn what_had_stood_is_told_and_what_never_stood_or_stands_behind_a_newer_one_is_let_be() {
    use behaviours::conducts::policy;
    for (stood, newer, decided) in policy::CASES {
        assert_eq!(policy::decided(*stood, *newer), *decided, "stood {stood}, newer {newer}");
    }
}

#[test]
fn a_conductor_of_version_two_answers_its_own_cases_and_greets_nobody() {
    let before = conducts::before();
    assert_eq!(before.meta().version, conducts::BEFORE);
    before.meta().check_cases(&before).unwrap();
    assert!(before.meta().words.is_empty());
    assert!(!before.meta().takes.iter().any(|one| one.name == "offers"));
}

#[test]
fn the_factorys_conductor_offers_the_tour_and_a_project_and_reads_its_three_files_of_words() {
    let conductor = conducts::behaviour();
    assert_eq!(
        conductor.meta().words,
        [conducts::GREETING, conducts::NOTE, conducts::grouped::GROUP_CHOICES]
    );
    assert_eq!(conducts::fifth().meta().words, [conducts::GREETING, conducts::NOTE]);
    let offers = conducts::offers();
    let keys: Vec<&str> = offers.as_array().unwrap().iter().filter_map(|one| one["key"].as_str()).collect();
    assert_eq!(keys, ["tutorial", "template"]);
    for file in [conducts::GREETING, conducts::NOTE] {
        let name = format!("std/prompts/{file}");
        assert!(behaviours::words::words(&name).is_some(), "{name} ships");
    }
}

#[test]
fn a_conductor_of_version_three_answers_its_own_cases_and_does_not_look_again_once_it_listens() {
    let third = conducts::third();
    assert_eq!(third.meta().version, conducts::THIRD);
    third.meta().check_cases(&third).unwrap();
    assert!(!third.meta().hears.iter().any(|one| one.name.as_deref() == Some("listening")));
    assert_eq!(third.meta().words, [conducts::GREETING, conducts::NOTE]);
}

#[test]
fn a_conductor_looks_again_at_what_it_owes_as_it_begins_to_listen() {
    let conductor = conducts::behaviour();
    assert_eq!(conductor.meta().version, conducts::VERSION);
    let listening =
        conductor.meta().hears.iter().find(|one| one.name.as_deref() == Some("listening")).cloned();
    let listening = listening.expect("it hears itself become active");
    assert_eq!((listening.on.as_str(), listening.scope.as_deref()), ("instance.active", Some("own")));
}

#[test]
fn a_conductor_of_version_six_answers_its_own_cases_and_hears_what_agents_say_each_message_in_its_own_turn() {
    let conductor = conducts::grouped::behaviour();
    assert_eq!(conductor.meta().version, conducts::SIXTH);
    conductor.meta().check_cases(&conductor).unwrap();
    let asked = conductor.meta().hears.iter().find(|one| one.name.as_deref() == Some("asked")).unwrap();
    assert_eq!((asked.on.as_str(), asked.turn.as_deref()), ("channel.message", Some("${event.data.id}")));
    let fifth = conducts::fifth();
    assert_eq!(fifth.meta().version, conducts::FIFTH);
    fifth.meta().check_cases(&fifth).unwrap();
    assert!(!fifth.meta().hears.iter().any(|one| one.name.as_deref() == Some("asked")));
}

#[test]
fn a_conductor_of_version_seven_keeps_a_word_it_could_not_say_as_owed_and_hears_itself_added_to_a_channel() {
    let conductor = conducts::owing::behaviour();
    assert_eq!(conductor.meta().version, conducts::SEVENTH);
    conductor.meta().check_cases(&conductor).unwrap();
    let joined = conductor.meta().hears.iter().find(|one| one.name.as_deref() == Some("joined")).unwrap();
    assert_eq!(joined.on, "channel.joined");
    let keeps = conductor.meta().takes.iter().find(|one| one.name == conducts::owing::KEEPS_UNSAID).unwrap();
    assert_eq!(keeps.default, Some(serde_json::json!(true)));
    // Version 6 takes no such setting, so a failure whose word it could not say is decided told there.
    let sixth = conducts::grouped::behaviour();
    assert!(!sixth.meta().takes.iter().any(|one| one.name == conducts::owing::KEEPS_UNSAID));
    assert!(!sixth.meta().hears.iter().any(|one| one.name.as_deref() == Some("joined")));
}

#[test]
fn a_conductor_of_version_eight_takes_up_what_it_owes_a_page_at_a_time_and_hears_that_more_is_owed() {
    let conductor = conducts::paged::behaviour();
    assert_eq!(conductor.meta().version, conducts::EIGHTH);
    conductor.meta().check_cases(&conductor).unwrap();
    let owing = conductor.meta().hears.iter().find(|one| one.name.as_deref() == Some("owing")).unwrap();
    assert_eq!((owing.on.as_str(), owing.scope.as_deref()), ("process.owing", Some("own")));
    assert!(conductor.meta().does.iter().any(|one| one == conducts::paged::MORE));
    let page = conductor.meta().takes.iter().find(|one| one.name == conducts::paged::PAGE).unwrap();
    assert_eq!(page.default, Some(serde_json::json!(50)));
    // A page of the most a page may be, three decisions each and the reads beside, stays under a run's ceiling.
    const { assert!(80 * 3 + 16 <= behaviour::MOST_DECIDED) };
    // Version 7 takes no page, so it reads everything it owes at once.
    let seventh = conducts::owing::behaviour();
    assert!(!seventh.meta().takes.iter().any(|one| one.name == conducts::paged::PAGE));
}

#[test]
fn a_conductor_of_version_nine_gives_a_project_whose_conductor_failed_one_again_held_past_its_settings() {
    let conductor = conducts::again::behaviour();
    assert_eq!(conductor.meta().version, conducts::NINTH);
    conductor.meta().check_cases(&conductor).unwrap();
    let setting =
        |name: &str| conductor.meta().takes.iter().find(|one| one.name == name).unwrap().default.clone();
    assert_eq!(setting(conducts::again::AGAIN_MOST), Some(serde_json::json!(3)));
    assert_eq!(setting(conducts::again::AGAIN_WITHIN), Some(serde_json::json!("10m")));
    assert_eq!(setting(conducts::again::TOLD_ALSO), Some(serde_json::json!([])));
    // Version 8 takes none of them, so a project whose conductor failed is given one only at the next start there.
    let eighth = conducts::paged::behaviour();
    assert!(!eighth.meta().takes.iter().any(|one| one.name == conducts::again::AGAIN_MOST));
}

#[test]
fn a_conductor_of_version_ten_answers_its_own_cases_and_hears_its_projects_fleet_arranged() {
    let conductor = conducts::behaviour();
    assert_eq!(conductor.meta().version, conducts::VERSION);
    assert_eq!(conducts::VERSION, "10");
    conductor.meta().check_cases(&conductor).unwrap();
    let gates = conductor.meta().hears.iter().find(|one| one.name.as_deref() == Some("gates")).unwrap();
    assert_eq!(gates.on.as_str(), "fleet.arranged");
    assert!(conductor.meta().does.iter().any(|one| one == "ready.keep"));
    // Version 9 checks no gates.
    let ninth = conducts::again::behaviour();
    assert!(!ninth.meta().does.iter().any(|one| one == "ready.keep"));
}
