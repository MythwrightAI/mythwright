//! The command line's help over HTTP (card 1357): what `help --json`
//! prints, and each topic as `help <name>` prints it, served beside the
//! guides to anybody signed in, from the one place both are made
//! (`manual::commands`), so a client that offers what the program does
//! need not run it.

use reqwest::{Method, StatusCode};

use crate::Rig;
use crate::held::key;

#[tokio::test]
async fn the_help_is_served_as_help_json_prints_it_to_anybody_signed_in_and_to_nobody_else() {
    let rig = Rig::new().await;
    let served = rig.read("/api/about/help").await;
    assert_eq!(served, manual::commands::described(), "the route and `help --json` are one value");
    assert_eq!(served["program"], brand::CLI);
    // Every command says what it is for in a line, and what it is written as; every topic its line.
    for command in served["commands"].as_array().unwrap() {
        let name = command["name"].as_str().unwrap();
        if ["credential", "tier"].contains(&name) {
            continue;
        }
        let line = command["line"].as_str().unwrap();
        assert!(!line.is_empty() && !line.contains('\n'), "`{name}` has no line: {command}");
        assert!(!command["forms"].as_array().unwrap().is_empty(), "{command}");
    }
    for topic in served["topics"].as_array().unwrap() {
        let line = topic["line"].as_str().unwrap();
        assert!(!line.is_empty() && !line.contains('\n') && !line.starts_with('#'), "{topic}");
    }
    // Who may read the guides may read the help: anybody signed in, whatever little they hold.
    let narrow = key(&rig, &["channels:read"]).await;
    let (status, theirs) = rig.call(Method::GET, "/api/about/help", Some(&narrow), None).await;
    assert_eq!(status, StatusCode::OK, "{theirs}");
    assert_eq!(theirs, served);
    let (status, topic) = rig.call(Method::GET, "/api/about/help/board", Some(&narrow), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "a command with no topic is none: {topic}");
    let (status, topic) = rig.call(Method::GET, "/api/about/help/columns", Some(&narrow), None).await;
    assert_eq!(status, StatusCode::OK, "{topic}");
    // Nobody who is not signed in is told anything.
    for path in ["/api/about/help", "/api/about/help/columns"] {
        let (status, refused) = rig.call(Method::GET, path, None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{path}: {refused}");
    }
}

#[tokio::test]
async fn every_topic_the_help_answers_the_route_answers_by_each_of_its_names_with_the_same_text() {
    let rig = Rig::new().await;
    for names in manual::commands::TOPICS {
        for name in names.iter() {
            // A word asks for one topic: `threads` was once a word of two, and only the first answered it.
            let topics = manual::commands::TOPICS.iter().filter(|other| other.contains(name)).count();
            assert_eq!(topics, 1, "`help {name}` is a word of {topics} topics");
            let said = rig.read(&format!("/api/about/help/{name}")).await;
            let printed = manual::topic(name).unwrap_or_else(|| panic!("`help {name}` says nothing"));
            assert_eq!(said["text"], printed, "`help {name}`");
            assert_eq!(
                (&said["name"], &said["asked"]),
                (&serde_json::json!(names[0]), &serde_json::json!(name))
            );
            assert_eq!(said["also"], serde_json::json!(&names[1..]), "{name}");
            assert_eq!(said, manual::commands::topic_said(name).unwrap(), "`help {name} --json`");
        }
    }
    // The program's name is written as the command line writes it.
    let api = rig.read("/api/about/help/api").await;
    let text = api["text"].as_str().unwrap();
    assert!(text.starts_with(&format!("{} api <METHOD> <path>", brand::CLI)), "{text}");
    // A topic there is not is not found, and says where the topics are.
    let (status, refused) = rig.get("/api/about/help/nothing").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert!(refused.to_string().contains("GET /api/about/help"), "{refused}");
}
