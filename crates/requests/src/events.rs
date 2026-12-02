//! What is said of a saved request beyond what is said of any record:
//! that it was sent and answered, in the write that lists the answer on
//! it, and what a collection of them came to once each was sent. The
//! answer itself is a row of `responses`, said as any row is made
//! (`record.created`). Heard by whoever may read records.

use behaviour::EventSpec;
use behaviour::ValueType::*;

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "request.answered",
            "A saved request was sent and answered: what came back is a row of the project's `responses`, \
             listed first among the request's answers. What was sent and what came back are in that row, each \
             secret written as its name.",
        )
        .field("record", String, "the saved request, by its id")
        .field("project", String, "the project it is of")
        .field("collection", String, "its table, `requests`")
        .field("response", String, "the row its answer is kept as, by its id")
        .maybe("status", Number, "the status it was answered with")
        .field("by", String, "who sent it, as an actor")
        .maybe("passed", Bool, "whether every check it says held of the answer; nothing, where it says none"),
        EventSpec::new(
            crate::collected::RAN,
            "A collection of saved requests was run, every one kept in a folder sent in turn and each answer              kept with what came of its checks: how many passed, how many failed, and how long it all took.",
        )
        .field("project", String, "the project they are of")
        .field("folder", String, "the folder run, with the folders in it; nothing, for every saved request")
        .field("passed", Int, "how many were answered as their checks say, or answered well where they say none")
        .field("failed", Int, "how many were not, or could not be sent")
        .field("ms", Int, "how long it took, every one of them, in milliseconds")
        .field("by", String, "who ran it, as an actor"),
    ];
    behaviour::events::heard(all, &[("request", "records:read"), ("requests", "records:read")])
}
