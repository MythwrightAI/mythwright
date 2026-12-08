//! Agents talked with on a card: who the newest comment asks and who
//! follows the card after it, from what was said there in order.

use kernel::talked::{Placed, Said, Speaker, Talk, card, heard, says_stop, talk, tops};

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
fn who_said_something_is_told_by_their_actor_and_a_behaviours_step_on_somebodys_leave_is_the_conductor() {
    assert_eq!(Speaker::of("user:ada", false), Speaker::Person);
    assert_eq!(Speaker::of("key:k1", false), Speaker::Person);
    assert_eq!(Speaker::of("agent:helper", false), Speaker::Agent("helper".into()));
    assert_eq!(Speaker::of("user:ada", true), Speaker::Conductor);
    assert_eq!(Speaker::of("key:k1", true), Speaker::Conductor);
    assert_eq!(Speaker::of("conductor:shop", true), Speaker::Conductor);
    // Run as an agent, or as the factory itself, a step's words ask nobody.
    assert_eq!(Speaker::of("agent:helper", true), Speaker::Factory);
    assert_eq!(Speaker::of("system", true), Speaker::Factory);
    assert_eq!(Speaker::of("bot:mythbot", true), Speaker::Factory);
    assert_eq!(Speaker::of("system", false), Speaker::Factory);
    assert_eq!(Speaker::of("bot:Mythbot", false), Speaker::Factory);
    assert_eq!(Speaker::of("conductor:shop", false), Speaker::Factory);
}

fn conductor(named: &[&str]) -> Said {
    Said { by: Speaker::Conductor, ..person(named) }
}

#[test]
fn the_conductor_naming_an_agent_asks_it_however_lately_it_answered_and_hands_it_the_card() {
    // The worker answered since the last person's comment, and is asked all the same.
    let said = [person(&["helper"]), agent("worker", &[]), conductor(&["worker"])];
    assert_eq!(
        talk(&said, true, false),
        came(&["worker"], &["worker"]),
        "handed it as a person's naming hands it"
    );
    assert_eq!(talk(&[conductor(&[])], true, false), came(&[], &[]), "naming nobody, it asks nobody");
    let said = [person(&["helper"]), conductor(&[])];
    assert_eq!(talk(&said, true, false), came(&[], &["helper"]), "and the follower stays");
}

#[test]
fn the_conductor_asks_an_agent_once_between_two_comments_by_people_so_nothing_goes_back_and_forth() {
    let mut said = vec![conductor(&["worker"]), agent("worker", &[])];
    // The worker's acts set the conductor off again: it is not asked a second time.
    said.push(conductor(&["worker"]));
    assert_eq!(talk(&said, true, false).asked, names(&[]));
    // Nor does what the conductor says let agents ask each other in a ring.
    said.push(agent("worker", &["helper"]));
    assert_eq!(talk(&said, true, false).asked, names(&["helper"]));
    said.push(agent("helper", &["worker"]));
    assert_eq!(talk(&said, true, false).asked, names(&[]), "worker was asked already");
    // A person speaks: the conductor may ask it again.
    said.push(person(&[]));
    said.push(conductor(&["worker"]));
    assert_eq!(talk(&said, true, false).asked, names(&["worker"]));
    // Told to stop by the conductor's words, it asks nobody and they follow no more.
    let said = [person(&["worker"]), Said { stop: true, ..conductor(&["worker"]) }];
    assert_eq!(talk(&said, true, false), came(&[], &[]));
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

/// A comment by a person (`p`) or an agent (`a`), at `seq`, in the thread `top` begins.
fn at(seq: u64, top: u64, by: char) -> Placed {
    Placed { seq, top, person: by == 'p' }
}

#[test]
fn a_comment_that_answers_nothing_is_heard_with_the_cards_conversation_and_an_agents_answers_are_part_of_it()
{
    // A person names an agent (1), which answers under it (2); a person says something on the card (3).
    let said = [at(1, 1, 'p'), at(2, 1, 'a'), at(3, 3, 'p')];
    assert_eq!(heard(&said), vec![0, 1, 2]);
    assert_eq!(card(&said), vec![0, 1, 2]);
}

#[test]
fn a_reply_by_a_person_begins_a_conversation_of_its_thread_from_the_card_as_it_was_at_its_first_comment() {
    // 1 and 3 on the card, 2 the agent's answer to 1, 4 a person's reply to 1, 5 an agent's in that thread.
    let said = [at(1, 1, 'p'), at(2, 1, 'a'), at(3, 3, 'p'), at(4, 1, 'p'), at(5, 1, 'a')];
    assert_eq!(heard(&said[..4]), vec![0, 1, 3], "the card up to 1, and 1's thread; not 3");
    assert_eq!(heard(&said), vec![0, 1, 3, 4]);
    assert_eq!(card(&said), vec![0, 1, 2], "the card's own leaves the thread out from the reply on");
    // A comment on the card after it is heard without the thread.
    let more = [&said[..], &[at(6, 6, 'p')]].concat();
    assert_eq!(heard(&more), vec![0, 1, 2, 5]);
}

#[test]
fn following_and_stopping_hold_for_a_thread_alone() {
    // Ada names helper on the card (1, answered at 2); in 1's thread she names scout (3, answered at 4).
    let placed = [at(1, 1, 'p'), at(2, 1, 'a'), at(3, 1, 'p'), at(4, 1, 'a')];
    let said = [person(&["helper"]), agent("helper", &[]), person(&["scout"]), agent("scout", &[])];
    let read = |placed: &[Placed], said: &[Said]| -> Talk {
        let heard: Vec<Said> = heard(placed).into_iter().map(|at| said[at].clone()).collect();
        talk(&heard, true, false)
    };
    // In the thread, naming nobody asks scout; on the card, helper.
    let in_thread = [&placed[..], &[at(5, 1, 'p')]].concat();
    let on_card = [&placed[..], &[at(5, 5, 'p')]].concat();
    let then = [&said[..], &[person(&[])]].concat();
    assert_eq!(read(&in_thread, &then), came(&["scout"], &["scout"]));
    assert_eq!(read(&on_card, &then), came(&["helper"], &["helper"]));
    // Told to stop in the thread, helper still follows the card.
    let placed = [at(1, 1, 'p'), at(2, 1, 'a'), at(3, 1, 'p'), at(4, 4, 'p')];
    let said = [person(&["helper"]), agent("helper", &[]), stop(&["helper"]), person(&[])];
    assert_eq!(read(&placed, &said), came(&["helper"], &["helper"]));
    assert_eq!(read(&placed[..3], &said[..3]).following, names(&[]));
}

#[test]
fn two_agents_naming_each_other_in_a_thread_are_each_asked_once_there() {
    let placed = [at(1, 1, 'p'), at(2, 1, 'p'), at(3, 1, 'a'), at(4, 1, 'a'), at(5, 1, 'a')];
    let said = [
        person(&[]),
        person(&["helper"]),
        agent("helper", &["scout"]),
        agent("scout", &["helper"]),
        agent("helper", &["scout"]),
    ];
    let asked = |upto: usize| -> Vec<String> {
        let heard: Vec<Said> = heard(&placed[..upto]).into_iter().map(|at| said[at].clone()).collect();
        talk(&heard, true, false).asked
    };
    assert_eq!(asked(3), names(&["scout"]));
    assert_eq!(asked(4), names(&[]), "helper was asked already in this thread");
    assert_eq!(asked(5), names(&[]));
}

#[test]
fn a_reply_is_in_the_thread_of_the_comment_its_chain_begins_with() {
    let said = [(1, None), (2, Some(1)), (3, Some(2)), (4, None), (5, Some(9)), (6, Some(4))];
    assert_eq!(tops(&said), vec![1, 1, 1, 4, 5, 4], "one answering what is not there begins its own");
}

fn asking(worker: &str, named: &[&str]) -> Said {
    Said { by: Speaker::Asking(worker.into()), ..person(named) }
}

#[test]
fn a_worker_asking_its_cards_lead_asks_it_however_lately_it_answered_and_it_still_follows() {
    // The assistant answered since the last person's comment, and is asked all the same.
    let said = [person(&["assistant"]), agent("assistant", &[]), asking("shop-worker-1", &["assistant"])];
    assert_eq!(talk(&said, true, false), came(&["assistant"], &["assistant"]));
    // Not the worker itself, and nobody where it names nobody.
    assert_eq!(talk(&[asking("shop-worker-1", &["shop-worker-1"])], true, false), came(&[], &[]));
    let said = [person(&["assistant"]), agent("assistant", &[]), asking("shop-worker-1", &[])];
    assert_eq!(talk(&said, true, false), came(&[], &["assistant"]), "the follower stays");
}

#[test]
fn after_a_worker_asks_agents_naming_each_other_are_each_asked_once_until_a_person_speaks() {
    let mut said = vec![asking("shop-worker-1", &["helper"])];
    assert_eq!(talk(&said, true, false), came(&["helper"], &["helper"]), "an agent it names is handed it");
    said.push(agent("helper", &["scout"]));
    assert_eq!(talk(&said, true, false).asked, names(&["scout"]));
    said.push(agent("scout", &["helper"]));
    assert_eq!(talk(&said, true, false).asked, names(&[]), "helper was asked already");
    // With following off it asks whom it names, and nobody follows.
    assert_eq!(talk(&said[..1], false, false), came(&["helper"], &[]));
}
