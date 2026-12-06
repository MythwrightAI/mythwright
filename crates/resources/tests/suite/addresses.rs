//! Every form of address read and said again, and one that is none refused in a sentence.

use kernel::ErrorKind;
use resources::Address;

#[test]
fn every_form_of_address_is_read_and_said_again_as_it_was_written() {
    let cases = [
        ("page:@-topics-80", Address::Page("@-topics-80".into())),
        ("table:shop/notes", Address::Table { group: "shop".into(), name: "notes".into() }),
        (
            "record:shop/notes/shop-notes-3",
            Address::Record { group: "shop".into(), table: "notes".into(), id: "shop-notes-3".into() },
        ),
        ("channel:c-17", Address::Channel("c-17".into())),
        ("repository:shop", Address::Repository("shop".into())),
        ("library:shop/docs", Address::Library { group: "shop".into(), name: "docs".into() }),
        ("agent:shop-worker-1", Address::Agent("shop-worker-1".into())),
        ("process:i-42", Address::Process("i-42".into())),
        ("project:shop", Address::Project("shop".into())),
        ("type:experiment", Address::Type("experiment".into())),
    ];
    for (said, address) in cases {
        assert_eq!(Address::parse(said).unwrap(), address, "{said}");
        assert_eq!(address.to_string(), said);
    }
}

#[test]
fn a_records_id_is_everything_after_its_table_whatever_it_holds() {
    // A document's id holds `:` where its path held `/`, and a `/` written in one stays in it.
    let document = Address::parse("record:shop/docs/shop-docs:guides:hours").unwrap();
    assert_eq!(
        document,
        Address::Record { group: "shop".into(), table: "docs".into(), id: "shop-docs:guides:hours".into() }
    );
    let slashed = Address::parse("record:shop/notes/a/b").unwrap();
    assert_eq!(slashed, Address::Record { group: "shop".into(), table: "notes".into(), id: "a/b".into() });
    assert_eq!(slashed.to_string(), "record:shop/notes/a/b");
}

#[test]
fn an_address_that_is_none_is_refused_in_a_sentence_that_says_what_one_is() {
    for said in [
        "shop",
        "board:shop",
        "table:",
        "table:shop",
        "table:shop/no tes",
        "table:Shop!/notes",
        "record:shop/notes",
        "record:shop/notes/",
        "page:a/b",
        "repository:shop/docs",
        "project:my shop",
    ] {
        let refused = Address::parse(said).unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Invalid, "{said}");
        assert!(
            refused.message.starts_with(&format!("`{said}` is no address: ")),
            "{said}: {}",
            refused.message
        );
        assert!(refused.message.contains("`table:<project>/<name>`"), "{said}: {}", refused.message);
    }
}
