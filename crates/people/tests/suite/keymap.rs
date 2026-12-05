//! The keys somebody bound to the client's commands themselves, kept with
//! their account (`people::keymap`): what a keymap is held to, case for
//! case with the table the client reads, whose it is, and who is told.

use journal::EventQuery;
use kernel::principal::MEMBER_SCOPES;
use kernel::{ErrorKind, Principal, PrincipalKind};
use people::keymap::{CONTEXTS, checked, keys};
use serde_json::{Value, json};

use crate::Rig;

/// The table the client reads too: the contexts, and keymaps with the
/// sentence each comes to, or nothing and what is kept of it.
fn table() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/keymapcases.json");
    let kept = std::fs::read_to_string(path).expect("the table of keymaps is in the client's sources");
    serde_json::from_str(&kept).expect("the table is its contexts and a list of cases")
}

fn person(id: &str, scopes: &[&str]) -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: id.into(),
        name: id.into(),
        scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    }
}

#[test]
fn a_keymap_is_kept_written_one_way_or_refused_in_its_sentence_case_for_case() {
    let table = table();
    assert_eq!(table["contexts"], json!(CONTEXTS), "the client binds keys in the contexts kept here");
    let cases = table["cases"].as_array().unwrap();
    assert!(cases.len() > 20, "the table is there");
    for case in cases {
        match checked(&case[0]) {
            Ok(kept) => {
                assert!(case[1].is_null(), "{} was kept, and was to be refused: {}", case[0], case[1]);
                assert_eq!(json!(kept), case[2], "{} is kept written one way", case[0]);
            }
            Err(said) => assert_eq!(Some(said.as_str()), case[1].as_str(), "{}", case[0]),
        }
    }
}

#[test]
fn keys_are_written_in_small_letters_with_their_modifiers_in_one_order() {
    assert_eq!(keys("Shift+Ctrl+P").unwrap(), "ctrl+shift+p");
    assert_eq!(keys("meta+alt+mod+K").unwrap(), "mod+alt+meta+k");
    assert_eq!(keys(" g   g ").unwrap(), "g g");
    assert_eq!(keys("ctrl+/").unwrap(), "ctrl+/");
    assert_eq!(keys("F12").unwrap(), "f12");
    assert!(
        keys("f0").is_err() && keys("f01").is_err(),
        "the function keys are f1 to f24, as they are written"
    );
    assert!(keys("ctrl++").is_err(), "a plus is written `plus`");
}

#[tokio::test]
async fn a_keymap_is_its_owners_said_to_them_alone_and_kept_whole() {
    let rig = Rig::new().await;
    let keymaps = &rig.keymaps;
    let ada = person("ada", &["*"]);
    let grace = person("grace", MEMBER_SCOPES);
    let none = keymaps.of(&ada).await.unwrap();
    assert_eq!((none.keymap, none.nth), (None, 0), "nothing kept until something is");

    let palette = json!([{ "context": "anywhere", "bindings": { "Ctrl+Alt+P": "palette.show" } }]);
    let kept = keymaps.keep(&grace, &palette).await.unwrap();
    assert_eq!(kept.nth, 1);
    assert_eq!(
        json!(kept.keymap),
        json!([{ "context": "anywhere", "bindings": { "ctrl+alt+p": "palette.show" } }])
    );
    let again = json!([{ "bindings": { "alt+ctrl+p": "palette.show" } }]);
    assert_eq!(
        keymaps.keep(&grace, &again).await.unwrap().nth,
        1,
        "the same keys written another way are no write"
    );
    assert_eq!(keymaps.of(&ada).await.unwrap().keymap, None, "somebody else's is nobody else's");
    let unbound = keymaps
        .keep(&grace, &json!([{ "context": "selection", "bindings": { "ctrl+b": null } }]))
        .await
        .unwrap();
    assert_eq!(
        (unbound.nth, json!(unbound.keymap)),
        (2, json!([{ "context": "selection", "bindings": { "ctrl+b": null } }])),
        "kept whole: what is not said any more is not kept"
    );

    let said =
        rig.journal.read(EventQuery { topics: "keymap.*".into(), ..Default::default() }).await.unwrap();
    assert_eq!(said.len(), 2, "each change said once, and nothing that came to what was kept");
    assert_eq!(
        said[0].data["keymap"],
        json!([{ "context": "anywhere", "bindings": { "ctrl+alt+p": "palette.show" } }])
    );
    let told = |who: &Principal| said.iter().filter(|event| rig.journal.may_tell(who, event)).count();
    assert_eq!((told(&grace), told(&ada)), (2, 0));
}

#[tokio::test]
async fn reading_and_changing_a_keymap_take_what_themes_take_and_an_agent_keeps_none() {
    let rig = Rig::new().await;
    let keymaps = &rig.keymaps;
    assert_eq!(keymaps.of(&person("grace", &["clock:read"])).await.unwrap_err().kind, ErrorKind::Denied);
    let reads = person("grace", &["themes:read"]);
    assert!(keymaps.of(&reads).await.is_ok());
    assert_eq!(keymaps.keep(&reads, &json!([])).await.unwrap_err().kind, ErrorKind::Denied);
    let writes = person("grace", &["themes:write"]);
    assert!(keymaps.keep(&writes, &json!([])).await.is_ok());
    let refused =
        keymaps.keep(&writes, &json!([{ "context": "nowhere", "bindings": {} }])).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Invalid);
    assert!(refused.message.contains("is no context keys are bound in"), "{refused:?}");
    let agent = Principal { kind: PrincipalKind::Agent, ..person("worker", &["*"]) };
    assert!(keymaps.of(&agent).await.unwrap_err().message.contains("an agent or a device has none"));
}

#[tokio::test]
async fn vim_mode_is_off_until_turned_on_and_kept_beside_the_keymap_whichever_is_changed() {
    let rig = Rig::new().await;
    let keymaps = &rig.keymaps;
    let grace = person("grace", MEMBER_SCOPES);
    assert!(!keymaps.of(&grace).await.unwrap().vim, "off where nothing was said");
    assert_eq!(keymaps.vim(&grace, false).await.unwrap().nth, 0, "turning off what is off is no write");
    let on = keymaps.vim(&grace, true).await.unwrap();
    assert_eq!((on.vim, on.keymap, on.nth), (true, None, 1), "on, with no keymap kept for it");
    let bound = json!([{ "context": "vim_visual", "bindings": { "x": "my-pack.visualise" } }]);
    let kept = keymaps.keep(&grace, &bound).await.unwrap();
    assert!(kept.vim, "keeping a keymap leaves Vim mode as it was");
    let off = keymaps.vim(&grace, false).await.unwrap();
    assert_eq!((off.vim, json!(off.keymap)), (false, bound), "turning it off leaves the keymap as it was");
    let said =
        rig.journal.read(EventQuery { topics: "keymap.*".into(), ..Default::default() }).await.unwrap();
    assert_eq!(
        said.iter().map(|event| event.data["vim"].clone()).collect::<Vec<_>>(),
        [json!(true), json!(true), json!(false)]
    );
    assert_eq!(
        keymaps.vim(&person("grace", &["themes:read"]), true).await.unwrap_err().kind,
        ErrorKind::Denied
    );
}
