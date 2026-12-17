//! Words of an article a page links to commented on from a terminal (card 1272): `record comment <page> --on <quote>
//! --article <url>` says it on the page, on the part that names the article, and only of an article the page links to.

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn words_of_an_article_a_page_links_to_are_commented_on_from_a_terminal() {
    let rig = Rig::signed_in().await;
    let queues = "https://example.com/queues";
    let body = format!("Reading: [queues]({queues}).");
    let made = rig.run(&["page", "make", "Reading", "--body", &body, "--json"]).await.ok();
    let made: serde_json::Value = serde_json::from_str(&made).unwrap();
    let page = made["id"].as_str().expect("the page's id").to_string();
    let on =
        ["record", "comment", &page, "--on", "the tail", "--article", queues, "@nobody", "is", "this", "so?"];
    assert_eq!(rig.run(&on).await.ok().trim(), format!("said on {page}"));
    let told = rig.run(&["board", "history", &page, "--json"]).await.ok();
    let lines: serde_json::Value = serde_json::from_str(&told).unwrap();
    let line =
        lines["history"].as_array().unwrap().iter().rfind(|line| line["data"]["anchor"].is_object()).cloned();
    let line = line.expect("the comment in the page's history");
    let part = kernel::onarticle::part_of(queues);
    assert_eq!(line["data"]["anchor"], serde_json::json!({ "quote": "the tail", "part": part }), "{line}");

    // Of an article the page does not link to, refused in a sentence; and `--article` says whose words `--on` are.
    let elsewhere =
        ["record", "comment", &page, "--on", "the tail", "--article", "https://example.com/x", "so?"];
    let refused = rig.run(&elsewhere).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("names no article"), "{}", refused.err);
    let refused = rig.run(&["record", "comment", &page, "--article", queues, "so?"]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("`--article` says whose words `--on` quotes"), "{}", refused.err);
}
