//! Whose a view is, as plain values (`typed::whose`): who sees it, what a
//! save or a removal comes to, and a table declared again over views
//! people saved.

use kernel::{Error, Result};
use studio::View;
use studio::views::Visibility;
use studio::whose::{Saving, free, kept_over, put, take};

fn view(name: &str, private_to: Option<&str>) -> View {
    View {
        name: name.into(),
        kind: "table".into(),
        saved: true,
        visibility: if private_to.is_some() { Visibility::Private } else { Visibility::Shared },
        owner: private_to.map(str::to_string),
        ..View::default()
    }
}

fn names(views: &[View]) -> Vec<&str> {
    views.iter().map(|view| view.name.as_str()).collect()
}

fn may() -> Result<()> {
    Ok(())
}

fn may_not() -> Result<()> {
    Err(Error::denied("may not"))
}

#[test]
fn a_private_view_is_seen_by_its_owner_alone_and_a_shared_one_by_everybody() {
    let mine = view("Mine", Some("user:mira"));
    assert!(mine.seen_by("user:mira"));
    assert!(!mine.seen_by("user:theo") && !mine.seen_by("agent:mira") && !mine.seen_by("system"));
    assert!(view("Board", None).seen_by("agent:walls"));
    // One said to be private with nobody's name is nobody's to see.
    assert!(!View { visibility: Visibility::Private, ..view("Lost", None) }.seen_by("user:mira"));
}

#[test]
fn a_new_view_is_its_makers_alone_and_takes_a_name_of_its_own_beside_one_they_cannot_see() {
    let mut views = vec![view("board", None), view("Mine", Some("user:mira"))];
    let kept = put("board", &mut views, view("Mine", None), &Saving::default(), "user:theo", may).unwrap();
    assert_eq!(
        (kept.name.as_str(), kept.visibility, kept.owner.as_deref()),
        ("Mine 2", Visibility::Private, Some("user:theo"))
    );
    // A name a view they see has is refused, renaming onto it included.
    let refused = put(
        "board",
        &mut views,
        view("mine 2", None),
        &Saving { was: Some("board".into()), share: false },
        "user:theo",
        may,
    );
    assert!(refused.unwrap_err().message.contains("has a view called `Mine 2` already"));
    // Saved again, one's own stays one's own; shared, it is everybody's.
    let again = put("board", &mut views, view("Mine", None), &Saving::default(), "user:mira", may).unwrap();
    assert_eq!(again.visibility, Visibility::Private);
    let shared =
        put("board", &mut views, view("Mine", None), &Saving { was: None, share: true }, "user:mira", may)
            .unwrap();
    assert_eq!((shared.visibility, shared.owner.as_deref()), (Visibility::Shared, Some("user:mira")));
    assert_eq!(names(&views), ["board", "Mine", "Mine 2"]);
    // A rename keeps who sees it.
    let renamed = put(
        "board",
        &mut views,
        view("Ours", None),
        &Saving { was: Some("Mine 2".into()), share: false },
        "user:theo",
        may,
    )
    .unwrap();
    assert_eq!(renamed.visibility, Visibility::Private);
    assert_eq!(names(&views), ["board", "Mine", "Ours"]);
    // Nothing is saved by whoever may not change the table.
    assert!(
        put("board", &mut views, view("Theirs", None), &Saving::default(), "user:theo", may_not).is_err()
    );
    assert_eq!(free(&views, "board", None), "board 2");
}

#[test]
fn a_view_is_taken_away_by_whoever_sees_it_and_never_the_last_one_everybody_sees() {
    let mut views = vec![view("board", None), view("Mine", Some("user:mira"))];
    assert!(
        take("board", &mut views, "Mine", "user:theo", may).unwrap_err().message.contains("no view called")
    );
    assert!(
        take("board", &mut views, "board", "user:mira", may)
            .unwrap_err()
            .message
            .contains("only view of `board` everybody sees")
    );
    assert_eq!(take("board", &mut views, "Mine", "user:mira", may).unwrap().name, "Mine");
    assert_eq!(names(&views), ["board"]);
}

#[test]
fn a_table_declared_again_keeps_what_people_saved_and_a_private_view_never_stands_for_a_declared_one() {
    let declared =
        vec![View { saved: false, ..view("board", None) }, View { saved: false, ..view("order", None) }];
    let saved = vec![view("board", None), view("order", Some("user:mira")), view("Mine", Some("user:theo"))];
    let views = kept_over(declared, saved);
    assert_eq!(names(&views), ["board", "order", "order 2", "Mine"]);
    assert!(views[0].saved && !views[1].saved && views[1].visibility == Visibility::Shared);
    assert_eq!(views[2].owner.as_deref(), Some("user:mira"));
}
