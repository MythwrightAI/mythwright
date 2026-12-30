//! Which of the person's filters git is told are required, from what it says
//! of their settings, how it is told, and what is read of its stopping.

use kernel::git::filtered::{FILTERS, Unfiltered, require, takes_in, to_require, unfiltered};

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
    let says = of("one.large", "large").unwrap().says();
    for part in ["Nothing was committed", "`large`", "`one.large`", "Mend the filter", "`.gitattributes`"] {
        assert!(says.contains(part), "{part}: {says}");
    }
    // That it may be set to be let fail is not offered.
    assert!(!says.contains("required"), "{says}");
}
