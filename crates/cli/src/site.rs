//! `site`: a folder served as plain files (`served::plain`). Like
//! `store`, it is a program a behaviour hosts (a static site's builder,
//! `behaviours::builders`) and talks to no daemon: it is in this binary
//! so that there is nothing more to install.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use api::plain::FolderServer;

use crate::args::Args;
use served::asked::Asked;

/// Says `message` as an error and gives the exit code (also `moved`, `store` and `repack`).
pub(crate) fn fail(message: &str, code: u8) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::from(code)
}

pub async fn site(args: &Args) -> ExitCode {
    let usage = format!("`{} site serve FOLDER [--listen ADDRESS]`", brand::CLI);
    match args.word(1) {
        Some("serve") => {}
        Some(other) => return fail(&format!("`site {other}` is not a command; there is {usage}"), 2),
        None => return fail(&format!("`site` serves a folder as plain files: {usage}"), 2),
    }
    let Some(folder) = args.word(2).map(PathBuf::from) else {
        return fail(&format!("which folder? {usage}"), 2);
    };
    // Hosted as a service it is told its port in `PORT`, as every service is.
    let hosted = std::env::var("PORT").ok().filter(|port| !port.is_empty());
    let listen = match (args.value("listen"), hosted) {
        (Some(listen), _) => listen.to_string(),
        (None, Some(port)) => format!("127.0.0.1:{port}"),
        (None, None) => "127.0.0.1:0".to_string(),
    };
    if args.heed().check().is_err() {
        return ExitCode::from(2);
    }
    let Ok(listen) = listen.parse::<SocketAddr>() else {
        return fail(&format!("`{listen}` is not an address like 127.0.0.1:7801"), 2);
    };
    let folder = std::path::absolute(&folder).unwrap_or(folder);
    let mut asked = Asked::listening();
    let server = match FolderServer::start(&folder, listen).await {
        Ok(server) => server,
        Err(err) => return fail(&err.message, 1),
    };
    println!("serving {} at {}", folder.display(), server.url());
    asked.heard().await;
    server.stop().await;
    ExitCode::SUCCESS
}
