//! The checks a step of a guided process names (`deciding::checked`, card 1420): tables of what each is handed
//! and every way it fails, each with its sentence, and a pass.

use deciding::checked::{sections, team};
use deciding::tickets::checked;
use serde_json::{Value, json};

fn listed(words: &[&str]) -> Vec<String> {
    words.iter().map(|one| one.to_string()).collect()
}

#[test]
fn a_plans_tickets_hold_together_or_each_way_they_do_not_is_said() {
    // The tickets; the milestones the plan names; the start of each sentence said, in order.
    let cases: Vec<(Value, Vec<String>, Vec<&str>)> = vec![
        // They hold together: in a line, as a tree, with parts and milestones known.
        (json!([{ "title": "Floor" }, { "title": "Shelves", "after": [1] }]), listed(&[]), vec![]),
        (
            json!([{ "title": "Shop", "milestone": "one" }, { "title": "Till", "part_of": 1, "after": [1], "milestone": "one" }]),
            listed(&["one", "two"]),
            vec![],
        ),
        (json!([]), listed(&[]), vec![]),
        // A ticket with no title.
        (json!([{ "body": "no title" }]), listed(&[]), vec!["ticket 1 has no `title`"]),
        // One that waits on itself, or on one that is not there.
        (json!([{ "title": "a", "after": [1] }]), listed(&[]), vec!["ticket 1 waits on itself"]),
        (
            json!([{ "title": "a", "after": [3] }]),
            listed(&[]),
            vec!["ticket 1 waits on 3, and there is no such ticket"],
        ),
        (
            json!([{ "title": "a", "after": [0] }]),
            listed(&[]),
            vec!["ticket 1 waits on 0, and there is no such ticket"],
        ),
        (json!([{ "title": "a", "after": "1" }]), listed(&[]), vec!["`after` of ticket 1 is the places"]),
        // Several that wait on each other in a ring.
        (
            json!([{ "title": "a", "after": [3] }, { "title": "b", "after": [1] }, { "title": "c", "after": [2] }]),
            listed(&[]),
            vec!["tickets 1, 3, 2 wait on each other in a ring"],
        ),
        // A part of itself, or of one that is not there.
        (json!([{ "title": "a", "part_of": 1 }]), listed(&[]), vec!["ticket 1 is part of itself"]),
        (
            json!([{ "title": "a", "part_of": 9 }]),
            listed(&[]),
            vec!["ticket 1 is part of 9, and there is no such ticket"],
        ),
        // A milestone the plan does not name; with none named, any is.
        (
            json!([{ "title": "a", "milestone": "three" }]),
            listed(&["one"]),
            vec!["ticket 1 is for the milestone `three`"],
        ),
        (json!([{ "title": "a", "milestone": "three" }]), listed(&[]), vec![]),
        // Several ways at once, each said.
        (
            json!([{ "after": [1] }, { "title": "b", "part_of": 5 }]),
            listed(&[]),
            vec!["ticket 1 has no `title`", "ticket 1 waits on itself", "ticket 2 is part of 5"],
        ),
    ];
    for (tickets, milestones, said) in cases {
        let reasons = checked(tickets.as_array().unwrap(), &milestones);
        assert_eq!(reasons.len(), said.len(), "{tickets}: {reasons:?}");
        for (reason, starts) in reasons.iter().zip(&said) {
            assert!(reason.starts_with(starts), "{tickets}: `{reason}` begins otherwise than `{starts}`");
        }
    }
}

#[test]
fn a_document_has_each_section_its_caller_lists_or_each_it_misses_is_said() {
    let spec =
        "# Spec\n\n## Purpose\n\nMugs for the morning.\n\n## Users\n\n### Buyers\n\nPeople who buy mugs.\n";
    // The document; the sections asked; the start of each sentence said, in order.
    let cases: [(&str, Vec<String>, Vec<&str>); 9] = [
        (spec, listed(&["Purpose", "Users"]), vec![]),
        // Asked in other letters, with a colon, or marked: the same section.
        (spec, listed(&["purpose:", "**Users**"]), vec![]),
        (spec, listed(&[]), vec![]),
        (spec, listed(&["Purpose", "Platform"]), vec!["it has no section `Platform`"]),
        (
            "## Purpose\n\n## Users\n\nSome.\n",
            listed(&["Purpose", "Users"]),
            vec!["its section `Purpose` says nothing"],
        ),
        ("", listed(&["Purpose"]), vec!["it has no section `Purpose`"]),
        // A heading in a block of code is no heading.
        ("```\n## Purpose\n```\n", listed(&["Purpose"]), vec!["it has no section `Purpose`"]),
        // A heading with no space after its marks is no heading.
        ("##Purpose\n\nWords.\n", listed(&["Purpose"]), vec!["it has no section `Purpose`"]),
        (
            "# Spec\n",
            listed(&["Purpose", "Users"]),
            vec!["it has no section `Purpose`", "it has no section `Users`"],
        ),
    ];
    for (content, required, said) in cases {
        let missed = sections(content, &required);
        assert_eq!(missed.len(), said.len(), "{content:?}: {missed:?}");
        for (one, starts) in missed.iter().zip(&said) {
            assert!(one.starts_with(starts), "{content:?}: `{one}` begins otherwise than `{starts}`");
        }
    }
}

#[test]
fn a_team_covers_its_work_or_each_way_it_does_not_is_said() {
    let usual = json!([
        { "title": "work", "role": "worker", "does": "work" },
        { "title": "review", "role": "reviewer", "does": "review" },
    ]);
    let agents = |rows: Value| rows.as_array().unwrap().clone();
    // The agents' rows; the stages; the start of each sentence said, in order.
    let cases: Vec<(Value, Value, Vec<&str>)> = vec![
        // The usual team, a count said or not.
        (
            json!([{ "role": "worker", "count": 1 }, { "role": "reviewer", "count": 1 }]),
            usual.clone(),
            vec![],
        ),
        (json!([{ "role": "worker" }, { "role": "reviewer" }]), usual.clone(), vec![]),
        // A reviewer of another name, who works the stage that reviews.
        (
            json!([{ "role": "worker" }, { "role": "critic" }]),
            json!([{ "title": "work", "role": "worker" }, { "title": "look", "role": "critic", "does": "review" }]),
            vec![],
        ),
        // Nobody reviews: none of the role, or a row of it brought up none.
        (
            json!([{ "role": "worker", "count": 1 }]),
            json!([{ "title": "work", "role": "worker", "does": "work" }]),
            vec!["nobody reviews"],
        ),
        (
            json!([{ "role": "worker", "count": 1 }, { "role": "reviewer", "count": 0 }]),
            usual.clone(),
            vec![
                "its stage `review` is worked by the role `reviewer`, and no agent is of it",
                "nobody reviews",
            ],
        ),
        // A role no agent covers.
        (
            json!([{ "role": "reviewer", "count": 1 }]),
            usual.clone(),
            vec!["its stage `work` is worked by the role `worker`, and no agent is of it"],
        ),
        // No agent at all.
        (json!([]), json!([]), vec!["it has no agent", "nobody reviews"]),
    ];
    for (rows, stages, said) in cases {
        let missed = team(&agents(rows.clone()), stages.as_array().unwrap());
        assert_eq!(missed.len(), said.len(), "{rows} {stages}: {missed:?}");
        for (one, starts) in missed.iter().zip(&said) {
            assert!(one.starts_with(starts), "{rows}: `{one}` begins otherwise than `{starts}`");
        }
    }
}
