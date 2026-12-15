//! A project given another id from the terminal (`project rename <project>
//! <name> --id <new-id>`, card 1326): said to be carried as the factory
//! next starts where nothing keeps it running, and after that start every
//! command finds it by its new id and by its old, which `project aliases`
//! lists; refused, in the daemon's sentence, where the id cannot be.

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_projects_id_is_changed_from_the_terminal_and_its_old_id_answers_for_it() {
    let mut rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["board", "add", "shop", "Hello"]).await.ok();

    let refused = rig.run(&["project", "rename", "shop", "--id", "Argo Fab"]).await;
    assert!(refused.code != 0 && refused.err.contains("as `argo-fab`"), "{}", refused.err);
    let asked = rig.run(&["project", "rename", "shop", "Argo Fab", "--id", "argofab"]).await.ok();
    assert!(asked.contains("`shop` is called Argo Fab"), "{asked}");
    assert!(asked.contains("`shop` becomes `argofab` as the factory next starts"), "{asked}");

    rig.restart().await;
    let listed = rig.run(&["project", "list"]).await.ok();
    assert!(
        listed.contains("argofab") && listed.contains("Argo Fab") && !listed.contains("shop "),
        "{listed}"
    );
    for said in ["argofab", "shop"] {
        let board = rig.run(&["board", said]).await.ok();
        assert!(board.contains("shop-1  Hello"), "{said}: {board}");
    }
    let added = rig.run(&["board", "add", "shop", "Second"]).await.ok();
    assert!(added.contains("added argofab-2"), "{added}");
    let channel = rig.run(&["read", "argofab"]).await.ok();
    assert!(channel.contains("This project's id is now `argofab` (it was `shop`)"), "{channel}");
    let aliases = rig.run(&["project", "aliases"]).await.ok();
    assert!(
        aliases.contains("for 30 days") && aliases.contains("shop is argofab now (answers until"),
        "{aliases}"
    );
    let kept = rig.run(&["project", "aliases", "--days", "7"]).await.ok();
    assert!(kept.contains("for 7 days"), "{kept}");
    let help = rig.run(&["help", "project"]).await.ok();
    assert!(help.contains("project rename <project> <name> [--id <new-id> [--move-folder]]"), "{help}");
    assert!(help.contains("project aliases [--days N]"), "{help}");
}
