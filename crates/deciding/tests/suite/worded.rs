//! What agents are told in words of the blocks here (the checklist of how
//! a piece of work is finished and what is asked once its time ran out,
//! what to do where its branch no longer merged, what judges are shown of
//! each entry), held word for word to what was kept of them: the words
//! are files of `prompts/` that a person may change, and as they ship they
//! say what the code said before they were files.

use std::path::PathBuf;

use deciding::contested::shown::{Shown, shown};
use deciding::finished::{after, told};
use deciding::reviews::{Verdict, VerdictCame, verdict};

/// The file `tests/suite/told/<name>.txt`, which `text` must be byte for
/// byte, or which is written from it where `WRITE_TOLD` is set.
fn as_kept(name: &str, text: &str) {
    let at = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("tests/suite/told/{name}.txt"));
    if std::env::var_os("WRITE_TOLD").is_some() {
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(&at, text).unwrap();
        return;
    }
    let kept = std::fs::read_to_string(&at)
        .unwrap_or_else(|_| panic!("nothing is kept as `{name}`: WRITE_TOLD=1 cargo test -p deciding writes it"));
    assert!(text == kept, "what was told is not what is kept as `{name}`:\n{text}\n--- kept:\n{kept}");
}

#[test]
fn the_checklist_of_how_work_is_finished_and_what_is_asked_once_its_time_ran_out_are_what_was_kept() {
    let finish = vec!["its tests pass".to_string(), "the docs it changes say what is new".to_string()];
    let later = vec!["the whole gate, run when the work lands".to_string(), "a review by a person".to_string()];
    let card = "Shop: the cart\nAdd a cart. The gate passes, and a person looks.";
    let named = told("shop-7", &finish, &later, card);
    as_kept("finish-named", &named);
    as_kept("finish-later", &told("shop-7", &finish, &later, "Shop: the cart"));
    as_kept("finish-plain", &told("shop-7", &finish, &[], ""));
    as_kept("after-checklist", &after("shop-7", &named));
    as_kept("after-plain", &after("shop-7", ""));
}

#[test]
fn what_whoever_works_an_item_is_told_where_its_branch_no_longer_merged_is_what_was_kept() {
    let behind = |person: bool, files: usize, conflict: &str| {
        let asked = Verdict {
            verdict: "passed".into(),
            item: "shop-1".into(),
            status: "review".into(),
            here: "review".into(),
            pass: "done".into(),
            fail: "doing".into(),
            merge: true,
            merged: "conflict".into(),
            begun: true,
            files: (1..=files).map(|at| format!("src/file{at}.rs")).collect(),
            conflict: conflict.into(),
            by: "shop-reviewer-1".into(),
            person,
            approved: 1,
            seats: 1,
            ..Verdict::default()
        };
        match verdict(&asked).unwrap().0 {
            VerdictCame::Back(says) => says,
            other => panic!("it was not sent back: {other:?}"),
        }
    };
    as_kept("behind-approved", &behind(false, 2, "CONFLICT in src/file1.rs"));
    as_kept("behind-passed-many", &behind(true, 23, ""));
}

#[test]
fn what_judges_are_shown_of_each_entry_is_what_was_kept() {
    let entry = |way: &str, letter: &str, unhidden: bool, said: &str, changed: &str, patch: &str| Shown {
        way: way.into(),
        letter: letter.into(),
        state: "kept".into(),
        key: format!("shop-1--{way}"),
        said: said.into(),
        changed: changed.into(),
        patch: patch.into(),
        unhidden,
    };
    let entries = [
        entry("otter", "A", false, "otter did it.", " CHANGES.md | 1 +\n", "+changed\n"),
        entry("slate", "B", true, "  ", "", ""),
    ];
    as_kept("judged-blind", &shown(&entries, true).0);
    as_kept("judged-ways", &shown(&entries, false).0);
}
