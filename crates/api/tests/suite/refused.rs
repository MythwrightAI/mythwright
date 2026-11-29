//! What a person's first mistakes are answered with, where the answer is
//! the daemon's: an apply to a project that is not there.

use reqwest::StatusCode;
use serde_json::json;

use crate::Rig;
use crate::held::said;

const HELLO: &str = "\
blueprint: hello
steps:
  say: { do: log, with: { message: hello } }
";

#[tokio::test]
async fn an_apply_to_a_project_that_is_not_there_is_refused_and_starts_nothing() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    let before = rig.read("/api/instances").await["instances"].as_array().unwrap().len();
    // A project's name misspelt: applied all the same, it ran under a
    // name nothing answers to.
    for asked in [
        json!({ "source": HELLO, "project": "shpo", "wait": true }),
        json!({ "behaviour": "std/docs", "project": "shpo" }),
    ] {
        let (status, refused) = rig.post("/api/apply", asked).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
        assert_eq!(
            said(&refused),
            format!(
                "there is no project `shpo`, so nothing was applied; `{} project list` says which there are",
                brand::CLI
            )
        );
    }
    assert_eq!(rig.read("/api/instances").await["instances"].as_array().unwrap().len(), before);
    // The one that is there is applied to, and so is no project at all.
    for asked in [json!({ "source": HELLO, "project": "shop", "wait": true }), json!({ "source": HELLO })] {
        let applied = rig.send("/api/apply", asked).await;
        assert!(applied["instance"].is_string(), "{applied}");
    }
}
