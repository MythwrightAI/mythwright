//! Every route the daemon serves, held to what whoever asks opens (decision 0012, §2): by the layer before its handler
//! where its path is under `/api` and names a project (D1, `api::doors`), by a door its handler asks of what it hands
//! out or changes, or as the factory's own, or whoever asks alone, with why. A route this does not classify fails here,
//! so that one added later says how it is held before it lands; and so does a line that classifies no route. The leak
//! suite asks every route classified as handing out rows (`leaks.rs`).

use std::collections::BTreeMap;

/// How a route is held to what whoever asks opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Held {
    /// Its path names a project: the layer answers whoever does not open it before its handler (D1).
    Layered,
    /// Its handler asks a door, by what each thing it hands out or changes is of (§2's doors, D2 to D11, and §3's).
    Door(&'static str),
    /// Of the factory's own, or of whoever asks alone, and of no project: with why.
    Factory(&'static str),
}

use Held::{Door, Factory};

const PROGRAM: &str = "what the program is and offers, of no project";
const OWN: &str =
    "what whoever asks keeps for themselves: their account, sessions, look and keys, of no project";
const MANAGED: &str = "the factory's people, settings, machine and devices, held to `admin` or to the owner's own scopes, of no project";
const PUBLISHED: &str = "what is published is read by whoever reads it (L16)";
const OUTSIDE: &str = "a way in for a program outside, proved by what it holds: what it says names a project only by an emit, held as one";

/// Each path, or the start of one at a `/`, with how what it begins is held; the longest that a route begins with
/// classifies it. A route under `/api` whose path names a project is `Layered` whatever is said here.
pub(crate) const CLASSIFIED: &[(&str, Held)] = &[
    ("/api/about", Factory(PROGRAM)),
    ("/api/meta", Factory(PROGRAM)),
    ("/api/routes", Factory(PROGRAM)),
    ("/api/icons", Factory(PROGRAM)),
    ("/api/bookmarks", Factory("what a page outside said of itself, kept by its address, of no project")),
    ("/api/articles", Door("D5: read from a link of a page whoever asks opens by its place")),
    ("/api/actions", Factory(PROGRAM)),
    ("/api/examples", Factory("an example is loaded as the factory's blueprints, which are no project's")),
    ("/api/experiments", Factory(PROGRAM)),
    ("/api/releases", Factory(PROGRAM)),
    (
        "/api/updates",
        Factory(
            "what an update left to look at, read by the factory's owner alone, in a session of their own",
        ),
    ),
    ("/api/packages", Factory(MANAGED)),
    ("/api/providers", Factory(MANAGED)),
    ("/api/auth", Factory(OWN)),
    ("/api/me", Factory(OWN)),
    ("/api/elevations", Factory(OWN)),
    (
        "/api/terminals",
        Door("D1: opening checks the project, management checks the owner and I/O checks the opening page"),
    ),
    // A grant is its giver's, its agent's and `admin`'s to read (decision 0029), and names a channel, which giving it asks as the giver.
    ("/api/grants", Factory(OWN)),
    ("/api/grants/usual", Factory(MANAGED)),
    ("/api/grants/{id}", Factory(OWN)),
    ("/api/grants/{id}/withdraw", Factory(OWN)),
    ("/api/arranged", Door("D9: the side panel's things, each left out where it is not opened")),
    ("/api/appearance", Factory(OWN)),
    ("/api/clock", Factory(OWN)),
    ("/api/keymap", Factory(OWN)),
    ("/api/notes", Factory(OWN)),
    ("/api/themes", Factory(OWN)),
    ("/api/accounts", Factory(MANAGED)),
    ("/api/invites", Factory(MANAGED)),
    ("/api/groups", Factory(MANAGED)),
    ("/api/members", Factory(MANAGED)),
    ("/api/credentials", Factory(OWN)),
    ("/api/devices", Factory(MANAGED)),
    ("/api/gateway", Factory(MANAGED)),
    ("/api/callers", Factory(MANAGED)),
    // Issuers the owner named by key (decision 0038): the factory's, held to `admin`; and the door a statement is
    // brought to, which signs whoever it names in as signing in with a password does, and names no project.
    ("/api/issuers", Factory(MANAGED)),
    ("/api/signin", Factory(OUTSIDE)),
    ("/api/secrets", Factory(MANAGED)),
    ("/api/signins", Factory(MANAGED)),
    ("/api/system", Factory(MANAGED)),
    ("/api/machine", Factory(MANAGED)),
    ("/api/profiles", Factory(MANAGED)),
    (
        "/api/profile/vars",
        Factory("what is true of this factory's profile, of no project, read by whoever reads blueprints"),
    ),
    (
        "/api/project-aliases",
        Door(
            "D1: the ids projects had, each listed only where whoever asks opens the project it is now; set by `admin`",
        ),
    ),
    ("/api/setups", Factory(MANAGED)),
    ("/api/parts", Factory(MANAGED)),
    ("/api/bots", Factory(MANAGED)),
    ("/api/channel-limits", Factory(MANAGED)),
    ("/api/metrics", Factory("the daemon's own measurements, by route and kind, held to `admin`")),
    // A project's figures go to whoever opens it, the factory's own and the disks to `admin` (card 1629).
    (
        "/api/storage",
        Door("D8: the projects opened, each named one opened or not there; the factory's own to `admin`"),
    ),
    ("/api/storage/settings", Factory(MANAGED)),
    ("/api/people", Factory("shows people, never membership (L13)")),
    ("/api/emoji", Factory("the factory's own emoji, kept for everybody who may see them, of no project")),
    (
        "/api/blueprints",
        Door(
            "D1: a project named in the query or the body is one whoever asks opens, or it is not there, asked first (`routes::behaved::held`); a kept version is there where they open a project that has it, the factory's for everybody (`modules::known`)",
        ),
    ),
    (
        "/api/begin",
        Door(
            "D1: each step asks that whoever asks opens the project it names, before it is done (`setup::started`)",
        ),
    ),
    ("/api/projects", Door("D8: the list, of the projects opened; one made is its maker's")),
    (
        "/api/work",
        Door(
            "D8: a project named is one whoever asks opens, or it is not there; with none named, the projects opened",
        ),
    ),
    (
        "/api/workspaces",
        Door("D8: a workspace listed to its members and to whoever opens a project in it, with those"),
    ),
    (
        "/api/workspaces/{id}/graph",
        Door("D8: the workspace, asked first; D5: each page, document, card and record by its place"),
    ),
    ("/api/workspaces/{id}/members", Factory(MANAGED)),
    ("/api/workspaces/{id}/reach", Factory(MANAGED)),
    // Held by `hiddenspaces.rs` here, and by `hidden.rs` of the suite of `resources`.
    (
        "/api/workspaces/{id}/tree",
        Door("D8: the workspace, asked before its tree is read or changed; D9: the tree, of what is opened"),
    ),
    ("/api/resources", Door("D9: an address resolves to nothing where what it names is not opened")),
    ("/api/types", Factory("the resource types the factory keeps, of no project")),
    ("/api/agent/templates", Factory("the templates an agent is made from, of no project")),
    ("/api/client/frames", Factory(OWN)),
    ("/api/agents", Door("D8 and §3: an agent listed, made, moved and asked by whoever opens what it opens")),
    (
        "/api/turns",
        Door("D8: a turn of an agent not shown to whoever asks is not there for them (`Agents::call_off`)"),
    ),
    ("/api/agent", Door("§3: an agent's own way in, as its slot")),
    ("/api/fleet", Door("D8: the fleets, of the projects opened")),
    ("/api/conductors", Door("D8: the conductors, of the projects opened")),
    ("/api/processes", Door("D7: a process by its project")),
    ("/api/runs", Door("D7: a run by its process's project")),
    ("/api/apply", Door("D7: a process applied in a project takes opening it")),
    ("/api/comparisons", Door("D7: a comparison's processes by their project")),
    ("/api/pipelines", Door("D7: a pipeline's runs by their project")),
    ("/api/starts", Door("D7: what was started, by its project")),
    ("/api/board/items", Door("D2: a card by its project")),
    ("/api/records", Door("D2: a record by its project, a page's by its place (D5)")),
    ("/api/collections", Door("D2: the tables, of the projects opened")),
    ("/api/fills", Door("D2: a table's pipelines, by its project")),
    (
        "/api/connect",
        Door(
            "D1: the project named in the query or the body, or the one a connect is in, is one whoever asks opens, or it is not there, asked before anything of its files is said (`sources::Connects`; held by `outsideconnects::a_file_being_connected_in_a_project_somebody_does_not_open_is_not_there_for_them_at_any_door`); D8: the agent it names is one shown to whoever asks, or it is not there (`Agents::may_name`; held by `outsideconnects::an_agent_somebody_is_not_shown_is_a_name_nobody_has_at_every_door_that_takes_one`)",
        ),
    ),
    ("/api/automations", Door("D2: a table's automations, by its project")),
    (
        "/api/asked",
        Door(
            "D2: an ask, by the project it is of (`told::opened`), a run's and a take's too, and a change by where its record is besides",
        ),
    ),
    ("/api/following", Door("D2 and D4: what is followed, by its project")),
    ("/api/channels", Door("D4: a channel by its project")),
    ("/api/invitations", Door("D4: an invitation by its channel, and its invitee's (cards 278, 1349)")),
    ("/api/messages", Door("D4: a message by its channel")),
    ("/api/attachments", Door("D4: an attachment by its channel or record")),
    ("/api/saved", Door("D4: a saved message by its channel")),
    (
        "/api/reactions",
        Door(
            "D4: a marked message by its channel, and D2: a marked comment by its record's project, a page's by its place (D5)",
        ),
    ),
    (
        "/api/inbox",
        Door(
            "D11: a line by what it is of; D8: an agent a conversation is written to is one shown to whoever writes, or it is not there (`Agents::converse_on`; held by `outsideconnects::an_agent_of_a_project_somebody_does_not_open_is_written_to_as_one_nobody_has`)",
        ),
    ),
    ("/api/pages", Door("D5: a page by its place")),
    ("/api/code", Door("D1 and D5: a page's code by its place, a document's by the project it names")),
    ("/api/search", Door("D2, D3, D4 and D5: every hit by what it is of")),
    ("/api/search/settings", Factory(MANAGED)),
    // Read by anybody signed in, whose client draws every question by them; changed under `admin` (card 1479).
    ("/api/decide/settings", Factory(MANAGED)),
    (
        "/api/together",
        Door(
            "each read asked of its own route as whoever asked them all, through every layer and door it has alone",
        ),
    ),
    ("/api/search/reindex", Factory(MANAGED)),
    ("/api/search/status", Factory("how many things the index holds, held to `admin`")),
    ("/api/events", Door("D6: an event by its project, its process or its row's place")),
    ("/api/history", Door("D6: what happened, by its project")),
    ("/api/trash", Door("D10: an entry by its project, a page's by its place")),
    ("/api/environments", Door("§6: an environment by its project (`Looking`)")),
    ("/api/services", Door("L11: a service by the project it is named for")),
    ("/api/emit", Door("§3: an emit naming a project takes opening it")),
    ("/api/livepages", Door("D1: a page by the project its body names")),
    ("/api/sites", Door("D1: a site by the project its body names")),
    ("/api/mockups", Door("D2: a mockup by its table's project")),
    ("/api/preview", Factory(PUBLISHED)),
    // Addresses outside `/api` that name a project, which the layer is not around: each asks as it is opened.
    ("/pages/{project}", Door("D1: a live page by the project its address names (`served::pages::open`)")),
    (
        "/sites/{project}",
        Door(
            "D1: a site by the project its address names (`served::sites::design_of`), and D5: its pages by place",
        ),
    ),
    ("/library/{project}", Door("D2: a library's pages by its table's project")),
    ("/pages/in", Factory(PUBLISHED)),
    ("/sites/in", Factory(PUBLISHED)),
    ("/mockups", Factory(PUBLISHED)),
    ("/in", Factory(OUTSIDE)),
];

/// Whether the layer before the routes answers for the project `path` names: it is around the routes under `/api` alone
/// (`routes/mod.rs`), so an address outside it that names one is held by its own door.
fn layered(path: &str) -> bool {
    path.starts_with("/api/") && api::doors::named(path, path).is_some()
}

/// How `route` (`METHOD /path`) is held, or none where nothing classifies it.
pub(crate) fn held(route: &str) -> Option<Held> {
    let path = route.split_once(' ').map_or(route, |(_, path)| path);
    if layered(path) {
        return Some(Held::Layered);
    }
    CLASSIFIED
        .iter()
        .filter(|(start, _)| path == *start || path.starts_with(&format!("{start}/")))
        .max_by_key(|(start, _)| start.len())
        .map(|(_, held)| *held)
}

/// What the API serves by a crate below it as a service, routed whole (`route_service`, `nest_service` in
/// `routes/mod.rs`), each as `ANY /api/<path>`: what the route test of the guide does not read.
fn services() -> Vec<String> {
    let mod_rs =
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/routes/mod.rs"))
            .unwrap();
    let mut found = Vec::new();
    for call in [".route_service(\"", ".nest_service(\""] {
        for (at, _) in mod_rs.match_indices(call) {
            let rest = &mod_rs[at + call.len()..];
            found.push(format!("ANY /api{}", &rest[..rest.find('"').unwrap()]));
        }
    }
    assert!(!found.is_empty(), "routes/mod.rs routes services by `route_service` and `nest_service`");
    found
}

#[test]
fn every_route_the_daemon_serves_is_held_to_what_whoever_asks_opens_and_says_how() {
    let mut served = crate::routed::served();
    served.extend(services());
    let unheld: Vec<&String> = served.iter().filter(|route| held(route).is_none()).collect();
    assert!(
        unheld.is_empty(),
        "these routes are not classified by how they are held to what whoever asks opens (decision 0012): add each \
         to CLASSIFIED in this file, with the door its handler asks, or why it is of the factory or of whoever asks \
         alone: {unheld:#?}"
    );
    // And every line classifies a route that is there, and is not one the layer holds whatever it says.
    let mut used: BTreeMap<&str, usize> = BTreeMap::new();
    for route in &served {
        let path = route.split_once(' ').map_or(route.as_str(), |(_, path)| path);
        if layered(path) {
            continue;
        }
        let start = CLASSIFIED
            .iter()
            .filter(|(start, _)| path == *start || path.starts_with(&format!("{start}/")))
            .max_by_key(|(start, _)| start.len());
        if let Some((start, _)) = start {
            *used.entry(start).or_default() += 1;
        }
    }
    let stale: Vec<&str> =
        CLASSIFIED.iter().map(|(start, _)| *start).filter(|start| !used.contains_key(start)).collect();
    assert!(stale.is_empty(), "these lines of CLASSIFIED classify no route served: {stale:?}");
}

#[test]
fn a_route_is_layered_where_its_path_names_a_project_and_by_nothing_else() {
    let cases: &[(&str, &str, Option<&str>)] = &[
        ("/api/projects/{id}/board", "/api/projects/shop/board", Some("shop")),
        ("/api/projects/{id}", "/api/projects/shop", Some("shop")),
        ("/api/collections/{project}/{name}/rows", "/api/collections/shop/notes/rows", Some("shop")),
        ("/api/board/{project}/items", "/api/board/yard/items", Some("yard")),
        ("/api/board/items/{id}", "/api/board/items/shop-1", None),
        ("/api/projects", "/api/projects", None),
        ("/api/workspaces/{id}", "/api/workspaces/home", None),
        ("/api/channels/{id}/messages", "/api/channels/c1/messages", None),
    ];
    for (route, path, meant) in cases {
        assert_eq!(api::doors::named(route, path).as_deref(), *meant, "{route} as {path}");
    }
    // Outside `/api` the layer is not there to ask, so an address that names a project says which door does.
    assert_eq!(held("GET /api/board/{project}"), Some(Held::Layered));
    for address in ["GET /pages/{project}/{*path}", "GET /sites/{project}", "GET /library/{project}/{name}"] {
        assert!(matches!(held(address), Some(Door(_))), "{address}: {:?}", held(address));
    }
}
