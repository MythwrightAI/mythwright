//! `record earlier <record> <number>`: what a record's fields of words said
//! before and after the change at that line of its history, as the
//! daemon keeps it (`GET /api/records/<id>/earlier/<seq>`): the number is
//! the one `board history` and `record history` put before a line that
//! kept a field's earlier text. As a line's Earlier text in the client.

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{list, show, text};

pub async fn earlier(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the record")?;
    let seq = args.need(3, "the number of the line of its history, as its history numbers it")?;
    let seq: u64 = seq.trim_start_matches('#').parse().map_err(|_| {
        format!("`{seq}` is no number of a line: give the one its history puts before it, as `#1204`")
    })?;
    let read = client.get(&format!("/api/records/{}/earlier/{seq}", encode(id))).await?;
    show(client, &read, || {
        let fields = list(&read["fields"]);
        if fields.is_empty() {
            return format!("nothing was kept of what {id} said before at #{seq}");
        }
        let each = fields.iter().map(|one| {
            let field = text(one, "field");
            format!("{field}, before:\n{}\n\n{field}, after:\n{}", text(one, "was"), text(one, "now"))
        });
        each.collect::<Vec<_>>().join("\n\n")
    });
    Ok(())
}
