//! What is said of a workspace's tree (`crate::tree`): that it was changed, said in the write that keeps it, and heard
//! by whoever may read projects. It carries no tree: what it names may be kept from some who hear it, who read it again
//! as they may see it. And of the resource types (`crate::types`): one saved or taken away, said in the write that
//! keeps it, and a type's file that does not read, said once; each heard by whoever may read projects.

use behaviour::EventSpec;
use behaviour::ValueType::*;

/// Said in the write that changes a workspace's tree.
pub const ARRANGED: &str = "workspace.arranged";
/// Said in the write that keeps a type.
pub const TYPE_SAVED: &str = "type.saved";
/// Said in the write that takes a type away.
pub const TYPE_REMOVED: &str = "type.removed";
/// Said once of a type's file that does not read, by what it says.
pub const TYPE_REFUSED: &str = "type.refused";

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
        EventSpec::new(TYPE_SAVED, "A resource type was saved: made, or a new version of it kept.")
            .field("name", String, "the type")
            .field("version", Int, "the version kept")
            .field("by", String, "who saved it, as an actor"),
        EventSpec::new(
            TYPE_REMOVED,
            "A resource type was taken away. Its tables stay, owned by it, and are taken up again by Update where a \
             type of the name is saved again.",
        )
        .field("name", String, "the type")
        .field("by", String, "who took it away, as an actor"),
        EventSpec::new(
            TYPE_REFUSED,
            "A type's file in the application project does not read, or is not what the kept type may become: it is \
             left, and the kept type stands. Said once of what the file says.",
        )
        .field("name", String, "the type the file is called after")
        .field("path", String, "the file, from the top of the application project")
        .field("why", String, "what is wrong, beginning with the line it is on"),
    ];
    behaviour::events::heard(
        all,
        &[
            (ARRANGED, "projects:read"),
            (TYPE_SAVED, "projects:read"),
            (TYPE_REMOVED, "projects:read"),
            (TYPE_REFUSED, "projects:read"),
        ],
    )
}
