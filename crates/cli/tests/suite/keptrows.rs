//! `record add | set | remove` of a table whose rows are written by what
//! keeps it: refused in the daemon's sentence, which names what keeps it,
//! and taken with `--override` from somebody who may change its columns,
//! whose doing it then is; a table somebody said is kept is refused the
//! same until it is said to be written by hand again.

use crate::Rig;

/// A table its blueprint keeps, with a row of its own, and one people write.
const KEEPER: &str = "blueprint: keeper
steps:
  runs:
    do: collection.ensure
    with:
      name: runs
      by_hand: false
      fields:
        title: { type: text, required: true }
  notes:
    do: collection.ensure
    with:
      name: notes
      fields:
        title: { type: text, required: true }
  run:
    do: record.add
    with: { collection: runs, fields: { title: first } }
";

#[tokio::test]
async fn a_row_of_a_kept_table_is_refused_from_the_terminal_and_mended_with_override() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("keeper.bp");
    std::fs::write(&file, KEEPER).unwrap();
    let made = rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    assert!(made.contains(" ok in "), "{made}");

    for asked in [
        vec!["record", "add", "shop", "runs", "title=made up"],
        vec!["record", "set", "shop-runs-1", "title=other"],
        vec!["record", "remove", "shop-runs-1"],
    ] {
        let refused = rig.run(&asked).await;
        assert!(
            refused.code != 0
                && refused.err.contains("written by the blueprint `keeper` and nothing else")
                && refused.err.contains("--override"),
            "{asked:?}: {}",
            refused.err
        );
    }
    let shown = rig.run(&["record", "show", "shop-runs-1"]).await.ok();
    assert!(shown.contains("title: first"), "{shown}");

    // Mended by hand, it is the owner's, and said so.
    let mended = rig.run(&["record", "set", "shop-runs-1", "--override", "title=First run"]).await.ok();
    assert_eq!(mended.trim(), "changed shop-runs-1");
    let shown = rig.run(&["record", "show", "shop-runs-1"]).await.ok();
    assert!(shown.contains("title: First run") && shown.contains("last edited: "), "{shown}");
    let added = rig.run(&["record", "add", "shop", "runs", "--override", "title=Missed"]).await.ok();
    assert_eq!(added.trim(), "added shop-runs-2 to runs");
    let gone = rig.run(&["record", "remove", "shop-runs-2", "--override"]).await.ok();
    assert_eq!(gone.trim(), "took shop-runs-2 away");

    // A table people write, said to be kept, is refused the same, and written again once said otherwise.
    rig.run(&["record", "kept", "shop", "notes", "kept"]).await.ok();
    let refused = rig.run(&["record", "add", "shop", "notes", "title=Hello"]).await;
    assert!(refused.code != 0 && refused.err.contains("record kept shop notes by-hand"), "{}", refused.err);
    rig.run(&["record", "kept", "shop", "notes", "by-hand"]).await.ok();
    let added = rig.run(&["record", "add", "shop", "notes", "title=Hello"]).await.ok();
    assert_eq!(added.trim(), "added shop-notes-1 to notes");
}
