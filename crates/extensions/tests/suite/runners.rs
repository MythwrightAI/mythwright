//! What a package says of running blocks of code: each package here that
//! says runners held to its own cases (`examples/runners.json`), and the
//! lines and limits of a manifest written here, read and refused.

use std::path::Path;

use extensions::Extension;
use extensions::runners::{BOUNDS, Limits};
use serde_json::{Value, json};

fn words(value: &Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_string()).collect()
}

#[test]
fn every_package_that_says_runners_runs_each_language_its_cases_name_with_what_they_say() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions");
    let mut held = 0;
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let Ok(source) = std::fs::read_to_string(entry.path().join("extension.yaml")) else { continue };
        let beside = extensions::extension::beside(&entry.path());
        let extension = Extension::load_package(&source, &beside).unwrap();
        let Some(runs) = &extension.runs else { continue };
        let name = extension.name.clone();
        let cases: Value = serde_json::from_str(
            &std::fs::read_to_string(entry.path().join("examples/runners.json")).unwrap_or_else(|_| {
                panic!("{name} says runners and has no `examples/runners.json` to hold them to")
            }),
        )
        .unwrap();
        assert_eq!(json!(runs.limits), cases["limits"], "{name}: its limits");
        assert_eq!(json!(runs.gpu), cases["gpu"], "{name}: how a GPU is reached and named");
        for case in cases["blocks"].as_array().unwrap() {
            let language = case["language"].as_str().unwrap();
            let runner = runs.of(language).unwrap_or_else(|| panic!("{name}: nothing runs `{language}`"));
            assert_eq!(runner.name, case["runner"], "{name}: {language}");
            assert_eq!(runner.tool(), case["tool"], "{name}: {language}");
            assert_eq!(runner.file, case["file"], "{name}: {language}");
            assert_eq!(runner.build, words(&case["build"]), "{name}: {language}");
            assert_eq!(runner.run, words(&case["run"]), "{name}: {language}");
            assert_eq!(runner.gpu, case["gpu"], "{name}: {language}");
            if !case["beside"].is_null() {
                assert_eq!(json!(runner.beside), case["beside"], "{name}: {language}");
                assert_eq!(json!(runner.env), case["env"], "{name}: {language}");
            }
            if let Some(missing) = case["missing"].as_str() {
                assert_eq!(runner.missing_said(), missing, "{name}: {language}");
            }
        }
        for language in cases["none"].as_array().unwrap() {
            assert!(runs.of(language.as_str().unwrap()).is_none(), "{name}: {language} has a runner");
        }
        held += 1;
    }
    assert!(held > 0, "a package here says runners");
}

/// A manifest of runners, with what is written after them.
fn manifest(runners: &str, rest: &str) -> String {
    format!("extension: blocks\nrunners:\n{runners}\n{rest}\n")
}

#[test]
fn a_runner_line_says_its_languages_its_file_what_builds_and_runs_it_and_its_tool_is_the_first_word_of_what_builds()
 {
    let source = manifest(
        "  shell: { languages: [Sh, shell], file: main.sh, run: [sh, main.sh] }\n  \
         made: { languages: [made], file: main.m, build: [maker, main.m], run: [./main, --quiet], seconds: 3, memory: 512, beside: [../kit], env: { KIT_HOME: ../kit } }\n  \
         card: { languages: [card], file: main.k, build: [kc, main.k], run: [./main], gpu: true, missing: \"No kc here.\" }",
        "gpu: { devices: [/dev/card0, \"/dev/card*\"], reads: [/opt/card/lib], named: [[card-info, --name]] }",
    );
    let extension = Extension::load(&source).unwrap();
    let runs = extension.runs.unwrap();
    let shell = runs.of("SH").unwrap();
    assert_eq!(
        (shell.name.as_str(), shell.tool(), shell.languages.clone()),
        ("shell", "sh", vec!["sh".to_string(), "shell".into()])
    );
    assert!(shell.build.is_empty() && !shell.gpu);
    let made = runs.of("made").unwrap();
    assert_eq!(made.tool(), "maker");
    assert_eq!(made.run, ["./main", "--quiet"]);
    assert_eq!(made.env, [("KIT_HOME".to_string(), "../kit".to_string())]);
    // Its own time and memory, and the rest as every run's.
    assert_eq!(made.limits(&runs.limits), Limits { seconds: 3, memory: 512, ..Limits::default() });
    assert_eq!(shell.limits(&runs.limits), Limits::default());
    let card = runs.of("card").unwrap();
    assert!(card.gpu);
    assert_eq!(card.missing_said(), "No kc here.");
    assert!(shell.missing_said().contains("`sh`, which runs a block in sh, is not on this machine"));
    assert_eq!(runs.gpu.devices, ["/dev/card0", "/dev/card*"]);
    assert_eq!(runs.gpu.named, [vec!["card-info".to_string(), "--name".into()]]);
    assert!(runs.of("cobol").is_none());
    // Listed with the package.
    assert_eq!(extension_listed(&source)["runners"]["runners"].as_array().unwrap().len(), 3);
}

fn extension_listed(source: &str) -> Value {
    Extension::load(source).unwrap().listed()
}

#[test]
fn the_limits_are_what_the_manifest_says_within_their_bounds_and_the_usual_ones_where_it_says_none() {
    let line = "  shell: { languages: [sh], file: main.sh, run: [sh, main.sh] }";
    let usual = Extension::load(&manifest(line, "")).unwrap().runs.unwrap();
    assert_eq!(usual.limits, Limits { seconds: 10, build: 60, memory: 2048, output: 65536, files: 256 });
    let said = manifest(line, "limits: { seconds: 1, build: 1800, memory: 64, output: 1024, files: 4096 }");
    let said = Extension::load(&said).unwrap().runs.unwrap();
    assert_eq!(said.limits, Limits { seconds: 1, build: 1800, memory: 64, output: 1024, files: 4096 });
    for (name, least, most) in BOUNDS {
        for wrong in [least - 1, most + 1] {
            let problems =
                Extension::load(&manifest(line, &format!("limits: {{ {name}: {wrong} }}"))).err().unwrap();
            assert_eq!(
                problems,
                [format!("`limits.{name}` is a whole number from {least} to {most}")],
                "{name}: {wrong}"
            );
        }
    }
}

#[test]
fn a_manifest_whose_runners_cannot_be_run_as_they_are_said_is_refused_saying_where() {
    let refused =
        |runners: &str, rest: &str| Extension::load(&manifest(runners, rest)).err().unwrap_or_default();
    let said = refused("  made: { languages: [made], file: main.m, run: [./main] }", "");
    assert!(said.iter().any(|problem| problem.contains("that nothing builds")), "{said:?}");
    let said = refused(
        "  one: { languages: [same], file: a.s, run: [sh, a.s] }\n  two: { languages: [same], file: b.s, run: [sh, b.s] }",
        "",
    );
    assert!(
        said.iter().any(|problem| problem.contains("runs `same`, which another runner runs already")),
        "{said:?}"
    );
    let said = refused("  card: { languages: [card], file: main.k, run: [kc, main.k], gpu: true }", "");
    assert!(said.iter().any(|problem| problem.starts_with("`gpu.devices` is needed")), "{said:?}");
    let said = refused("  up: { languages: [up], file: ../main.u, run: [u, main.u] }", "");
    assert!(said.iter().any(|problem| problem.contains("is not a file's name")), "{said:?}");
    let said = refused("  odd: { languages: [odd], file: main.o, run: [\"${ x }\"], wall: [] }", "");
    assert!(said.iter().any(|problem| problem.contains("none is worked out")), "{said:?}");
    assert!(
        said.iter().any(|problem| problem.starts_with("`runners.odd.wall` is not a known field")),
        "{said:?}"
    );
    let said =
        refused("  kit: { languages: [kit], file: k.k, run: [k], env: { KIT_HOME: ../elsewhere } }", "");
    assert!(
        said.iter().any(|problem| problem.starts_with("`runners.kit.env.KIT_HOME` is a variable")),
        "{said:?}"
    );
    let said = refused("  none: { file: main.n, run: [n] }", "");
    assert!(said.iter().any(|problem| problem.starts_with("`runners.none.languages` is needed")), "{said:?}");
    // Limits with no runners are said of nothing.
    let said = Extension::load("extension: blocks\nlimits: { seconds: 3 }\nactions: {}\nprogram: x\n")
        .err()
        .unwrap_or_default();
    assert!(said.iter().any(|problem| problem.starts_with("`limits` is said of `runners`")), "{said:?}");
}
