//! What is said of a workspace's tree (`crate::tree`): that it was changed, said in the write that keeps it, and heard
//! by whoever may read projects. It carries no tree: what it names may be kept from some who hear it, who read it again
//! as they may see it.

use behaviour::EventSpec;
use behaviour::ValueType::*;

/// Said in the write that changes a workspace's tree.
pub const ARRANGED: &str = "workspace.arranged";

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            ARRANGED,
            "How a workspace's resource groups, pages, channels, folders and links are arranged in the side panel \
             was changed: a folder made or renamed, something moved, a link put in or taken out.",
        )
        .field("workspace", String, "the workspace")
        .field("nth", Int, "how many times its tree has been written, this time among them")
        .field("by", String, "who changed it, as an actor"),
    ];
    behaviour::events::heard(all, &[(ARRANGED, "projects:read")])
}
