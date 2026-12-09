//! A page's address as people read it (`kernel::topics::address`), held to the client's cases.

use kernel::topics::address::{self, LONGEST};

#[test]
fn a_pages_words_are_its_titles_and_its_number_as_the_client_writes_them() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/pageaddresscases.json");
    let cases: Vec<(String, String, Option<String>)> =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert!(!cases.is_empty());
    for (title, id, words) in cases {
        assert_eq!(address::words(&id, &title), words, "{title}");
    }
}

#[test]
fn a_pages_words_are_cut_where_a_word_ends_and_a_word_longer_than_all_of_them_where_it_has_to_be() {
    let long = "Why the build of the shop takes eleven minutes on a cold cache and two on a warm one";
    assert!(address::slug(long).chars().count() <= LONGEST);
    assert_eq!(address::slug(&"x".repeat(80)), "x".repeat(LONGEST));
    assert_eq!(address::slug("?!"), "");
}

#[test]
fn only_a_pages_id_has_a_number() {
    assert_eq!(address::number_of("@-topics-1248"), Some(1248));
    for id in ["@-topics-", "@-topics-012", "@-topics-1a", "topics-12", "shop-docs", "12"] {
        assert_eq!(address::number_of(id), None, "{id}");
    }
}
