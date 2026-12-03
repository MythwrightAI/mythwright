use serde_json::json;
use shaped::started::{self, SHIPPED};

#[test]
fn the_start_screen_that_ships_reads_and_has_a_setup_guide_that_can_be_taken_out() {
    let read = started::read(SHIPPED).unwrap();
    assert_eq!(read["header"]["mark"], true);
    assert_eq!(read["header"]["title"], json!(null), "the product's name is the client's to say");
    let kinds: Vec<&str> =
        read["sections"].as_array().unwrap().iter().map(|one| one["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["buttons", "recent", "pinned", "setup"]);
    let without = SHIPPED.replace("[[section]]\nkind = \"setup\"\ntitle = \"Setup Guide\"\n", "");
    assert_ne!(without, SHIPPED);
    let kinds = started::read(&without).unwrap()["sections"].as_array().unwrap().len();
    assert_eq!(kinds, 3);
}

#[test]
fn every_command_the_start_screen_that_ships_runs_is_one_of_the_clients() {
    let client =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/commandspecs.ts"))
            .unwrap();
    let read = started::read(SHIPPED).unwrap();
    let buttons = read["sections"][0]["buttons"].as_array().unwrap();
    assert!(buttons.len() >= 4, "{read}");
    for button in buttons {
        let id = button["command"].as_str().unwrap();
        assert!(client.contains(&format!("{{ id: '{id}',")), "{id} is no command of the client's");
    }
}

#[test]
fn a_start_screen_is_read_as_it_is_written() {
    let text = "[header]\nmark = false\ntitle = \"Bench\"\nwords = \"  Pick   one. \"\n\n\
                [[section]]\nkind = \"buttons\"\nbuttons = [{ command = \"tab.new\", label = \"A tab\" }, { command = \"graph.open\" }]\n\n\
                [[section]]\nkind = \"recent\"\n\n[[section]]\nkind = \"pinned\"\ntitle = \"Kept\"\ncount = 2\n";
    assert_eq!(
        started::read(text).unwrap(),
        json!({
            "header": { "mark": false, "title": "Bench", "words": "Pick one." },
            "sections": [
                { "kind": "buttons", "title": null, "buttons": [
                    { "command": "tab.new", "label": "A tab" },
                    { "command": "graph.open", "label": null },
                ] },
                { "kind": "recent", "title": null, "count": 6 },
                { "kind": "pinned", "title": "Kept", "count": 2 },
            ],
        })
    );
    assert_eq!(
        started::read("").unwrap(),
        json!({ "header": { "mark": true, "title": null, "words": null }, "sections": [] })
    );
}

#[test]
fn a_start_screen_that_cannot_be_read_says_why_in_a_sentence() {
    let cases = [
        ("[[section]\nkind = 1", "it is not TOML"),
        ("colour = \"red\"", "`colour` is nothing a start screen says"),
        ("header = 3", "`header` is to be a table"),
        ("[header]\nsize = 3", "the header says `size`"),
        ("[header]\nmark = \"yes\"", "the header's `mark` is to be true or false"),
        ("[[section]]\ntitle = \"x\"", "section 1 says no `kind`"),
        (
            "[[section]]\nkind = \"recent\"\n[[section]]\nkind = \"weather\"",
            "section 2 is of the kind `weather`: a section is `buttons`, `recent`, `pinned` or `setup`",
        ),
        ("[[section]]\nkind = \"buttons\"", "section 1 has no `buttons`"),
        (
            "[[section]]\nkind = \"buttons\"\nbuttons = [{ label = \"x\" }]",
            "button 1 of section 1 names no `command`",
        ),
        (
            "[[section]]\nkind = \"buttons\"\nbuttons = [{ command = \"Tab New\" }]",
            "names the command `Tab New`",
        ),
        (
            "[[section]]\nkind = \"buttons\"\nbuttons = [{ command = \"tab.new\", keys = \"t\" }]",
            "says `keys`: a button says `command` and `label`",
        ),
        (
            "[[section]]\nkind = \"recent\"\ncount = 0",
            "section 1's `count` is to be a whole number from 1 to 20",
        ),
        ("[[section]]\nkind = \"setup\"\ncount = 3", "section 1 (setup) says `count`"),
    ];
    for (text, said) in cases {
        let why = started::read(text).unwrap_err();
        assert!(why.contains(said), "{text:?}: {why}");
    }
}
