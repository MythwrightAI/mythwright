//! What an agent asked on a page is told of asking for a visual of it, of
//! which section, and what is said under the reply once the visual came
//! out (`topics::asked`).

use kernel::topics::visual::Visual;
use serde_json::{Value, json};
use topics::asked::{came_out_line, section_asked, visualise_told};
use topics::context::{About, May, Said, prompt};

const BODY: &str = "# Scaling out\n\nWhy one is not enough.\n\n## Load\n\nRequests queue when load rises.\n";

/// The page as `Topics::read` hands it, with these replies, each its number and the words it was said on.
fn read(replies: &[(u64, Value)]) -> Value {
    let all: Vec<Value> = replies.iter().map(|(seq, on)| json!({ "seq": seq, "on": on })).collect();
    json!({ "replies": all })
}

#[test]
fn the_section_asked_on_is_the_innermost_heading_the_words_stand_under_or_over_them_or_their_threads() {
    let under = json!({ "quote": "Requests queue", "under": ["Scaling out", "Load"] });
    assert_eq!(section_asked(BODY, &read(&[]), &[], Some(&under)), "Load");
    // Said with no headings, the heading over the words on the page.
    let bare = json!({ "quote": "Requests queue" });
    assert_eq!(section_asked(BODY, &read(&[]), &[], Some(&bare)), "Load");
    // A reply in a thread says no words: those its thread began on.
    let thread = read(&[(4, json!({ "quote": "one is not enough" })), (5, Value::Null)]);
    assert_eq!(section_asked(BODY, &thread, &[4, 5], None), "Scaling out");
    // On the page as a whole, or on words it does not say, none.
    assert_eq!(section_asked(BODY, &read(&[(4, Value::Null)]), &[4], None), "");
    assert_eq!(section_asked(BODY, &read(&[]), &[], Some(&json!({ "quote": "nowhere" }))), "");
}

#[test]
fn an_agent_is_told_the_command_of_the_section_or_to_name_one_in_the_words_that_ship() {
    let told = |words: &blocks::told::Prompt, with: &[(&str, &str)]| words.told(None, None, with);
    let cli = brand::CLI;
    let on = visualise_told("@-topics-3", ("Scaling out", "Load"), true, told);
    for said in [
        "The reply is on the section \"Load\", so ask for it so:".to_string(),
        format!(
            "    {cli} page visualise @-topics-3 --heading \"Load\" --simulation --changes \"<what they asked to see>\""
        ),
        "(\"show me what happens as load rises\")".to_string(),
        "it appears in the page \"Scaling out\" beside that".to_string(),
    ] {
        assert!(on.contains(&said), "{said}\nnot in:\n{on}");
    }
    assert!(on.contains("an agent of the page's project makes it"), "{on}");
    let whole = visualise_told("@-topics-3", ("Scaling out", ""), true, told);
    assert!(whole.contains("The reply is on the page as a whole"), "{whole}");
    assert!(whole.contains("--heading \"<the section's heading>\""), "{whole}");
    // On a page of no project, an agent of the factory makes it, asked by the same command (card 870, A2).
    let factory = visualise_told("@-topics-3", ("Scaling out", "Load"), false, told);
    assert!(factory.contains("an agent of the factory makes it"), "{factory}");
    assert!(factory.contains("--heading \"Load\" --simulation"), "{factory}");

    // Told last before the reply that is for it, and nothing where it is not.
    let about =
        About { id: "@-topics-3".into(), title: "Scaling out".into(), asks: on.clone(), ..About::default() };
    let all = May { read: true, write: true };
    let given = prompt(&about, &[], &Said { who: "ada".into(), body: "@helper show me".into() }, all);
    assert!(
        given.ends_with(&format!("{on}\n\nThe newest reply, from ada, is for you:\n@helper show me")),
        "{given}"
    );
    let none = prompt(
        &About { asks: String::new(), ..about },
        &[],
        &Said { who: "ada".into(), body: "".into() },
        all,
    );
    assert!(!none.contains("page visualise"), "{none}");
}

#[test]
fn what_is_said_under_the_reply_names_what_was_made_of_what_and_links_to_its_page_or_says_why_not() {
    let one = |kind: &str, heading: &str, passage: &str, status: &str, why: &str| Visual {
        kind: kind.into(),
        heading: heading.into(),
        passage: passage.into(),
        status: status.into(),
        why: why.into(),
        ..Visual::default()
    };
    let link = "[Scaling out](topic:@-topics-3)";
    assert_eq!(
        came_out_line(&one("simulation", "Load", "", "made", ""), "@-topics-3", "Scaling out"),
        format!(
            "The simulation of \"Load\" asked for here is ready in {link}, beside that section and in the Visual tab \
             of the page's drawer."
        )
    );
    assert_eq!(
        came_out_line(&one("passage", "", "Requests queue.", "made", ""), "@-topics-3", "Scaling [out]"),
        format!(
            "The picture of \"Requests queue.\" asked for here is ready in {link}, beside those words and in the \
             Visual tab of the page's drawer."
        )
    );
    assert_eq!(
        came_out_line(&one("simulation", "Load", "", "failed", "No tutor."), "@-topics-3", "Scaling out"),
        "The simulation of \"Load\" asked for here could not be made: No tutor."
    );
    // A library's document is linked by its id, escaped where it holds what a link may not (card 1352).
    let made = one("simulation", "Load", "", "made", "");
    assert!(
        came_out_line(&made, "shop-docs:guides:install", "Installing it")
            .contains("[Installing it](topic:shop-docs:guides:install)")
    );
    assert!(
        came_out_line(&made, "shop-docs:My notes", "My notes")
            .contains("[My notes](topic:shop-docs:My%20notes)")
    );
}
