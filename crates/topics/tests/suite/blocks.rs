//! A page's blocks (card 905): what the kernel reads of a table block, held to what a table is.

#[test]
fn a_table_blocks_kinds_are_the_kinds_of_view_a_table_has() {
    // A form among them: a block laid out as one puts the form on the page (card 926, F8).
    assert_eq!(kernel::topics::tabled::LAYOUTS, typed::LAYOUTS);
}

#[test]
fn a_sub_pages_block_taken_out_or_put_back_tells_no_follower() {
    let said = serde_json::json!({ "record": "@-topics-2", "parent": "@-topics-1", "cleared": false });
    assert!(!kernel::topics::tells_followers("topic.unplaced", &said, true));
    assert!(!kernel::topics::tells_followers("topic.unplaced", &said, false));
}
