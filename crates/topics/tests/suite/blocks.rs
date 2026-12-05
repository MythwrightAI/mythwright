//! A page's blocks (card 905): what the kernel reads of a table block, held to what a table is.

#[test]
fn a_table_blocks_kinds_are_the_kinds_of_view_a_table_has() {
    // But a form: a form is a view (card 926), and putting one on a page is its own later step (forms F4 to F7), which
    // adds it here.
    let views: Vec<&str> = typed::LAYOUTS.iter().copied().filter(|kind| *kind != "form").collect();
    assert_eq!(kernel::topics::tabled::LAYOUTS, views.as_slice());
}

#[test]
fn a_sub_pages_block_taken_out_or_put_back_tells_no_follower() {
    let said = serde_json::json!({ "record": "@-topics-2", "parent": "@-topics-1", "cleared": false });
    assert!(!kernel::topics::tells_followers("topic.unplaced", &said, true));
    assert!(!kernel::topics::tells_followers("topic.unplaced", &said, false));
}
