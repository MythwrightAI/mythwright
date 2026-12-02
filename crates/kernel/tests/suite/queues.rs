//! What an agent's queue does, as its slot says (`kernel::queues`).

use kernel::queues::{OnStop, Order, asked_by_a_message};

#[test]
fn each_word_of_stopping_is_read_back_as_it_is_said_and_anything_else_is_refused_naming_the_words() {
    for word in OnStop::WORDS {
        assert_eq!(OnStop::of(word).map(OnStop::word), Ok(*word));
    }
    assert_eq!(OnStop::of("hand-on"), Ok(OnStop::HandOn));
    let refused = OnStop::of("drop").unwrap_err();
    assert!(refused.contains("`drop`") && refused.contains("`keep`"), "{refused}");
    // What is kept and cannot be read is what ships.
    assert_eq!(OnStop::kept("drop"), OnStop::Fail);
    assert_eq!(OnStop::default(), OnStop::Fail);
}

#[test]
fn each_order_is_read_back_as_it_is_said_and_anything_else_is_refused_naming_the_words() {
    for word in Order::WORDS {
        assert_eq!(Order::of(word).map(Order::word), Ok(*word));
    }
    assert_eq!(Order::of("people-first"), Ok(Order::PeopleFirst));
    assert!(Order::of("newest").unwrap_err().contains("`oldest`"));
    assert_eq!(Order::kept(""), Order::Oldest);
}

#[test]
fn a_message_asked_in_no_askers_word_is_a_persons_and_work_a_step_asked_for_is_not() {
    let cases = [
        ("message", None, true),
        ("message", Some(""), true),
        ("message", Some("round-2"), false),
        ("task", None, false),
        ("task", Some("round-1"), false),
        ("consult", Some("seat"), false),
    ];
    for (kind, asking, person) in cases {
        assert_eq!(asked_by_a_message(kind, asking), person, "{kind} {asking:?}");
    }
}

#[test]
fn the_oldest_order_ranks_everything_alike_and_the_others_put_one_kind_first() {
    let cases = [
        (Order::Oldest, "message", 0),
        (Order::Oldest, "task", 0),
        (Order::PeopleFirst, "message", 0),
        (Order::PeopleFirst, "task", 1),
        (Order::PeopleFirst, "consult", 1),
        (Order::CardsFirst, "message", 1),
        (Order::CardsFirst, "task", 0),
    ];
    for (order, kind, rank) in cases {
        assert_eq!(order.rank(kind, None), rank, "{order:?} {kind}");
    }
}

#[test]
fn what_is_held_of_a_queue_is_what_its_slot_said_last() {
    let held = kernel::queues::Held::default();
    assert_eq!((held.order("a"), held.stopped("a")), (Order::Oldest, false));
    held.is("a", Order::PeopleFirst, false);
    assert_eq!((held.order("a"), held.stopped("a")), (Order::PeopleFirst, true));
    held.is("a", Order::Oldest, true);
    assert_eq!((held.order("a"), held.stopped("a")), (Order::Oldest, false));
}
