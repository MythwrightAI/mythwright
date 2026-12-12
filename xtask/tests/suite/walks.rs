//! Which of the client's checks are walked, and how they are shared out.

use std::path::{Path, PathBuf};
use std::time::Duration;

use xtask::walks::{
    Came, LIMIT, MOST_GROUPS, Script, apart, asked, available_gb, checks, chosen, grouped, groups_for,
    imports, line, printed, resting, took, touched, verdict,
};

fn args(said: &[&str]) -> Vec<String> {
    said.iter().map(|one| one.to_string()).collect()
}

fn script(file: &str, text: &str) -> Script {
    Script { file: file.to_string(), text: text.to_string() }
}

fn names(said: &[&str]) -> Vec<String> {
    args(said)
}

/// A folder of scripts as `ui/scripts/` has them: checks, helpers they
/// import (one in TypeScript, one importing another), and a check that
/// starts another rather than importing it.
fn folder() -> Vec<Script> {
    vec![
        script(
            "walkthrough.mjs",
            "import { drawerAtRest } from './drawer.mjs';\nimport { saysWhere } from './where.ts';",
        ),
        script(
            "drawer.mjs",
            "import { endsWithThis } from \"./ends.mjs\";\nexport function drawerAtRest() {}",
        ),
        script("ends.mjs", "export function endsWithThis() {}"),
        script("where.ts", "export function saysWhere() {}"),
        script("phone.mjs", "const { gear } = await import('./gear.mjs');"),
        script("gear.mjs", "export const gear = 1;"),
        script(
            "headed.mjs",
            "spawnSync(process.execPath, [new URL('./widths.mjs', import.meta.url).pathname]);",
        ),
        script("widths.mjs", "import { saysWhere } from './where.ts';"),
        script("channel.mjs", "// stands alone"),
        script("restrate.mjs", ""),
        script("restrate-tabs.mjs", ""),
    ]
}

#[test]
fn a_check_is_every_script_no_other_one_imports_and_one_another_only_starts_is_still_one() {
    assert_eq!(
        checks(&folder()),
        names(&["channel", "headed", "phone", "restrate", "restrate-tabs", "walkthrough", "widths"])
    );
}

#[test]
fn what_a_script_imports_is_read_in_either_quote_and_from_an_import_as_it_runs() {
    assert_eq!(
        imports("import a from './a.mjs';\nimport b from \"./b.ts\";\nawait import('./c.mjs')"),
        ["a.mjs", "b.ts", "c.mjs"]
    );
    assert!(
        imports("import { chromium } from 'playwright-core';").is_empty(),
        "a package is no script of the folder"
    );
}

#[test]
fn every_check_is_walked_where_nothing_narrows_them() {
    let every = checks(&folder());
    assert_eq!(chosen(&every, &asked(&[]).unwrap(), None).unwrap(), every);
}

#[test]
fn only_the_checks_named_are_walked_in_the_order_named_and_each_once() {
    let every = checks(&folder());
    let only = asked(&args(&["--only", "phone,channel", "--only", "phone"])).unwrap();
    assert_eq!(chosen(&every, &only, None).unwrap(), names(&["phone", "channel"]));
}

#[test]
fn a_name_that_is_no_check_is_refused_with_those_that_have_it_in_their_names() {
    let every = checks(&folder());
    let refused = chosen(&every, &asked(&args(&["--only", "rest"])).unwrap(), None).unwrap_err();
    assert!(refused.contains("`rest`") && refused.contains("restrate, restrate-tabs"), "{refused}");
    let helper = chosen(&every, &asked(&args(&["--except", "drawer"])).unwrap(), None).unwrap_err();
    assert!(helper.contains("`drawer`"), "a helper is no check to leave out: {helper}");
}

#[test]
fn the_checks_left_out_are_not_walked_whatever_else_chose_them() {
    let every = checks(&folder());
    let except = asked(&args(&["--except", "widths,restrate-tabs"])).unwrap();
    assert_eq!(
        chosen(&every, &except, None).unwrap(),
        names(&["channel", "headed", "phone", "restrate", "walkthrough"])
    );
    let both = asked(&args(&["--only", "phone,channel", "--except", "phone"])).unwrap();
    assert_eq!(chosen(&every, &both, None).unwrap(), names(&["channel"]));
}

#[test]
fn nothing_changed_since_a_commit_walks_only_the_walkthrough() {
    let every = checks(&folder());
    let since = asked(&args(&["--changed-since", "abc123"])).unwrap();
    let none = touched(&[], &folder());
    assert_eq!(chosen(&every, &since, Some(&none)).unwrap(), names(&["walkthrough"]));
}

#[test]
fn a_change_walks_each_check_it_touched_with_the_walkthrough() {
    let every = checks(&folder());
    let since = asked(&args(&["--changed-since", "abc123"])).unwrap();
    let changed = names(&["ui/scripts/channel.mjs", "ui/src/app.tsx", "docs/working/client-checks.md"]);
    let touched = touched(&changed, &folder());
    assert_eq!(touched, names(&["channel"]));
    assert_eq!(chosen(&every, &since, Some(&touched)).unwrap(), names(&["channel", "walkthrough"]));
}

#[test]
fn a_changed_helper_touches_every_check_that_imports_it_however_far_down() {
    // ends.mjs is imported by drawer.mjs, which the walkthrough imports.
    assert_eq!(touched(&names(&["ui/scripts/ends.mjs"]), &folder()), names(&["walkthrough"]));
    assert_eq!(touched(&names(&["ui/scripts/where.ts"]), &folder()), names(&["walkthrough", "widths"]));
    assert_eq!(touched(&names(&["ui/scripts/gear.mjs"]), &folder()), names(&["phone"]));
}

#[test]
fn a_changed_resting_check_is_chosen_and_still_walked_apart() {
    let touched = touched(&names(&["ui/scripts/restrate.mjs"]), &folder());
    let since = asked(&args(&["--changed-since", "abc123"])).unwrap();
    let chose = chosen(&checks(&folder()), &since, Some(&touched)).unwrap();
    assert_eq!(apart(&chose), (names(&["walkthrough"]), names(&["restrate"])));
}

#[test]
fn the_resting_rate_checks_are_kept_apart_from_the_groups() {
    assert!(resting("restrate") && resting("restrate-tabs") && resting("firstload") && resting("reload"));
    assert!(!resting("rest") && !resting("restrated") && !resting("walkthrough") && !resting("firstloads"));
    assert!(!resting("reloaded") && !resting("reloadflash"));
    let every = checks(&folder());
    let (busy, alone) = apart(&every);
    assert_eq!(alone, names(&["restrate", "restrate-tabs"]));
    assert!(busy.iter().all(|check| !resting(check)), "{busy:?}");
    assert_eq!(busy.len() + alone.len(), every.len());
}

#[test]
fn checks_with_nothing_known_of_them_are_dealt_evenly_among_the_groups() {
    let checks: Vec<String> = (0..10).map(|at| format!("check{at:02}")).collect();
    let groups = grouped(&checks, 3, &[]);
    let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
    assert_eq!(sizes, [4, 3, 3]);
    let mut all: Vec<String> = groups.concat();
    all.sort();
    assert_eq!(all, checks, "every check is walked once");
    assert_eq!(groups[0][..2], names(&["check00", "check03"]), "dealt in turn, in the order given");
}

#[test]
fn checks_known_to_be_long_are_given_out_first_so_the_groups_end_near_together() {
    let checks = names(&["a", "b", "c", "d", "e"]);
    let took = vec![
        ("a".to_string(), 100),
        ("b".to_string(), 10),
        ("c".to_string(), 10),
        ("d".to_string(), 10),
        ("e".to_string(), 90),
    ];
    let groups = grouped(&checks, 2, &took);
    assert_eq!(groups, [names(&["a", "c"]), names(&["e", "b", "d"])], "110 s each");
}

#[test]
fn there_are_never_more_groups_than_checks_nor_none() {
    assert_eq!(grouped(&names(&["a", "b"]), 3, &[]).len(), 2);
    assert_eq!(grouped(&names(&["a"]), 0, &[]), [names(&["a"])]);
    assert!(grouped(&[], 3, &[]).is_empty());
}

#[test]
fn the_groups_at_once_are_what_the_machine_has_room_for_and_never_more_than_three_unasked() {
    assert_eq!(groups_for(32, Some(40)), MOST_GROUPS);
    assert_eq!(groups_for(32, None), MOST_GROUPS);
    assert_eq!(groups_for(8, Some(40)), 2, "a group is four processors");
    assert_eq!(groups_for(32, Some(5)), 1, "a group is four GB");
    assert_eq!(groups_for(1, Some(1)), 1, "one at least");
    assert_eq!(asked(&args(&["--groups", "5"])).unwrap().groups, Some(5), "asked for, more may be had");
}

#[test]
fn the_memory_to_give_is_read_from_what_linux_says_of_it() {
    let said = "MemTotal:       41000000 kB\nMemFree:         8000000 kB\nMemAvailable:   22020096 kB\n";
    assert_eq!(available_gb(said), Some(21));
    assert_eq!(available_gb("MemTotal: 1 kB\n"), None);
}

#[test]
fn what_an_earlier_walk_wrote_says_how_long_each_check_took() {
    let walked = "phone: exit 0, 72 s\ntools: exit 1, 98 s\nphone: exit 0, 66 s\nbroken line\nlong: exit ended at the limit, 1200 s\n";
    assert_eq!(
        took(walked),
        [("tools".to_string(), 98), ("phone".to_string(), 66), ("long".to_string(), 1200)]
    );
}

#[test]
fn each_check_is_said_in_a_line_as_the_group_scripts_said_it_and_read_back_so() {
    assert_eq!(line("phone", &Came::Exit(0), 72), "phone: exit 0, 72 s");
    assert_eq!(line("told", &Came::Exit(1), 33), "told: exit 1, 33 s");
    assert_eq!(line("slow", &Came::Limit, 1200), "slow: exit ended at the limit, 1200 s");
    assert!(
        Came::Exit(0).passed() && !Came::Exit(1).passed() && !Came::Limit.passed() && !Came::Killed.passed()
    );
    assert_eq!(took(&line("slow", &Came::Limit, 1200)), [("slow".to_string(), 1200)]);
}

#[test]
fn what_a_check_printed_is_in_the_folder_for_one_round_and_in_a_folder_of_each_round_for_more() {
    let out = Path::new("/out");
    assert_eq!(printed(out, "phone", 1, 1), PathBuf::from("/out/phone.out"));
    assert_eq!(printed(out, "phone", 2, 3), PathBuf::from("/out/round-2/phone.out"));
}

#[test]
fn the_verdict_names_each_check_that_failed_and_where_what_it_printed_is() {
    assert_eq!(verdict(5, &[], 0), "walks passed: every one of 5 checks");
    assert_eq!(verdict(1, &[], 0), "walks passed: the one check");
    let failed = vec![("told".to_string(), PathBuf::from("/out/told.out"))];
    assert_eq!(verdict(5, &failed, 0), "walks FAILED: 1 of 5: told (/out/told.out)");
    assert!(verdict(5, &[], 2).starts_with("walks FAILED"), "what was left running fails a walk");
}

#[test]
fn walks_are_asked_wrongly_with_a_sentence_and_how_they_are_asked() {
    for wrong in [&["--groups", "0"][..], &["--rounds", "x"], &["--only"], &["--fast", "1"]] {
        let refused = asked(&args(wrong)).unwrap_err();
        assert!(refused.contains("usage: cargo xtask walks"), "{wrong:?}: {refused}");
    }
    let both = asked(&args(&["--only", "phone", "--changed-since", "HEAD"])).unwrap_err();
    assert!(both.contains("ask one"), "{both}");
    let all = asked(&args(&["--rounds", "2", "--limit", "60", "--out", "here"])).unwrap();
    assert_eq!((all.rounds, all.limit, all.out), (2, Duration::from_secs(60), Some(PathBuf::from("here"))));
    assert_eq!(asked(&[]).unwrap().limit, LIMIT);
}
