//! `type`: a resource type saved from its file, listed, used in a group once its plan is shown, and updated there
//! (card 865, G4); a wrong line of its file refused by its line before anything is sent.

use crate::Rig;

#[tokio::test]
async fn a_type_is_saved_from_its_file_used_in_a_group_and_updated_there_and_a_wrong_line_is_refused_by_it() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Research"]).await.ok();
    let folder = crate::scratch("typecmd");
    let file = folder.join("experiment.toml");
    let first = "name = \"experiment\"\nversion = 1\nsays = \"A thing tried.\"\n\n[fields.title]\ntype = \"text\"\nrequired = true\n\n[fields.result]\ntype = \"text\"\n";
    std::fs::write(&file, first).unwrap();
    let saved = rig.run(&["type", "save", file.to_str().unwrap()]).await.ok();
    assert!(saved.contains("The type `experiment` is kept, at version 1."), "{saved}");
    let listed = rig.run(&["type", "list"]).await.ok();
    assert!(listed.contains("experiment  v1  A thing tried."), "{listed}");
    let used = rig.run(&["type", "use", "research", "experiment", "--yes"]).await;
    assert!(used.err.contains("`research` is given the table `experiment`"), "{}", used.err);
    assert!(
        used.out.contains("`experiment` is the type of `research`'s table `experiment`."),
        "{}",
        used.out
    );

    let second =
        first.replace("version = 1", "version = 2").replace("[fields.result]\ntype = \"text\"\n", "");
    std::fs::write(&file, &second).unwrap();
    rig.run(&["type", "save", file.to_str().unwrap()]).await.ok();
    let updated = rig.run(&["type", "update", "research", "experiment", "--yes"]).await;
    assert!(
        updated.err.contains("goes from version 1 of its type to 2.\nFields added: none. Hidden: result."),
        "{}",
        updated.err
    );

    std::fs::write(&file, second.replace("type = \"text\"", "type = \"texts\"")).unwrap();
    let wrong = rig.run(&["type", "save", file.to_str().unwrap()]).await;
    assert!(wrong.code != 0 && wrong.err.contains("line 5: the field `title` is a `texts`"), "{}", wrong.err);
}
