//! `record list --follow` (card 947, L1): a table's rows printed, then each row as it changes as the view shows it,
//! from the live table, with the real program.

use crate::Rig;
use crate::followed::Following;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_tables_rows_followed_are_printed_then_each_as_it_changes() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop", "--bare"]).await.ok();
    let text = "blueprint: notes\nsteps:\n  table:\n    do: collection.ensure\n    with:\n      project: shop\n      name: notes\n      fields:\n        title: { type: text }\n";
    let file = rig.dir.join("notes.bp");
    std::fs::write(&file, text).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    rig.run(&["record", "add", "shop", "notes", "title=First"]).await.ok();
    let mut follow = Following::start(&rig.dir, &rig.url, &["record", "list", "shop", "notes", "--follow"]);
    let first = follow.next().await;
    assert!(first.starts_with("+ shop-notes-1") && first.contains("title First"), "{first}");
    rig.run(&["record", "add", "shop", "notes", "title=Second"]).await.ok();
    let id = "shop-notes-2";
    let second = follow.next().await;
    assert!(second.starts_with(&format!("+ {id}")) && second.contains("title Second"), "{second}");
    rig.run(&["record", "remove", id]).await.ok();
    assert_eq!(follow.next().await, format!("- {id}"));
}
