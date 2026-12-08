//! Which numbers a packed run named, and who said what each numbers: what
//! `run_named` keeps of a run as it is packed, found as a removal finds an
//! unpacked one (`"seq":N,` in its event and its steps' outputs), with the
//! run its copy of that says it was said by (`source.run`).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde_json::Value;

/// Every number `texts` name as an event is written (`"seq":N,`), each with
/// the run that said it, where a copy of it there says one.
pub fn named(texts: &[&str]) -> BTreeMap<u64, Option<String>> {
    static SEQ: OnceLock<regex_lite::Regex> = OnceLock::new();
    let seq = SEQ.get_or_init(|| regex_lite::Regex::new(r#""seq":(\d+),"#).expect("a pattern"));
    let mut found: BTreeMap<u64, Option<String>> = BTreeMap::new();
    for text in texts {
        for number in seq.captures_iter(text).filter_map(|one| one[1].parse::<u64>().ok()) {
            found.entry(number).or_default();
        }
        if let Ok(value) = serde_json::from_str::<Value>(text) {
            said_by(&value, &mut found);
        }
    }
    found
}

/// The run each copy of an event in `value` says it was said by.
fn said_by(value: &Value, found: &mut BTreeMap<u64, Option<String>>) {
    match value {
        Value::Object(map) => {
            let seq = map.get("seq").and_then(Value::as_u64).filter(|_| map.contains_key("topic"));
            let run = map.get("source").and_then(|source| source.get("run")).and_then(Value::as_str);
            if let (Some(seq), Some(run)) = (seq, run) {
                found.insert(seq, Some(run.to_string()));
            }
            map.values().for_each(|one| said_by(one, found));
        }
        Value::Array(all) => all.iter().for_each(|one| said_by(one, found)),
        _ => {}
    }
}
