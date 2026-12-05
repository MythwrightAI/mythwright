//! How a page and its replies are printed in a terminal (`mw page list`, `mw page show`): out of the command line
//! (`cli`) when that crate was at its ceiling; it reads nothing but what the route answered.

use serde_json::{Value, json};

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

/// A page's line: its id, where it stands (a blank column where it has no
/// status), what it is called, and its discussion's replies where it has one.
pub fn line(topic: &Value) -> String {
    let data = &topic["data"];
    let place = match (data["project"].as_str(), data["workspace"].as_str()) {
        // A library's page, a folder's or a document's is of its project's library (`shelf`).
        (Some(project), _) if data["library"].is_string() => {
            format!("project {project}, {}", text(data, "file"))
        }
        (Some(project), _) => format!("project {project}"),
        (None, Some(workspace)) => format!("workspace {workspace}"),
        _ => "nowhere".to_string(),
    };
    let replies = match topic["replies"].as_u64() {
        _ if data[kernel::topics::DISCUSSION] == json!(false) => ", no discussion".to_string(),
        Some(0) | None => String::new(),
        Some(1) => ", 1 reply".to_string(),
        Some(many) => format!(", {many} replies"),
    };
    format!("{}  {:<9} {}  ({place}{replies})", text(topic, "id"), text(data, "status"), text(data, "title"))
}

/// The replies under `parent`, each further in than what it answers.
pub fn replies(all: &[Value], parent: Option<u64>, depth: usize, out: &mut Vec<String>) {
    for reply in all.iter().filter(|reply| reply["parent"].as_u64() == parent) {
        let words = text(reply, "body").replace('\n', " ");
        out.push(format!("{}{}  [{}] {words}", "  ".repeat(depth), reply["seq"], text(reply, "who")));
        replies(all, reply["seq"].as_u64(), depth + 1, out);
    }
}
