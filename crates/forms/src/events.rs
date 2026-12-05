//! What is said of a form (card 926): that somebody sent one, to them
//! alone, and who may send one, to whoever may read its table. A sent
//! form's row is said by its own `record.created`, marked with the form,
//! in the same write.

use behaviour::EventSpec;
use behaviour::ValueType::*;
use behaviour::events::ANYONE;

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "form.sent",
            "Somebody sent a form: told to them alone, with what they answered as they sent it and no row's id, in \
             the write that keeps the row.",
        )
        .field("project", String, "the project")
        .field("table", String, "the table the form adds a row to")
        .field("form", String, "the form, by its id")
        .field("at", Int, "when, in milliseconds since 1970")
        .field("answers", Object, "what was answered, by each question's field"),
        EventSpec::new(
            "form.senders",
            "Who may send a form was said again: who was let in or out, by whom; told to whoever may read its table.",
        )
        .field("project", String, "the project")
        .field("table", String, "the table")
        .field("form", String, "the form, by its id")
        .field("senders", List, "who may send it now: `members`, `user:<id>` or `group:<id>` each")
        .field("was", List, "who could send it before")
        .field("by", String, "who said so, as an actor: whose leave it is sent by from now"),
    ];
    behaviour::events::heard(all, &[("form.sent", ANYONE), ("form.senders", "records:read")])
}
