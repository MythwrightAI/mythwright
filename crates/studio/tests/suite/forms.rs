//! What a form may be (`typed::forms`, card 926, F1), as plain values: a form of a table written by hand, asking each
//! field the table needs and only fields a person fills in, refused in its sentence otherwise; which form it is and
//! who may send it are the daemon's, never what is sent or declared; and a view from before reads as it did.

use serde_json::{Value, json};
use studio::views::Visibility;
use studio::whose::{Saving, put};
use studio::{Collection, View};
use typed::forms::{Form, Question, settled, shared};

/// A table of leads: a name it needs, an email, a budget, a flag and a choice.
fn leads(fields: Value) -> Collection {
    Collection {
        project: "shop".into(),
        name: "leads".into(),
        model: None,
        fields: serde_json::from_value(fields).unwrap(),
        views: Vec::new(),
        store: studio::Store::Local,
        owner: None,
        of_type: None,
        type_version: None,
        created: 0,
        updated: 0,
        formers: Vec::new(),
        history: Vec::new(),
        at: None,
        takes: None,
        reads: None,
        steers: None,
        shown: Default::default(),
        fields_kept: Default::default(),
    }
}

fn fields() -> Value {
    json!([
        { "name": "name", "kind": "text", "required": true },
        { "name": "email", "kind": "text" },
        { "name": "budget", "kind": "number" },
        { "name": "approved", "kind": "flag" },
        { "name": "owner", "kind": "actor" },
    ])
}

fn asks(fields: &[(&str, bool)]) -> Form {
    Form {
        title: "Talk to us".into(),
        questions: fields
            .iter()
            .map(|(field, required)| Question {
                field: field.to_string(),
                required: *required,
                ..Question::default()
            })
            .collect(),
        ..Form::default()
    }
}

fn refused(table: &Collection, form: &Form, why: &str) {
    let said = form.check(table).expect_err("refused").message;
    assert!(said.contains(why), "expected `{why}` in: {said}");
}

#[test]
fn a_form_asking_what_a_person_fills_in_of_a_table_written_by_hand_is_a_form() {
    assert!(asks(&[("name", true), ("email", false), ("budget", false)]).check(&leads(fields())).is_ok());
}

#[test]
fn each_thing_a_form_may_not_be_is_refused_in_its_sentence() {
    let table = leads(fields());
    refused(&table, &asks(&[("email", false)]), "does not ask `name` as needed");
    refused(&table, &asks(&[("name", false)]), "does not ask `name` as needed");
    refused(
        &table,
        &asks(&[("name", true), ("colour", false)]),
        "asks `colour`, which is no field of the table",
    );
    refused(&table, &asks(&[("name", true), ("email", false), ("email", false)]), "asks `email` twice");
    refused(
        &table,
        &asks(&[("name", true), ("owner", false)]),
        "asks `owner`, which a person does not fill in",
    );
    refused(&table, &Form::default(), "asks nothing");
    // A limit is so many times over one of its spans (F4), and a span that is none of them, or no times, is refused.
    let limited = |count: u32, per: &str| Form {
        limit: Some(typed::forms::Limit { count, per: per.into(), each: true }),
        ..asks(&[("name", true)])
    };
    refused(&table, &limited(1, "fortnight"), "a limit is how many times over one of hour, day, week, ever");
    refused(&table, &limited(0, "day"), "a limit is how many times over one of hour, day, week, ever");
    for per in typed::forms::SPANS {
        assert!(limited(3, per).check(&table).is_ok(), "{per}");
    }
    // A table whose rows another keeps, or a guarded field, takes no form.
    let mut kept = leads(fields());
    kept.store = studio::Store::Files;
    refused(&kept, &asks(&[("name", true)]), "this factory's own database");
    let mut steering = leads(fields());
    steering.steers = Some("cards".into());
    refused(&steering, &asks(&[("name", true)]), "written by what keeps it");
    let mut guarded = fields();
    guarded[3]["takes"] = json!(["admin"]);
    refused(&leads(guarded), &asks(&[("name", true)]), "writing its field `approved` takes more");
}

fn form_view(name: &str, form: Form) -> View {
    View { name: name.into(), kind: "form".into(), saved: true, form: Some(form), ..View::default() }
}

#[test]
fn which_form_it_is_and_who_may_send_it_are_the_daemons_never_what_is_sent() {
    let mut table = leads(fields());
    // Sent saying an id, senders and a granter of its own choosing: none of it is kept.
    let mut sent = asks(&[("name", true)]);
    (sent.id, sent.senders, sent.granted_by) =
        (Some("form_mine".into()), vec!["members".into()], Some("user:eve".into()));
    let saving = Saving { was: None, share: true };
    let kept =
        put("leads", &mut table.views, form_view("Talk", sent), &saving, "user:ada", || Ok(())).unwrap();
    let form = kept.form.unwrap();
    assert_eq!((form.id, form.senders, form.granted_by), (None, Vec::<String>::new(), None));
    // Shared, it is given an id made here, which a later save carries over with who may send it.
    let made = settled(&mut table, "Talk", 1_000, &|_| false).unwrap();
    let id = made.form.as_ref().and_then(|form| form.id.clone()).expect("an id once shared");
    assert!(id.starts_with("form_") && id != "form_mine", "{id}");
    table.views[0].form.as_mut().unwrap().senders = vec!["members".into()];
    let mut again = asks(&[("name", true), ("email", false)]);
    again.senders = vec!["user:eve".into()];
    let kept =
        put("leads", &mut table.views, form_view("Talk", again), &Saving::default(), "user:ada", || Ok(()))
            .unwrap();
    let form = kept.form.unwrap();
    assert_eq!((form.id.as_deref(), form.senders.clone()), (Some(id.as_str()), vec!["members".to_string()]));
    assert!(shared(&table, &id).is_some(), "found by its id once shared");
}

#[test]
fn a_forms_id_is_made_again_where_another_form_of_its_project_has_it() {
    let mut table = leads(fields());
    let saving = Saving { was: None, share: true };
    put(
        "leads",
        &mut table.views,
        form_view("Talk", asks(&[("name", true)])),
        &saving,
        "user:ada",
        || Ok(()),
    )
    .unwrap();
    // The first id made is another table's form's: one more is made, and that is kept.
    let tried = std::sync::Mutex::new(Vec::<String>::new());
    let elsewhere = |id: &str| {
        let mut tried = tried.lock().unwrap();
        tried.push(id.to_string());
        tried.len() == 1
    };
    let made = settled(&mut table, "Talk", 1_000, &elsewhere).unwrap();
    let id = made.form.and_then(|form| form.id).unwrap();
    let tried = tried.lock().unwrap();
    assert!(tried.len() >= 2 && tried[0] != id && tried.last() == Some(&id), "{tried:?} {id}");
}

#[test]
fn a_private_form_is_given_no_id_and_is_found_by_none() {
    let mut table = leads(fields());
    put(
        "leads",
        &mut table.views,
        form_view("Mine", asks(&[("name", true)])),
        &Saving::default(),
        "user:ada",
        || Ok(()),
    )
    .unwrap();
    let made = settled(&mut table, "Mine", 1_000, &|_| false).unwrap();
    assert_eq!((made.visibility, made.form.unwrap().id), (Visibility::Private, None));
}

#[test]
fn a_view_from_before_forms_reads_and_is_written_as_it_was() {
    let before = json!({ "name": "All", "kind": "table", "saved": true, "visibility": "shared" });
    let view: View = serde_json::from_value(before.clone()).unwrap();
    assert_eq!(view.form, None);
    let written = serde_json::to_value(&view).unwrap();
    assert!(written.get("form").is_none(), "{written}");
}

#[test]
fn a_table_type_writes_a_shared_form_without_which_it_is_or_who_may_send_it() {
    let mut form = asks(&[("name", true)]);
    (form.id, form.senders, form.granted_by) =
        (Some("form_1".into()), vec!["members".into()], Some("user:ada".into()));
    let view = View { visibility: Visibility::Shared, ..form_view("Talk", form) };
    let written = typed::written::views(&[view]);
    let said = &written["Talk"]["form"];
    assert!(said["questions"].is_array(), "{said}");
    for daemons in ["id", "senders", "granted_by"] {
        assert!(said.get(daemons).is_none(), "{daemons} written: {said}");
    }
}

#[test]
fn a_form_is_never_declared() {
    let views = json!({ "Talk": { "kind": "form" } });
    let said = typed::declared::Spec::read(&fields_map(), &views, None).expect_err("refused").message;
    assert!(said.contains("is a form, which is made by somebody who may change the table"), "{said}");
}

fn fields_map() -> Value {
    json!({ "name": { "type": "text", "required": true } })
}
