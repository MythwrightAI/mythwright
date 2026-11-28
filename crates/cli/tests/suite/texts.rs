//! `texts`: how what is running comes by new blueprints, said and changed
//! from the terminal.

use crate::Rig;

#[tokio::test(flavor = "multi_thread")]
async fn the_terminal_says_how_texts_are_come_by_and_changes_it_saying_what_following_gives_up() {
    let rig = Rig::signed_in().await;
    let usual = rig.run(&["texts"]).await.ok();
    assert!(
        usual.starts_with("nothing was said of how texts are come by, so it is as usual for "),
        "{usual}"
    );
    assert!(usual.contains("A text that is taken lands in place"), "{usual}");

    let held = rig.run(&["texts", "held", "--lands", "again"]).await.ok();
    assert!(held.starts_with("texts are held: what is running goes on with the blueprints it has"), "{held}");
    assert!(
        held.contains("lands by its steps being run again") && held.contains("\nsaid by user:"),
        "{held}"
    );

    // Following says what it gives up, to the owner who turns it on.
    let follow = rig.run(&["texts", "follow", "--lands", "in-place"]).await.ok();
    assert!(
        follow.starts_with("texts are followed: a blueprint that changes is taken as it changes"),
        "{follow}"
    );
    assert!(
        follow.contains("an agent among them, changes what runs with the authority of whoever applied it"),
        "{follow}"
    );
    assert!(follow.contains("lands in place"), "{follow}");
    // And with nothing held, there is nothing to put a tree back on.
    let unknown = rig.run(&["texts", "sometimes"]).await;
    assert_eq!(unknown.code, 1, "{}", unknown.out);
    assert!(unknown.err.contains("is not a way texts are come by"), "{}", unknown.err);
    let back = rig.run(&["texts", "usual"]).await.ok();
    assert!(back.starts_with("nothing was said of how texts are come by"), "{back}");
    assert!(rig.run(&["help", "texts"]).await.ok().contains("How texts are come by:"));
}

#[tokio::test(flavor = "multi_thread")]
async fn words_a_blueprint_links_are_made_a_projects_own_under_their_own_name() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let name = "std/prompts/lane-round.md";
    let made = rig.run(&["own", name, "--project", "shop"]).await.ok();
    let file = format!("@blueprints/{name}");
    assert!(made.starts_with(&format!("`{name}` is now `shop`'s own: `{file}`\n")), "{made}");
    // Words have no summary to explain them by: what was forked from is said by `--say`.
    assert!(made.contains(&format!("own {name} --project shop --say` says that")), "{made}");
    let own = rig.placed("shop").join(name);
    assert!(own.is_file(), "{made}");
    assert!(!rig.placed("shop").join(brand::blueprint_file(name)).exists());
    let same = rig.run(&["own", name, "--project", "shop", "--say"]).await.ok();
    assert!(same.contains("it says what the one that ships says"), "{same}");
    assert!(same.contains("Nowhere: it is the default as it was forked."), "{same}");
    // Another blank in the project's words: said as words, with no version.
    let text = std::fs::read_to_string(&own).unwrap();
    std::fs::write(&own, text.replacen("${why}", "${why} ${tone}", 1)).unwrap();
    let moved = rig.run(&["own", name, "--project", "shop", "--say"]).await.ok();
    assert!(moved.contains("; it was changed since it was forked"), "{moved}");
    let differs = "Where it differs from the default it was forked from";
    assert_eq!(part(&moved, differs), ["Its words changed.", "The blank `${tone}` is new."], "{moved}");
    assert!(!moved.contains("version"), "words say none: {moved}");
    let back = rig.run(&["own", name, "--project", "shop", "--back", "--force"]).await.ok();
    assert!(back.contains("is the one that ships again in `shop`") && !own.exists(), "{back}");
}

/// The part of what a terminal printed that is headed `title`: its lines, as far as the next heading.
fn part<'a>(printed: &'a str, title: &str) -> Vec<&'a str> {
    let after = printed.split(&format!("\n{title}\n")).nth(1).unwrap_or_default();
    after.lines().take_while(|line| line.starts_with("  ")).map(str::trim).collect()
}
