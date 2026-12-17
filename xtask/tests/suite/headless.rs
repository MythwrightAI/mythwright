//! The `headless` gate: every route the client calls is sent by a named command, or listed in
//! `docs/api/headless.md` with why; what is still to close only shrinks; and what the client keeps in the
//! browser alone is listed. The reading of the sources (`sent`) is held to canaries each way: what is a
//! request and what is only a path written down, and the ways a path is made.

use std::collections::BTreeSet;

use crate::general::gate_said;
use xtask::headless::{Judged, judged, keeps_in_the_browser, reached};
use xtask::sent::{Bindings, Routes, Side, sent};

/// The routes the guide writes down for these tests.
const GUIDE: &str = "\
| Route | Scope | Does |
|---|---|---|
| `GET /api/things` | signed in | Lists. |
| `POST /api/things` | signed in | Adds. |
| `GET /api/things/{id}` | signed in | Reads one. |
| `PUT /api/things/{id}` | signed in | Writes one. |
| `DELETE /api/things/{id}` | signed in | Removes one. |
| `PUT /api/things/{id}/icon` | signed in | An icon. |
| `GET /api/things/{id}/log` | signed in | A log. |
| `POST /api/channels/{id}/keep` | signed in | Keeps. |
| `POST /api/channels/{id}/open` | signed in | Opens. |
| `POST /api/channels/{id}/leave` | signed in | Leaves. |
| `POST /api/types/{name}/use` | signed in | Uses. |
| `POST /api/types/{name}/update` | signed in | Updates. |
| `POST /api/types/{name}/drop` | signed in | Drops. |
| `PUT /api/saved/{message}` | signed in | Saves. |
| `DELETE /api/saved/{message}` | signed in | Unsaves. |
| `GET /api/pages/{id}` | signed in | A page. |
| `GET /api/pages/{id}/move` | signed in | Where it may move. |
| `GET /api/themes/chosen` | signed in | The theme worn. |
| `GET /api/themes/{id}` | signed in | A theme. |
| `GET /api/telemetry/{project}` | signed in | Telemetry. |
| `GET /api/telemetry/{project}/captured` | signed in | Captured. |
| `GET /library/{project}/{*path}` | signed in | A page to open. |
";

fn routes() -> Routes {
    Routes::read(&[GUIDE])
}

/// What a client file of `text` sends, as `METHOD /route` sorted.
fn client(text: &str) -> Vec<String> {
    said(&sent(text, Side::Client, &routes(), &Bindings::new()))
}

/// What a command's file of `text` sends.
fn command(text: &str) -> Vec<String> {
    said(&sent(text, Side::Command, &routes(), &Bindings::new()))
}

fn said(read: &xtask::sent::Read) -> Vec<String> {
    let all: BTreeSet<String> = read.sent.iter().map(|one| format!("{} {}", one.method, one.route)).collect();
    all.into_iter().collect()
}

#[test]
fn a_path_the_client_sends_is_read_with_its_method_and_one_written_in_a_comment_or_a_page_address_is_not() {
    let text = "\
// call('DELETE', `/things/${id}`) is how it was once removed.
/** `GET /api/things/{id}/log` is read by the drawer. */
export const things = () => call<Thing[]>('GET', '/things');
export const thing = (id: string) => gathered<Thing>(`/things/${encodeURIComponent(id)}`);
export const write = (id: string, on: boolean) => call(on ? 'PUT' : 'DELETE', `/things/${id}`, {});
const link = '/things';
export const open = (project: string, path: string) => window.open(`/library/${project}/${path}`, '_blank');
";
    assert_eq!(
        client(text),
        [
            "DELETE /api/things/{id}",
            "GET /api/things",
            "GET /api/things/{id}",
            "GET /library/{project}/{*path}",
            "PUT /api/things/{id}"
        ]
    );
}

#[test]
fn a_path_a_command_writes_in_an_error_or_a_comment_is_not_sent_and_one_it_asks_for_is() {
    let text = r#"
// client.post("/api/things", body) was how it was added.
pub async fn things(client: &Client) -> Result<(), String> {
    let found = client.get("/api/things").await.map_err(|_| "`mw api GET /api/things/{id}/log` says why".to_string())?;
    let one = client.call(Method::PUT, &format!("/api/things/{}", encode(id)), Some(body)).await?;
    Err(format!("no thing at /api/things/{id}; `mw things` lists them"))
}
"#;
    assert_eq!(command(text), ["GET /api/things", "PUT /api/things/{id}"]);
}

#[test]
fn a_method_that_cannot_be_read_is_said_as_unread_and_never_guessed() {
    let text = "export const send = (method: string, id: string) => call(method, `/things/${id}`);\n";
    let read = sent(text, Side::Client, &routes(), &Bindings::new());
    assert!(read.sent.is_empty(), "{:?}", read.sent);
    assert_eq!(read.unread.len(), 1, "{:?}", read.unread);
    // A route with one method is sent with it, written or not.
    assert_eq!(
        client("export const log = (m: string, id: string) => call(m, `/things/${id}/log`);\n"),
        ["GET /api/things/{id}/log"]
    );
}

#[test]
fn a_path_bound_to_a_name_is_sent_where_the_name_is_with_what_it_is_called_with() {
    let text = "\
const at = (id: string, more = '') => `/things/${encodeURIComponent(id)}${more}`;
export const read = (id: string) => call('GET', at(id));
export const icon = (id: string) => call('PUT', `${at(id)}/icon`, {});
export function log(id: string) {
  return shown(`/api${at(id)}/log`);
}
";
    assert_eq!(
        client(text),
        ["GET /api/things/{id}", "GET /api/things/{id}/log", "PUT /api/things/{id}/icon"]
    );
}

#[test]
fn a_hole_after_a_slash_is_a_part_of_the_path_whatever_else_its_name_names() {
    let text = r#"
pub async fn page(client: &Client, path: &str) -> Result<Value, String> {
    let path = format!("/api/things/{}", encode(path));
    client.get(&format!("/api/pages/{path}/move")).await
}
"#;
    assert_eq!(command(text), ["GET /api/pages/{id}/move"]);
}

#[test]
fn a_part_written_as_a_hole_is_a_route_s_word_only_where_the_file_says_that_word() {
    // Called with: only the words the closure is given, not every word of a channel's routes.
    let channels = r#"
pub async fn channel(client: &Client, words: &str) -> Result<(), String> {
    let at = |door: &str| format!("/api/channels/{}/{door}", encode(&channel));
    match words {
        "keep" => client.post(&at("keep"), json!({})).await?,
        _ => client.post(&at("open"), json!({})).await?,
    };
    Ok(())
}
"#;
    assert_eq!(command(channels), ["POST /api/channels/{id}/keep", "POST /api/channels/{id}/open"]);
    // Matched as.
    let types = r#"
pub async fn types(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        Some(doing @ ("use" | "update")) => {
            client.post(&format!("/api/types/{}/{doing}", encode(name)), body).await?;
        }
        _ => {}
    }
    Ok(())
}
"#;
    assert_eq!(command(types), ["POST /api/types/{name}/update", "POST /api/types/{name}/use"]);
    // Typed as, in the client.
    let typed = "export const use = (name: string, doing: 'use' | 'drop') => call('POST', `/types/${name}/${doing}`);\n";
    assert_eq!(client(typed), ["POST /api/types/{name}/drop", "POST /api/types/{name}/use"]);
    // A hole that says no word is a route's own hole, and a word of a route is no hole's.
    assert_eq!(
        client("export const one = (id: string) => call('GET', `/themes/${id}`);\n"),
        ["GET /api/themes/{id}"]
    );
    assert_eq!(
        client("export const worn = () => call('GET', '/themes/chosen');\n"),
        ["GET /api/themes/chosen"]
    );
}

#[test]
fn a_method_bound_to_a_name_is_read_where_the_name_is_bound() {
    let text = r#"
pub async fn saved(client: &Client, doing: &str, id: &str) -> Result<(), String> {
    let how = if doing == "save" { reqwest::Method::PUT } else { reqwest::Method::DELETE };
    client.call(how, &format!("/api/saved/{}", encode(id)), None).await?;
    Ok(())
}
"#;
    assert_eq!(command(text), ["DELETE /api/saved/{message}", "PUT /api/saved/{message}"]);
}

#[test]
fn an_apostrophe_in_an_element_s_text_and_a_regular_expression_in_a_hole_hide_nothing_after_them() {
    let text = "\
export function Note() {
  return <p class=\"faint\">It's kept here, isn't it?</p>;
}
export const host = (at: string) => `${at.replace(/^https?:\\/\\//, '')}`;
export const placed = (markdown: string): boolean => /(`{3,}|~{3,})\\s*(decide|tabs)/i.test(markdown);
export const all = () => call('GET', '/things');
";
    assert_eq!(client(text), ["GET /api/things"]);
}

#[test]
fn a_choice_of_two_literals_in_a_hole_is_either_path() {
    let text = "\
const at = (project: string, captured?: boolean) => `/telemetry/${project}${captured ? '/captured' : ''}`;
export const read = (project: string) => call('GET', at(project));
";
    assert_eq!(client(text), ["GET /api/telemetry/{project}", "GET /api/telemetry/{project}/captured"]);
}

/// The client's files, a command's, and what the gate says of them with this list and room.
fn judge(
    client: &[(&str, &str)],
    commands: &[(&str, &str)],
    list: &str,
    room: usize,
) -> Result<String, Vec<String>> {
    let owned = |files: &[(&str, &str)]| -> Vec<(String, String)> {
        files.iter().map(|(path, text)| (path.to_string(), text.to_string())).collect()
    };
    let reached = reached(&[GUIDE], &owned(client), &owned(commands));
    let keeping: BTreeSet<String> = client
        .iter()
        .filter(|(_, text)| keeps_in_the_browser(text))
        .map(|(path, _)| path.to_string())
        .collect();
    let commands: BTreeSet<String> = ["things", "record"].iter().map(|word| word.to_string()).collect();
    judged(&Judged { reached: &reached, list, keeping: &keeping, commands: &commands, cli: "sm", room })
}

const THINGS: (&str, &str) = (
    "ui/src/things.ts",
    "export const things = () => call('GET', '/things');\nexport const log = (id: string) => call('GET', `/things/${id}/log`);\n",
);
const LISTS: (&str, &str) = ("crates/cli/src/things.rs", "let found = client.get(\"/api/things\").await?;\n");

/// A list with these rows under `Still to close`.
fn list(gaps: &[&str]) -> String {
    let mut text =
        "# List\n\n## Still to close\n\n### 1. Things\n\n| Route | What |\n|---|---|\n".to_string();
    for gap in gaps {
        text.push_str(&format!("| `{gap}` | A thing. |\n"));
    }
    text
}

#[test]
fn a_route_the_client_calls_that_no_command_sends_and_no_row_lists_fails_naming_where_it_is_called() {
    let refused = judge(&[THINGS], &[LISTS], &list(&[]), 0).unwrap_err();
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(
        refused[0].starts_with("ui/src/things.ts:2: the client calls `GET /api/things/{id}/log`"),
        "{refused:?}"
    );
    let passed = judge(&[THINGS], &[LISTS], &list(&["GET /api/things/{id}/log"]), 1).unwrap();
    assert!(passed.contains("2 routes the client calls: 1 by a named command"), "{passed}");
    assert!(passed.contains("1 still to close"), "{passed}");
}

#[test]
fn a_gap_a_command_now_sends_is_taken_out_and_its_room_lowered() {
    let logs = (
        "crates/cli/src/logs.rs",
        "let log = client.get(&format!(\"/api/things/{}/log\", encode(id))).await?;\n",
    );
    let refused = judge(&[THINGS], &[LISTS, logs], &list(&["GET /api/things/{id}/log"]), 1).unwrap_err();
    assert!(
        refused.iter().any(|one| one.contains(
            "a command sends `GET /api/things/{id}/log` now: take its row out, and lower the room"
        )),
        "{refused:?}"
    );
    let refused = judge(&[THINGS], &[LISTS, logs], &list(&[]), 1).unwrap_err();
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(refused[0].contains("lower the room for them from 1 to 0"), "{refused:?}");
    assert!(judge(&[THINGS], &[LISTS, logs], &list(&[]), 0).is_ok());
}

#[test]
fn the_list_of_gaps_only_shrinks_and_a_new_route_is_never_listed_as_one() {
    let refused =
        judge(&[THINGS], &[], &list(&["GET /api/things", "GET /api/things/{id}/log"]), 1).unwrap_err();
    assert!(
        refused
            .iter()
            .any(|one| one.contains("2 routes are listed as still to close, and the room for them is 1")),
        "{refused:?}"
    );
}

#[test]
fn a_row_of_a_route_the_client_no_longer_calls_or_twice_or_under_no_heading_fails() {
    let text = format!(
        "{}| `GET /api/things/{{id}}/log` | Again. |\n| `PUT /api/things/{{id}}` | Gone. |\n\n## Elsewhere\n",
        list(&["GET /api/things/{id}/log"])
    );
    let refused = judge(&[THINGS], &[LISTS], &text, 2).unwrap_err();
    let all = refused.join("\n");
    assert!(all.contains("is listed on line"), "{all}");
    assert!(all.contains("the client no longer calls `PUT /api/things/{id}`: take its row out"), "{all}");
    assert!(all.contains("`## Elsewhere` is no heading of the list"), "{all}");
}

#[test]
fn a_route_reached_another_way_names_a_command_the_command_line_answers_to() {
    let another = |command: &str| {
        format!(
            "# List\n\n## Reached another way\n\n| Route | Command | How |\n|---|---|---|\n| `GET /api/things/{{id}}/log` | `{command}` | The same. |\n"
        )
    };
    assert!(judge(&[THINGS], &[LISTS], &another("sm things log"), 0).is_ok());
    let refused = judge(&[THINGS], &[LISTS], &another("sm nothing"), 0).unwrap_err();
    assert!(refused[0].contains("names the command that reaches it"), "{refused:?}");
}

#[test]
fn a_file_that_keeps_something_in_the_browser_alone_is_listed_with_what_it_keeps() {
    let kept = (
        "ui/src/wide.ts",
        "// localStorage is named here in a comment only.\nexport const wide = () => localStorage.getItem('wide');\n",
    );
    let said = ("ui/src/said.ts", "// Nothing is kept in localStorage here.\nexport const said = 1;\n");
    let rows = |rows: &str| {
        format!(
            "{}\n## Kept in the browser alone\n\n| File | Kind | What |\n|---|---|---|\n{rows}",
            list(&["GET /api/things/{id}/log"])
        )
    };
    let refused = judge(&[THINGS, kept, said], &[LISTS], &rows(""), 1).unwrap_err();
    assert!(refused[0].starts_with("ui/src/wide.ts: keeps something in the browser alone"), "{refused:?}");
    let refused =
        judge(&[THINGS, kept, said], &[LISTS], &rows("| `ui/src/wide.ts` | `wide` | How wide. |\n"), 1)
            .unwrap_err();
    assert!(refused[0].contains("`ui/src/wide.ts` keeps is one of layout, copy, page, gap"), "{refused:?}");
    let passed =
        judge(&[THINGS, kept, said], &[LISTS], &rows("| `ui/src/wide.ts` | `layout` | How wide. |\n"), 1)
            .unwrap();
    assert!(passed.contains("1 files keep something"), "{passed}");
    let refused = judge(&[THINGS, said], &[LISTS], &rows("| `ui/src/wide.ts` | `layout` | How wide. |\n"), 1)
        .unwrap_err();
    assert!(refused[0].contains("keeps nothing in the browser now: take its row out"), "{refused:?}");
}

#[test]
fn a_name_one_file_of_the_client_binds_to_a_path_is_followed_into_the_file_that_imports_it() {
    let at = (
        "ui/src/thingsat.ts",
        "export const thingAt = (id: string) => `/things/${encodeURIComponent(id)}`;\n",
    );
    let uses = (
        "ui/src/views/thing.tsx",
        "import { thingAt as at } from '../thingsat.ts';\nexport const gone = (id: string) => call('DELETE', at(id));\n",
    );
    let refused = judge(&[at, uses], &[], &list(&[]), 0).unwrap_err();
    assert!(
        refused[0].starts_with("ui/src/views/thing.tsx:2: the client calls `DELETE /api/things/{id}`"),
        "{refused:?}"
    );
}

#[test]
fn the_gate_fails_where_the_list_is_not_there() {
    let (passed, told) = gate_said("headless", &[THINGS]);
    assert!(!passed, "{told}");
    assert!(told.contains("docs/api/headless.md is not there"), "{told}");
}
