//! The examples that ship do what they say.
//!
//! An example is something a person copies. One that nothing runs goes
//! wrong without anyone hearing of it: the two-agents example added its
//! cards where no lane took them, and said nothing. So each example is run
//! by a test or a check somewhere, and one test here says so of them all.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Rig;
use crate::held::{key, said};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every text under `dir` and the folders in it, read whole.
fn read_all(dir: &Path, into: &mut String) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            read_all(&path, into);
        } else if let Ok(text) = std::fs::read_to_string(&path) {
            into.push_str(&text);
        }
    }
}

/// A shop with a library and one agent to ask, run by a stand-in that
/// answers as it is told to: briefly, and sure of it; or, told to say
/// first what it would check, at more length and unsure. And the research
/// example loaded into the factory (`research/answer.js` and
/// `research/research.js`, built into the program).
async fn shop_that_researches() -> Rig {
    let rig = Rig::with("api-research", |config, _| {
        let unsure = "I would need to check what the till keeps. Sales by day (unsure). Next: the till.";
        let asked = ["read", "where", "what you would need to check", "("];
        let checks = ["say", unsure, "say", "DECISION: unsure", ")"];
        let answers = ["say", "Sales by day.", "say", "DECISION: answered"];
        let scholar = crate::standin::argv(&[&asked[..], &checks[..], &answers[..]].concat());
        config.adapters.push(("scholar".into(), scholar));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["docs"] })).await;
    rig.send("/api/channels", json!({ "name": "desk" })).await;
    // mw example add research
    let put = rig.send("/api/examples/research", json!({})).await;
    assert_eq!(put["blueprints"].as_array().map(Vec::len), Some(2), "{put}");
    rig
}

/// Every file under `dir` and the folders in it, by where it is within
/// `dir`, with its text.
fn files_of(dir: &Path, within: &str, into: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let (path, name) = (entry.path(), entry.file_name().to_string_lossy().into_owned());
        if path.is_dir() {
            files_of(&path, &format!("{within}{name}/"), into);
        } else {
            into.push((format!("{within}{name}"), std::fs::read_to_string(&path).unwrap()));
        }
    }
}

#[test]
fn an_example_built_into_the_program_is_its_folder_of_the_repository_whole() {
    assert!(!api::examples::OFFERED.is_empty());
    for example in api::examples::OFFERED {
        let mut there = Vec::new();
        files_of(&repo().join("examples").join(example.name), "", &mut there);
        there.sort();
        let mut built_in: Vec<(String, String)> =
            example.files.iter().map(|(file, text)| (file.to_string(), text.to_string())).collect();
        built_in.sort();
        assert_eq!(
            built_in, there,
            "`examples/{}` and what the program has of it differ: a file of the folder that is not listed in \
             `api::examples::OFFERED` is not loaded with the rest",
            example.name
        );
        // Each file is a blueprint, under the name it is listed by.
        assert_eq!(example.files.len(), example.behaviours.len(), "{}", example.name);
        for ((file, text), name) in example.files.iter().zip(example.behaviours) {
            let loaded = modules::script(text, modules::script::FUEL)
                .unwrap_or_else(|why| panic!("examples/{}/{file} does not load: {why}", example.name));
            assert_eq!(&loaded.meta().name, name, "examples/{}/{file}", example.name);
        }
    }
}

#[test]
fn every_blueprint_of_an_example_loads_and_answers_its_own_cases() {
    let mut loaded = 0;
    for entry in std::fs::read_dir(repo().join("examples")).unwrap().flatten() {
        // A package's blueprints are held by its cases (`packages.rs`).
        if entry.path().join("extension.yaml").is_file() {
            continue;
        }
        for file in std::fs::read_dir(entry.path()).into_iter().flatten().flatten() {
            let path = file.path();
            if path.extension().is_some_and(|ending| ending == "js") {
                let text = std::fs::read_to_string(&path).unwrap();
                modules::script(&text, modules::script::FUEL)
                    .unwrap_or_else(|why| panic!("{} does not load: {why}", path.display()));
                loaded += 1;
            }
        }
    }
    assert!(loaded >= 8, "only {loaded} blueprints were found under examples/");
}

#[tokio::test]
async fn an_example_is_loaded_into_the_factory_as_its_own_blueprints_and_again_is_what_is_kept() {
    let rig = Rig::new().await;
    // Which there are is said with what each is and the blueprints it brings.
    let listed = rig.read("/api/examples").await;
    let research = listed.as_array().unwrap().iter().find(|one| one["name"] == "research").unwrap();
    assert_eq!(research["blueprints"], json!(["research-answer", "research"]), "{listed}");
    assert!(research["says"].as_str().is_some_and(|says| says.ends_with('.')), "{listed}");

    // One nobody offers is refused saying which there are.
    let (status, none) = rig.post("/api/examples/bakery", json!({})).await;
    assert_eq!(status, reqwest::StatusCode::NOT_FOUND, "{none}");
    assert!(said(&none).contains("no example called `bakery`") && said(&none).contains("research"), "{none}");

    // Loaded, each is the factory's own, current, as `blueprint load` keeps one.
    let put = rig.send("/api/examples/research", json!({})).await;
    let loaded: Vec<(&str, bool)> = put["blueprints"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["name"].as_str().unwrap(), one["new"] == true))
        .collect();
    assert_eq!(loaded, [("research-answer", true), ("research", true)], "{put}");
    let kept = rig.read("/api/blueprints/research").await;
    let versions = kept["versions"].as_array().unwrap();
    assert_eq!(versions.len(), 1, "{kept}");
    assert_eq!(versions[0]["current"], true, "{kept}");

    // Loaded again, nothing new is kept: it is there as it came.
    let again = rig.send("/api/examples/research", json!({})).await;
    assert!(again["blueprints"].as_array().unwrap().iter().all(|one| one["new"] == false), "{again}");
    assert_eq!(rig.read("/api/blueprints/research").await["versions"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn loading_an_example_takes_what_loading_a_blueprint_takes() {
    let rig = Rig::new().await;
    // A key that may read and write the project, and may not start or load anything.
    let narrow = key(&rig, &["projects", "blueprints:read", "board", "channels"]).await;
    let (status, refused) =
        rig.call(reqwest::Method::POST, "/api/examples/research", Some(&narrow), Some(json!({}))).await;
    assert_eq!(status, reqwest::StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("blueprints:run"), "{refused}");
    let (status, _) = rig.get("/api/blueprints/research").await;
    assert_eq!(status, reqwest::StatusCode::NOT_FOUND, "nothing was loaded for it");
}

/// Asks these questions of the shop, and gives what the run came to.
async fn ask(rig: &Rig, questions: &[&str]) -> serde_json::Value {
    let params = json!({ "project": "shop", "questions": questions, "channel": "desk" });
    let asked = json!({ "blueprint": "research", "project": "shop", "params": params, "wait": true });
    rig.send("/api/apply", asked).await
}

/// What was said in the shop's channel, each line.
async fn said_at_the_desk(rig: &Rig) -> Vec<String> {
    let messages = rig.read("/api/channels/desk/messages").await;
    let all = messages["messages"].as_array().unwrap().iter();
    all.map(|message| message["body"].as_str().unwrap_or_default().to_string()).collect()
}

#[tokio::test]
async fn a_question_is_put_to_an_agent_in_the_words_of_a_file_and_its_answer_is_a_document() {
    let rig = shop_that_researches().await;
    rig.send("/api/agents", json!({ "name": "scholar", "adapter": "scholar", "project": "shop" })).await;
    let question = "What should a small shop measure first?";
    let applied = ask(&rig, &[question]).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");

    // It was asked in the words of the way it was told, with the question in them.
    let asked = crate::fleets::given(&rig, "scholar").await;
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(asked[0].contains(question) && asked[0].contains("five lines or fewer"), "{asked:?}");
    // What it answered is a document of the library, called after the question.
    let kept = rig.read("/api/records/shop-docs:what-should-a-small-shop-measure-first").await;
    assert_eq!(kept["data"]["title"], question, "{kept}");
    assert_eq!(kept["data"]["body"], "Sales by day.", "{kept}");
    // The agent said it where the work is reported, and where it was kept is said after it.
    let said = said_at_the_desk(&rig).await;
    assert!(said.iter().any(|line| line == "Sales by day."), "{said:?}");
    assert!(
        said.iter().any(|line| line.ends_with("shop-docs:what-should-a-small-shop-measure-first.")),
        "{said:?}"
    );
    // And what came of asking is said, for whatever counts it.
    let came = rig.event("research.answered", |_| true).await;
    assert_eq!((&came.data["question"], &came.data["came"]), (&json!(question), &json!("answered")));
}

#[tokio::test]
async fn with_nobody_who_can_answer_nothing_is_kept_and_why_is_said() {
    let rig = shop_that_researches().await;
    // Nobody at all: nothing is answered, and nothing fails.
    let applied = ask(&rig, &["Where do the boxes go?"]).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let said = said_at_the_desk(&rig).await;
    assert_eq!(said, ["Nothing was answered to \"Where do the boxes go?\": there is no agent to ask"]);
    // An agent on the assistant that is built in, which needs no model:
    // it cannot do this, and what it says of that is what is said.
    rig.send("/api/agents", json!({ "name": "helper", "project": "shop" })).await;
    let applied = ask(&rig, &["Who counts the till?"]).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let said = said_at_the_desk(&rig).await;
    let last = said.last().unwrap();
    assert!(
        last.starts_with("Nothing was answered to \"Who counts the till?\": ")
            && last.contains("the built-in assistant cannot do this work")
            && last.contains("help packages"),
        "{said:?}"
    );
    let came = rig.event("research.answered", |event| event.data["question"] == "Who counts the till?").await;
    assert_eq!(came.data["came"], "unanswered");
    let records = rig.read("/api/collections/shop/docs/records").await;
    let titles: Vec<&str> = records["records"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["data"]["title"].as_str())
        .collect();
    assert!(!titles.iter().any(|title| title.contains("till") || title.contains("boxes")), "{titles:?}");
}

#[tokio::test]
async fn two_ways_of_asking_are_compared_with_each_question_going_one_of_them() {
    let rig = shop_that_researches().await;
    rig.send("/api/agents", json!({ "name": "scholar", "adapter": "scholar", "project": "shop" })).await;
    // mw compare start prompts --project shop --of research-answer --per question \
    //     --count question=research.answered:question:came \
    //     --way brief --way careful --with careful.words=careful
    let asked = json!({
        "name": "prompts", "project": "shop", "of": "research-answer", "per": "question",
        "counts": [{ "name": "question", "topic": "research.answered", "thing": "question", "by": ["came"] }],
        "ways": [{ "name": "brief" }, { "name": "careful", "with": { "words": "careful" } }],
    });
    rig.send("/api/comparisons", asked).await;
    let questions = [
        "What should a small shop measure first?",
        "When is a queue too long?",
        "Which shelf sells most?",
        "How many tills does a shop need?",
    ];
    let applied = ask(&rig, &questions).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");

    // Two were asked briefly and two carefully, and each was kept.
    let told = crate::fleets::given(&rig, "scholar").await;
    let careful = told.iter().filter(|prompt| prompt.contains("what you would need to check")).count();
    let brief = told.iter().filter(|prompt| prompt.contains("five lines or fewer")).count();
    assert_eq!((brief, careful), (2, 2), "{told:?}");
    let records = rig.read("/api/collections/shop/docs/records").await;
    let kept = records["records"].as_array().unwrap().iter();
    assert_eq!(kept.filter(|one| one["data"]["tags"] == json!(["research"])).count(), 4, "{records}");

    // Laid beside each other: each way with the words it read, how many
    // questions it was given, what came of them and what its agent chose.
    let laid = crate::soon("what came of each question to be counted", async {
        loop {
            let laid = rig.read("/api/comparisons/prompts").await["beside"].clone();
            let rows = laid["rows"].as_array().unwrap();
            let counted = rows.iter().filter(|row| row["kind"] == "came").count();
            if counted == 2 {
                return laid;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
    let columns = laid["columns"].as_array().unwrap();
    assert_eq!(columns.len(), 2, "{laid}");
    let ways: Vec<&Value> = columns.iter().map(|column| &column["way"]).collect();
    assert_eq!(ways, [&json!("brief"), &json!("careful")], "{laid}");
    assert_eq!((&columns[0]["given"], &columns[1]["given"]), (&json!(2), &json!(2)), "{laid}");
    let row = |what: &str| {
        let rows = laid["rows"].as_array().unwrap();
        rows.iter().find(|row| row["what"] == what).unwrap_or_else(|| panic!("no row {what}: {laid}")).clone()
    };
    let count = |what: &str, column: usize| row(what)["by"][column]["count"].as_u64().unwrap_or(0);
    assert_eq!((count("question answered", 0), count("question answered", 1)), (2, 0), "{laid}");
    assert_eq!((count("question unsure", 0), count("question unsure", 1)), (0, 2), "{laid}");
    let chose: Vec<String> = laid["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["kind"] == "chose")
        .map(|row| row["what"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(chose, ["agent.turn answered", "agent.turn unsure"], "{laid}");
    // Nothing in it says which way is the better one.
    let written = laid.to_string();
    for word in ["better", "best", "winner", "score"] {
        assert!(!written.contains(word), "`{word}` in {written}");
    }
}

#[test]
fn every_example_that_ships_is_run_by_a_test_or_a_check() {
    let repo = repo();
    // Whatever runs something here: each crate's tests, the client's
    // checks, and the tests of an example that is a program.
    let mut runs = String::new();
    for entry in std::fs::read_dir(repo.join("crates")).unwrap().flatten() {
        read_all(&entry.path().join("tests"), &mut runs);
    }
    read_all(&repo.join("ui/scripts"), &mut runs);
    for entry in std::fs::read_dir(repo.join("examples")).unwrap().flatten() {
        read_all(&entry.path().join("tests"), &mut runs);
    }
    let mut unrun = Vec::new();
    // Each blueprint of an example, by its file's name: a folder of
    // `examples/` that is no package, and its files that are JavaScript.
    for entry in std::fs::read_dir(repo.join("examples")).unwrap().flatten() {
        let folder = entry.path();
        if folder.join("extension.yaml").is_file() {
            continue;
        }
        for file in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = file.file_name().to_string_lossy().to_string();
            let path = format!("examples/{}/{name}", entry.file_name().to_string_lossy());
            if name.ends_with(".js")
                && !runs.contains(&path)
                && !runs.contains(&format!("{}/{name}", entry.file_name().to_string_lossy()))
            {
                unrun.push(path);
            }
        }
    }
    // An example that is a package (a folder with a manifest) is played
    // by its cases, as the packages that ship are, by the command line's
    // suite (`packages.rs`), which reads `examples/` for them.
    for entry in std::fs::read_dir(repo.join("examples")).unwrap().flatten() {
        let folder = entry.path();
        if !folder.join("extension.yaml").is_file() {
            continue;
        }
        let cases = std::fs::read_dir(folder.join("examples"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|case| case.file_name().to_string_lossy().ends_with(".case.json"))
            .count();
        if cases == 0 {
            unrun.push(format!("examples/{}", entry.file_name().to_string_lossy()));
        }
    }
    assert!(
        unrun.is_empty(),
        "nothing runs {unrun:?}. An example that nothing runs goes wrong unnoticed: \
         start it in a test (as `examples.rs` does) and say there what it is to do, or, for an \
         example that is a package, give it cases beside a stand-in for its program (`examples/`)"
    );
}

#[tokio::test]
async fn the_notes_by_period_are_five_tables_each_naming_the_one_it_is_in_with_the_days_kept_private() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Life", "bare": true, "set_up": false })).await;
    let source = std::fs::read_to_string(repo().join("examples/period-notes/period-notes.js")).unwrap();
    rig.send("/api/blueprints", json!({ "source": source, "file": "period-notes.js" })).await;
    let asked = json!({ "blueprint": "period-notes", "project": "life", "wait": true });
    let applied = rig.send("/api/apply", asked).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let listed = rig.read("/api/collections?project=life").await;
    let of = |name: &str| {
        let all = listed["collections"].as_array().unwrap();
        all.iter().find(|one| one["name"] == name).cloned().unwrap_or_else(|| panic!("no {name}: {listed}"))
    };
    for (table, names) in [
        ("years", None),
        ("quarters", Some("year")),
        ("months", Some("quarter")),
        ("weeks", Some("month")),
        ("days", Some("week")),
    ] {
        let read = of(table);
        let field = |name: &str| {
            let all = read["fields"].as_array().unwrap();
            all.iter().find(|one| one["name"] == name).cloned().unwrap_or_else(|| panic!("{table}: {read}"))
        };
        assert_eq!(
            (field("title")["kind"].clone(), read["at"].clone()),
            (json!("text"), json!(format!("notes/{table}")))
        );
        if let Some(named) = names {
            let one = field(named);
            assert_eq!(one["kind"], "record", "{table}: {read}");
            assert_eq!(one["of"], json!([format!("{named}s")]), "{table}: {read}");
        }
    }
    let days = of("days");
    assert_eq!(days["reads"], "private:journal", "{days}");
}
