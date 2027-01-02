//! Which versions are there for whoever asks (decision 0012, card 1853): one loaded for a project is there for whoever
//! opens a project that runs it, ran it or first loaded it, one the factory keeps or ran for everybody, and to anybody
//! else it is a version nobody has, in every list, every count and every refusal.

use std::collections::BTreeSet;
use std::sync::Arc;

use behaviour::{Behaviours, Kind};
use journal::{EventQuery, Journal};
use kernel::{ManualClock, Opens, Principal};
use modules::{Kept, Loader, Loading};
use serde_json::{Value, json};

use crate::REVIEW_JS;

/// No words handed beside a text.
static NO_WORDS: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();

async fn keeper() -> (Journal, Arc<Kept>) {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let kept = Kept::open(journal.clone(), Arc::new(Loader::new())).await.unwrap();
    (journal, Arc::new(kept))
}

/// Somebody who opens `projects` and no other.
fn opening(name: &str, projects: &[&str]) -> Principal {
    let projects: BTreeSet<String> = projects.iter().map(|project| project.to_string()).collect();
    let opens = Opens::Only { projects, workspaces: BTreeSet::new() };
    Principal { id: name.into(), name: name.into(), opens, ..Principal::system() }
}

/// The review at `version`, which finds `word` good.
fn review(version: &str, word: &str) -> String {
    REVIEW_JS
        .replace("name: \"review\",", &format!("name: \"review\", version: \"{version}\","))
        .replace("\"good\"", &format!("\"{word}\""))
}

/// Loads `source` for `project` (none: the factory) as `by`: whether it was new to them.
async fn load(kept: &Kept, source: &str, by: &Principal, project: Option<&str>) -> bool {
    let vouch = |_: &behaviour::Meta| Ok(());
    let loading =
        Loading { kind: Kind::Script, source, by, project, name: None, vouch: &vouch, words: &NO_WORDS };
    kept.load_in(loading).await.unwrap().new
}

/// The versions of `review` that `who` is shown.
fn shown(kept: &Kept, who: &Principal) -> Vec<String> {
    let versions = kept.versions_for("review", who).unwrap_or_default();
    versions.iter().map(|one| one["version"].as_str().unwrap().to_string()).collect()
}

/// What is said of `version` of `review`, or of its current one, to `who`, by each way there is to it; and whether a
/// version that is there for them is among the answers.
async fn ways(kept: &Arc<Kept>, who: &Principal, version: &str) -> Vec<String> {
    let found = |version: Option<&str>| match kept.found_by(who).find("review", version) {
        Ok(found) => format!("found {}", found.meta().version),
        Err(why) => why,
    };
    let text = |version: Option<&str>| match kept.source_for("review", version, who) {
        Ok(text) => text,
        Err(why) => why.message,
    };
    let mut ways = vec![found(Some(version)), found(None), text(Some(version)), text(None)];
    ways.push(match kept.make_current_in(Some("yard"), "review", version, who).await {
        Ok(()) => "made current".to_string(),
        Err(why) => why.message,
    });
    ways
}

#[tokio::test]
async fn a_version_loaded_for_a_project_somebody_does_not_open_is_one_nobody_has() {
    let (journal, kept) = keeper().await;
    let (ada, grace) = (Principal::system(), opening("grace", &["yard"]));
    // Before anything of the name is kept, and after the shop has two of its own: the same to Grace, by every way.
    let none = ways(&kept, &grace, "7").await;
    let nothing = kept.versions_for("review", &grace).unwrap_err().message;
    load(&kept, &review("6", "fine"), &ada, Some("shop")).await;
    load(&kept, &review("7", "Zanzibar"), &ada, Some("shop")).await;
    assert_eq!(ways(&kept, &grace, "7").await, none);
    assert_eq!(kept.versions_for("review", &grace).unwrap_err().message, nothing);
    assert_eq!(shown(&kept, &ada), ["6", "7"]);
    assert_eq!(kept.own_of("yard", "review"), None, "nothing was switched");

    // With one of her own beside them: counted as the only one, and the only one a refusal names.
    load(&kept, &review("8", "good"), &grace, Some("yard")).await;
    let hers = kept.versions_for("review", &grace).unwrap();
    assert_eq!((hers.len(), &hers[0]["nth"], &hers[0]["version"]), (1, &json!(1), &json!("8")), "{hers:?}");
    assert_eq!(kept.list_own_for("yard", &grace)[0]["versions"], json!(1));
    assert_eq!(kept.list_own("yard")[0]["versions"], json!(3));
    let of_hidden = ways(&kept, &grace, "7").await;
    let of_nobody: Vec<String> =
        ways(&kept, &grace, "99").await.into_iter().map(|said| said.replace("99", "7")).collect();
    assert_eq!(of_hidden, of_nobody);
    assert_eq!(of_hidden[0], "`review` has no version 7 kept; it has 8");
    assert!(!of_hidden.concat().contains("Zanzibar"), "{of_hidden:?}");
    let topics = EventQuery { topics: "blueprint.current".into(), ..Default::default() };
    assert_eq!(journal.read(topics).await.unwrap().len(), 3, "a load each, and no switch");

    // Whoever opens the shop too is shown them all, and what the factory finds for a run is asked nothing.
    let nell = opening("nell", &["shop", "yard"]);
    assert_eq!(shown(&kept, &nell), ["6", "7", "8"]);
    assert_eq!(kept.found_by(&nell).find("review", Some("7")).unwrap().meta().version, "7");
    assert_eq!(kept.find("review", Some("7")).unwrap().meta().version, "7");
}

#[tokio::test]
async fn a_version_two_projects_have_names_only_the_projects_whoever_asks_opens() {
    let (_, kept) = keeper().await;
    let (ada, grace) = (Principal::system(), opening("grace", &["yard"]));
    let one = review("1", "good");
    assert!(load(&kept, &one, &ada, Some("shop")).await);
    // The same text, which is the same version: new to her, who is not told of the other.
    assert!(load(&kept, &one, &grace, Some("yard")).await);
    assert!(!load(&kept, &one, &ada, Some("till")).await, "whoever opens everything is told it is kept");
    let hers = kept.versions_for("review", &grace).unwrap();
    assert_eq!(hers[0]["projects"], json!(["yard"]), "{hers:?}");
    assert_eq!((&hers[0]["project"], &hers[0]["by"]), (&Value::Null, &Value::Null), "{hers:?}");
    assert!(!json!(hers).to_string().contains("shop"), "{hers:?}");
    let all = kept.versions("review").unwrap();
    assert_eq!(all[0]["projects"], json!(["shop", "till", "yard"]), "{all:?}");
    assert_eq!(all[0]["project"], json!("shop"));
}

#[tokio::test]
async fn a_version_a_project_ran_is_there_still_for_whoever_opens_it_once_another_took_its_place() {
    let (journal, kept) = keeper().await;
    let (ada, grace) = (Principal::system(), opening("grace", &["yard"]));
    let (first, second, third) = (review("1", "good"), review("2", "fine"), review("3", "well"));
    for text in [&first, &second, &third] {
        load(&kept, text, &ada, Some("shop")).await;
    }
    // Each of the three ways one leaves: another loaded, another made current, and taken away.
    load(&kept, &first, &grace, Some("yard")).await;
    load(&kept, &second, &grace, Some("yard")).await;
    assert_eq!(shown(&kept, &grace), ["1", "2"]);
    kept.make_current_in(Some("yard"), "review", "1", &grace).await.unwrap();
    assert_eq!(shown(&kept, &grace), ["1", "2"]);
    kept.remove(Some("yard"), "review", &grace).await.unwrap();
    assert_eq!(shown(&kept, &grace), ["1", "2"], "and the third, which her project never ran, is not there");

    // So after a restart, by what was kept.
    let restarted = Arc::new(Kept::open(journal.clone(), Arc::new(Loader::new())).await.unwrap());
    assert_eq!(shown(&restarted, &grace), ["1", "2"]);
    restarted.make_current_in(Some("yard"), "review", "2", &grace).await.unwrap();
    assert_eq!(restarted.own_of("yard", "review").as_deref(), Some("2"));
    assert_eq!(shown(&restarted, &opening("nell", &["till"])), [""; 0]);
}

#[tokio::test]
async fn a_version_is_hidden_from_whoever_does_not_open_what_it_was_loaded_for_and_from_nobody_else() {
    let (_, kept) = keeper().await;
    let (ada, grace) = (Principal::system(), opening("grace", &["yard"]));
    load(&kept, &review("1", "good"), &ada, None).await;
    load(&kept, &review("2", "fine"), &ada, Some("shop")).await;
    load(&kept, &review("3", "well"), &grace, Some("yard")).await;
    let hidden = |version: &str, who: &Principal| kept.hidden_from("review", version, who);
    assert!(hidden("2", &grace), "the shop's, asked for by somebody who does not open it");
    assert!(!hidden("1", &grace) && !hidden("3", &grace), "the factory's, and her own project's");
    assert!(!hidden("9", &grace), "one nobody has is not hidden: it is not there");
    assert!(!hidden("2", &ada) && !hidden("2", &opening("nell", &["shop"])));
    assert!(hidden("3", &opening("nell", &["shop"])), "and hers from who opens the shop alone");
}

#[tokio::test]
async fn what_the_factory_keeps_or_ran_is_there_for_everybody() {
    let (_, kept) = keeper().await;
    let (ada, grace) = (Principal::system(), opening("grace", &["yard"]));
    // One the factory was loaded with, and one tried in the shop first and made the factory's after.
    load(&kept, &review("1", "good"), &ada, None).await;
    load(&kept, &review("2", "fine"), &ada, Some("shop")).await;
    assert_eq!(shown(&kept, &grace), ["1"]);
    assert_eq!(kept.list_for(&grace)[0]["versions"], json!(1));
    kept.make_current("review", "2", &ada).await.unwrap();
    assert_eq!(shown(&kept, &grace), ["1", "2"]);
    assert_eq!(kept.source_for("review", None, &grace).unwrap(), review("2", "fine"));
    // Replaced, both are there still.
    load(&kept, &review("3", "well"), &ada, None).await;
    assert_eq!(shown(&kept, &grace), ["1", "2", "3"]);
    kept.make_current_in(Some("yard"), "review", "2", &grace).await.unwrap();
    assert_eq!(kept.own_of("yard", "review").as_deref(), Some("2"));
}

#[tokio::test]
async fn the_factory_itself_is_told_what_each_project_runs_of_its_own_and_whose_a_version_is() {
    let (_, kept) = keeper().await;
    let (ada, grace) = (Principal::system(), opening("grace", &["yard"]));
    assert!(!kept.any());
    load(&kept, &review("1", "good"), &ada, None).await;
    load(&kept, &review("2", "fine"), &ada, Some("shop")).await;
    load(&kept, &review("3", "well"), &ada, Some("shop")).await;
    load(&kept, &review("2", "fine"), &grace, Some("yard")).await;
    let in_use = kept.in_use().into_iter().map(|(project, row)| (project, row.version));
    let own = |project: &str, version: &str| (Some(project.to_string()), version.to_string());
    let runs = [(None, "1".to_string()), own("shop", "3"), own("yard", "2")];
    assert_eq!(in_use.collect::<Vec<_>>(), runs);
    assert!(kept.any());
    assert_eq!((kept.current_of("review"), kept.current_of("other")), (Some("1".to_string()), None));
    // Version 3 is there for whoever opens the shop, and is hidden from everybody else.
    assert!(!kept.hides_any(&opening("ada", &["shop"])) && kept.hides_any(&grace));
    // The one it was first loaded for before those that run it or ran it; the factory is no project.
    assert_eq!(kept.whose("review", "2"), ["shop", "yard"]);
    assert_eq!(kept.whose("review", "3"), ["shop"]);
    for nobodys in ["1", "9"] {
        assert_eq!(kept.whose("review", nobodys), [""; 0]);
    }
    assert_eq!(kept.row("review", "3").unwrap().source, review("3", "well"));
    assert!(kept.row("review", "9").is_none());
}
