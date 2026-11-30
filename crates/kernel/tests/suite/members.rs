//! Who is on a card and what each does there: a line a member, read and
//! kept, each setting over what the board or the member itself says.

use kernel::members::{self, Member};
use kernel::talked::{Follows, Said, Speaker, talk_as};
use serde_json::{Value, json};

fn helper() -> Member {
    Member::of("agent:helper")
}

#[test]
fn a_member_is_kept_as_one_line_and_read_back_as_it_was() {
    let member = helper()
        .set("role", &json!("reviewer"))
        .and_then(|one| one.set("follows", &json!(false)))
        .and_then(|one| one.set("may", &json!("read")))
        .and_then(|one| one.set("model", &json!("deep")))
        .and_then(|one| one.set("turns", &json!(3)))
        .and_then(|one| one.set("cost", &json!("1.5")))
        .unwrap();
    let line = member.kept();
    assert_eq!(line, "agent:helper role=reviewer follows=off may=read model=deep turns=3 cost=1.5");
    assert_eq!(Member::read(&line), Some(member));
    assert_eq!(Member::read("user:7 notify=all").unwrap().notify.as_deref(), Some("all"));
}

#[test]
fn a_line_that_is_no_member_is_passed_over_and_one_said_again_is_the_later() {
    let lines = [
        "nobody".to_string(),
        "agent:helper role=boss".into(),
        "agent:helper".into(),
        "agent:helper role=watcher".into(),
    ];
    let all = members::read(&lines);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].role.as_deref(), Some("watcher"));
}

#[test]
fn a_setting_is_refused_in_a_sentence_where_it_is_none_of_its_values_or_not_one_for_whoever_it_is() {
    for (member, name, value, says) in [
        (helper(), "role", json!("boss"), "is not a role on a card"),
        (helper(), "may", json!("all"), "is not what an agent may do"),
        (helper(), "turns", json!(0), "a whole number, 1 or more"),
        (helper(), "turns", json!(1.5), "a whole number"),
        (helper(), "cost", json!(-1), "more than none"),
        (helper(), "model", json!("two words"), "has no space in it"),
        (helper(), "notify", json!("all"), "an agent is not told"),
        (Member::of("user:7"), "follows", json!("on"), "is no agent"),
        (helper(), "colour", json!("red"), "is not something said"),
    ] {
        let refused = member.set(name, &value).unwrap_err();
        assert!(refused.contains(says), "{name}={value}: {refused}");
    }
    // Nothing leaves it unsaid.
    let unsaid = helper().set("role", &json!("watcher")).unwrap().set("role", &Value::Null).unwrap();
    assert!(unsaid.says_nothing());
}

#[test]
fn whether_an_agent_follows_is_its_own_say_then_its_roles_then_the_boards() {
    let watcher = helper().set("role", &json!("watcher")).unwrap();
    let asked = helper().set("role", &json!("asked")).unwrap();
    let own = asked.clone().set("follows", &json!("on")).unwrap();
    assert_eq!(members::follows(None, true), (true, members::FROM_BOARD));
    assert_eq!(members::follows(Some(&helper()), false), (false, members::FROM_BOARD));
    assert_eq!(members::follows(Some(&watcher), false), (true, members::FROM_ROLE));
    assert_eq!(members::follows(Some(&asked), true), (false, members::FROM_ROLE));
    assert_eq!(members::follows(Some(&own), false), (true, members::FROM_CARD));
    let scout = Member::of("agent:scout").set("role", &json!("watcher")).unwrap();
    let clerk = Member::of("agent:clerk").set("follows", &json!("off")).unwrap();
    // Only those it says something of, by name: the rest go as the board says.
    assert_eq!(
        members::following(&[helper(), scout, clerk]),
        [("scout".to_string(), true), ("clerk".to_string(), false)]
    );
}

#[test]
fn what_a_person_is_told_and_what_an_agent_may_do_fall_back_to_their_own() {
    let person = Member::of("user:7");
    assert_eq!(members::notify(None), ("mentions", members::FROM_OWN));
    assert_eq!(
        members::notify(Some(&person.clone().set("role", &json!("watcher")).unwrap())),
        ("all", members::FROM_ROLE)
    );
    assert_eq!(
        members::notify(Some(&person.set("notify", &json!("none")).unwrap())),
        ("none", members::FROM_CARD)
    );
    let reads = helper().set("may", &json!("read")).unwrap();
    let changes = helper().set("may", &json!("change")).unwrap();
    assert_eq!(members::may_change(None, true), (true, members::FROM_OWN));
    assert_eq!(members::may_change(Some(&reads), true), (false, members::FROM_CARD));
    // Never more than it holds.
    assert_eq!(members::may_change(Some(&changes), false), (false, members::FROM_CARD));
}

#[test]
fn an_agent_past_its_spend_limit_on_a_card_stops_there_and_it_is_said_why() {
    let limited = helper().set("turns", &json!(2)).unwrap().set("cost", &json!(1)).unwrap();
    assert_eq!(members::spent(None, 99, 99.0), None);
    assert_eq!(members::spent(Some(&limited), 1, 0.5), None);
    let turns = members::spent(Some(&limited), 2, 0.5).unwrap();
    assert!(turns.starts_with("helper has had 2 turns on this card"), "{turns}");
    let cost = members::spent(Some(&limited), 1, 1.25).unwrap();
    assert!(cost.contains("have cost $1.25, and its Members allow $1.00"), "{cost}");
}

#[test]
fn a_change_of_who_is_on_a_card_is_said_in_words_of_what_changed() {
    let reviewer = helper().set("role", &json!("reviewer")).unwrap();
    let quiet = reviewer.clone().set("follows", &json!("off")).unwrap();
    for (was, now, says) in [
        (None, Some(helper()), "brought helper onto it"),
        (None, Some(reviewer.clone()), "brought helper onto it, and made helper a reviewer here"),
        (Some(reviewer.clone()), Some(quiet.clone()), "set helper to answer here only when named"),
        (Some(quiet.clone()), None, "took helper off it"),
        (
            Some(helper()),
            Some(helper().set("model", &json!("deep")).unwrap().set("turns", &json!(1)).unwrap()),
            "set helper to run on deep here and limited helper to 1 turn here",
        ),
        (Some(reviewer.clone()), Some(helper()), "gave helper no role of its own here"),
    ] {
        assert_eq!(members::said(was.as_ref(), now.as_ref(), "helper"), says);
    }
}

#[test]
fn the_reviewers_a_card_names_are_its_agents_whose_role_there_is_a_reviewer() {
    let all = [
        helper().set("role", &json!("reviewer")).unwrap(),
        Member::of("user:7").set("role", &json!("reviewer")).unwrap(),
        Member::of("agent:scout").set("role", &json!("watcher")).unwrap(),
        Member::of("agent:clerk").set("role", &json!("reviewer")).unwrap(),
    ];
    assert_eq!(members::reviewers(&all), ["helper", "clerk"]);
}

fn person(named: &[&str]) -> Said {
    Said { by: Speaker::Person, named: named.iter().map(|one| one.to_string()).collect(), stop: false }
}

#[test]
fn an_agent_its_card_sets_to_follow_answers_without_being_named_is_not_handed_off_and_is_told_to_stop_by_words()
 {
    let follows = Follows { board: false, own: vec![("helper".into(), true)] };
    // Never named, it is asked by what people say.
    let came = talk_as(&[person(&[])], &follows, false);
    assert_eq!(came.asked, ["helper"]);
    // Another named is asked, and the helper follows still.
    let came = talk_as(&[person(&["scout"]), person(&[])], &follows, false);
    assert_eq!(came.asked, ["helper"], "the scout follows nothing on a board that says so");
    // Told to stop by words, it is told to stop, which whoever reads the
    // card takes in by setting its Members not to follow there.
    let stop = Said { stop: true, ..person(&["helper"]) };
    assert_eq!(talk_as(std::slice::from_ref(&stop), &follows, false).stopped, ["helper"]);
    let set_off = Follows { board: false, own: vec![("helper".into(), false)] };
    assert_eq!(talk_as(&[stop, person(&[])], &set_off, false).asked, Vec::<String>::new());
}

#[test]
fn an_agent_its_card_sets_not_to_follow_answers_only_where_it_is_named() {
    let follows = Follows { board: true, own: vec![("helper".into(), false)] };
    let came = talk_as(&[person(&["helper", "scout"]), person(&[])], &follows, false);
    assert_eq!(came.asked, ["scout"]);
    assert_eq!(came.following, ["scout"]);
    assert_eq!(talk_as(&[person(&["helper"])], &follows, false).asked, ["helper"], "named, it answers");
}
