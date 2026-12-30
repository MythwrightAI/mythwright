//! What a script writes out of what it begins (`modules::begins`, card 1918): the names in its steps, however a step is
//! written, and nothing that is put together as it runs or is said of something else.

use modules::begins::{Begins, Elsewhere, Worth, Written, of_itself, written};
use serde_json::{Value, json};

fn acts(word: &str) -> bool {
    word.contains('.')
}

fn read(source: &str) -> Written {
    written(source, &acts).unwrap_or_else(|why| panic!("{why}: {source}"))
}

/// The names `source` begins, each as a value (null, one known only as it runs).
fn names(source: &str) -> Vec<Value> {
    read(source).begins.iter().filter(|one| one.asked).map(|one| one.name.value()).collect()
}

fn only(source: &str) -> Begins {
    let mut found = read(source).begins;
    assert_eq!(found.len(), 1, "{found:?}");
    found.remove(0)
}

#[test]
fn a_step_is_read_as_a_mapping_and_as_a_call_that_is_handed_its_action() {
    let said =
        r#"return { do: [{ key: "a", do: "call", with: { blueprint: "soup@2", with: { salt: true } } }] };"#;
    assert_eq!(names(said), [json!("soup@2")]);
    assert_eq!(only(said).with.value(), json!({ "salt": true }));
    let handed = r#"var made = steps.need("a", "start", { blueprint: 'soup@2', as: "x" }, { when: true });"#;
    assert_eq!(names(handed), [json!("soup@2")]);
    assert_eq!(
        names(r#"need({ "key": "a", "do": "call", "with": { "blueprint": `soup@2` } })"#),
        [json!("soup@2")]
    );
}

#[test]
fn each_action_that_begins_one_is_read_where_it_says_the_name() {
    let of = |does: &str, with: &str| {
        names(&format!("return {{ do: [{{ key: 'a', do: '{does}', with: {with} }}] }};"))
    };
    assert_eq!(of("instance.start", "{ blueprint: 'a@1', params: {} }"), [json!("a@1")]);
    assert_eq!(of("interview.start", "{ project: 'yard', blueprint: 'a@1' }"), [json!("a@1")]);
    assert_eq!(
        of("project.set_up", "{ rows: [{ blueprint: 'a@1' }, { blueprint: 'b' }] }"),
        [json!("a@1"), json!("b")]
    );
    assert_eq!(of("project.begin", "{ name: 'Yard', set_up: [{ blueprint: 'a@1' }] }"), [json!("a@1")]);
    let ways = "{ of: 'a', ways: [{ version: '1' }, { blueprint: 'b@2' }, { version: next }] }";
    assert_eq!(of("compare.start", ways), [json!("a@1"), json!("b@2"), json!(null)]);
    let each = "return { do: [{ key: 'a', do: 'call', each: [{ blueprint: 'a@1' }, { blueprint: 'b@1' }], with: {} }] };";
    assert_eq!(names(each), [json!("a@1"), json!("b@1")]);
}

#[test]
fn a_name_said_as_it_was_said_before_is_read_and_goes_after_the_one_said_now() {
    for does in ["call", "start"] {
        let of =
            |with: &str| names(&format!("return {{ do: [{{ key: 'a', do: '{does}', with: {with} }}] }};"));
        assert_eq!(of("{ behaviour: 'soup@2', with: {} }"), [json!("soup@2")]);
        assert_eq!(of("{ behaviour: 'soup@2', blueprint: 'tea@1' }"), [json!("tea@1")]);
    }
    let ways = "({ do: 'compare.start', with: { of: 'a', ways: [{ behaviour: 'b', version: '2' }, { behaviour: 'c@1', blueprint: 'd@1' }] } })";
    assert_eq!(names(ways), [json!("b@2"), json!("d@1")]);
    // The runner takes the older word in those alone.
    assert_eq!(names("({ do: 'instance.start', with: { behaviour: 'soup@2' } })"), [json!(null); 0]);
}

#[test]
fn what_is_done_around_a_step_and_by_the_rules_that_watch_it_is_read_as_steps_are() {
    let begins = "{ do: 'instance.start', with: { blueprint: 'soup@2' } }";
    for around in ["on_start", "on_success", "on_fail", "on_timeout", "on_finish"] {
        let step = format!("({{ key: 'a', do: 'board.get', with: {{}}, {around}: [{begins}] }})");
        assert_eq!(names(&step), [json!("soup@2")], "{around}");
    }
    let watched = |rule: &str| {
        read(&format!("({{ key: 'a', do: 'call', with: {{ blueprint: 'b' }}, watch: [{rule}] }})"))
    };
    let begun = watched("{ after: '1m', do: 'instance.start', with: { blueprint: 'soup@2' } }").begins;
    assert_eq!(begun.iter().map(|one| one.name.value()).collect::<Vec<_>>(), ["b", "soup@2"]);
    // An event a rule says asks for a pipeline's run as a step's does.
    for fires in ["after: '1m'", "every: '1m'", "log: 'slow'"] {
        let asks = format!(
            "{{ {fires}, emit: {{ topic: 'pipeline.asked', pipeline: 'p', with: {{ shape: 'soup@2' }} }} }}"
        );
        let begun = watched(&asks).begins;
        assert_eq!((begun.len(), begun[1].asked), (2, false), "{asks}");
        assert_eq!(begun[1].with.value(), json!({ "shape": "soup@2" }));
    }
    // One begun by a name the runner fills as it is done is known only then.
    assert!(read("({ key: 'a', do: 'noop', on_fail: [{ do: 'instance.start', with: { blueprint: '${params.soup}' } }] })").open());
}

#[test]
fn what_a_text_says_of_itself_that_it_begins_is_read_in_each_place_it_can_say_it() {
    let meta = |of: &str, entry: Value| -> behaviour::Meta {
        serde_json::from_value(json!({ "name": "a", "version": "1", of: [entry] })).unwrap()
    };
    let begins =
        json!({ "do": "instance.start", "with": { "blueprint": "soup@2", "params": { "salt": true } } });
    for place in ["on_success", "on_fail", "on_finish", "on_update", "stops", "held", "goes_on"] {
        let found = of_itself(&meta(place, begins.clone()));
        assert_eq!(found.len(), 1, "{place}");
        assert_eq!(
            (found[0].name.value(), found[0].with.value()),
            (json!("soup@2"), json!({ "salt": true }))
        );
        let told = json!({ "do": "instance.start", "with": { "blueprint": "${params.soup}" } });
        assert!(of_itself(&meta(place, told))[0].name.is_open(), "{place}");
        // No such entry does a run's own steps, nor does one that only says a name begin it.
        for none in [
            json!({ "do": "call", "with": { "blueprint": "soup@2" } }),
            json!({ "do": "emit", "with": { "topic": "shop.sold", "blueprint": "soup@2" } }),
        ] {
            assert_eq!(of_itself(&meta(place, none)), [], "{place}");
        }
    }
}

#[test]
fn a_step_says_in_which_other_project_it_begins_what_it_names() {
    let begun = only(r#"({ do: "interview.start", with: { project: "yard", blueprint: "soup" } })"#);
    assert_eq!(begun.elsewhere, Some(Elsewhere::Project(Worth::Said(json!("yard")))));
    let begun = only(r#"({ do: "project.begin", with: { name: "Yard", set_up: [{ blueprint: "soup" }] } })"#);
    assert_eq!(begun.elsewhere, Some(Elsewhere::Called(Worth::Said(json!("Yard")))));
    assert_eq!(only(r#"({ do: "call", with: { blueprint: "soup" } })"#).elsewhere, None);
}

#[test]
fn what_a_pipelines_run_is_asked_with_is_read_and_its_name_is_not_one_to_begin() {
    let asked = r#"({ key: "a", do: "emit", with: { topic: "pipeline.asked", pipeline: "p", with: { shape: "soup@2" } } })"#;
    let asked = only(asked);
    assert!(!asked.asked);
    assert_eq!(asked.with.value(), json!({ "shape": "soup@2" }));
    assert_eq!(
        read(r#"({ do: "emit", with: { topic: "shop.sold", pipeline: "soup@2" } })"#),
        Written::default()
    );
}

#[test]
fn a_name_given_once_to_a_word_is_read_where_the_word_is_used() {
    let step = |given: &str, name: &str| {
        format!(
            "{given}\nfunction next(view) {{ return {{ do: [{{ key: 'a', do: 'call', with: {{ blueprint: {name} }} }}] }}; }}"
        )
    };
    assert_eq!(names(&step("var SOUP = 'soup@2';", "SOUP")), [json!("soup@2")]);
    assert_eq!(
        names(&step("const NAMES = { soup: 'soup@2', tea: 'tea@1' }", "NAMES.soup")),
        [json!("soup@2")]
    );
    assert_eq!(
        names(&step("const NAMES = { soup: 'soup@2', tea: 'tea@1' }", "NAMES['tea']")),
        [json!("tea@1")]
    );
    assert_eq!(names(&step("var ALL = ['soup@2', 'tea@1'];", "ALL[view.nth]")), [json!(["soup@2", "tea@1"])]);
    assert_eq!(names("var with_ = { blueprint: 'soup@2' }; s.need('a', 'call', with_);"), [json!("soup@2")]);
}

#[test]
fn a_word_given_more_than_one_thing_is_not_taken_for_the_first() {
    assert_eq!(
        names("var a = 'soup@2'; a = view.name; s.need('a', 'call', { blueprint: a });"),
        [json!(null)]
    );
    assert_eq!(
        names("var a = 'soup@2'; function f(a) { s.need('a', 'call', { blueprint: a }); }"),
        [json!(null)]
    );
    assert_eq!(names("var a = 'soup@' + 2; s.need('a', 'call', { blueprint: a });"), [json!(null)]);
}

#[test]
fn one_of_several_names_written_out_is_each_of_them() {
    let name = |name: &str| names(&format!("s.need('a', 'call', {{ blueprint: {name} }});"));
    assert_eq!(name("first ? 'a@1' : 'b@1'"), [json!(["a@1", "b@1"])]);
    assert_eq!(name("view.with.soup || 'soup@2'"), [json!(["soup@2"])]);
    assert_eq!(name("way === 'x@1' ? 'a@1' : 'b@1'"), [json!(["a@1", "b@1"])]);
}

#[test]
fn a_name_put_together_as_it_runs_is_not_found() {
    for name in ["'soup@' + version", "`soup@${version}`", "['soup', version].join('@')", "view.with.soup"] {
        let read = read(&format!("s.need('a', 'call', {{ blueprint: {name} }});"));
        assert!(read.open(), "{name}");
        let words: Vec<&String> = read.loose.iter().filter(|word| word.contains("soup@2")).collect();
        assert!(words.is_empty(), "{name}: {words:?}");
    }
}

#[test]
fn a_name_handed_to_a_function_of_the_texts_own_is_kept_apart_as_one_it_may_begin() {
    let own = "function begin(name) { return { key: name, do: 'call', with: { blueprint: name } }; }\n\
               function next() { return { do: [begin('soup@2')] }; }";
    let read = read(own);
    assert!(read.open());
    assert!(read.loose.contains(&"soup@2".to_string()), "{read:?}");
    let assigned = self::read("s.need('a', 'call', Object.assign({ blueprint: 'soup@2' }, more));");
    assert!(assigned.open() && assigned.loose.contains(&"soup@2".to_string()), "{assigned:?}");
}

#[test]
fn what_is_only_said_of_a_name_is_none_that_is_begun() {
    for said in [
        "// call soup@2\n/* 'soup@2' */ var a = 1;",
        "var meta = { name: 'x', settings: [{ default: 'soup@2' }] };",
        "if (name === 'soup@2') { log(name); }",
        "switch (name) { case 'soup@2': break; }",
        "if (['soup@2', 'tea'].indexOf(name) < 0 || name.includes('soup@2')) {}",
        "s.need('a', 'record.set', { fields: { does: 'soup@2' } });",
        "({ key: 'a', do: 'channel.post', with: { body: 'soup@2' } })",
        "var a = { 'soup@2': 1 };",
        "var a = /soup@2'/.test(name);",
    ] {
        assert_eq!(read(said), Written::default(), "{said}");
    }
}

#[test]
fn the_tables_a_text_reads_are_named() {
    let reads = "s.need('a', 'rows.read', { collection: 'stages' }); ({ do: 'record.list', with: { collection: 'x' } })";
    assert_eq!(read(reads).reads, ["stages", "x"]);
}

#[test]
fn a_text_that_cannot_be_read_says_why_and_one_that_says_too_much_ends() {
    for broken in ["function next( {", "var a = 'never closed", "a)", "var a = `x${b`", &"(".repeat(5000)] {
        assert!(written(broken, &acts).is_err(), "{}", &broken[..broken.len().min(40)]);
    }
    let mut much = "var a0 = ['x', 'x'];".to_string();
    for at in 1..60 {
        much.push_str(&format!("var a{at} = [a{0}, a{0}];", at - 1));
    }
    much.push_str("s.need('a', 'call', { blueprint: 'soup@2', with: { all: a59 } });");
    assert!(written(&much, &acts).is_err());
}

#[test]
fn every_script_that_ships_is_read_and_what_it_begins_is_found() {
    let mut begun = Vec::new();
    for (name, source) in behaviours::SCRIPTS {
        let read = written(source, &acts).unwrap_or_else(|why| panic!("`{name}` is not read: {why}"));
        begun.extend(
            read.begins.iter().filter_map(|one| Some((*name, one.name.value().as_str()?.to_string()))),
        );
    }
    for (name, begins) in [
        ("std/chain", "std/chain-wait"),
        ("std/chain", "std/later"),
        ("std/entry", "std/work"),
        ("std/fills", "std/fill"),
        ("std/keep-moving", "std/later"),
        ("std/store", "std/slot"),
    ] {
        assert!(begun.contains(&(name, begins.to_string())), "`{name}` begins `{begins}`: {begun:?}");
    }
}
