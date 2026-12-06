//! The pinned release's field numbers, read from its `.proto` files as
//! they are kept under `proto/` (`proto/PINNED.txt`): what every request
//! the cases send is encoded by. A case that decodes what is encoded so
//! holds the decoder to the release, field by field.

use std::collections::HashMap;
use std::sync::OnceLock;

/// Where each file the cases name is, under `proto/opentelemetry/proto/`.
fn path_of(file: &str) -> String {
    match file.strip_prefix("collector/") {
        Some(signal) => format!("collector/{signal}/v1/{signal}_service.proto"),
        None => format!("{file}/v1/{file}.proto"),
    }
}

fn text_of(file: &str) -> String {
    static READ: OnceLock<std::sync::Mutex<HashMap<String, String>>> = OnceLock::new();
    let read = READ.get_or_init(Default::default);
    let mut read = read.lock().unwrap();
    read.entry(file.to_string())
        .or_insert_with(|| {
            let path = format!("{}/proto/opentelemetry/proto/{}", env!("CARGO_MANIFEST_DIR"), path_of(file));
            std::fs::read_to_string(&path)
                .unwrap_or_else(|err| panic!("the pinned file {path} could not be read: {err}"))
        })
        .clone()
}

/// The lines of `message` (nested messages as `Span.Event`) that are its own fields: its own, and those of a `oneof`
/// in it, and none of a message or enum declared inside it.
fn own_lines(text: &str, message: &str) -> Vec<String> {
    let mut lines: Vec<&str> = text.lines().collect();
    for name in message.split('.') {
        let opening = format!("message {name} {{");
        let start = lines
            .iter()
            .position(|line| line.trim_start().starts_with(&opening))
            .unwrap_or_else(|| panic!("no message {message} in the pinned file"));
        let mut depth = 0;
        let mut end = start;
        for (at, line) in lines.iter().enumerate().skip(start) {
            depth += line.matches('{').count() as i32 - line.matches('}').count() as i32;
            if depth == 0 {
                end = at;
                break;
            }
        }
        lines = lines[start + 1..end].to_vec();
    }
    // Within the message: of what is nested, only a `oneof`'s lines are its own.
    let mut own = Vec::new();
    let mut stack: Vec<bool> = Vec::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        if trimmed.ends_with('{') {
            stack.push(trimmed.starts_with("oneof "));
            continue;
        }
        if trimmed.starts_with('}') {
            stack.pop();
            continue;
        }
        if stack.iter().all(|oneof| *oneof) {
            own.push(trimmed.to_string());
        }
    }
    own
}

/// The number of `field` of `message` in the pinned file `file` (`common`, `trace`, `collector/trace`, …).
pub fn n(file: &str, message: &str, field: &str) -> u32 {
    let text = text_of(file);
    for line in own_lines(&text, message) {
        let Some((declared, number)) = line.split_once('=') else { continue };
        if declared.split_whitespace().last() == Some(field) {
            let number = number.trim().trim_end_matches(';').trim();
            return number
                .parse()
                .unwrap_or_else(|_| panic!("`{field}` of {message} is numbered `{number}`"));
        }
    }
    panic!("{message} in the pinned {file} has no field `{field}`")
}

/// The value of `name` in the enum `enumeration` of `file`.
pub fn e(file: &str, enumeration: &str, name: &str) -> i64 {
    let text = text_of(file);
    let opening = format!("enum {enumeration} {{");
    let start = text.find(&opening).unwrap_or_else(|| panic!("no enum {enumeration} in the pinned {file}"));
    let body = &text[start..start + text[start..].find('}').unwrap()];
    for line in body.lines() {
        if let Some((declared, number)) = line.trim().split_once('=')
            && declared.trim() == name
        {
            return number.trim().trim_end_matches(';').trim().parse().unwrap();
        }
    }
    panic!("the enum {enumeration} in the pinned {file} has no `{name}`")
}

#[test]
fn the_pinned_release_is_the_one_its_note_names_and_is_read_for_its_numbers() {
    let pinned = std::fs::read_to_string(format!("{}/proto/PINNED.txt", env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert!(pinned.contains("v1.12.0"), "{pinned}");
    // A few numbers the decoder reads, said here as the release has them: the cases encode every other by `n`.
    assert_eq!(n("trace", "Span", "trace_id"), 1);
    assert_eq!(n("trace", "Span", "name"), 5);
    assert_eq!(n("trace", "Span.Event", "name"), 2);
    assert_eq!(n("trace", "Span", "status"), 15);
    assert_eq!(n("common", "AnyValue", "kvlist_value"), 6);
    assert_eq!(n("metrics", "Metric", "histogram"), 9);
    assert_eq!(n("metrics", "NumberDataPoint", "as_int"), 6);
    assert_eq!(n("logs", "LogRecord", "observed_time_unix_nano"), 11);
    assert_eq!(e("trace", "SpanKind", "SPAN_KIND_CONSUMER"), 5);
    assert_eq!(e("metrics", "AggregationTemporality", "AGGREGATION_TEMPORALITY_CUMULATIVE"), 2);
}
