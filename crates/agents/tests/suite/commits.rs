//! A commit of a project's repository as `places::commit` reads it from
//! what git answered: which words are commits, the commit itself, the
//! branches that hold it, the files it changed and where a remote shows
//! it, each a function of plain values held to its cases.

use places::commit::{
    Filed, Holder, One, Touched, Who, counted, filed, holding, is_id, known_in, one, page_of, paths, pieces,
};

const WHOLE: &str = "8f340d97a1b2c3d4e5f60718293a4b5c6d7e8f90";

#[test]
fn a_word_is_asked_about_only_where_it_is_written_as_a_commits_id() {
    let cases = [
        ("8f340d9", true),
        ("8f340d97", true),
        (WHOLE, true),
        ("1234567", true),
        ("8f340d", false),
        ("8F340D97", false),
        ("8f340d97z", false),
        ("--all", false),
        ("HEAD~1", false),
        ("8f340d97a1b2c3d4e5f60718293a4b5c6d7e8f901", false),
    ];
    for (word, expected) in cases {
        assert_eq!(is_id(word), expected, "{word}");
    }
}

#[test]
fn a_word_is_a_commit_only_where_git_says_what_it_names_is_one_that_begins_with_it() {
    let asked: Vec<String> =
        ["8f340d9", "deadbee", "abcdef0", "1234567", "cafe123"].iter().map(|word| word.to_string()).collect();
    let said = format!(
        "{WHOLE} commit\ndeadbee missing\nabcdef0 ambiguous\n1234567aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa tree\n\
         0000000000000000000000000000000000000001 commit\n"
    );
    let known = known_in(&asked, &said);
    // A tree is no commit; and a branch called `cafe123` is at a commit that does not begin with it.
    assert_eq!(known.into_iter().collect::<Vec<_>>(), [("8f340d9".to_string(), WHOLE.to_string())]);
    assert!(known_in(&asked, "").is_empty(), "git said nothing: nothing is known");
}

#[test]
fn a_commit_is_read_with_its_message_whole_and_who_wrote_and_committed_it() {
    let said = format!(
        "{WHOLE}\0Ada\0ada@example.com\x001700000000\0Bo\0bo@example.com\x001700000060\0aaaaaaa bbbbbbb\0\
         Add the cart\n\nIt holds what is bought.\n\n"
    );
    assert_eq!(
        one(&said),
        Some(One {
            commit: WHOLE.into(),
            author: Who { name: "Ada".into(), email: "ada@example.com".into(), at: 1_700_000_000_000 },
            committer: Who { name: "Bo".into(), email: "bo@example.com".into(), at: 1_700_000_060_000 },
            parents: vec!["aaaaaaa".into(), "bbbbbbb".into()],
            message: "Add the cart\n\nIt holds what is bought.".into(),
        })
    );
    let first = format!("{WHOLE}\0Ada\0a@x\x001\0Ada\0a@x\x001\0\0First\n");
    assert_eq!(one(&first).map(|one| one.parents), Some(vec![]), "a first commit has no parent");
    for broken in ["", "nothing", "8f340d9\0Ada\0a@x\0soon\0Ada\0a@x\x001\0\0x"] {
        assert_eq!(one(broken), None, "{broken:?}");
    }
}

#[test]
fn the_branches_that_hold_a_commit_are_its_own_first_and_no_remotes_head() {
    let said = "refs/remotes/origin/HEAD\nrefs/remotes/origin/main\nrefs/heads/main\nrefs/heads/lane/shop-4\nrefs/tags/v1\n";
    assert_eq!(
        holding(said),
        [
            Holder { name: "main".into(), remote: None },
            Holder { name: "lane/shop-4".into(), remote: None },
            Holder { name: "origin/main".into(), remote: Some("origin".into()) },
        ]
    );
}

#[test]
fn the_files_a_commit_changed_are_each_given_their_piece_of_the_patch_and_what_it_adds_and_takes_away() {
    let named = "M\0README.md\0R090\0old/cart.rs\0src/cart.rs\0A\0new file.txt\0D\0gone.md\0";
    let touched = paths(named);
    assert_eq!(
        touched,
        [
            Touched { path: "README.md".into(), was: None, how: "modified" },
            Touched { path: "src/cart.rs".into(), was: Some("old/cart.rs".into()), how: "renamed" },
            Touched { path: "new file.txt".into(), was: None, how: "added" },
            Touched { path: "gone.md".into(), was: None, how: "deleted" },
        ]
    );
    let patch = "diff --git a/README.md b/README.md\nindex 1..2 100644\n--- a/README.md\n+++ b/README.md\n\
                 @@ -1,2 +1,2 @@\n # Shop\n-old\n+new\n+more\n\
                 diff --git a/old/cart.rs b/src/cart.rs\nsimilarity index 90%\n";
    let split = pieces(patch);
    assert_eq!(split.len(), 2);
    assert!(split[0].starts_with("diff --git a/README.md") && split[0].ends_with("+more\n"));
    assert_eq!(counted(&split[0]), (2, 1), "the lines `---` and `+++` before the first `@@` are not counted");
    assert_eq!(counted(&split[1]), (0, 0));
    let (files, more) = filed(touched, split);
    assert_eq!(more, 0);
    assert_eq!(files.len(), 4);
    assert_eq!((files[0].added, files[0].removed), (2, 1));
    // The patch was cut before the last two: they are listed with nothing of it.
    assert_eq!(files[3], Filed { path: files[3].path.clone(), added: 0, removed: 0, patch: String::new() });
    assert!(pieces("nothing before\n").is_empty());
}

#[test]
fn a_remote_s_page_of_a_commit_is_found_only_for_an_address_a_browser_can_open_there() {
    let page =
        |host: &str, path: &str| Some((host.to_string(), format!("https://{host}/{path}/commit/{WHOLE}")));
    let cases = [
        ("https://example.org/acme/shop.git", page("example.org", "acme/shop")),
        ("https://ada:secret@example.org/acme/shop", page("example.org", "acme/shop")),
        ("git@example.org:acme/shop.git", page("example.org", "acme/shop")),
        ("ssh://git@example.org/acme/shop.git", page("example.org", "acme/shop")),
        (
            "https://example.org:8443/acme/shop/",
            Some(("example.org".into(), format!("https://example.org:8443/acme/shop/commit/{WHOLE}"))),
        ),
        (
            "http://box.local/shop.git",
            Some(("box.local".into(), format!("http://box.local/shop/commit/{WHOLE}"))),
        ),
        ("ssh://git@example.org:2222/acme/shop.git", None),
        ("/home/ada/shop.git", None),
        ("file:///home/ada/shop.git", None),
        ("../shop", None),
        ("https://example.org/", None),
        ("https://example.org/acme/../shop", None),
        ("https://example.org/acme/sh\"op", None),
        ("javascript:alert(1)", None),
    ];
    for (address, expected) in cases {
        assert_eq!(page_of(address, WHOLE), expected, "{address}");
    }
    assert_eq!(page_of("https://example.org/acme/shop", "--all"), None);
}
