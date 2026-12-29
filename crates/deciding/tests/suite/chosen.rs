use deciding::chosen::{decision, without_decision};

#[test]
fn the_last_choice_stands_and_neither_choice_is_shown() {
    let options = ["blocked".into(), "done".into()];
    for (last, choice) in [("", "blocked"), ("\nDECISION: done", "done")] {
        let reply = format!("Hand-back\n**DECISION: blocked**\n\nFollow-up{last}");
        assert_eq!(decision(&reply, &options).as_deref(), Some(choice));
        assert_eq!(without_decision(&reply, &options), "Hand-back\n\nFollow-up");
    }
}
