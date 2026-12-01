//! `design`: a project's design library (`help design`). What a library
//! is, and what its files may hold, is the daemon's; what is here is the
//! words a person types:
//!
//! ```text
//! design init <project>      give it the library that ships, where it has not got it
//! ```

use serde_json::json;

use crate::args::Args;
use crate::client::Client;
use crate::work::show;

/// What gives a project the library that ships.
const LIBRARY: &str = "std/design-library";

pub async fn run(client: &Client, args: &Args) -> Result<(), String> {
    match args.need(1, "what to do: init")? {
        "init" => {
            let project = args.need(2, "the project")?;
            let asked = json!({ "blueprint": LIBRARY, "project": project, "wait": true });
            let applied = client.post("/api/apply", asked).await?;
            let finished = &applied["finished"];
            if finished["status"] != "ok" {
                let why = finished["error"].as_str().unwrap_or("it did not finish");
                return Err(format!("`{project}` was not given a design library: {why}"));
            }
            let (written, kept) =
                (finished["outputs"]["written"].as_u64(), finished["outputs"]["kept"].as_u64());
            show(client, &applied, || {
                let kept = match kept.unwrap_or(0) {
                    0 => String::new(),
                    1 => ", and left the one that was there as it was".to_string(),
                    n => format!(", and left the {n} that were there as they were"),
                };
                let files = match written.unwrap_or(0) {
                    1 => "one file".to_string(),
                    n => format!("{n} files"),
                };
                format!(
                    "`{project}` has a design library: {files} written{kept}. Its tokens are `design/tokens.json`, its \
                     components `design/components/`, its screens `design/screens/` and where they are laid out \
                     `design/canvas.json`, shown on its Design page."
                )
            });
            Ok(())
        }
        other => Err(format!("`design {other}` is nothing to do: `{} help design`", brand::CLI)),
    }
}
