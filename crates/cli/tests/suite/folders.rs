//! `folders`: the folders of this machine whose files a table opens, said,
//! listed and taken off from the terminal (`hosting::machine`); saying one
//! is asked again elevated for that command, as anything that hands power
//! on is.

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn folders_says_lists_and_takes_off_a_folder_whose_files_are_read() {
    let rig = Rig::signed_in().await;
    let runs = rig.dir.join("runs");
    std::fs::create_dir_all(&runs).unwrap();
    let runs = kernel::whole::whole(&runs).unwrap().to_string_lossy().to_string();

    let none = rig.run(&["folders"]).await.ok();
    assert!(none.contains("no folder's files are read; `"), "{none}");
    assert!(none.contains(" folders add <folder>` adds one"), "{none}");

    let added = rig.run(&["folders", "add", &runs, "--reader", "records:read"]).await;
    assert_eq!(added.code, 0, "{}\n{}", added.out, added.err);
    assert!(added.out.contains(&format!("{runs}  read by records:read")), "{}", added.out);
    assert!(added.err.contains("elevated for this command"), "{}", added.err);
    let listed = rig.run(&["folders", "list", "--json"]).await.ok();
    let listed: serde_json::Value = serde_json::from_str(&listed).unwrap();
    assert_eq!(listed["folders"][0]["reader"], "records:read");

    // A path that is not whole is said so, and nothing is kept.
    let refused = rig.run(&["folders", "add", "runs"]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("is not a whole path"), "{}", refused.err);

    let removed = rig.run(&["folders", "remove", &runs]).await.ok();
    assert!(removed.contains("no folder's files are read"), "{removed}");
}
