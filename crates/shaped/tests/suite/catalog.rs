use shaped::catalog::{self, Kind};

#[test]
fn a_part_is_known_by_its_folder_and_how_its_file_is_written() {
    let cases = [
        ("blueprints/std/told.js", Some(Kind::Blueprint)),
        ("prompts/lane-round/new.md", Some(Kind::Prompt)),
        ("packages/one/extension.yaml", Some(Kind::Package)),
        ("packages/one/two/extension.yaml", None),
        ("themes/grid-iron.json", Some(Kind::Theme)),
        ("themes/some/grid-iron.json", None),
        ("settings/std/board.toml", Some(Kind::Setting)),
        ("start/screen.toml", Some(Kind::Start)),
        ("start/other.toml", None),
        ("start/booting.txt", Some(Kind::Start)),
        ("start/booting.svg", None),
        ("channels/tools.toml", Some(Kind::Tools)),
        ("channels/other.toml", None),
        ("agents/worker.toml", Some(Kind::Template)),
        ("agents/my-own.toml", Some(Kind::Template)),
        ("agents/Big.toml", None),
        ("agents/deep/worker.toml", None),
        ("insights/builds.toml", Some(Kind::Insight)),
        ("insights/test-runs.toml", Some(Kind::Insight)),
        ("insights/coverage.toml", None),
        ("telemetry/spans.toml", Some(Kind::Insight)),
        ("telemetry/logs.toml", Some(Kind::Insight)),
        ("telemetry/traces.toml", None),
        ("README.md", None),
        ("prompts/../x.md", None),
        ("blueprints/", None),
    ];
    for (path, kind) in cases {
        assert_eq!(catalog::kind_of(path), kind, "{path}");
    }
}

#[test]
fn what_the_loading_screen_says_ships_as_a_part_of_the_start_folder() {
    let part = catalog::shipped_at(None, "start/booting.txt").expect("the loading screen's lines ship");
    assert_eq!((part.kind, part.text.as_str()), (Kind::Start, kernel::booting::SHIPPED));
}

#[test]
fn every_blueprint_word_and_theme_that_ships_is_a_part_and_a_blueprint_says_no_version() {
    let all = catalog::shipped(None);
    for (name, _) in behaviours::SCRIPTS {
        let path = format!("blueprints/{name}.js");
        let part = all.iter().find(|part| part.path == path).unwrap_or_else(|| panic!("{path}"));
        assert!(!part.text.lines().any(|line| line.starts_with("  version:")), "{path}");
        assert!(part.text.contains(&format!("name: \"{name}\"")), "{path}");
    }
    for (name, _) in behaviours::words::WORDS {
        let path = catalog::of_words(name).unwrap();
        assert!(all.iter().any(|part| part.path == path && part.kind == Kind::Prompt), "{path}");
    }
    assert_eq!(all.iter().filter(|part| part.kind == Kind::Theme).count(), shaped::themes::SHIPPED.len());
    let board = all.iter().find(|part| part.path == "settings/std/board.toml").expect("the board's settings");
    assert!(
        board.text.contains("columns = [\"backlog\", \"ready\", \"doing\", \"review\", \"done\"]"),
        "{}",
        board.text
    );
    let mut paths: Vec<&str> = all.iter().map(|part| part.path.as_str()).collect();
    paths.dedup();
    assert_eq!(paths.len(), all.len(), "each part once");
}

#[test]
fn a_blueprint_written_in_rust_is_read_as_a_loaded_one_the_same_with_the_setting_that_names_blueprints() {
    let shipped = behaviours::shipped();
    let mut naming = Vec::new();
    for one in shipped.all() {
        naming.extend(named_by(one.meta()));
    }
    naming.sort();
    naming.dedup();
    let stage = "row in does begins runs review proposal merges hands routes";
    let segments = "segments in does ready";
    let wanted = [
        "std/agent activates".to_string(),
        "std/arrangement proposal".into(),
        "std/arrangement review".into(),
        "std/fleet agents in activates".into(),
        "std/fleet gate in does ready".into(),
        "std/fleet proposal".into(),
        "std/fleet review".into(),
        format!("std/fleet {segments}"),
        "std/fleet stages in does begins runs review proposal merges hands routes".into(),
        format!("std/lane-round {segments}"),
        format!("std/planning {stage}"),
        format!("std/planning {segments}"),
        "std/project rows in blueprint".into(),
        format!("std/reviewing {stage}"),
        format!("std/reviewing {segments}"),
        "std/role activates".into(),
        format!("std/working {stage}"),
        format!("std/working {segments}"),
    ];
    assert_eq!(naming, wanted);
    // And the words that stand there for something else, where a name alone is asked for (`Setting::words`).
    let mut words = Vec::new();
    for setting in shipped.all().flat_map(|one| one.meta().takes.iter().map(move |takes| (one.meta(), takes)))
    {
        let (meta, setting) = setting;
        let said = setting.words.iter().map(|(of, words)| format!("{} {of}: {}", meta.name, words.join(" ")));
        words.extend(said);
    }
    words.sort();
    words.dedup();
    let usual = format!("{} {}", agents::reacting::USUAL, agents::reacting::NONE);
    let wanted = [
        format!("std/agent activates: {usual}"),
        format!("std/fleet activates: {usual}"),
        "std/fleet does: plan work review".into(),
        format!("std/role activates: {usual}"),
    ];
    assert_eq!(words, wanted);
    // As a project's own copy of one is said by its text, and read as it is loaded (card 1865).
    for one in shipped.all().filter(|one| !named_by(one.meta()).is_empty()) {
        let read = modules::said::meta(&modules::said::meta_json(one.meta())).unwrap();
        assert_eq!(read.takes, one.meta().takes, "{}", one.meta().name);
    }
}

/// Each setting of `meta` that names blueprints, or is handed rows whose cells do (card 1892).
fn named_by(meta: &behaviour::Meta) -> Vec<String> {
    let whole = meta.takes.iter().filter(|setting| setting.names_blueprints());
    let whole = whole.map(|setting| format!("{} {}", meta.name, setting.name));
    let within = meta.takes.iter().filter(|setting| !setting.offers_in.is_empty());
    let within =
        within.map(|setting| format!("{} {} in {}", meta.name, setting.name, setting.offers_in.join(" ")));
    whole.chain(within).collect()
}

#[test]
fn a_blueprint_written_as_a_script_says_which_of_its_settings_name_blueprints() {
    let mut naming = Vec::new();
    for (name, text) in behaviours::SCRIPTS {
        if ["offers: \"blueprints\"", "offers_in: ["].iter().any(|word| text.contains(word)) {
            naming.push(*name);
        }
    }
    naming.sort();
    // The pipeline's is a field of its table, and the others' a setting.
    assert_eq!(naming, ["std/contended", "std/council", "std/pipeline", "std/starter"]);
}

#[test]
fn what_a_settings_part_says_as_it_ships_reads_back_as_the_behaviours_own_defaults() {
    for (name, text) in catalog::settings() {
        let said = shaped::words::fitted(&name, &text).unwrap_or_else(|why| panic!("{name}: {why}\n{text}"));
        let shipped = behaviours::shipped();
        let found = behaviour::Behaviours::find(&shipped, &name, None).unwrap();
        for setting in &found.meta().takes {
            if let Some(default) = setting.default.as_ref().filter(|value| !value.is_null()) {
                assert_eq!(said.get(&setting.name), Some(default), "{name} {}", setting.name);
            }
        }
    }
}

#[test]
fn a_setting_the_behaviour_does_not_take_or_of_another_kind_is_said() {
    let wrong = shaped::words::fitted("std/board", "colums = [\"a\"]\n").unwrap_err();
    assert!(wrong.contains("`std/board` takes no setting `colums`"), "{wrong}");
    let wrong = shaped::words::fitted("std/board", "columns = 3\n").unwrap_err();
    assert!(wrong.contains("`columns` is to be"), "{wrong}");
    assert!(shaped::words::fitted("std/board", "columns = [\"todo\", \"done\"]\n").is_ok());
}

#[test]
fn each_theme_that_ships_reads_as_its_own_colours() {
    for theme in shaped::themes::SHIPPED {
        let read = shaped::themes::read(theme.id, &theme.text()).unwrap();
        assert_eq!(read["colours"], theme.colours(), "{}", theme.id);
        assert_eq!(read["stands_for"], theme.id);
    }
}

#[test]
fn every_word_the_daemon_tells_agents_itself_is_a_part_that_ships_as_it_is_built_in_and_will_do() {
    let told = agents::prompts::every().chain(deciding::prompts::PROMPTS);
    let parts = shaped::catalog::shipped(None);
    for prompt in told {
        let path =
            shaped::catalog::of_words(prompt.name).unwrap_or_else(|| panic!("{} is no words", prompt.name));
        let part = parts.iter().find(|part| part.path == path);
        let part = part.unwrap_or_else(|| {
            panic!("{} is not among the parts: list it in `behaviours::WORDS`", prompt.name)
        });
        assert_eq!(part.text, prompt.ships, "{} ships as it is built in", prompt.name);
        assert_eq!(prompt.unfit(prompt.ships), None, "{} as it ships", prompt.name);
    }
}

#[test]
fn every_insight_that_ships_is_a_part_and_its_contract_reads_for_a_project() {
    let all = catalog::shipped(None);
    for (word, kind, table, text) in shaped::insights::SHIPPED {
        let path = shaped::insights::path_of(table);
        assert!(all.iter().any(|part| part.path == path && part.kind == Kind::Insight), "{path}");
        assert_eq!(shaped::insights::wrong(text), None, "{word}");
        let contract = typed::contract::read(&shaped::insights::for_project(text, "shop")).unwrap();
        assert_eq!((contract.fills.as_str(), contract.source.topic), (*table, format!("{kind}.ran.shop")));
    }
    assert!(
        shaped::insights::wrong("name = \"Builds\"\n").is_some(),
        "a contract with nothing it fills is said wrong"
    );
}

#[test]
fn the_worker_is_told_to_attach_evidence_mark_logs_and_ask_instead_of_guessing() {
    let all = catalog::shipped(None);
    let round = &all.iter().find(|part| part.path == "prompts/lane-round.md").unwrap().text;
    for words in [
        "would show that what you changed works, attach it to the card",
        "record attach ${item} <file>",
        "--says",
        "--mark",
        "do not guess: change nothing",
        "choose `ask`",
    ] {
        assert!(round.contains(words), "{words}: {round}");
    }
}

/// The owner, 2026-12-08 (card 1173): before writing a script to time, record, schedule or automate
/// something, an agent sees whether the factory's own command does it. The fleet's worker is told so
/// each round (`prompts/lane-round.md`), and its architect in what it is told as a new fleet makes it
/// (`settings/std/fleet.toml`, its `agents` row); each is a part, so a factory that changed its own
/// is offered the new words as a merge, never written over.
#[test]
fn the_worker_and_the_architect_are_told_to_use_the_factorys_own_command_before_writing_a_script() {
    let all = catalog::shipped(None);
    let text = |path: &str| {
        all.iter().find(|part| part.path == path).unwrap_or_else(|| panic!("{path}")).text.clone()
    };
    let round = text("prompts/lane-round.md");
    assert!(
        round.contains("Before you write a script to time, record, schedule, check or automate something"),
        "{round}"
    );
    let fleet = text("settings/std/fleet.toml");
    let architect =
        fleet.lines().find(|line| line.contains("You are an architect")).unwrap_or_else(|| panic!("{fleet}"));
    for told in [round.as_str(), architect] {
        for command in [
            "`measure`",
            "`emit` with a pipeline that fills a table",
            "blueprints and their triggers",
            "`page`",
            "`api`",
        ] {
            assert!(told.contains(command), "{command}: {told}");
        }
        assert!(told.contains("only where it cannot, and say so"), "{told}");
    }
}
