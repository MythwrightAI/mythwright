//! `table columns add|remove` and `table column --icon`: a column added as Add a property adds one, taken away
//! with what its rows held, and the icon its head is drawn with chosen and declared again, each as the daemon says
//! it, and the daemon's own sentence where it refuses.

use crate::Rig;

const NOTES: &str = "blueprint: notes
steps:
  notes:
    do: collection.ensure
    with: { name: notes, fields: { title: { type: text, required: true } } }
";

#[tokio::test]
async fn a_column_is_added_given_an_icon_and_taken_away_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("notes.bp");
    std::fs::write(&file, NOTES).unwrap();
    assert!(rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok().contains(" ok in "));

    // Added, holding a choice; said with the name it is known by.
    let added = rig
        .run(&["table", "columns", "add", "shop", "notes", "Mood", "--kind", "choice", "--of", "calm,busy"])
        .await
        .ok();
    assert!(added.contains("added to notes of shop: mood: choice of calm, busy"), "{added}");
    let copied =
        rig.run(&["table", "columns", "add", "shop", "notes", "Feeling", "--like", "mood"]).await.ok();
    assert!(copied.contains("feeling: choice of calm, busy"), "{copied}");
    // Its icon chosen, said with it, and as declared again.
    let iconed = rig.run(&["table", "column", "shop", "notes", "mood", "--icon", "calendar-days"]).await.ok();
    assert!(iconed.contains("icon: calendar-days"), "{iconed}");
    let declared = rig.run(&["table", "column", "shop", "notes", "mood", "--icon", "declared"]).await.ok();
    assert!(declared.contains("mood: choice") && !declared.contains("icon:"), "{declared}");
    // One thing at a time: the icon with another flag is refused before anything is sent.
    let two = rig.run(&["table", "column", "shop", "notes", "mood", "--icon", "star", "--label", "M"]).await;
    assert!(two.code != 0, "{}", two.out);

    // Taken away; one the table declares is its declaration's, in the daemon's sentence.
    let gone = rig.run(&["table", "columns", "remove", "shop", "notes", "feeling"]).await.ok();
    assert!(gone.contains("feeling is taken away from notes of shop"), "{gone}");
    let said = rig.run(&["table", "column", "shop", "notes", "feeling"]).await;
    assert!(said.code != 0 && said.err.contains("no column called feeling"), "{}", said.err);
    let declared = rig.run(&["table", "columns", "remove", "shop", "notes", "title"]).await;
    assert!(declared.code != 0 && !declared.err.is_empty(), "{}", declared.out);
    let wrong = rig.run(&["table", "columns", "rename", "shop", "notes"]).await;
    assert!(wrong.code != 0 && wrong.err.contains("adds a column or removes one"), "{}", wrong.err);
}
