//! The behaviours packages bring: found by the name the package gives each
//! while it is installed, each version kept as it is installed, so that
//! what was started on one goes on with it after the package changes or is
//! taken away; and refused where a text does not load, calls itself by
//! another name, or says a version kept with another text.

use std::sync::{Arc, Mutex};

use behaviour::Behaviours;
use journal::{EventQuery, Journal};
use kernel::{ManualClock, Principal};
use modules::brought::Texts;
use modules::{Brought, Loader};

/// A package's behaviour at a version, which ends saying which.
fn text(version: &str) -> String {
    format!(
        "var meta = {{ name: \"reach/open\", version: \"{version}\", ends: [\"done\"] }};\nfunction next() {{ return \
         {{ end: \"done\", said: {{ version: \"{version}\" }} }}; }}\n"
    )
}

/// What the packages installed bring, which a test changes as a package is.
fn installed() -> (Arc<Mutex<Option<String>>>, Texts) {
    let now = Arc::new(Mutex::new(None::<String>));
    let read = now.clone();
    let texts: Texts =
        Arc::new(move |name: &str| (name == "reach/open").then(|| read.lock().unwrap().clone()).flatten());
    (now, texts)
}

#[tokio::test]
async fn a_version_a_package_brought_is_found_by_its_version_after_the_package_brings_another_or_is_gone() {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let (now, texts) = installed();
    let brought = Brought::open(journal.clone(), Arc::new(Loader::new()), texts.clone()).await.unwrap();
    let who = Principal::system();
    *now.lock().unwrap() = Some(text("2"));
    brought.keep(&[("reach/open".into(), text("2"))], &Default::default(), Some(&who)).await.unwrap();
    assert_eq!(
        brought.find("reach/open", None).unwrap().meta().version,
        "2",
        "the name finds what it brings now"
    );

    *now.lock().unwrap() = Some(text("3"));
    brought.keep(&[("reach/open".into(), text("3"))], &Default::default(), Some(&who)).await.unwrap();
    assert_eq!(brought.find("reach/open", None).unwrap().meta().version, "3");
    assert_eq!(
        brought.find("reach/open", Some("2")).unwrap().meta().version,
        "2",
        "an earlier version is kept"
    );

    // Taken away, and opened again on the same journal, as after a restart.
    *now.lock().unwrap() = None;
    let again = Brought::open(journal.clone(), Arc::new(Loader::new()), texts).await.unwrap();
    let gone = again.find("reach/open", None).err().unwrap();
    assert!(gone.contains("there is no behaviour called `reach/open`"), "{gone}");
    assert_eq!(again.find("reach/open", Some("3")).unwrap().meta().version, "3", "what runs on it goes on");

    let query = EventQuery { topics: "behaviour.loaded".into(), ..Default::default() };
    let said: Vec<_> =
        journal.read(query).await.unwrap().into_iter().map(|event| event.data["version"].clone()).collect();
    assert_eq!(said, ["2", "3"], "each version is said once, as it is kept");
}

#[tokio::test]
async fn a_package_whose_behaviour_cannot_be_kept_is_refused_with_a_sentence() {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let (_, texts) = installed();
    let brought = Brought::open(journal, Arc::new(Loader::new()), texts).await.unwrap();
    let who = Principal::system();
    brought.keep(&[("reach/open".into(), text("2"))], &Default::default(), Some(&who)).await.unwrap();

    let other = text("2").replace("said: {", "said: { other: true,");
    let refused = brought
        .keep(&[("reach/open".into(), other)], &Default::default(), Some(&who))
        .await
        .unwrap_err()
        .to_string();
    assert!(refused.contains("`reach/open` was brought at version 2 with another text"), "{refused}");
    let named = brought
        .keep(&[("reach/shut".into(), text("4"))], &Default::default(), Some(&who))
        .await
        .unwrap_err()
        .to_string();
    assert!(named.contains("the package's behaviour `reach/shut` calls itself `reach/open`"), "{named}");
    let broken = brought
        .keep(&[("reach/open".into(), "var meta = ".into())], &Default::default(), Some(&who))
        .await
        .unwrap_err();
    assert!(broken.to_string().contains("the package's behaviour `reach/open` does not load"), "{broken}");
}
