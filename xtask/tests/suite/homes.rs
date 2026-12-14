//! The `homes` gate: no tracked file, binary or not, says a path into
//! somebody's home folder or a scratch folder, and the pattern that finds
//! one is held to its canaries before it is trusted. Paths here are written
//! with `|` for `/` and `!` for `\` (`homes::canary`), so that this file
//! says none of them.

use xtask::homes::{self, canary, found};

use crate::general::gate_said;

fn paths(file: &str, text: &str) -> Vec<String> {
    found(file, canary(text).as_bytes()).into_iter().map(|one| one.path).collect()
}

#[test]
fn every_canary_is_caught_or_let_through_as_it_is_meant() {
    assert_eq!(homes::canaries_missed(), Vec::<String>::new());
}

#[test]
fn a_name_that_stands_for_anybody_passes_and_one_that_begins_like_it_does_not() {
    assert!(paths("a.rs", "let at = \"|home|ada|shop\";").is_empty());
    assert!(paths("a.rs", "\"|home|some one|a $folder|x\"").is_empty());
    assert_eq!(paths("a.rs", "\"|home|adam|shop\""), [canary("|home|adam")]);
    assert_eq!(paths("a.rs", "'C:!!Users!!jane!!x'"), [canary("C:!!Users!!jane")]);
}

#[test]
fn each_path_is_found_on_its_line() {
    let text = canary("one\ntwo |home|jane|x\nthree\nfour |root|.ssh|x\n");
    let lines: Vec<usize> = found("a.txt", text.as_bytes()).iter().map(|one| one.line).collect();
    assert_eq!(lines, [2, 4]);
}

#[test]
fn a_binary_file_is_read_as_bytes_whatever_comes_before_a_path() {
    // A database's row: its length in the byte before the text, and bytes that are no text at all.
    let mut bytes = vec![0xff, 0xfe, 0, b'S'];
    bytes.extend(canary("|home|jane|shop").as_bytes());
    bytes.extend([0, 0xc3]);
    assert_eq!(found("a.db", &bytes).len(), 1);
    // In text a folder named `home` inside a path is no home folder.
    assert!(paths("a.rs", "slots|builder|home|.gitconfig").is_empty());
}

#[test]
fn a_file_kept_as_built_may_say_its_one_name_and_no_other() {
    let (file, name, _) = homes::KEPT_AS_BUILT[0];
    let said = canary(&format!("\u{0}|home|{name}|.cargo|x"));
    assert!(found(file, said.as_bytes()).is_empty());
    assert_eq!(found("other.wasm", said.as_bytes()).len(), 1);
    let other = canary("\u{0}|home|jane|.cargo|x");
    assert_eq!(found(file, other.as_bytes()).len(), 1);
}

#[test]
fn the_gate_refuses_a_planted_file_and_passes_without_it() {
    let (passed, told) = gate_said("homes", &[("notes.txt", "nothing here\n")]);
    assert!(passed, "{told}");
    let planted = canary("made in |home|jane|work|fixture\n");
    let (passed, told) = gate_said("homes", &[("fixture.txt", &planted)]);
    assert!(!passed && told.contains("fixture.txt:1:") && told.contains(&canary("|home|jane")), "{told}");
    let binary = canary("\u{0}\u{1}x|tmp|agent-1000|s|x\u{0}");
    let (passed, told) = gate_said("homes", &[("fixture.db", &binary)]);
    assert!(!passed && told.contains("fixture.db:1:"), "{told}");
}
