//! Local children do not pass through the daemon's normal action checks.
//! Ask the originating daemon, independently of the client destination.
//! The turn's original grant remains a ceiling if its slot changes.

use agents::bare::Refused;
use agents::launches::Origin;
use catalogue::{Request, Verb};
use hosting::measured::Found;
use std::time::Duration;

async fn allowed(origin: &Origin, argv: Option<&[String]>) -> Result<bool, String> {
    let unavailable = || "The factory did not confirm this command. Ask a person on the card.".to_string();
    // One that is not there is most often being started again, and no person has to be asked for that.
    let away = || {
        "The factory is not answering, so nothing was started. It may be being started again: try again in a moment."
            .to_string()
    };
    // `origin.url` is plain HTTP on this device. Once the daemon can be asked encrypted (card 1561), the origin
    // carries the key to expect too, and it is checked here before the credential is sent, never again in clear.
    let token = std::fs::read_to_string(&origin.token).map_err(|_| unavailable())?;
    let request = Request::asking(Verb::Post, "/api/me/launch".into(), Some(serde_json::json!(argv)));
    let response = link::tls::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|_| unavailable())?
        .post(format!("{}{}", origin.url, request.path))
        .bearer_auth(token.trim())
        .json(&request.body)
        .send()
        .await
        .map_err(|_| away())?;
    if response.status() == reqwest::StatusCode::FORBIDDEN {
        return Ok(false);
    }
    // As it stops it may answer that it cannot, or be gone part-way through what it says.
    if response.status().is_server_error() {
        return Err(away());
    }
    let answer = response.error_for_status().map_err(|_| unavailable())?.bytes().await.map_err(|_| away())?;
    let answer: serde_json::Value = serde_json::from_slice(&answer).map_err(|_| unavailable())?;
    if answer["allowed"] != origin.slot {
        return Err(unavailable());
    }
    Ok(origin.permits(argv))
}

/// Whether this may start what it was asked to, or why not. The origin where it was asked about: an agent's, held to
/// its slot's commands. Nobody else is asked about, nor is an agent on `full`.
pub async fn check(name: &str, argv: Option<&[String]>) -> Result<Option<Origin>, String> {
    let Some(origin) = Origin::here()? else { return Ok(None) };
    if !allowed(&origin, argv).await? {
        // Each says what would let it, since naming a command helps in one of these alone.
        return Err(match argv.map(|args| args.join(" ")) {
            None => format!(
                "Your slot does not let you run `{} {name}`: it starts something or writes files on this machine \
                 without asking the factory, which takes `full`. Ask a person on the card to do it.",
                brand::CLI
            ),
            Some(command) if origin.only_reads() => format!(
                "Your slot does not let you run `{command}`: it is on `read`, which runs no command. Ask a person \
                 on the card."
            ),
            Some(command) => format!(
                "Your slot does not name `{command}` as a command you may run. Ask a person on the card to allow it."
            ),
        });
    }
    Ok(Some(origin))
}

/// What is started for the first word of a command that may be run, or why nothing is. For an agent's, the program
/// that name was as its turn began; for anybody else, and by a turn begun by a daemon from before, what the system finds.
pub fn found(origin: Option<&Origin>, command: &str) -> Result<Found, String> {
    let Some(bare) = origin.and_then(|origin| origin.bare.as_ref()) else { return Ok(Found::default()) };
    match bare.starts_now(command) {
        Ok(program) => Ok(Found { program, path: Some(bare.path.clone()) }),
        Err(why) => Err(not_started(command, &why)),
    }
}

/// Why nothing was started for the bare name `command`, and what to do.
fn not_started(command: &str, why: &Refused) -> String {
    let named = "Ask a person on the card to name it for you with its path";
    match why {
        Refused::Another(at) => format!(
            "`{command}` was not started: what is at `{}` is not the file that was there as your turn began. If it \
             was installed again since, it goes with your next turn.",
            at.display()
        ),
        Refused::NotHeld(why) => format!(
            "`{command}` was not started: behind your wall it could not be kept as the program it is, since {why}. \
             Ask a person on the card to let you read the folder it is kept in, where it is not shown to you, or to \
             name it for you with the path of the program itself."
        ),
        Refused::InItsOwn(at) => format!(
            "`{command}` was not started: it is at `{at}`, where you can put a program yourself, and nothing is \
             found there by its bare name. {named}, `{at}`.",
            at = at.display()
        ),
        Refused::Nowhere => format!(
            "`{command}` was not started: it was in no folder of the `PATH` your turn began with. One installed \
             since goes with your next turn. Is it in a folder of the project, as `.venv/bin/{command}` would be? \
             {named}."
        ),
    }
}

/// The private wrapper entry points run before the normal runtime exists.
pub fn internal(name: &str) -> Result<(), String> {
    if Origin::here()?.is_some() {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?
            .block_on(check(name, None))?;
    }
    Ok(())
}
