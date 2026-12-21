//! A page's layout blocks and their ids as plain text (card 1221), held to the cases the client reads too
//! (`crates/kernel/tests/cases/blockidcases.json`): each block's id, kind, first words and the block it is inside.

use kernel::topics::laid::{self, Laid};
use serde_json::{Value, json};

fn cases() -> Value {
    let path = format!("{}/tests/cases/blockidcases.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn shown(block: &Laid) -> Value {
    let mut said = json!({ "id": block.id, "kind": block.kind, "words": block.words, "in": block.within });
    if block.again {
        said["again"] = json!(true);
    }
    if let Some(wrong) = &block.wrong {
        said["wrong"] = json!(wrong);
    }
    if !block.keys.is_empty() {
        said["keys"] = Value::Array(block.keys.iter().map(|one| one.as_value()).collect());
    }
    said
}

#[test]
fn every_layout_block_is_read_as_the_client_reads_it() {
    for case in cases()["pages"].as_array().unwrap() {
        let read: Vec<Value> = laid::laid(case["body"].as_str().unwrap()).iter().map(shown).collect();
        assert_eq!(Value::Array(read), case["blocks"], "{}", case["says"]);
    }
}

const PAGE: &str = "# A shop\n\n```section\nid: hero\n# Who we are\n```\n\n````columns\n## Fast\n---\n## Cheap\n```button\nid: start\ntext: Start\nto: /pricing\n```\n````\n";

fn ids(text: &str) -> Vec<Option<String>> {
    laid::laid(text).into_iter().map(|block| block.id).collect()
}

#[test]
fn a_blocks_id_stays_as_its_words_change_it_moves_and_blocks_are_put_before_it() {
    let hero = |text: &str| laid::laid(text).into_iter().find(|block| block.id.as_deref() == Some("hero"));
    let reworded = PAGE.replace("# Who we are", "# What we sell");
    assert_eq!(hero(&reworded).unwrap().words, "What we sell");
    let before = PAGE.replace("# A shop\n", "# A shop\n\n```section\nA new band.\n```\n");
    assert_eq!(ids(&before), [None, Some("hero".into()), None, Some("start".into())]);
    let band = "```section\nid: hero\n# Who we are\n```\n";
    let moved = format!("{}\n{band}", PAGE.replace(band, ""));
    assert_eq!(ids(&moved), [None, Some("start".into()), Some("hero".into())]);
    assert_eq!(hero(&moved).unwrap().kind, "section");
}

#[test]
fn an_id_is_taken_out_of_the_text_its_block_is_read_as() {
    assert_eq!(
        laid::named("name: card\nid: price\ntitle: Pro"),
        Ok((Some("price".to_string()), "name: card\ntitle: Pro".to_string()))
    );
    assert_eq!(laid::named("## Fast\nid: words"), Ok((None, "## Fast\nid: words".to_string())));
    assert!(laid::named("id: a b\nWords.").unwrap_err().starts_with("a b is no id"));
    assert!(laid::is_id("hero_2-b") && !laid::is_id(&"a".repeat(41)) && !laid::is_id("-a"));
}
