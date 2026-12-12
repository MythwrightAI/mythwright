//! A commit of a project's repository named in what somebody wrote: which
//! words are commits there, asked in a batch, and a commit as its view
//! shows it (its message, who wrote and committed it, its parents, the
//! branches that hold it, where a remote shows it and what it changed),
//! for whoever may read the project.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::{key, said};
use crate::lanes::git;

/// A project whose folder is a repository with three commits on `main`,
/// the second also on `origin/main` as a fetch would have left it; a
/// branch called by hex; and a remote at `example.org`. Its folder and
/// the commits, oldest first.
async fn shop(rig: &Rig) -> (std::path::PathBuf, Vec<String>) {
    let dir = rig.dir.join("shop");
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "--quiet", "-b", "main", "."]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    let mut commits = Vec::new();
    for (file, words, message) in [
        ("README.md", "# Shop\n", "The first"),
        ("cart.rs", "fn cart() {}\n", "Add the cart\n\nIt holds what is **bought**."),
        ("README.md", "# Shop\n\nWhat it sells.\n", "Say what the shop sells"),
    ] {
        std::fs::write(dir.join(file), words).unwrap();
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "--quiet", "-m", message]);
        commits.push(git(&dir, &["rev-parse", "HEAD"]));
    }
    git(&dir, &["remote", "add", "origin", "https://ada:secret@example.org/acme/shop.git"]);
    git(&dir, &["update-ref", "refs/remotes/origin/main", &commits[1]]);
    git(&dir, &["branch", "cafe123", &commits[0]]);
    rig.send("/api/projects", json!({ "name": "Shop", "path": dir, "set_up": false })).await;
    (dir, commits)
}

#[tokio::test]
async fn the_words_that_are_commits_of_a_projects_repository_are_known_in_one_batch_and_no_other_is() {
    let rig = Rig::new().await;
    let (dir, commits) = shop(&rig).await;
    let tree = git(&dir, &["rev-parse", "HEAD^{tree}"]);
    let words = [
        &commits[2][..8],
        commits[0].as_str(),
        &commits[1][..7],
        &commits[1][..7],
        "deadbee",
        "cafe123",
        &tree[..10],
        "--all",
        "HEAD",
        "8F340D9",
    ];
    let answer = rig.send("/api/projects/shop/git/commits/known", json!({ "words": words })).await;
    assert_eq!(
        answer["known"],
        json!({
            commits[2][..8].to_string(): commits[2],
            commits[0].clone(): commits[0],
            commits[1][..7].to_string(): commits[1],
        }),
        "a word that names nothing, a branch, a tree or no id at all is no commit: {answer}"
    );

    // Words of no project's repository are no commit, and nothing fails.
    let plain = rig.dir.join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    rig.send("/api/projects", json!({ "name": "Plain", "path": plain, "set_up": false })).await;
    let none =
        rig.send("/api/projects/plain/git/commits/known", json!({ "words": [&commits[0][..7]] })).await;
    assert_eq!(none["known"], json!({}));

    // For whoever may read the project, and nobody else.
    let narrow = key(&rig, &["board:read"]).await;
    let body = json!({ "words": [&commits[0][..7]] });
    let (status, refused) =
        rig.call(Method::POST, "/api/projects/shop/git/commits/known", Some(&narrow), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, _) = rig.post("/api/projects/nothing/git/commits/known", json!({ "words": [] })).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_commit_is_shown_with_its_message_parents_branches_files_and_where_its_remote_shows_it() {
    let rig = Rig::new().await;
    let (_dir, commits) = shop(&rig).await;

    let cart = rig.read(&format!("/api/projects/shop/git/commits/{}", &commits[1][..8])).await;
    assert_eq!(cart["commit"], commits[1], "{cart}");
    assert_eq!(cart["message"], "Add the cart\n\nIt holds what is **bought**.");
    assert_eq!(
        (&cart["author"]["name"], &cart["author"]["email"]),
        (&json!("Ada"), &json!("ada@example.com"))
    );
    assert_eq!(cart["committer"]["name"], "Ada");
    assert!(cart["author"]["at"].as_i64().unwrap() > 1_600_000_000_000, "in milliseconds: {cart}");
    assert_eq!(cart["parents"], json!([commits[0]]));
    let branches: Vec<&str> =
        cart["branches"].as_array().unwrap().iter().map(|one| one["name"].as_str().unwrap()).collect();
    assert_eq!(branches, ["main", "origin/main"], "the branch at the first commit does not hold the second");
    assert_eq!(
        cart["hosted"],
        json!([{ "remote": "origin", "host": "example.org",
                 "link": format!("https://example.org/acme/shop/commit/{}", commits[1]) }]),
        "no secret written into the remote's address is handed on"
    );
    assert!(!cart.to_string().contains("secret"), "{cart}");
    let files = cart["files"].as_array().unwrap();
    assert_eq!(files.len(), 1, "{cart}");
    assert_eq!((&files[0]["path"], &files[0]["how"]), (&json!("cart.rs"), &json!("added")));
    assert_eq!((&files[0]["added"], &files[0]["removed"]), (&json!(1), &json!(0)));
    assert!(files[0]["patch"].as_str().unwrap().contains("+fn cart() {}"), "{cart}");
    assert_eq!((&cart["more"], &cart["cut"]), (&json!(0), &json!(false)));

    // The newest is on no remote's branch, so no remote shows it; the first has no parent and changed what it made.
    let newest = rig.read(&format!("/api/projects/shop/git/commits/{}", commits[2])).await;
    assert_eq!(newest["hosted"], json!([]), "{newest}");
    assert_eq!(newest["files"][0]["how"], "modified");
    assert_eq!((&newest["files"][0]["added"], &newest["files"][0]["removed"]), (&json!(2), &json!(0)));
    let first = rig.read(&format!("/api/projects/shop/git/commits/{}", commits[0])).await;
    assert_eq!(first["parents"], json!([]));
    assert_eq!(first["files"][0]["path"], "README.md");

    // Nothing that is not a commit's id is shown, and nothing is guessed.
    for asked in ["deadbeef", "cafe123", "HEAD", "--all", &commits[0][..6]] {
        let (status, refused) = rig.get(&format!("/api/projects/shop/git/commits/{asked}")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{asked}: {refused}");
        assert!(said(&refused).contains("has no commit"), "{refused}");
    }

    // For whoever may read the project, and nobody else.
    let narrow = key(&rig, &["board:read"]).await;
    let way = format!("/api/projects/shop/git/commits/{}", commits[1]);
    let (status, refused) = rig.call(Method::GET, &way, Some(&narrow), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let reader = key(&rig, &["projects:read"]).await;
    let (status, read): (StatusCode, Value) = rig.call(Method::GET, &way, Some(&reader), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
}
