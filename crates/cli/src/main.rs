//! The one binary.
//!
//! It is the daemon (`serve`), the thing that keeps the daemon running
//! (`up`), and the command-line client that people and agents use to act on
//! the factory. One binary means one thing to install and no version skew
//! between the daemon and the tool that talks to it.

mod activated;
mod applied;
// How the command line reads its words came out of this crate when it was at its ceiling
// (`manual::args`), and is offered here under the name it had.
use manual::args;
// Half the command families came out of this crate when it was at its ceiling (card 1134), with the client they
// ask through (`commanded::client`) and what they print with (`commanded::shown`), and are offered here under the
// names they had.
use commanded::{
    analysed, answered, automated, behaved, channels, client, compare, designed, devices, elevated, emojied,
    environs, extensions, external, flagged, follows, granted, held, inbox, memory, noted, profiled, ran,
    reacted, signins, topics, workspaces,
};
mod asked;
mod attached;
mod begunsteps;
mod bots;
mod callers;
mod checked;
mod coded;
mod collab;
mod committed;
mod conducted;
mod connected;
mod created;
mod credential;
mod docs;
mod drafted;
mod drained;
mod earlier;
mod examples;
mod files;
mod folders;
mod formed;
mod gitseen;
mod gone;
mod grouped;
mod histories;
mod installed;
mod issuers;
mod keymapped;
mod kinded;
mod launch;
mod launched;
mod measured;
mod membered;
mod members;
mod moved;
mod opened;
mod outlined;
mod pairing;
mod parted;
mod pathed;
mod piped;
mod profiles;
mod records;
mod removed;
mod repack;
mod resourced;
mod routed;
mod sent;
mod serve;
mod settled;
mod site;
mod sought;
mod spent;
mod stopped;
mod store;
mod studied;
mod tabled;
mod templated;
mod trash;
mod treed;
mod typecmd;
mod unboarded;
mod unpack;
mod withdrawn;
mod work;

use std::process::ExitCode;

use args::Args;
use client::Client;

fn main() -> ExitCode {
    // Started by the daemon as the wrapper of a program it starts
    // (`hosting::wrapped`): asked of nobody, and read before anything
    // else, since what follows the word is another program's command
    // line and none of it is this one's to understand, or to refuse for
    // not being text.
    let mut raw = std::env::args_os().skip(1);
    if raw.next().is_some_and(|word| word == hosting::wrapped::WRAPS) {
        if let Err(why) = launch::internal(hosting::wrapped::WRAPS) {
            return usage(&why);
        }
        let words: Vec<std::ffi::OsString> = raw.collect();
        return ExitCode::from(hosting::wrapped::wraps(&words).clamp(0, 255) as u8);
    }
    // Or as what keeps the factory's unit of the system's service manager there (`hosting::memory`).
    if std::env::args_os().nth(1).is_some_and(|word| word == hosting::memory::HOLDS) {
        return ExitCode::from(hosting::memory::holds().clamp(0, 255) as u8);
    }
    // And so whatever this process starts from here on may be wrapped by
    // this program started again.
    hosting::wrapped::answers();
    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(_) if std::env::args().nth(1).as_deref() == Some("install") => {
            return usage("An option needs a value. Nothing was installed.");
        }
        Err(message) => return usage(&message),
    };
    if let Some(folder) = args.value("config") {
        if folder.is_empty() {
            return usage("`--config` needs a folder");
        }
        brand::set_config_dir(folder.into());
    }
    // How many threads the work is done on is said before there are any
    // (`serve::workers`): the runtime is made here and not for us.
    let workers = match serve::workers(&args) {
        Ok(workers) => workers,
        Err(message) => return usage(&message),
    };
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(workers).enable_all().build();
    match runtime {
        Ok(runtime) => {
            let done = runtime.block_on(run(args));
            wound_up(runtime);
            done
        }
        Err(err) => {
            eprintln!("error: this program could not start its threads: {err}");
            ExitCode::FAILURE
        }
    }
}

/// How long work still under way off the runtime's threads is waited for
/// as the program ends, once what it was asked has been done.
const ENDING: std::time::Duration = std::time::Duration::from_secs(10);

/// Ends the runtime, waiting for work still under way on its blocking
/// threads for [`ENDING`] at most. Dropped, a runtime waits for that work
/// however long it takes, and a daemon that had said it was stopping could
/// go on as a process with its keeper waiting on it, answering nothing and
/// saying nothing (card 1333): work that is still under way at the bound
/// is cut off, as a stop of the whole machine would cut it, and said.
fn wound_up(runtime: tokio::runtime::Runtime) {
    let began = std::time::Instant::now();
    runtime.shutdown_timeout(ENDING);
    if began.elapsed() >= ENDING {
        eprintln!(
            "warning: work of this program's was still under way {} s after it was done, and was cut off as it ended",
            ENDING.as_secs()
        );
    }
}

/// Runs the command, and refuses it where it was given a flag it never
/// asked for: before anything was sent, where it sends anything (the
/// client asks first), and otherwise as it ends. Said once, as a mistake
/// in what was typed. A command that failed before it came to read all
/// it takes said why, and is not said to take none of what it did not
/// come to.
async fn run(args: Args) -> ExitCode {
    let done = act(&args).await;
    let heed = args.heed();
    let refused = match heed.refused() {
        Some(refusal) => Some(refusal),
        None if done == ExitCode::SUCCESS => heed.check().err(),
        None => None,
    };
    match refused {
        None => done,
        Some(refusal) => usage(&refusal),
    }
}

async fn act(args: &Args) -> ExitCode {
    // What only prints is refused before it prints, as the rest are.
    let prints = matches!(args.word(0), None | Some("help" | "version"));
    if prints && args.heed().check().is_err() {
        return ExitCode::from(2);
    }
    let Some(command) = args.word(0) else {
        println!("{}", manual::overview());
        return ExitCode::SUCCESS;
    };
    let starts = match command {
        // Neither has a help of its own: with `--help` they start as without it.
        "serve" | "up" => true,
        // Any other prints its help and ends.
        _ if args.has("help") => false,
        "desktop" | "install" => true,
        "open" => !args.has("link"),
        "resource" | "resources" => args.has("open"),
        _ => false,
    };
    if starts && let Err(why) = launch::check(command, None).await {
        return usage(&why);
    }
    match command {
        "serve" => return serve::serve(args).await,
        "up" => return serve::up(args).await,
        // Asked of a factory that is stopped, and done to its files.
        "repack" if !args.has("help") => return repack::repack(args),
        "apart" if !args.has("help") => return moved::apart(args).await,
        // Laying behaviours out is a matter of their text and nobody's daemon.
        // A program of its own, which a behaviour hosts: it talks to no daemon.
        "store" if !args.has("help") => return store::store(args).await,
        // The same, for a folder served as plain files (a static site's builder).
        "site" if !args.has("help") => return site::site(args).await,
        // Asked by git, of a step that sends a branch as a key the factory
        // keeps: it talks to no daemon either.
        "credential" if !args.has("help") => return credential::credential(args),
        // What is on this device, whichever of it is running: asked of the
        // list the factories keep, not of a daemon.
        "profiles" | "env" | "environments" if !args.has("help") => return profiles::list(args).await,
        // A profile started over: asked of the list and of its folder, not of the daemon this would talk to.
        "profile" if !args.has("help") && !matches!(args.word(1), Some("set" | "unset")) => {
            return match args.word(1) {
                Some("reset") => profiles::reset(args).await,
                _ => {
                    eprintln!(
                        "error: `{} profile` does: reset <name>, set <name> <value>, unset <name>. `{} profiles` lists them",
                        brand::CLI,
                        brand::CLI
                    );
                    ExitCode::from(2)
                }
            };
        }
        // What an issuer does (a key made, a statement signed): of a file of this machine, asking no daemon.
        "issuer" | "issuers" if !args.has("help") && matches!(args.word(1), Some("keypair" | "sign")) => {
            return ended(args, issuers::local(args));
        }
        // A program written out as pages, which asks no daemon either.
        "docs" if !args.has("help") => return docs::docs(args).await,
        // The window, started on its own, and a release checked and put in place: done here, of no daemon.
        "desktop" if !args.has("help") => return ended(args, launched::desktop(args)),
        "install" if !args.has("help") => return ended(args, installed::install(args)),
        // Measure checks the child argv itself before looking up repository metadata.
        "measure" if !args.has("help") => return measured::measure(args).await,
        "help" => {
            return match args.word(1) {
                // Every command, its flags and the topics, as values.
                None if args.has("json") => {
                    println!("{:#}", manual::commands::described());
                    ExitCode::SUCCESS
                }
                None => {
                    println!("{}", manual::overview());
                    ExitCode::SUCCESS
                }
                // One topic as a value, as the API answers it (`GET /api/about/help/{name}`).
                Some(topic) if args.has("json") => match manual::commands::topic_said(topic) {
                    Some(said) => {
                        println!("{said:#}");
                        ExitCode::SUCCESS
                    }
                    None => usage(&format!(
                        "there is no help on `{topic}`; `{} help` lists every command",
                        brand::CLI
                    )),
                },
                Some(topic) => match manual::topic(topic) {
                    Some(text) => {
                        println!("{text}");
                        ExitCode::SUCCESS
                    }
                    None => usage(&format!(
                        "there is no help on `{topic}`; `{} help` lists every command",
                        brand::CLI
                    )),
                },
            };
        }
        "version" => {
            // This program, which is not always the one a running daemon
            // is: `status` says that one.
            if args.has("json") {
                let said = serde_json::json!({
                    "program": brand::CLI, "product": brand::DISPLAY, "version": api::place::version(),
                    "reads": api::place::said(),
                });
                println!("{said:#}");
                return ExitCode::SUCCESS;
            }
            // A nightly says which night and which commit it is.
            println!("{} {}", brand::DISPLAY, api::place::version());
            println!("{}", api::place::said());
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    if args.has("help") {
        println!("{}", manual::topic(command).unwrap_or_else(manual::overview));
        return ExitCode::SUCCESS;
    }

    if command == "agent" && matches!(args.word(1), Some("join" | "place")) && args.has("app") {
        return ended(args, pairing::local(args).await);
    }
    let mut client = match Client::new(args) {
        Ok(client) => client,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    let outcome = match command {
        "open" if matches!(args.word(1), Some("mockup" | "page" | "site")) => {
            opened::way(&client, args).await
        }
        "open" => opened::open(&client, args).await,
        "status" => work::status(&client).await,
        "down" => work::down(&client, args).await,
        "register" => opened::register(&mut client, args).await,
        "login" => opened::login(&client, args).await,
        "logout" => work::logout(&client, args).await,
        "whoami" => work::whoami(&client).await,
        "elevate" => elevated::elevate(&client, args).await,
        "elevations" => elevated::elevations(&client, args).await,
        "terminals" => elevated::terminals(&client, args).await,
        "project" | "projects" => work::project(&client, args).await,
        "setup" | "setups" => commanded::setupkept::setup(&client, args).await,
        "profile" => profiles::change(&client, args).await,
        "git" => committed::git(&client, args).await,
        "file" | "files" => files::file(&client, args).await,
        "workspace" | "workspaces" => workspaces::workspace(&client, args).await,
        "fleet" => work::fleet(&client, args).await,
        "apply" => work::apply(&client, args).await,
        "processes" => work::processes(&client, args).await,
        "process" => work::process(&client, args).await,
        "stop" => work::stop(&client, args).await,
        "work" => held::work(&client, args).await,
        "runs" => ran::runs(&client, args).await,
        "run" => ran::run(&client, args).await,
        "logs" => ran::logs(&client, args).await,
        "memory" => memory::run(&client, args).await,
        "trash" => trash::trash(&client, args).await,
        "actions" => work::actions(&client, args).await,
        "channel" | "channels" => channels::channel(&client, args).await,
        "factory" => commanded::factoried::factory(&client, args).await,
        "clock" => commanded::factoried::clock(&client, args).await,
        "bots" if matches!(args.word(1), Some("history" | "holds" | "off" | "on")) => {
            commanded::spoken::bots(&client, args).await
        }
        "bots" => bots::bots(&client).await,
        "conductor" | "conductors" => conducted::conductor(&client, args).await,
        "offer" | "offers" => conducted::offer(&client, args).await,
        "tour" => conducted::offered(&client, args, "tutorial").await,
        "begin" => conducted::offered(&client, args, "template").await,
        "read" => channels::read(&client, args).await,
        "post" => channels::post(&client, args).await,
        "attachment" => attached::attachment(&client, args).await,
        "inbox" => inbox::inbox(&client, args).await,
        "to" => inbox::to(&client, args).await,
        "saved" | "save" | "unsave" => inbox::saved(&client, args).await,
        "grant" | "grants" => granted::grant(&client, args).await,
        "react" => reacted::react(&client, args, true).await,
        "unreact" => reacted::react(&client, args, false).await,
        "reactions" => reacted::reactions(&client, args).await,
        "decide" => answered::decide(&client, args).await,
        "emoji" => emojied::emoji(&client, args).await,
        "note" => noted::note(&client, args).await,
        "ask" => asked::ask(&client, args).await,
        "asked" => asked::asked(&client, args).await,
        "approve" => asked::decide(&client, args, true).await,
        "decline" => asked::decide(&client, args, false).await,
        "working" => pathed::working(&client, args).await,
        "board" => collab::board(&client, args).await,
        "record" | "records" => records::record(&client, args).await,
        "table" | "tables" => tabled::table(&client, args).await,
        "automation" | "automations" => automated::automation(&client, args).await,
        "page" | "pages" if args.word(1) == Some("preview") => {
            commanded::seldom::preview(&client, args).await
        }
        "page" | "pages" => topics::page(&client, args).await,
        "about" => commanded::seldom::about(&client, args).await,
        "study" => studied::study(&client, args).await,
        "follow" => follows::follow(&client, args, true).await,
        "unfollow" => follows::follow(&client, args, false).await,
        "following" => follows::following(&client).await,
        "agent" | "agents" => collab::agent(&client, args).await,
        "search" => sought::search(&client, args).await,
        "history" => histories::history(&client, args).await,
        "events" => collab::events(&client, args).await,
        "emit" => collab::emit(&client, args).await,
        "insights" => measured::insights(&client, args).await,
        "api" => sent::api(&client, args).await,
        "metrics" => collab::metrics(&client, args).await,
        "compare" | "comparisons" => compare::compare(&client, args).await,
        "blueprint" | "blueprints" => behaved::behaviour(&client, args).await,
        "example" | "examples" => examples::example(&client, args).await,
        "telemetry" => commanded::telemetried::telemetry(&client, args).await,
        "services" => match args.word(1) {
            Some("log") => commanded::watched::log(&client, args).await,
            None => collab::services(&client).await,
            Some(other) => Err(format!(
                "`services {other}` is not a command: `services` lists what runs, and `services log <name>` says \
                 what one printed"
            )),
        },
        "device" | "devices" => devices::device(&client, args).await,
        "names" | "name" => devices::names(&client, args).await,
        "extension" | "extensions" | "package" | "packages" => extensions::extension(&client, args).await,
        "signin" | "signins" => signins::signin(&client, args).await,
        "secret" | "secrets" => signins::secret(&client, args).await,
        "caller" | "callers" => callers::caller(&client, args).await,
        "issuer" | "issuers" => issuers::issuer(&client, args).await,
        "form" | "forms" => formed::form(&client, args).await,
        "invite" | "key" | "keys" | "give" => collab::admin(&client, args).await,
        "group" | "groups" => grouped::group(&client, args).await,
        "member" | "members" => members::member(&client, args).await,
        "flag" | "flags" => flagged::run(&client, args).await,
        "pipeline" | "pipelines" => piped::run(&client, args).await,
        "connect" => connected::run(&client, args).await,
        "folders" | "folder" => folders::folders(&client, args).await,
        "settings" => settled::run(&client, args).await,
        "part" => parted::run(&client, args).await,
        "design" => designed::run(&client, args).await,
        "keymap" => keymapped::run(&client, args).await,
        "theme" | "themes" => commanded::themed::theme(&client, args).await,
        "appearance" => commanded::themed::appearance(&client, args).await,
        "code" => coded::run(&client, args).await,
        // The door over standard input and output is a crate of its own (`mcp`), handed what it needs of this program.
        "resource" | "resources" => resourced::resource(&client, args).await,
        "storage" => commanded::storage::storage(&client, args).await,
        "tree" => treed::tree(&client, args).await,
        "type" | "types" => typecmd::types(&client, args).await,
        "mcp" => match args.heed().check() {
            Ok(()) => {
                mcp::serve(mcp::Asked {
                    agent: client.agent.clone(),
                    url: client.url.clone(),
                    version: api::place::version(),
                    refused: manual::offered::refused,
                })
                .await
            }
            Err(why) => Err(why),
        },
        other => return usage(&format!("`{other}` is not a command; `{} help` lists them", brand::CLI)),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        // A flag refused is said once, as `run` says it.
        Err(message) if args.heed().refused().as_ref() == Some(&message) => ExitCode::FAILURE,
        Err(message) => {
            if !message.is_empty() {
                eprintln!("error: {message}");
            }
            ExitCode::FAILURE
        }
    }
}

/// How a command that asks no daemon ends: said once where it failed, and a
/// flag refused left for `run` to say.
fn ended(args: &Args, done: Result<(), String>) -> ExitCode {
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) if args.heed().refused().as_ref() == Some(&message) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn usage(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::from(2)
}
