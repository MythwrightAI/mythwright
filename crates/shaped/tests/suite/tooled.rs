use shaped::tooled::{SHIPPED, read};

#[test]
fn the_tabs_every_channel_comes_with_ship_as_docs_channel_and_board() {
    assert_eq!(read(SHIPPED).unwrap(), ["docs", "channel", "board"]);
}

#[test]
fn every_tab_that_ships_is_one_the_client_draws() {
    let client =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/context.ts")).unwrap();
    for tab in read(SHIPPED).unwrap() {
        let named = if tab == "channel" { "id: MEMBERS".to_string() } else { format!("id: '{tab}'") };
        assert!(client.contains(&named), "{tab} is no tab of the client's");
    }
}

#[test]
fn a_list_of_tabs_is_read_as_it_is_written_and_refused_with_why() {
    assert_eq!(read("tabs = []\n").unwrap(), Vec::<String>::new());
    assert_eq!(
        read("tabs = [\"board\", \"weather\"]\n").unwrap(),
        ["board", "weather"],
        "what a tab can be is the client's"
    );
    let cases = [
        ("tabs = \"docs\"\n", "says no `tabs`"),
        ("", "says no `tabs`"),
        ("tabs = [\"docs\"]\ncolour = \"red\"\n", "`colour` is nothing this file says"),
        ("tabs = [3]\n", "tab 1 is to be a name in quotes"),
        ("tabs = [\"two words\"]\n", "tab 1 is to be one word"),
        ("tabs = [\"docs\", \"docs\"]\n", "names `docs` twice"),
        ("tabs = [", "it is not TOML"),
    ];
    for (text, said) in cases {
        let why = read(text).unwrap_err();
        assert!(why.contains(said), "{text:?}: {why}");
    }
}
