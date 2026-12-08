//! What is said of what the factory fetches of the web for pages (`crate::fetched`): that it fetches at all, turned
//! in Settings (`iconed`), and each site's icon, bookmarked page, its picture and article kept or not had, once.
//! They came out of `api` with the routes that say them, and `api` hands them out with its own.

use behaviour::events::ANYONE;
use behaviour::{EventSpec, ValueType::*};

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "system.icons",
            "Whether the factory fetches the small icons of the sites pages link to, and what a page a bookmark \
             links to says of itself, was turned on or off, in Settings: on, it asks once, as a link is first \
             written into a page.",
        )
        .field("on", Bool, "whether it fetches them now")
        .field("by", String, "who turned it, as an actor")
        .field("by_name", String, "who turned it, by name"),
        EventSpec::new("site.icon.kept", "A site's small icon was fetched, once, and kept for the links to it.")
            .field("site", String, "the site, as its host and the port it says"),
        EventSpec::new(
            "site.icon.missing",
            "A site linked to was asked for its small icon, once, and gave none: its links keep a plain mark.",
        )
        .field("site", String, "the site, as its host and the port it says"),
        EventSpec::new(
            "bookmark.kept",
            "A page a bookmark links to was fetched, once, and what it says of itself kept: its bookmarks are drawn \
             as cards of it.",
        )
        .field("url", String, "the address the bookmark links to"),
        EventSpec::new(
            "bookmark.missing",
            "A page a bookmark links to was asked, once, and said nothing of itself: its bookmarks stay plain cards.",
        )
        .field("url", String, "the address the bookmark links to"),
        EventSpec::new("bookmark.picture.kept", "A bookmarked page's picture was fetched, once, and kept.")
            .field("url", String, "the address the bookmark links to"),
        EventSpec::new(
            "bookmark.picture.missing",
            "A bookmarked page's picture was asked, once, and was not had: its cards are drawn without it.",
        )
        .field("url", String, "the address the bookmark links to"),
        EventSpec::new(
            "article.kept",
            "A page a link leads to was fetched, once, as somebody first read it in the drawer, and its article kept.",
        )
        .field("url", String, "the address the link leads to"),
        EventSpec::new(
            "article.missing",
            "A page a link leads to was asked, once, as somebody first read it in the drawer, and did not answer.",
        )
        .field("url", String, "the address the link leads to"),
    ];
    behaviour::events::heard(
        all,
        &[
            ("system.icons", ANYONE),
            // Which sites pages link to is the factory's own to see: a page's links are read as the page is.
            ("site.icon", "admin"),
            // A bookmark is said to whoever may read the page it was first written in, as its revision was.
            ("bookmark", "records:read"),
            // Said to whoever read it alone (`member:own:`): which pages somebody reads is theirs.
            ("article", "records:read"),
        ],
    )
}
