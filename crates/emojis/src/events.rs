//! What is said of the factory's own emoji, each in the write that changes
//! its row (`crate::Emojis`), and heard by whoever may see them
//! (`emoji:read`): a picture's bytes are never said, only what it is.

use behaviour::EventSpec;
use behaviour::ValueType::*;

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "emoji.added",
            "Somebody added an emoji of the factory's own, offered beside the built-in ones from now on and drawn \
             wherever its name is written between colons.",
        )
        .field("name", String, "what it is called, without its colons")
        .field("kind", String, "what its picture is: `image/png`, `image/gif`, `image/webp` or `image/svg+xml`")
        .field("bytes", Int, "how big its picture is")
        .field("by", String, "who added it, as an actor")
        .field("by_name", String, "who added it, by name"),
        EventSpec::new(
            "emoji.removed",
            "An emoji of the factory's own was removed, into the Trash where it keeps what is deleted: where its \
             name is written it is read as the name from now on.",
        )
        .field("name", String, "what it is called, without its colons")
        .field("by", String, "who removed it, as an actor")
        .field("by_name", String, "who removed it, by name")
        .field("added_by", String, "who had added it, as an actor")
        .maybe("trash", String, "what it is in the Trash, by its id; none where it went at once"),
        EventSpec::new(
            "emoji.restored",
            "An emoji of the factory's own was given back from the Trash, its picture as it was, and is drawn \
             wherever its name is written again.",
        )
        .field("name", String, "what it is called, without its colons")
        .field("by", String, "who gave it back, as an actor")
        .field("by_name", String, "who gave it back, by name")
        .field("added_by", String, "who had added it, as an actor")
        .field("trash", String, "what it was in the Trash, by its id"),
    ];
    behaviour::events::heard(all, &[("emoji", crate::READ)])
}
