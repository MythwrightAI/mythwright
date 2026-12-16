//! `issuer`: the services outside the factory's owner names, by key, to say
//! who somebody is (`people::issuers`, decision 0038).
//!
//! `list`, `add`, `remove` and `cut` ask the daemon. `keypair` and `sign` ask
//! nobody: they are what an issuer does, for whoever writes one or tries
//! the door, and the private key they use is a file of this machine,
//! never a word of the command.

use std::path::Path;

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode, table};
use crate::work::{list, show, text};

/// The words of a list field, joined.
fn joined(value: &Value) -> String {
    let all: Vec<&str> = list(value).iter().filter_map(Value::as_str).collect();
    if all.is_empty() { "nothing".to_string() } else { all.join(", ") }
}

/// What taking access away came to, in a sentence.
fn ended(answer: &Value) -> String {
    let sessions = answer["sessions"].as_u64().unwrap_or_default();
    let keys = list(&answer["withdrawn"]).len();
    let stopped = list(&answer["stopped"]).len();
    let mut said = format!("{sessions} session(s) ended, {keys} key(s) withdrawn");
    if stopped > 0 {
        said.push_str(&format!(", {stopped} process(es) they applied stopped"));
    }
    for left in list(&answer["left"]) {
        said.push_str(&format!("\n{} could not be stopped: {}", text(left, "id"), text(left, "why")));
    }
    said
}

/// `issuer list | add <name> --key K --vouch W [--session 1d] | remove <name> | cut <name> <account> [--not]`.
pub async fn issuer(client: &Client, args: &Args) -> Result<(), String> {
    let cli = brand::CLI;
    match args.word(1) {
        None | Some("list") => {
            let found = client.get("/api/issuers").await?;
            show(client, &found, || {
                let rows: Vec<Vec<String>> = list(&found["issuers"])
                    .iter()
                    .map(|one| {
                        let cut = list(&one["cut"]).len();
                        vec![
                            text(one, "name").into(),
                            format!("{} key(s)", list(&one["keys"]).len()),
                            format!("vouches for {}", joined(&one["vouches"])),
                            format!(
                                "sessions last {}",
                                kernel::duration::format(one["session"].as_u64().unwrap_or(0))
                            ),
                            if cut > 0 { format!("{cut} cut off") } else { String::new() },
                        ]
                    })
                    .collect();
                let mut head = format!("this factory's id for issuers: {}", text(&found, "audience"));
                for one in list(&found["issuers"]).iter().filter(|one| one["refused"].is_string()) {
                    head.push_str(&format!(
                        "\n{} is not believed: {}",
                        text(one, "name"),
                        text(one, "refused")
                    ));
                }
                match rows.is_empty() {
                    true => format!("{head}\nno issuer is named. `{cli} help issuer` says how one is"),
                    false => format!("{head}\n{}", table(&rows)),
                }
            });
            Ok(())
        }
        Some("add") => {
            let name = args.need(2, "the issuer's name, such as `acme`")?;
            let keys = args.values("key");
            let vouches = args.values("vouch");
            let mut body = json!({ "keys": keys, "vouches": vouches });
            if let Some(session) = args.value("session") {
                body["session"] = json!(session);
            }
            let path = format!("/api/issuers/{}", encode(name));
            let made = client.call(reqwest::Method::PUT, &path, Some(body)).await?;
            show(client, &made, || {
                let first = match made["made"].as_bool() {
                    Some(true) => {
                        format!("{name} is named, and vouches for {}", joined(&made["issuer"]["vouches"]))
                    }
                    _ => format!(
                        "{name} is said again, and vouches for {}: {}",
                        joined(&made["issuer"]["vouches"]),
                        ended(&made)
                    ),
                };
                format!(
                    "{first}\nGive it this factory's id, which what it signs for here says: {}",
                    text(&made, "audience")
                )
            });
            Ok(())
        }
        Some("remove") => {
            let name = args.need(2, "the issuer's name")?;
            let gone =
                client.call(reqwest::Method::DELETE, &format!("/api/issuers/{}", encode(name)), None).await?;
            show(client, &gone, || format!("{name} is gone, and signs nobody in: {}", ended(&gone)));
            Ok(())
        }
        Some("cut") => {
            let name = args.need(2, "the issuer's name")?;
            let account = args.need(3, "the account, by its id or its address")?;
            let back = args.has("not");
            let path = format!("/api/issuers/{}/cut/{}", encode(name), encode(account));
            let method = if back { reqwest::Method::DELETE } else { reqwest::Method::PUT };
            let done = client.call(method, &path, None).await?;
            show(client, &done, || match back {
                true => format!("{account} signs in by the word of {name} again"),
                false => {
                    format!("{account} is cut off from signing in by the word of {name}: {}", ended(&done))
                }
            });
            Ok(())
        }
        Some(other) => Err(format!(
            "`issuer {other}` is not a command; there are `list`, `add <name>`, `remove <name>`, `cut <name> \
             <account>`, `keypair --out <file>` and `sign --from <file>`"
        )),
    }
}

/// `issuer keypair --out <file>` and `issuer sign --from <file> --for <id> --subject S --name N [--email E] [--within 5m]`:
/// what an issuer does, asking no daemon.
pub fn local(args: &Args) -> Result<(), String> {
    match args.word(1) {
        Some("keypair") => {
            let out = args.value("out").ok_or_else(|| {
                "missing `--out <file>`: where the private key is written, readable by you alone".to_string()
            })?;
            let seed = people::issuers::new_seed();
            let signer = people::issuers::seed_of(&seed).map_err(|err| err.message)?;
            link::own::write_private(Path::new(out), seed.as_bytes())
                .map_err(|why| format!("{out} could not be written: {why}"))?;
            println!("{}", people::stated::key_text(&signer.public()));
            eprintln!(
                "That is the public key, which the factory's owner names the issuer with (`{} issuer add <name> \
                 --key <it>`). The private key is in {out}: keep it as a password.",
                brand::CLI
            );
            Ok(())
        }
        Some("sign") => {
            let from =
                args.value("from").ok_or_else(|| "missing `--from <file>`: the private key".to_string())?;
            let audience = args.value("for").ok_or_else(|| {
                format!(
                    "missing `--for <id>`: the factory's id for issuers, which `{} issuer list` says",
                    brand::CLI
                )
            })?;
            let subject =
                args.value("subject").ok_or_else(|| "missing `--subject <id>`: whom it says".to_string())?;
            let name = args
                .value("name")
                .ok_or_else(|| "missing `--name <name>`: what they are called".to_string())?;
            let email = args.value("email").map(str::to_string);
            let within = args.value("within").unwrap_or("5m");
            let lives = kernel::duration::parse(within)
                .map_err(|why| format!("`{within}` is not how long the statement lives: {why}"))?;
            let seed =
                std::fs::read_to_string(from).map_err(|why| format!("{from} could not be read: {why}"))?;
            let signer = people::issuers::seed_of(&seed).map_err(|err| err.message)?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|since| since.as_secs() as i64)
                .unwrap_or_default();
            let said = people::stated::Said {
                aud: audience.to_string(),
                sub: subject.to_string(),
                name: name.to_string(),
                email,
                iat: now,
                exp: now + (lives / 1000) as i64,
                nonce: kernel::id::secret(),
            };
            println!("{}", people::stated::write(&signer, &said));
            Ok(())
        }
        _ => Err(format!(
            "`{} issuer` does `keypair` and `sign` here; `{} help issuer`",
            brand::CLI,
            brand::CLI
        )),
    }
}
