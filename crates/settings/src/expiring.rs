//! The rows of a project's tables past their keep (card 951 O4, `docs/design/otel.md` §6): what `fill.expire` does
//! (registered by `conducting`, beside `runs.delete`), asked by
//! the project's night (`std/runs-kept` 3, after its runs are packed and deleted), sends to the Trash the rows of each
//! table a pipeline fills whose contract says `[keep]` and which have not been written for its days, a window at a
//! time (`studio::expired`), each window one write and one entry, until none is left or the night's minutes are over.
//!
//! A table people write by hand is passed over and said: only one written by what keeps it (`by_hand: false`, as
//! every table a pipeline makes is) is trimmed, so no row a person could have written goes for its age. A paused
//! pipeline's table is trimmed too: its rows take room whether or not it fills. Taken up after a stop, it begins
//! again and finds only the rows still there and still past their age, so nothing goes twice.

use kernel::Source;
use runner::{ActionCx, ActionResult};
use serde_json::{Value, json};
use studio::Studio;
use studio::expired::Expiring;

use crate::fills::{contract_of, rows};

/// What is said of each window, in its write.
pub const EXPIRED: &str = "project.fill.expired";
/// A window: at most so many rows, and so many bytes of their data, as a file kept in sync writes a window.
pub const WINDOW: (usize, usize) = (1_000, 4 * 1024 * 1024);
/// For how many minutes a night trims at most, where it is not said.
const WITHIN: u64 = 60;

/// What `fill.expire` comes to for the place `cx` asks of, for at most `within` minutes (60 unless said). Registered by
/// `conducting`, which lets only the project's night ask it; the fills are read as the factory, since the night runs as
/// the conductor, which reads no records.
pub async fn expire(studio: &Studio, cx: &ActionCx, args: &kernel::Fields) -> ActionResult {
    // Its own project's alone: a night trims no other place's tables.
    let Some(project) = cx.project().map(str::to_string) else {
        // The factory's own night keeps no tables.
        return Ok(json!({ "rows": 0, "windows": 0, "tables": [] }));
    };
    let journal = cx.engine().journal();
    let minutes = args.get("within").and_then(Value::as_u64).unwrap_or(WITHIN);
    let until = journal.now_ms() + (minutes as i64) * 60_000;
    let by = cx.principal().clone();
    let (mut all, mut windows, mut tables, mut stopped) = (0, 0, Vec::new(), None);
    for row in rows(studio, &project, &kernel::Principal::system()).await? {
        let Ok(contract) = contract_of(&row) else { continue };
        let Some(keep) = contract.keep else { continue };
        let name = kernel::text::slug(&contract.fills);
        let Some(table) = studio.collections.find(&project, &name).await? else { continue };
        if table.shown.written_by_hand() {
            let why =
                "people write its rows by hand, and a row a person may have written never goes for its age";
            tables.push(json!({ "table": name, "pipeline": contract.name, "passed": why }));
            continue;
        }
        let cut = keep.cut(journal.now_ms());
        let (mut gone, mut went) = (0, 0);
        loop {
            if journal.now_ms() >= until {
                stopped = Some(format!("its {minutes} minutes were over: what is left goes the next night"));
                break;
            }
            let said = json!({
                "project": project, "pipeline": contract.name, "table": name, "instance": cx.process(),
                "window": went + 1, "doing": cx.doing(),
            });
            let source: Source = cx.source();
            let also: studio::expired::Said = Box::new(move |writing, rows, trash| {
                let mut said = said;
                said["rows"] = json!(rows);
                said["trash"] = json!(trash);
                writing.say(EXPIRED, source, said).map(|_| ())
            });
            let expiring = Expiring {
                past: studio::expired::Past::Written(cut),
                most: WINDOW,
                trash_days: Some(keep.trash_days),
                also,
                forever: false,
                credit: None,
            };
            let window = studio.collections.expire(&table, expiring, &by).await?;
            if window.rows == 0 {
                break;
            }
            (gone, went) = (gone + window.rows, went + 1);
        }
        tables.push(json!({ "table": name, "pipeline": contract.name, "rows": gone, "windows": went }));
        (all, windows) = (all + gone, windows + went);
        if stopped.is_some() {
            break;
        }
    }
    let mut said = json!({ "rows": all, "windows": windows, "tables": tables });
    if let Some(stopped) = stopped {
        said["stopped"] = json!(stopped);
    }
    Ok(said)
}
