//! Agents talked with on a card: who the newest comment asks and who
//! follows the card after it, from what was said there in order.

use kernel::talked::{Said, Speaker, Talk, says_stop, talk};

fn person(named: &[&str]) -> Said {
    Said { by: Speaker::Person, named: named.iter().map(|one| one.to_string()).collect(), stop: false }
}

fn stop(named: &[&str]) -> Said {
    Said { stop: true, ..person(named) }
}

fn agent(name: &str, named: &[&str]) -> Said {
    Said { by: Speaker::Agent(name.into()), ..person(named) }
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|one| one.to_string()).collect()
}

fn came(asked: &[&str], following: &[&str]) -> Talk {
    Talk { asked: names(asked), following: names(following), stopped: Vec::new() }
}

#[test]
fn an_agent_named_by_a_person_is_asked_and_follows_the_card_from_then_on() {
    assert_eq!(talk(&[person(&["helper"])], true, false), came(&["helper"], &["helper"]));
    let said = [person(&["helper"]), agent("helper", &[]), person(&[])];
    assert_eq!(talk(&said, true, false), came(&["helper"], &["helper"]), "asked again without being named");
}

#[test]
fn with_following_off_an_agent_answers_only_where_it_is_named() {
    let said = [person(&["helper"]), agent("helper", &[]), person(&[])];
    assert_eq!(talk(&said, false, false), came(&[], &[]));
    assert_eq!(talk(&said[..1], false, false), came(&["helper"], &[]));
}

#[test]
fn a_comment_naming_nobody_on_a_card_that_is_done_asks_nobody_and_the_follower_stays() {
    let said = [person(&["helper"]), agent("helper", &[]), person(&[])];
    assert_eq!(talk(&said, true, true), came(&[], &["helper"]));
    // Named, it is asked all the same.
    let said = [person(&["helper"]), agent("helper", &[]), person(&["helper"])];
    assert_eq!(talk(&said, true, true), came(&["helper"], &["helper"]));
}

#[test]
fn told_to_stop_it_is_asked_nothing_and_follows_no_more() {
    let said = [person(&["helper"]), agent("helper", &[]), stop(&["helper"])];
    assert_eq!(talk(&said, true, false), Talk { stopped: names(&["helper"]), ..came(&[], &[]) });
    let said = [person(&["helper"]), agent("helper", &[]), stop(&["helper"]), person(&[])];
    assert_eq!(talk(&said, true, false), came(&[], &[]));
}

#[test]
fn a_person_naming_another_agent_hands_it_the_conversation() {
    let said =
        [person(&["helper"]), agent("helper", &[]), person(&["scout"]), agent("scout", &[]), person(&[])];
    assert_eq!(talk(&said, true, false), came(&["scout"], &["scout"]));
}

#[test]
fn an_agent_naming_another_hands_it_on_and_asks_it_once() {
    let said = [person(&["helper"]), agent("helper", &["scout"])];
    assert_eq!(talk(&said, true, false), came(&["scout"], &["scout"]));
    let said = [person(&["helper"]), agent("helper", &["scout"]), agent("scout", &[]), person(&[])];
    assert_eq!(talk(&said, true, false), came(&["scout"], &["scout"]), "the person is now talking to scout");
}

#[test]
fn two_agents_naming_each_other_are_each_asked_once_between_two_comments_by_people() {
    let mut said = vec![person(&["helper"]), agent("helper", &["scout"])];
    assert_eq!(talk(&said, true, false).asked, names(&["scout"]));
    said.push(agent("scout", &["helper"]));
    assert_eq!(talk(&said, true, false).asked, names(&[]), "helper was asked already");
    said.push(agent("helper", &["scout"]));
    assert_eq!(talk(&said, true, false).asked, names(&[]), "and scout answered already");
    // A person speaks, to scout, which follows now: each may be asked again.
    said.push(person(&[]));
    assert_eq!(talk(&said, true, false).asked, names(&["scout"]));
    said.push(agent("scout", &["helper"]));
    assert_eq!(talk(&said, true, false).asked, names(&["helper"]));
}

#[test]
fn an_agent_naming_itself_or_nobody_asks_nobody_and_the_factory_asks_nobody() {
    assert_eq!(talk(&[person(&["helper"]), agent("helper", &["helper"])], true, false).asked, names(&[]));
    assert_eq!(talk(&[person(&["helper"]), agent("helper", &[])], true, false).asked, names(&[]));
    let factory = Said { by: Speaker::Factory, ..person(&["helper"]) };
    assert_eq!(talk(&[person(&["helper"]), factory], true, false), came(&[], &["helper"]));
}

#[test]
fn who_said_something_is_told_by_their_actor_and_a_behaviours_step_is_the_factory() {
    assert_eq!(Speaker::of("user:ada", false), Speaker::Person);
    assert_eq!(Speaker::of("key:k1", false), Speaker::Person);
    assert_eq!(Speaker::of("agent:helper", false), Speaker::Agent("helper".into()));
    assert_eq!(Speaker::of("agent:helper", true), Speaker::Factory);
    assert_eq!(Speaker::of("user:ada", true), Speaker::Factory);
    assert_eq!(Speaker::of("system", false), Speaker::Factory);
    assert_eq!(Speaker::of("bot:Mythbot", false), Speaker::Factory);
}

#[test]
fn stopping_is_a_word_of_stopping_beside_the_names_and_nothing_else() {
    for said in [
        "@helper stop",
        "@helper Stop.",
        "Stop, @helper!",
        "@helper @scout stop following",
        "@helper unfollow",
    ] {
        assert!(says_stop(said), "{said}");
    }
    for said in ["@helper stop the build", "@helper what stops it?", "@helper"] {
        assert!(!says_stop(said), "{said}");
    }
}
