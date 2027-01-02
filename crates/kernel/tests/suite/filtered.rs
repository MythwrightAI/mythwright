//! Which of the person's filters git is told are required, from what it says
//! of their settings, how it is told, and what is read of its stopping; how a
//! file is held to the filter it names; and what a person is told.

use std::path::Path;

use kernel::git::filtered::{
    CHANGED, FILTERS, Filters, Held, NAMES, Put, Unfiltered, changed, named, require, switch_off, takes_in,
    to_require, unfiltered,
};

/// What a person's settings say, each its name and its value.
type Settings = &'static [(&'static str, &'static str)];

/// Settings as git writes them with `-z`: each its name, a line's end and its value.
fn answered(settings: Settings) -> String {
    settings.iter().map(|(name, value)| format!("{name}\n{value}\0")).collect()
}

#[test]
fn a_filter_that_changes_what_goes_in_is_to_be_required_where_the_settings_do_not_say() {
    let cases: [(Settings, &[&str]); 16] = [
        (&[("filter.large.clean", "store %f")], &["large"]),
        (&[("filter.large.process", "store")], &["large"]),
        // One that changes only what goes out is left alone, and so is one with nothing to run.
        (&[("filter.large.smudge", "fetch %f")], &[]),
        (&[("filter.large.clean", ""), ("filter.large.smudge", "fetch %f")], &[]),
        (&[("filter.large.clean", ""), ("filter.large.process", "")], &[]),
        (&[("filter.large.clean", ""), ("filter.large.process", "store")], &["large"]),
        // Whatever the settings say of it holds, wherever that stands.
        (&[("filter.large.clean", "store"), ("filter.large.required", "false")], &[]),
        (&[("filter.large.required", "true"), ("filter.large.clean", "store")], &[]),
        (&[("filter.large.required", ""), ("filter.large.clean", "store")], &[]),
        // The last word on each counts.
        (&[("filter.large.clean", "store"), ("filter.large.clean", "")], &[]),
        (&[("filter.large.clean", ""), ("filter.large.clean", "store")], &["large"]),
        // A name keeps its capitals, and may have dots, spaces and an `=`.
        (
            &[("filter.My.Large one.clean", "store"), ("filter.a=b.clean", "store"), ("filter.a.clean", "x")],
            &["My.Large one", "a", "a=b"],
        ),
        // What is said of one is not said of another.
        (
            &[("filter.Large.clean", "a"), ("filter.large.clean", "b"), ("filter.large.required", "false")],
            &["Large"],
        ),
        // A command of more than one line, with what reads as another setting in it.
        (&[("filter.large.clean", "store\nfilter.large.required\ntrue")], &["large"]),
        // Of no filter by name git makes nothing.
        (&[("filter.clean", "store")], &[]),
        (&[], &[]),
    ];
    for (settings, wanted) in cases {
        assert_eq!(to_require(Some(0), &answered(settings), "").unwrap(), wanted, "{settings:?}");
    }
    // One written with no value at all, which git takes for true, has its name alone.
    let bare = "filter.large.clean\nstore\0filter.large.required\0";
    assert_eq!(to_require(Some(0), bare, "").unwrap(), [""; 0]);
    // It answers 1 where there is none; ended any other way it said nothing of them.
    assert_eq!(to_require(Some(1), "", "").unwrap(), [""; 0]);
    let why = to_require(Some(128), "", "one\nfatal: bad config line 3 in file .git/config").unwrap_err();
    assert!(why.ends_with("settings name: fatal: bad config line 3 in file .git/config"), "{why}");
    assert!(to_require(None, "", "").is_err());
    // One whose name cannot be said as it is does not slip through, unless nothing is to be said of it.
    let odd = answered(&[("filter.l\u{fffd}rge.clean", "store")]);
    assert!(to_require(Some(0), &odd, "").unwrap_err().contains("not all text"));
    let said = odd + "filter.l\u{fffd}rge.required\nfalse\0";
    assert_eq!(to_require(Some(0), &said, "").unwrap(), [""; 0]);
    assert!(!kernel::git::writes(FILTERS));
}

#[test]
fn a_file_is_held_to_the_filter_it_names_by_what_the_settings_say_of_that_one() {
    let cases: [(Settings, Held); 18] = [
        (&[], Held::Unset),
        (&[("filter.Large.clean", "store")], Held::Unset),
        // Git makes nothing of it, and so nobody set the filter up.
        (&[("filter.large.about", "what is large")], Held::Unset),
        (&[("filter.large.clean", "store")], Held::Asked),
        (&[("filter.large.process", "store")], Held::Asked),
        (&[("filter.large.clean", "store"), ("filter.large.required", "true")], Held::Asked),
        // Whatever else is said of one that may fail.
        (&[("filter.large.required", "false")], Held::Alone),
        (&[("filter.large.clean", "store"), ("filter.large.required", "false")], Held::Alone),
        (&[("filter.large.required", "No"), ("filter.large.clean", "store")], Held::Alone),
        (&[("filter.large.required", "off"), ("filter.large.clean", "store")], Held::Alone),
        (&[("filter.large.required", "0"), ("filter.large.clean", "store")], Held::Alone),
        (&[("filter.large.required", ""), ("filter.large.clean", "store")], Held::Alone),
        // The last word counts.
        (
            &[
                ("filter.large.required", "false"),
                ("filter.large.required", "yes"),
                ("filter.large.clean", "a"),
            ],
            Held::Asked,
        ),
        // Whoever wrote it set nothing for the way in, and an empty command is none.
        (&[("filter.large.smudge", "fetch")], Held::Alone),
        (&[("filter.large.smudge", "fetch"), ("filter.large.clean", "")], Held::Alone),
        (&[("filter.large.smudge", "fetch"), ("filter.large.required", "true")], Held::Alone),
        (&[("filter.large.clean", ""), ("filter.large.process", "")], Held::Alone),
        // One that has to do its work and has nothing to do it with: git stops at it by itself.
        (&[("filter.large.required", "true")], Held::Asked),
    ];
    for (settings, wanted) in cases {
        let answered = answered(settings);
        assert_eq!(Filters::read(Some(0), &answered, "").unwrap().of("large"), wanted, "{settings:?}");
    }
    // One written with no value is true; and where git has none to say, every name is one nobody set up.
    let bare = "filter.large.clean\nstore\0filter.large.required\0";
    assert_eq!(Filters::read(Some(0), bare, "").unwrap().of("large"), Held::Asked);
    assert_eq!(Filters::read(Some(1), "", "").unwrap().of("large"), Held::Unset);
}

#[test]
fn the_files_put_forward_and_the_filters_they_name_are_read_from_what_git_answers() {
    let ids = ["0", "1", "2"].map(|digit| digit.repeat(40));
    let [none, one, two] = &ids;
    let said = [
        format!(":000000 100644 {none} {one} A\0new.env\0"),
        format!(":100644 100755 {one} {two} M\0a/one: two\n3.env\0"),
        // One taken away, a link, a repository inside, and one a merge left unmerged.
        format!(":100644 000000 {one} {none} D\0gone.env\0"),
        format!(":100644 120000 {one} {two} T\0link.env\0"),
        format!(":000000 160000 {none} {two} A\0parts\0"),
        format!(":100644 000000 {one} {none} U\0clashed.env\0"),
    ];
    let put = |file: &str, id: &String| Put { file: file.to_string(), id: id.clone() };
    assert_eq!(changed(&said.concat()), [put("new.env", one), put("a/one: two\n3.env", two)]);
    assert_eq!(changed(""), []);

    let said = "a.env\0filter\0My.Large one\0b.env\0filter\0unspecified\0c.env\0filter\0unset\0d.env\0filter\0set\0\
                e.env\0filter\0secrets\0";
    let wanted = [("a.env", "My.Large one"), ("e.env", "secrets")];
    let wanted = wanted.map(|(file, filter)| (file.to_string(), filter.to_string()));
    assert_eq!(named(said).into_iter().collect::<Vec<_>>(), wanted);
    assert!(named("").is_empty());
    for asked in [CHANGED, NAMES] {
        assert!(!kernel::git::writes(asked), "{asked:?}");
    }
    // It runs the filter, which writes.
    assert!(kernel::git::writes(&["hash-object", "--", "new.env"]));
}

#[test]
fn git_is_told_each_by_its_whole_name_and_one_with_an_equals_sign_another_way() {
    // Never started, only read: a name of its own, as a suite starts git in one place (`walled::` of the API).
    let mut git = std::process::Command::new("git-never-started");
    require(&mut git, &["My.Large one".to_string(), "a=b".to_string()]);
    let args: Vec<&str> = git.get_args().map(|arg| arg.to_str().unwrap()).collect();
    assert_eq!(
        args,
        [
            "-c",
            "filter.My.Large one.required=true",
            "--config-env=filter.a=b.required=FACTORY_FILTER_REQUIRED"
        ]
    );
    let env: Vec<_> = git.get_envs().map(|(name, value)| (name.to_str(), value.unwrap().to_str())).collect();
    assert_eq!(env, [(Some("FACTORY_FILTER_REQUIRED"), Some("true"))]);

    // Switched off, for what a file comes to without it: no command, and none that has to do its work.
    let mut git = std::process::Command::new("git-never-started");
    switch_off(&mut git, &["large".to_string(), "a=b".to_string()]).unwrap();
    let args: Vec<&str> = git.get_args().map(|arg| arg.to_str().unwrap()).collect();
    assert_eq!(
        args,
        [
            "-c",
            "filter.large.clean=",
            "-c",
            "filter.large.process=",
            "-c",
            "filter.large.required=",
            "--config-env=filter.a=b.clean=FACTORY_FILTER_OFF",
            "--config-env=filter.a=b.process=FACTORY_FILTER_OFF",
            "--config-env=filter.a=b.required=FACTORY_FILTER_OFF"
        ]
    );
    let env: Vec<_> = git.get_envs().map(|(name, value)| (name.to_str(), value.unwrap().to_str())).collect();
    assert_eq!(env, [(Some("FACTORY_FILTER_OFF"), Some(""))]);
    assert!(switch_off(&mut git, &["l\u{fffd}rge".to_string()]).unwrap_err().contains("not all text"));
}

#[test]
fn what_takes_files_in_is_known() {
    let cases: [(&[&str], bool); 10] = [
        (&["add", "-A"], true),
        (&["-c", "user.useConfigOnly=true", "commit", "-m", "one", "--", "a.md"], true),
        (&["update-index", "--add", "--remove", "--replace", "--", "parts"], true),
        // What is put forward already is kept as it is, and what is forgotten is not read.
        (&["commit", "--quiet", "-m", "add"], false),
        (&["update-index", "--force-remove", "--", "parts"], false),
        // The other way: what goes out.
        (&["checkout", "--quiet", "main"], false),
        (&["merge", "main"], false),
        (&["reset", "--hard"], false),
        (&["worktree", "add", "one"], false),
        (&[], false),
    ];
    for (asked, wanted) in cases {
        assert_eq!(takes_in(asked), wanted, "{asked:?}");
    }
}

/// What the crates that keep files ask of git that could take one in, as each
/// is written, and whether it does. What takes nothing in says why.
const ASKED: &[(&str, &str, bool)] = &[
    ("places/src/inside.rs", r#""add".to_string(), "-A".to_string()"#, true),
    ("places/src/inside.rs", r#""update-index", "--add", "--remove", "--replace", "--""#, true),
    ("projects/src/first.rs", r#""add", "--""#, true),
    ("shaped/src/committed.rs", r#""add", "--""#, true),
    (
        "shaped/src/committed.rs",
        r#""-c", "user.useConfigOnly=true", "commit", "--quiet", "--no-verify", &author, "-m", message, "--","#,
        true,
    ),
    ("places/src/filtered.rs", r#""add", "--renormalize", "--""#, true),
    // Forgets what is none any more, and reads no file.
    ("places/src/inside.rs", r#""update-index", "--force-remove", "--""#, false),
    // Each names no path, and so commits what was put forward before.
    ("places/src/kept.rs", r#""commit", "--quiet", &author, "-m", &message"#, false),
    ("places/src/reverted.rs", r#""commit", "--quiet", "-m", &title, "-m", &says"#, false),
    ("places/src/styled.rs", r#""commit", "--quiet", "-m", message, "-m", last"#, false),
    (
        "places/src/styled.rs",
        r#""commit", "--amend", "--quiet", "--allow-empty", "-m", message, "-m", &last"#,
        false,
    ),
    ("projects/src/first.rs", r#""commit", "--quiet", &author, "-m", &message"#, false),
    // No question: the words after which a repository is kept up.
    (
        "places/src/turns.rs",
        r#""commit", "merge", "rebase", "revert", "cherry-pick", "fetch", "pull", "am""#,
        false,
    ),
];

/// The words of a list of them as it is written in the source: what is said
/// outright, and `?` for each that is not.
fn words_of(list: &str) -> Vec<String> {
    list.split(',')
        .map(|word| word.trim().trim_end_matches(".to_string()"))
        .filter(|word| !word.is_empty())
        .map(|word| match word.strip_prefix('"').and_then(|word| word.strip_suffix('"')) {
            Some(word) => word.to_string(),
            None => "?".to_string(),
        })
        .collect()
}

#[test]
fn whatever_is_asked_of_git_that_could_take_files_in_is_known_to() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    for one in ["places", "projects", "shaped"] {
        let mut files = Vec::new();
        crate::whole::sources(&crates.join(one).join("src"), &crates, &mut files);
        assert!(files.len() > 2, "{one}: {files:?}");
        for file in files {
            let text = std::fs::read_to_string(crates.join(&file)).unwrap();
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            // Each list with none in it, and not a cell read by its name (`came["commit"]`).
            for (at, _) in text.match_indices('[') {
                let names_a_cell = |before: char| before.is_alphanumeric() || "_)]".contains(before);
                let Some((list, _)) = text[at + 1..].split_once(']') else { continue };
                if text[..at].ends_with(names_a_cell) || list.contains('[') {
                    continue;
                }
                let words = words_of(list);
                let mut words: &[String] = &words;
                while words.first().is_some_and(|word| word == "-c") {
                    words = words.get(2..).unwrap_or_default();
                }
                if words
                    .first()
                    .is_some_and(|word| ["add", "update-index", "commit"].contains(&word.as_str()))
                {
                    found.push((file.clone(), list.trim().to_string()));
                }
            }
        }
    }
    let mut known: Vec<(String, String)> =
        ASKED.iter().map(|(file, list, _)| (file.to_string(), list.to_string())).collect();
    found.sort();
    known.sort();
    assert_eq!(
        found, known,
        "what is asked of git here that could take a file in is held to the person's filters by \
         `kernel::git::filtered::takes_in`: see that it knows what is new, and say it in `ASKED`"
    );
    for (file, list, wanted) in ASKED {
        let words = words_of(list);
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        assert_eq!(takes_in(&words), *wanted, "{file}: {list}");
    }
}

#[test]
fn which_file_and_filter_git_stopped_for_is_read_from_its_words() {
    let of = |file: &str, filter: &str| Some(Unfiltered { file: file.into(), filter: filter.into() });
    let cases = [
        ("fatal: one.large: clean filter 'large' failed", of("one.large", "large")),
        (
            "no store there error: it failed 1 fatal: one.large: clean filter 'large' failed",
            of("one.large", "large"),
        ),
        // With what the filter and git said before, and what is said after.
        (
            "sh: 1: cannot create /x: Read-only file system\nerror: external filter 'x' failed 2\n\
             fatal: a/one two.large: clean filter 'My.Large' failed. The daemon's git may write only there",
            of("a/one two.large", "My.Large"),
        ),
        ("fatal: a: clean filter 'b' failed: clean filter 'c' failed", of("a: clean filter 'b' failed", "c")),
        ("fatal: one.large: clean filter 'large' failed\nand a word after it", of("one.large", "large")),
        // Gone on without it, git says only that it failed; and the other way round nothing is taken in.
        ("error: external filter 'x' failed 2", None),
        ("fatal: one.large: smudge filter large failed", None),
        ("fatal: pathspec 'clean filter' did not match any files", None),
        ("", None),
    ];
    for (said, wanted) in cases {
        assert_eq!(unfiltered(said), wanted, "{said}");
    }
}

#[test]
fn a_person_is_told_the_file_the_filter_and_the_three_ways_on() {
    let of = |filter: &str| Unfiltered { file: "one.large".into(), filter: filter.into() };
    let named = ["`large`", "`one.large`"];
    let ways = [
        "There are three ways on",
        "or take it out of `.gitattributes`",
        "`git config filter.large.required false`",
        "After either of the last two the file is committed as it is",
        "`.git/info/attributes`",
        "`core.attributesFile`",
    ];
    let failed = ["Nothing was committed", "could not", "Mend the filter"];
    let unset =
        ["`.gitattributes` says", "the git settings here have no command for it", "Set the filter up"];
    for (says, first) in [(of("large").says(), failed), (of("large").says_unset(), unset)] {
        for part in named.iter().chain(&ways).chain(&first) {
            assert!(says.contains(part), "{part}: {says}");
        }
    }
    // As a shell reads it, whatever the name.
    for (name, setting) in [
        ("My.Large-1", "git config filter.My.Large-1.required false"),
        ("a=b", "git config filter.a=b.required false"),
        ("My large", "git config 'filter.My large.required' false"),
        ("it's; $x", r"git config 'filter.it'\''s; $x.required' false"),
    ] {
        assert!(of(name).says().contains(&format!("`{setting}`")), "{}", of(name).says());
    }

    // In a commit already, mending is no way on, and neither is any other but to write that one again.
    let says = of("large").says_committed("abc1234");
    let again = [
        "`abc1234`",
        "history",
        "`git add --renormalize .`",
        "`git commit --amend`",
        "begin the branch anew",
    ];
    for part in named.iter().chain(&again) {
        assert!(says.contains(part), "{part}: {says}");
    }
    assert!(!says.contains("ways on") && !says.contains("required"), "{says}");
}
