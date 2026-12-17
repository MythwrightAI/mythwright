//! Which scopes there are, as one may be written down to be held.

use kernel::principal::{SCOPES, covers, named};

#[test]
fn a_scope_is_a_line_an_area_or_one_of_a_word_of_somebodys_own_and_never_everything() {
    for (scope, _) in SCOPES {
        assert!(named(scope), "{scope}");
    }
    for right in
        ["board", "environments", "private:hr", "emit:shop.paid", "extensions:reach", "run:std/agent", "run"]
    {
        assert!(named(right), "{right}");
    }
    for wrong in [
        "*",
        "",
        "nothing",
        "board:dance",
        "admin:read",
        "private:",
        "emit:a b",
        "secrets:write",
        "run:",
        "run:std/*",
    ] {
        assert!(!named(wrong), "{wrong}");
    }
}

#[test]
fn the_area_of_a_factorys_secrets_does_not_hold_the_secrets_of_an_environment() {
    let held = |list: &[&str]| list.iter().map(|one| one.to_string()).collect::<Vec<_>>();
    assert!(!covers(&held(&["secrets", "secrets:use", "admin"]), "environments:secrets"));
    assert!(covers(&held(&["environments"]), "environments:secrets"));
}

#[test]
fn somebody_held_within_a_ceiling_holds_what_both_hold_and_never_more_than_they_did() {
    let held = |list: &[&str]| list.iter().map(|one| one.to_string()).collect::<Vec<_>>();
    let who = |scopes: &[&str]| kernel::Principal {
        kind: kernel::PrincipalKind::User,
        id: "ada".into(),
        name: "Ada".into(),
        scopes: held(scopes),
        key: Some("cred_1".into()),
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    };
    let cases: &[(&[&str], &[&str], &[&str])] = &[
        // Everything, held to a few: those few.
        (&["*"], &["board:read", "agents"], &["agents", "board:read"]),
        // A whole area against a part of it, either way round: the part.
        (&["board"], &["board:read"], &["board:read"]),
        (&["board:read", "board:write"], &["board"], &["board:read", "board:write"]),
        // What only one of them holds: nothing.
        (&["board:read"], &["agents:read"], &[]),
        (&["board:read"], &[], &[]),
    ];
    for (holds, allow, comes) in cases {
        let within = who(holds).within(&held(allow));
        assert_eq!(within.scopes, held(comes), "{holds:?} within {allow:?}");
        assert_eq!(
            (within.name.as_str(), within.key.as_deref()),
            ("Ada", Some("cred_1")),
            "still whoever it was"
        );
    }
}

fn person(scopes: &[&str]) -> kernel::Principal {
    kernel::Principal {
        kind: kernel::PrincipalKind::User,
        id: "ada".into(),
        name: "Ada".into(),
        scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    }
}

#[test]
fn a_person_at_rest_holds_back_what_is_held_only_while_elevated_and_is_told_to_confirm() {
    let rested = person(&["admin", "elevated", "board"]).at_rest();
    assert_eq!(rested.scopes, vec!["admin".to_string(), "board".to_string()]);
    assert_eq!(rested.held_back, vec!["elevated".to_string()]);
    assert!(rested.holds_back("elevated:erase"));
    let refused = rested.require("elevated:erase").unwrap_err();
    assert_eq!(refused.kind, kernel::ErrorKind::Elevate);
    // Held whole, it is held as any scope is.
    assert!(person(&["elevated"]).require("elevated:grant").is_ok());
    // Not held at all, it is refused as anything is.
    assert_eq!(
        person(&["board"]).at_rest().require("elevated:read").unwrap_err().kind,
        kernel::ErrorKind::Denied
    );
}

#[test]
fn a_key_and_what_acts_later_hold_nothing_of_it_and_are_told_nothing_of_it() {
    let key =
        kernel::Principal { key: Some("cred_1".into()), ..person(&["admin", "elevated:erase"]) }.at_rest();
    assert_eq!((key.scopes.clone(), key.held_back.clone()), (vec!["admin".to_string()], Vec::new()));
    let refused = key.require("elevated:erase").unwrap_err();
    assert_eq!(refused.kind, kernel::ErrorKind::Denied);
    assert!(refused.message.contains("a key or an agent never holds it"), "{}", refused.message);
    let later = person(&["elevated", "board"]).for_later();
    assert_eq!((later.scopes, later.held_back), (vec!["board".to_string()], Vec::new()));
    // The factory itself is left as it is.
    assert!(kernel::Principal::system().at_rest().can("elevated:erase"));
}

#[test]
fn nothing_kept_for_later_holds_what_is_held_only_while_elevated() {
    let said = |scopes: &[&str]| scopes.iter().map(|scope| scope.to_string()).collect::<Vec<_>>();
    assert!(kernel::principal::refuse_kept(&said(&["board", "admin"]), "a key").is_ok());
    let refused = kernel::principal::refuse_kept(&said(&["board", "elevated:read"]), "a key").unwrap_err();
    assert!(refused.message.starts_with("a key never holds `elevated:read`"), "{}", refused.message);
    assert!(kernel::principal::elevated("elevated") && !kernel::principal::elevated("private:elevated"));
    for scope in ["elevated", "elevated:read", "elevated:grant", "elevated:erase"] {
        assert!(kernel::principal::named(scope), "{scope}");
    }
}

#[test]
fn a_conductor_is_a_bot_known_by_its_place_that_runs_and_reads_blueprints_and_reads_projects_and_channels_and_nothing_more()
 {
    use kernel::{Principal, PrincipalKind};
    let factorys = Principal::conductor(None);
    let shops = Principal::conductor(Some("shop"));
    assert_eq!((factorys.kind, factorys.actor()), (PrincipalKind::Bot, "conductor:@".to_string()));
    assert_eq!(shops.actor(), "conductor:shop");
    // A project called "factory" is its own, and never the factory's.
    assert_eq!(Principal::conductor(Some("factory")).actor(), "conductor:factory");
    // Channels read to hear what an agent asks there (card 1480); written in only through its own action.
    assert_eq!(shops.scopes, ["blueprints:run", "blueprints:read", "projects:read", "channels:read"]);
    for scope in ["records:write", "board:write", "channels:write", "admin", "projects:write"] {
        assert!(!shops.can(scope), "{scope}");
    }
    // Kept as it is to act later, and said as a bot.
    assert_eq!(shops.for_later(), shops);
    assert_eq!(serde_json::to_value(&shops).unwrap()["kind"], "bot");
}

#[test]
fn whoever_may_apply_every_blueprint_may_apply_each_by_its_name_and_one_given_one_name_applies_no_other() {
    let held = |list: &[&str]| list.iter().map(|one| one.to_string()).collect::<Vec<_>>();
    assert!(covers(&held(&["blueprints"]), "run:std/agent"));
    assert!(covers(&held(&["blueprints:run"]), "run:std/agent"));
    assert!(!covers(&held(&["blueprints:read"]), "run:std/agent"));
    assert!(!covers(&held(&["run:std/agent"]), "blueprints:run"));
    let one = person(&["run:std/agent"]);
    assert!(one.may_apply("std/agent") && one.may_apply("std/agent@12") && !one.may_apply("std/fleet"));
    assert!(one.may_apply_any() && !person(&["board"]).may_apply_any());
    assert_eq!(
        one.require_apply("std/fleet").unwrap_err().message,
        "Ada is not allowed to apply `std/fleet` (needs `run:std/fleet`, or `blueprints:run`, which is every blueprint's)"
    );
    assert_eq!(
        person(&["board"]).require_apply("std/fleet").unwrap_err().message,
        "Ada is not allowed to do this (needs `blueprints:run`)"
    );
    // Held to a ceiling, the narrower of the two.
    assert_eq!(person(&["blueprints"]).within(&held(&["run:std/agent"])).scopes, held(&["run:std/agent"]));
    assert_eq!(
        person(&["run:std/agent"]).within(&held(&["blueprints:run"])).scopes,
        held(&["run:std/agent"])
    );
}

#[test]
fn the_area_of_one_blueprint_says_it_is_a_part_of_applying_any_so_a_client_offers_it_to_whoever_holds_that() {
    let areas = kernel::principal::areas();
    let run = areas.iter().find(|area| area.area == "run").expect("the area of applying one blueprint");
    assert_eq!(run.part_of, Some("blueprints:run"));
    // What it says it is a part of is what the daemon holds it to: holding that holds the area whole.
    assert!(covers(&["blueprints:run".to_string()], run.area));
    assert!(covers(&["blueprints".to_string()], run.area));
    // No other area but writing files (below) is a part of anything beside itself, and the daemon says nothing of
    // one that is not.
    for area in areas.iter().filter(|area| !["run", "files"].contains(&area.area)) {
        assert_eq!(area.part_of, None, "{}", area.area);
    }
    let said = serde_json::to_value(&areas).unwrap();
    let board = said.as_array().unwrap().iter().find(|area| area["area"] == "board").unwrap();
    assert!(board.get("part_of").is_none(), "{board}");
}

#[test]
fn writing_a_projects_files_is_a_part_of_changing_projects_and_holds_nothing_else_of_them() {
    let areas = kernel::principal::areas();
    let files = areas.iter().find(|area| area.area == "files").expect("the area of writing files");
    assert_eq!((files.part_of, files.verbs.len()), (Some("projects:write"), 1));
    // Whoever may change projects writes their files, as every key made before it did (card 1379).
    for whole in ["projects:write", "projects", "*"] {
        assert!(covers(&[whole.to_string()], "files:write"), "{whole}");
    }
    // And writing files gives nothing else of a project.
    let only = ["files:write".to_string()];
    assert!(covers(&only, "files:write") && covers(&["files".to_string()], "files:write"));
    for other in ["projects:write", "projects:read", "records:write", "blueprints:run"] {
        assert!(!covers(&only, other), "{other}");
    }
    assert!(named("files:write") && named("files"));
}
