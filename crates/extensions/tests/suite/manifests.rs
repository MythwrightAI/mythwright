//! Manifests: the packages kept in this repository, each held to its own
//! examples (what the program printed, and what that should come to, and
//! what it starts its program with for a turn held each way it can be),
//! and a manifest written here that names no real program.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use extensions::extension::Reading;
use extensions::handed::Kind;
use extensions::{Extension, MANIFEST, Turn};
use kernel::{Cancel, Principal, PrincipalKind};
use serde_json::{Value, json};

/// Whoever asks, with everything.
pub(crate) fn ada() -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: "ada".into(),
        name: "Ada".into(),
        scopes: vec!["*".into()],
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    }
}

/// The packages kept beside the application.
pub(crate) fn packages() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions");
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.join(MANIFEST).is_file())
        .collect();
    found.sort();
    found
}

#[test]
fn every_package_here_checks_and_reads_its_own_examples_as_it_says_it_should() {
    let packages = packages();
    assert!(!packages.is_empty(), "there are packages to hold to their word");
    for package in packages {
        let name = package.file_name().unwrap().to_string_lossy().into_owned();
        let source = std::fs::read_to_string(package.join(MANIFEST)).unwrap();
        let beside = extensions::extension::beside(&package);
        let extension = Extension::load_package(&source, &beside)
            .unwrap_or_else(|problems| panic!("{name}: {problems:#?}"));
        assert_eq!(extension.name, name, "a package is called what its folder is called");
        let examples: Vec<PathBuf> = std::fs::read_dir(package.join("examples"))
            .unwrap()
            .flatten()
            .map(|entry| entry.path())
            .collect();
        let ending = |end: &str| examples.iter().filter(|path| path.to_string_lossy().ends_with(end)).count();

        // What its behaviours do is said in cases, which need a daemon to
        // play them: the command line's tests do that. Here, only that
        // there are some, and the stand-in for its program they are played
        // against; and that it says no behaviour, which nothing runs.
        assert!(
            extension.retired.is_empty(),
            "{name} still says {:?}, which nothing runs",
            extension.retired
        );
        if !extension.behaviours.is_empty() {
            assert!(
                ending(".case.json") > 0 && ending("stand-in.sh") == 1,
                "{name} has no cases, so nothing says its blueprints do what they say"
            );
        }
        if !extension.agent {
            assert_eq!(ending(".jsonl"), 0, "{name} brings no agent to read the output of");
            continue;
        }

        let mut read = 0;
        for path in examples {
            if path.extension().is_none_or(|extension| extension != "jsonl") {
                continue;
            }
            let expected: Value =
                serde_json::from_str(&std::fs::read_to_string(path.with_extension("expect.json")).unwrap())
                    .unwrap();
            let mut shown = Vec::new();
            let mut reading = Reading::new(&extension);
            for line in std::fs::read_to_string(&path).unwrap().lines() {
                reading.line(line, &mut |text| shown.push(text.to_string()));
            }
            let mut got = json!({
                "reply": reading.reply.text,
                "session": reading.reply.session,
                "model": reading.reply.model,
                "shown": shown,
                "cost_usd": reading.reply.cost_usd,
                "input_tokens": reading.reply.input_tokens,
                "output_tokens": reading.reply.output_tokens,
                "failure": reading.failure,
            });
            if let Some(total) = reading.reply.cost_total_usd {
                got["cost_total_usd"] = json!(total);
            }
            // What it was refused, where it says it was.
            if !reading.reply.refused.is_empty() {
                got["refused"] = json!(reading.reply.refused);
            }
            // Its list of tasks as it last said it, where it said one.
            if let Some(plan) = &reading.plan {
                got["plan"] = json!(plan);
            }
            // The helpers it started, where it said it started any.
            if !reading.reply.helpers.is_empty() {
                got["helpers"] = json!(reading.reply.helpers);
            }
            assert_eq!(got, expected, "{}", path.display());
            read += 1;
        }
        assert!(read > 0, "{name} has no examples, so nothing says it reads its program right");

        // And what it starts its program with: for a turn held each way its
        // program can be, the arguments, in order. Written with what a
        // turn is told standing in for itself (`<system>`, `<prompt>`,
        // and the factory's own command, `<cli>` and `<cli-path>`).
        let starts = package.join("examples/starts.json");
        let cases: Vec<Value> =
            serde_json::from_str(&std::fs::read_to_string(&starts).unwrap_or_else(|_| {
                panic!(
                    "{name} has no `examples/starts.json`, so nothing says what it starts its program with"
                )
            }))
            .unwrap();
        let filled = |word: &str| {
            word.replace("<system>", SYSTEM)
                .replace("<prompt>", PROMPT)
                .replace("<cli-path>", CLI_PATH)
                .replace("<cli>", brand::CLI)
        };
        let mut held = std::collections::BTreeSet::new();
        for case in &cases {
            let said = |key: &str| case[key].as_str();
            let permission =
                said("permission").unwrap_or_else(|| panic!("{name}: a case says no permission"));
            let cli = (case["cli"] != json!(false)).then(|| Path::new(CLI_PATH));
            let mut turn = asked(permission, said("model"), said("session"), cli);
            turn.web = case["web"] == json!(true);
            turn.steps = case["steps"] == json!(true);
            turn.settings = said("settings").map(PathBuf::from);
            turn.signin = said("signin").map(|kind| Kind::parse(kind).expect("a kind of sign-in"));
            let list = |key: &str| {
                case[key]
                    .as_array()
                    .map(|said| said.iter().filter_map(Value::as_str).map(str::to_string).collect())
                    .unwrap_or_default()
            };
            turn.commands = list("commands");
            turn.reads = list("reads");
            turn.changes = list("changes");
            let expected: Vec<String> =
                case["args"].as_array().unwrap().iter().map(|arg| filled(arg.as_str().unwrap())).collect();
            let log = Arc::new(std::sync::Mutex::new(Vec::new()));
            let recorded = log.clone();
            turn.progress = Arc::new(move |line| recorded.lock().unwrap().push(line.to_string()));
            assert_eq!(extension.started_with(&turn), expected, "{name}, held to `{permission}`: {case}");
            let log = log.lock().unwrap();
            let omitted = list("omitted");
            assert_eq!(log.len(), omitted.len(), "{name}: {case} {log:?}");
            for (line, path) in log.iter().zip(omitted) {
                assert!(line.contains(&path) && line.contains("because"), "{line}");
            }
            // And the variables it is given beside what any program is,
            // where the case says: none where it says none.
            let env: Vec<(String, String)> = case["env"]
                .as_object()
                .map(|env| {
                    env.iter().map(|(name, holds)| (name.clone(), filled(holds.as_str().unwrap()))).collect()
                })
                .unwrap_or_default();
            assert_eq!(
                extension.started_with_env(&turn),
                env,
                "{name}'s variables, held to `{permission}`: {case}"
            );
            held.insert(permission.to_string());
        }
        for permission in extension.permissions() {
            assert!(held.contains(&permission), "{name} has no case of a turn held to `{permission}`");
        }
    }
}

const SYSTEM: &str = "You are builder.";
const PROMPT: &str = "Build the cart.";
/// Where a made-up factory keeps its own command for an agent's program.
const CLI_PATH: &str = "/factory/bin/its-command";

/// A turn as a slot asks for one, with nothing around it.
pub(crate) fn asked(
    permission: &str,
    model: Option<&str>,
    session: Option<&str>,
    cli: Option<&Path>,
) -> Turn {
    Turn {
        id: "turn-test".into(),
        slot: "builder".into(),
        principal: ada(),
        system: SYSTEM.into(),
        prompt: PROMPT.into(),
        kind: "task".into(),
        options: Vec::new(),
        session: session.map(str::to_string),
        model: model.map(str::to_string),
        workdir: PathBuf::from("/work"),
        env: BTreeMap::new(),
        without: Vec::new(),
        hosting: None,
        behind: None,
        permission_mode: permission.into(),
        settings: None,
        signin: None,
        cli: cli.map(Path::to_path_buf),
        web: false,
        steps: false,
        commands: Vec::new(),
        reads: Vec::new(),
        changes: Vec::new(),
        cancel: Cancel::new(),
        progress: Arc::new(|_: &str| {}),
        planned: Arc::new(|_: &[extensions::planned::Task]| {}),
        kept: None,
    }
}

#[test]
fn a_package_reads_the_kind_of_sign_in_a_turn_was_handed_and_null_where_it_was_handed_none() {
    let source = r#"
extension: signing
agent:
  program: signing
  args:
    - when: ${ turn.signin == null }
      args: ["--as-its-person"]
    - when: ${ turn.signin != null }
      args: ["--handed", "${ turn.signin }"]
  output:
    - reply: ${ event.text }
"#;
    let extension = Extension::load(source).unwrap_or_else(|problems| panic!("{problems:#?}"));
    for (signin, expected) in [
        (None, &["--as-its-person"][..]),
        (Some(Kind::Key), &["--handed", "key"]),
        (Some(Kind::Token), &["--handed", "token"]),
        (Some(Kind::Folder), &["--handed", "folder"]),
    ] {
        let turn = Turn { signin, ..asked("edit", None, None, None) };
        assert_eq!(extension.started_with(&turn), expected, "{signin:?}");
    }
}

#[test]
fn a_manifest_with_mistakes_is_refused_with_all_of_them_and_where_each_is() {
    let wrong = r#"
extension: My Agent
agent:
  programme: thing
  args: nope
  output:
    - when: ${ event.kind == }
      sesion: ${ event.id }
  models:
    ask: { args: ["models"] }
"#;
    let Err(problems) = Extension::load(wrong) else { panic!("this must not load") };
    let all = problems.join("\n");
    for expected in [
        "`extension` must be a short name",
        "`agent.programme` is not a known field",
        "`agent.program` is needed",
        "`agent.args` must be a list",
        "`agent.output[0].when` does not read as a condition",
        "`agent.output[0].sesion` is not a known field",
        "`agent.output` needs at least one rule with `reply`",
        "`agent.models.ask` needs `answer`, `list` and `id`",
    ] {
        assert!(all.contains(expected), "missing: {expected}\n{all}");
    }
    assert!(Extension::load("extension: [").is_err(), "and one that is not even the right shape says so");
}

#[test]
fn a_package_brings_an_agent_or_behaviours_or_both_and_names_its_program_once() {
    let agent = "extension: both\nagent:\n  program: thing\n  output:\n    - reply: ${ event.text }\n";
    let behaviours = "blueprints:\n  setup: blueprints/setup.js\n";
    let text = "var meta = { name: \"both/setup\", ends: [\"done\"] };\nfunction next() { return { end: \"done\" }; }\n";
    let beside: BTreeMap<String, String> = [("blueprints/setup.js".to_string(), text.to_string())].into();
    let load = |source: String| {
        Extension::load_package(&source, &beside).unwrap_or_else(|problems| panic!("{problems:#?}"))
    };
    let brought = |extension: &Extension| extension.behaviours.keys().cloned().collect::<Vec<_>>();

    let only_agent = load(agent.to_string());
    assert!(only_agent.agent && only_agent.behaviours.is_empty() && only_agent.retired.is_empty());

    let both = load(format!("{agent}{behaviours}"));
    assert!(both.agent);
    assert_eq!(brought(&both), ["both/setup"], "under the names they are found by");
    assert_eq!(both.program, "thing", "the agent's program is the package's");

    // Behaviours alone: the program its actions run is named at the top,
    // for whoever asks whether it is here, and is nobody's agent.
    let only_behaviours = load(format!("extension: both\nprogram: no-such-program-here\n{behaviours}"));
    assert!(!only_behaviours.agent && !only_behaviours.available());
    assert_eq!(
        (only_behaviours.program.as_str(), only_behaviours.models_kind()),
        ("no-such-program-here", "none")
    );
    let no_program = load(format!("extension: both\n{behaviours}"));
    assert!(no_program.available(), "one that names no program has none to be missing");

    let Err(problems) = Extension::load(&format!("program: other\n{agent}")) else {
        panic!("a program said twice must not load")
    };
    assert_eq!(problems, ["`program` is said under `agent` when the package brings one; say it there only"]);
    let Err(problems) = Extension::load("extension: none\n") else {
        panic!("a package of nothing must not load")
    };
    assert!(problems[0].contains("brings nothing"), "{problems:?}");
}

#[test]
fn a_manifest_from_before_that_still_says_blueprints_loads_and_they_are_passed_over_by_name() {
    // What a package somebody has had for a while may still say: behaviours
    // and the files they linked, one of which no longer even checks.
    let before = "extension: old\nprogram: old-tool\nactions:\n  look:\n    description: Look.\n    args: [\"look\"]\n\
                  blueprints:\n  sync: |\n    blueprint: old/sync\n    steps:\n      go: { do: old.look }\n  \
                  broken: |\n    blueprint: something/else\n    steps: [\nprompts:\n  ask.md: |\n    Look.\n";
    let read = Extension::load(before).unwrap_or_else(|problems| panic!("{problems:#?}"));
    assert_eq!(
        read.retired,
        ["old/broken", "old/sync", "old/prompts/ask.md"],
        "each by the name it was found by"
    );
    assert!(read.behaviours.is_empty());
    assert_eq!(read.actions.len(), 1, "what it brings besides is read as before");

    // One that brought nothing but behaviours loads, and brings nothing to run.
    let only = Extension::load("extension: old\nblueprints:\n  sync: |\n    blueprint: old/sync\n")
        .unwrap_or_else(|problems| panic!("{problems:#?}"));
    assert!(!only.agent && only.actions.is_empty() && only.behaviours.is_empty());
    assert_eq!(only.retired, ["old/sync"]);
}

#[test]
fn a_package_brings_behaviours_from_files_of_its_folder_it_names_and_is_refused_one_it_has_not() {
    let manifest = "extension: reach\ntitle: Reach\nblueprints:\n  open: blueprints/open.js\n";
    let text = "var meta = { name: \"reach/open\", ends: [\"done\"] };\nfunction next() { return { end: \"done\" }; }\n";
    let beside: BTreeMap<String, String> = [
        ("blueprints/open.js".to_string(), text.to_string()),
        ("blueprints/unnamed.js".to_string(), "var meta = {};".to_string()),
    ]
    .into();
    let read = Extension::load_package(manifest, &beside).unwrap_or_else(|problems| panic!("{problems:#?}"));
    assert_eq!(
        read.behaviours.get("reach/open").map(String::as_str),
        Some(text),
        "found under the package's name"
    );
    assert_eq!(
        read.files.keys().collect::<Vec<_>>(),
        ["blueprints/open.js"],
        "what it names is kept, and no more"
    );

    let missing = Extension::load(manifest).err().unwrap().join("\n");
    assert!(
        missing
            .contains("`blueprints.open` names `blueprints/open.js`, which is not in the package's folder"),
        "{missing}"
    );
    let outside = Extension::load_package(&manifest.replace("blueprints/open.js", "../open.js"), &beside)
        .err()
        .unwrap();
    assert!(
        outside.join("\n").contains("a file of the package's `blueprints/` folder that ends `.js`"),
        "{outside:?}"
    );
}

#[test]
fn a_plan_rule_needs_its_list_and_words_a_task_rule_its_id_and_env_a_mapping_to_set() {
    let wrong = r#"
extension: planner
agent:
  program: planner
  env:
    - when: ${ turn.steps == true }
  output:
    - when: ${ event.type == "plan" }
      plan: { words: ${ task.text }, order: 1 }
    - when: ${ event.type == "task" }
      task: { words: ${ event.text } }
    - when: ${ event.type == "result" }
      reply: ${ event.text }
"#;
    let Err(problems) = Extension::load(wrong) else { panic!("this must not load") };
    let all = problems.join("\n");
    for expected in [
        "`agent.env[0].set` is needed",
        "`agent.output[0].plan.order` is not a known field",
        "`agent.output[0].plan` needs `tasks`",
        "`agent.output[1].task` needs `id`",
    ] {
        assert!(all.contains(expected), "missing: {expected}\n{all}");
    }
}

#[test]
fn a_helper_rule_needs_its_id_and_says_once_only_with_what_a_line_adds() {
    let wrong = r#"
extension: helping
agent:
  program: helping
  output:
    - when: ${ event.type == "start" }
      helper: { words: ${ event.text } }
    - when: ${ event.type == "usage" }
      helper: { id: ${ event.of }, once: ${ event.id }, price: 1 }
    - when: ${ event.type == "result" }
      reply: ${ event.text }
"#;
    let Err(problems) = Extension::load(wrong) else { panic!("this must not load") };
    let all = problems.join("\n");
    for expected in [
        "`agent.output[0].helper` needs `id`",
        "`agent.output[1].helper.price` is not a known field",
        "`agent.output[1].helper` says `once`, which is of `adds`",
    ] {
        assert!(all.contains(expected), "missing: {expected}\n{all}");
    }
}

#[test]
fn a_helper_is_started_by_a_line_with_its_words_and_one_never_started_is_passed_over() {
    let source = r#"
extension: helping
agent:
  program: helping
  output:
    - when: ${ event.start != null }
      helper: { id: ${ event.start }, words: ${ event.words } }
    - when: ${ event.of != null }
      helper: { id: ${ event.of }, adds: ${ event.adds }, once: ${ event.message }, cost_usd: ${ event.cost } }
    - when: ${ event.text != null }
      reply: ${ event.text }
"#;
    let extension = Extension::load(source).unwrap();
    let mut reading = Reading::new(&extension);
    for line in [
        r#"{"of":"nobody","adds":5}"#,
        r#"{"start":"a","words":"Read the cart"}"#,
        r#"{"start":"b"}"#,
        r#"{"of":"a","adds":7,"message":"m1"}"#,
        r#"{"of":"a","adds":7,"message":"m1"}"#,
        r#"{"of":"a","adds":3,"message":"m2","cost":0.5}"#,
        r#"{"text":"done"}"#,
    ] {
        reading.line(line, &mut |_| {});
    }
    assert_eq!(
        json!(reading.reply.helpers),
        json!([{ "words": "Read the cart", "tokens": 10, "cost_usd": 0.5 }]),
        "a line repeating a message's figure counts once; a helper said with no words, or never started, is none"
    );
}

/// The first block of code of `language` in `section`, as it is written.
fn block<'a>(section: &'a str, language: &str) -> &'a str {
    let opened = format!("```{language}\n");
    let from =
        section.find(&opened).unwrap_or_else(|| panic!("the worked example has a ```{language} block"));
    let rest = &section[from + opened.len()..];
    &rest[..rest.find("```").unwrap()]
}

#[test]
fn the_guides_worked_example_is_a_package_that_checks_and_reads_its_program_as_its_example_says() {
    let page = include_str!("../../../../docs/extensions.md");
    let section = page.split("### A worked example").nth(1).expect("the guide has its worked example");
    let section = section.split("\n## ").next().unwrap();
    // As it is written in its folder, read as `mw package check` reads it.
    let folder = std::env::temp_dir().join(format!("worked-example-{}", std::process::id())).join("hello");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(MANIFEST), block(section, "yaml")).unwrap();
    let said = extensions::brought::checked(&folder);
    std::fs::remove_dir_all(folder.parent().unwrap()).unwrap();
    let said = said.unwrap_or_else(|problems| panic!("the guide's example does not check: {problems}"));
    assert!(said.starts_with("`hello` checks: it brings an agent, which runs `hello-agent`"), "{said}");
    // What its program printed comes to what its example says.
    let extension = Extension::load(block(section, "yaml")).unwrap();
    let (mut reading, mut shown) = (Reading::new(&extension), Vec::new());
    for line in block(section, "jsonl").lines() {
        reading.line(line, &mut |text| shown.push(text.to_string()));
    }
    let got = json!({
        "reply": reading.reply.text, "session": reading.reply.session, "model": reading.reply.model, "shown": shown,
        "cost_usd": reading.reply.cost_usd, "input_tokens": reading.reply.input_tokens,
        "output_tokens": reading.reply.output_tokens, "failure": reading.failure,
    });
    let expected: Value = serde_json::from_str(block(section, "json")).unwrap();
    assert_eq!(got, expected);
    // And a manifest that does not check says every problem, and nothing is read of it.
    let wrong = std::env::temp_dir().join(format!("worked-wrong-{}.yaml", std::process::id()));
    std::fs::write(&wrong, "extension: hello\ntitle: Hello\ncolour: blue\n").unwrap();
    let refused = extensions::brought::checked(&wrong);
    std::fs::remove_file(&wrong).unwrap();
    let refused = refused.unwrap_err();
    assert!(refused.starts_with("the package does not check:"), "{refused}");
    assert!(refused.contains("colour"), "{refused}");
}

#[test]
fn a_package_says_whether_a_cost_is_for_the_turn_or_the_conversation() {
    let source = r#"
extension: priced
agent:
  program: priced
  output:
    - reply: ${ event.text }
      cost_usd: ${ event.cost }
"#;
    for (field, want) in [("cost_usd", (Some(1.5), None)), ("cost_total_usd", (None, Some(1.5)))] {
        let extension = Extension::load(&source.replace("cost_usd", field)).unwrap();
        let mut reading = Reading::new(&extension);
        reading.line(r#"{"text":"done","cost":1.5}"#, &mut |_| {});
        assert_eq!((reading.reply.cost_usd, reading.reply.cost_total_usd), want);
    }
    for more in ["      cost_total_usd: ${ event.total }", "    - cost_total_usd: ${ event.total }"] {
        let problems = Extension::load(&format!("{source}{more}\n")).err().unwrap();
        assert_eq!(
            problems,
            [
                "`agent.output` must choose either `cost_usd` for each turn or `cost_total_usd` for the conversation"
            ]
        );
    }
}

#[test]
fn answers_accumulate_even_when_only_their_tokens_are_new_but_the_last_reply_wins() {
    let source = r#"
extension: sample
agent:
  program: sample
  output:
    - reply: ${ event.text }
      input_tokens: ${ event.read }
      output_tokens: ${ event.wrote }
"#;
    for (field, words, expected, tokens) in [
        ("reply", &["one", "two"][..], "two", (2, 4)),
        ("answer", &["one", ""], "one", (3, 6)),
        ("answer", &["one", "one"], "one", (3, 6)),
        ("answer", &["one", "two", "three", "one"], "one\n\ntwo\n\nthree", (10, 20)),
    ] {
        let extension = Extension::load(&source.replace("reply", field)).unwrap();
        let mut reading = Reading::new(&extension);
        for (index, word) in words.iter().enumerate() {
            let n = index + 1;
            let event = json!({"text": word, "read": n, "wrote": n * 2});
            reading.line(&event.to_string(), &mut |_| {});
        }
        assert!(reading.finished);
        assert_eq!(reading.reply.text, expected);
        assert_eq!((reading.reply.input_tokens, reading.reply.output_tokens), tokens);
    }
}

#[test]
fn a_package_cannot_mix_reply_and_answer() {
    for indent in ["    - ", "      "] {
        let source = format!(
            "extension: sample\nagent:\n  program: sample\n  output:\n    - reply: ${{ event.text }}\n{indent}answer: ${{ event.text }}\n"
        );
        assert_eq!(
            Extension::load(&source).err().unwrap(),
            ["`agent.output` must choose either `reply` or `answer`"]
        );
    }
}

fn after_error(field: &str) -> extensions::Failure {
    let package = packages().into_iter().find(|dir| dir.join("examples/two-results.jsonl").exists()).unwrap();
    let source = std::fs::read_to_string(package.join(MANIFEST)).unwrap();
    let source = source.replace("answer: ${ event.result", &format!("{field}: ${{ event.result"));
    let extension = Extension::load_package(&source, &extensions::extension::beside(&package)).unwrap();
    let mut reading = Reading::new(&extension);
    for line in [
        r#"{"type":"result","result":"Hand-back","is_error":false}"#,
        r#"{"type":"result","result":"Limit reached","is_error":true}"#,
    ] {
        reading.line(line, &mut |_| {});
    }
    let message = reading.failure.take().unwrap();
    assert_eq!(message, "Limit reached");
    reading.failed(message)
}

#[test]
fn an_error_result_is_not_part_of_the_answer() {
    assert_eq!(after_error("answer").answer, "Hand-back");
}

#[test]
fn a_reply_before_an_error_is_not_an_answer() {
    assert!(after_error("reply").answer.is_empty());
}
