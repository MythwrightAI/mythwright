//! A block run: what is asked first, where it runs, and what is kept of it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use extensions::runners::{Gpu, Limits, Runner};
use hosting::{Shown, Walls};
use kernel::principal::own;
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::Ran;
use crate::asked::{self, Ask, Asking, Before};
use crate::kept::{self, Outcome, Row};
use crate::limited::{self, Ended, Held};

/// What is asked to be run.
#[derive(Clone, Debug, Default)]
pub struct Asked {
    /// The page: `topic:<id>`, or `file:<project>:<path>`.
    pub page: String,
    /// Which of its blocks that name their language, from nought.
    pub block: usize,
    /// The block as it is written now, where it is being written (a page
    /// in a browser, not saved yet), with its language; nothing to run it
    /// as the page keeps it.
    pub code: Option<String>,
    pub language: Option<String>,
    /// What the asker answered yes to, of what is asked once (`open`, `gpu`, `theirs`).
    pub allow: Vec<String>,
    /// A shorter time than its runner's, in seconds.
    pub seconds: Option<u64>,
    /// The hidden tests to run it with, by their name, where they are not
    /// the ones its fence names as the page keeps it (a fence being written).
    pub tests: Option<String>,
}

/// The most a block may hold, in bytes.
const LONGEST: usize = 256 * 1024;
/// How long the system is given to say which GPU it has.
const NAMING: Duration = Duration::from_secs(5);

/// Where a run is to be done.
enum Place {
    Walled(Walls),
    /// With no wall, and why there is none.
    Open(String),
}

/// The devices a GPU is, as they are on this machine.
fn devices(gpu: &Gpu) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for device in &gpu.devices {
        match device.strip_suffix('*') {
            Some(begins) => {
                let path = Path::new(begins);
                let (folder, name) = match begins.ends_with('/') {
                    true => (path, ""),
                    false => (
                        path.parent().unwrap_or(Path::new("/")),
                        path.file_name().and_then(|n| n.to_str()).unwrap_or(""),
                    ),
                };
                let mut each: Vec<PathBuf> = std::fs::read_dir(folder)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter(|entry| entry.file_name().to_string_lossy().starts_with(name))
                    .map(|entry| entry.path())
                    .collect();
                each.sort();
                found.extend(each);
            }
            None if Path::new(device).exists() => found.push(PathBuf::from(device)),
            None => {}
        }
    }
    found
}

/// Where a tool is found: a path it is named by, or along the daemon's path.
fn found(tool: &str) -> Option<PathBuf> {
    if Path::new(tool).components().count() > 1 {
        return Path::new(tool).is_file().then(|| PathBuf::from(tool));
    }
    let path = std::env::var_os("PATH");
    if cfg!(windows) {
        let endings = std::env::var("PATHEXT").ok();
        return hosting::named::found(tool, path.as_deref(), endings.as_deref());
    }
    // A file of that very name: what the system would start by it.
    std::env::split_paths(&path.unwrap_or_default())
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(tool))
        .find(|file| file.is_file())
}

/// Whether `runner` can run here, and why not in a sentence.
pub fn ready(runner: &Runner, gpu: &Gpu) -> std::result::Result<(), String> {
    if found(runner.tool()).is_none() {
        return Err(runner.missing_said());
    }
    if runner.gpu && devices(gpu).is_empty() {
        return Err(format!(
            "A block in {} runs on the GPU, and no GPU is given to programs on this machine (none of {} is here).",
            runner.languages.first().map_or("it", String::as_str),
            gpu.devices.join(", ")
        ));
    }
    Ok(())
}

fn hash(language: &str, code: &str) -> String {
    let digest = Sha256::digest(format!("{language}\n{code}").as_bytes());
    digest.iter().take(16).map(|byte| format!("{byte:02x}")).collect()
}

impl Ran {
    fn place(&self) -> Result<Place> {
        // Its block is the factory's, so there is nowhere else to send it.
        let instead = "a block is run only where its page is kept, so run it in a factory of your own";
        self.inner.hosting.may_start("a page's block of code", instead).map_err(Error::unavailable)?;
        match self.inner.hosting.walls() {
            Walls::Open => Ok(Place::Open("this factory was started holding no walls".into())),
            walls => match walls.can() {
                Ok(()) => Ok(Place::Walled(walls)),
                // A wall Linux could hold and does not is a failure, as an agent's is; elsewhere there is none to hold.
                Err(why) if cfg!(target_os = "linux") => Err(Error::unavailable(format!(
                    "A block is run behind a wall, and none can be held here: {why}."
                ))),
                Err(why) => Ok(Place::Open(why)),
            },
        }
    }

    /// The name of the GPU, asked of the system once.
    async fn gpu_name(&self, gpu: &Gpu) -> Option<String> {
        let named = gpu.named.clone();
        self.inner
            .gpu
            .get_or_init(|| async move {
                for way in &named {
                    let Some((program, args)) = way.split_first() else { continue };
                    let Some(program) = found(program) else { continue };
                    let mut command = tokio::process::Command::new(program);
                    command.args(args).stdin(std::process::Stdio::null()).kill_on_drop(true);
                    if let Ok(Ok(output)) = tokio::time::timeout(NAMING, command.output()).await {
                        let said = String::from_utf8_lossy(&output.stdout);
                        if let Some(line) = said.lines().map(str::trim).find(|line| !line.is_empty())
                            && output.status.success()
                        {
                            return Some(line.to_string());
                        }
                    }
                }
                None
            })
            .await
            .clone()
    }

    /// Whether running blocks is on, and how: each runner and whether it
    /// can run here, the limits, the wall, and what `by` allowed once.
    pub async fn status(&self, by: &Principal) -> Result<Value> {
        let runs = self.on()?;
        let runners: Vec<Value> = runs
            .runners
            .runners
            .iter()
            .map(|runner| {
                let why = ready(runner, &runs.runners.gpu).err();
                json!({
                    "name": runner.name, "languages": runner.languages, "gpu": runner.gpu, "tool": runner.tool(),
                    "ready": why.is_none(), "why": why, "limits": runner.limits(&runs.runners.limits),
                })
            })
            .collect();
        let wall = match self.place() {
            Ok(Place::Walled(_)) => json!({ "held": true }),
            Ok(Place::Open(why)) => json!({ "held": false, "why": why }),
            Err(err) => json!({ "held": false, "why": err.message, "refused": true }),
        };
        let gpu_ready =
            runs.runners.runners.iter().any(|runner| runner.gpu && ready(runner, &runs.runners.gpu).is_ok());
        let gpu = match gpu_ready {
            true => self.gpu_name(&runs.runners.gpu).await,
            false => None,
        };
        let actor = by.actor();
        let allowed = self
            .inner
            .journal
            .db()
            .call(move |connection| {
                Ok((kept::allowed(connection, &actor, "open")?, kept::allowed(connection, &actor, "gpu")?))
            })
            .await?;
        Ok(json!({
            "package": runs.package,
            "runners": runners,
            "limits": runs.runners.limits,
            "wall": wall,
            "gpu": gpu,
            "allowed": { "open": allowed.0, "gpu": allowed.1 },
            "may": Ran::may_run(&runs, by).is_ok(),
        }))
    }

    /// The last run of each of `page`'s blocks, as its project keeps them for `by`.
    pub async fn runs(&self, page: &str, by: &Principal) -> Result<Value> {
        self.on()?;
        let page = self.page(page, by).await?;
        let (id, project, asker) = (page.id.clone(), page.project.clone(), by.actor());
        let (rows, shown) = self
            .inner
            .journal
            .db()
            .call(move |connection| {
                Ok((kept::of_page(connection, &id)?, kept::shown(connection, project.as_deref())?))
            })
            .await?;
        let mut said = Vec::new();
        for row in kept::shown_to(rows, &shown, &asker) {
            let who = self.who(&row.by).await;
            said.push(kept::said(&row, &who));
        }
        Ok(json!({ "page": page.id, "shown": shown, "runs": said }))
    }

    pub(crate) async fn who(&self, actor: &str) -> String {
        let source = Source { actor: Some(actor.to_string()), ..Source::default() };
        studio::history::who(&self.inner.studio.identity, &source).await
    }

    /// Runs a block, as `by`: its run as it is kept, or what `by` is to be
    /// asked first (`asks`, `said`), in which case nothing ran.
    pub async fn run(&self, asked: Asked, by: &Principal) -> Result<Value> {
        let runs = self.on()?;
        Ran::may_run(&runs, by)?;
        let page = self.page(&asked.page, by).await?;
        let runs = self.on_for(page.project.as_deref())?;
        Ran::may_run(&runs, by)?;
        page.not_a_part()?;
        let kept_block = crate::blocks::nth(&page.text, asked.block);
        let (language, code) = match (&asked.code, &asked.language, &kept_block) {
            (Some(code), Some(language), _) => (language.trim().to_lowercase(), code.clone()),
            // Code sent alone is the block as somebody has it now, in the language the page keeps it in.
            (Some(code), None, Some(block)) => (block.language.clone(), code.clone()),
            (Some(_), None, None) => {
                return Err(Error::invalid("Say the block's `language` with its `code`."));
            }
            (None, _, Some(block)) => (block.language.clone(), block.code.clone()),
            (None, _, None) => {
                return Err(Error::not_found(format!(
                    "{} has no block {} that names its language: it has {}, counted from nought.",
                    page.id,
                    asked.block,
                    crate::blocks::fenced(&page.text).len()
                )));
            }
        };
        let tests = self.tests_for(&page, &asked).await?;
        if code.len() > LONGEST {
            return Err(Error::invalid(format!("A block run here holds at most {LONGEST} bytes.")));
        }
        let runner = runs.runners.of(&language).cloned().ok_or_else(|| {
            let all: Vec<&str> = runs
                .runners
                .runners
                .iter()
                .flat_map(|runner| runner.languages.first())
                .map(String::as_str)
                .collect();
            Error::invalid(format!("No runner here runs `{language}`: blocks in {} are run.", all.join(", ")))
        })?;
        ready(&runner, &runs.runners.gpu).map_err(Error::invalid)?;
        let place = self.place()?;
        let actor = by.actor();
        // A block as the page keeps it is of whoever wrote the page; one sent as it is being written that the page
        // does not keep yet is the asker's, typed there. Hidden tests somebody else kept run with it as the asker too,
        // unread, so they are asked of once for each text of them.
        let block_theirs = asked::theirs(&actor, page.writers.as_deref())
            && crate::blocks::fenced(&page.text).iter().any(|block| block.code == code);
        let tests_theirs = tests.as_ref().filter(|tests| tests.by != actor).map(|tests| tests.tests.as_str());
        let theirs_text: Vec<&str> =
            [block_theirs.then_some(code.as_str()), tests_theirs].into_iter().flatten().collect();
        let theirs_word = format!("theirs:{}:{}", page.id, hash(&language, &theirs_text.join("\n")));
        let answered = |ask: Ask| asked.allow.iter().any(|word| word == ask.word());
        let (who, words) =
            (actor.clone(), [Ask::Open.word().to_string(), Ask::Gpu.word().to_string(), theirs_word.clone()]);
        let had = self
            .inner
            .journal
            .db()
            .call(move |connection| {
                let mut had = [false; 3];
                for (at, word) in words.iter().enumerate() {
                    had[at] = kept::allowed(connection, &who, word)?;
                }
                Ok(had)
            })
            .await?;
        let asking = Asking {
            agent: by.kind != PrincipalKind::User,
            walled: matches!(place, Place::Walled(_)),
            gpu: runner.gpu,
            theirs: !theirs_text.is_empty(),
            allowed_open: had[0] || answered(Ask::Open),
            allowed_gpu: had[1] || answered(Ask::Gpu),
            allowed_theirs: had[2] || answered(Ask::Theirs),
        };
        match asked::before(asking) {
            Before::Ask(ask) => {
                let why = match &place {
                    Place::Open(why) => why.clone(),
                    Place::Walled(_) => String::new(),
                };
                let mut said = ask.said(&why);
                if ask == Ask::Theirs && tests_theirs.is_some() {
                    said.push_str(
                        " Its hidden tests, which somebody else kept and you do not see, run with it.",
                    );
                }
                return Ok(json!({ "asks": ask.word(), "said": said }));
            }
            Before::Refuse(said) => return Err(Error::denied(said)),
            Before::Run => {}
        }
        // What they answered yes to now is kept, so that it is asked once.
        let mut allowing = Vec::new();
        if answered(Ask::Open) && !had[0] && !asking.walled {
            allowing.push(Ask::Open.word().to_string());
        }
        if answered(Ask::Gpu) && !had[1] && runner.gpu {
            allowing.push(Ask::Gpu.word().to_string());
        }
        if answered(Ask::Theirs) && !had[2] && asking.theirs {
            allowing.push(theirs_word);
        }
        if !allowing.is_empty() && !asking.agent {
            self.allow(&actor, allowing).await?;
        }

        let _turn =
            self.inner.at_once.acquire().await.map_err(|_| Error::unavailable("The daemon is stopping."))?;
        let mut limits = runner.limits(&runs.runners.limits);
        if let Some(seconds) = asked.seconds.filter(|seconds| *seconds > 0) {
            limits.seconds = limits.seconds.min(seconds);
        }
        let gpu = match runner.gpu {
            true => self.gpu_name(&runs.runners.gpu).await.or_else(|| Some("a GPU".into())),
            false => None,
        };
        let program = match &tests {
            Some(tests) => crate::tested::joined(&code, &tests.tests),
            None => code.clone(),
        };
        let mut outcome = self.execute(&runner, &runs.runners.gpu, &limits, &program, &place).await?;
        outcome.gpu = gpu;
        // What is kept of a run with hidden tests is read by whoever reads the page: never a line of the tests.
        if let Some(tests) = &tests {
            outcome.output = crate::tested::hidden(&outcome.output, &tests.tests);
            outcome.errors = crate::tested::hidden(&outcome.errors, &tests.tests);
            let well = outcome.stage == "run" && outcome.stopped.is_none() && outcome.exit == Some(0);
            outcome.tests = Some(crate::tested::counted(&tests.name, &outcome.output, &outcome.errors, well));
        }
        let row = Row {
            page: page.id.clone(),
            block: asked.block as i64,
            by: actor.clone(),
            project: page.project.clone(),
            language,
            code,
            at: self.inner.journal.now_ms(),
            outcome,
        };
        let shown = self.shown_of(page.project.clone()).await?;
        // Heard as the page is read, or by who ran it alone, as its project keeps runs.
        let takes = match shown.as_str() {
            "own" => Some(own(&actor)),
            _ => page.takes.clone(),
        };
        let data = json!({
            "page": row.page, "block": row.block, "by": row.by, "project": row.project,
            "exit": row.outcome.exit, "ms": row.outcome.ms, "stopped": row.outcome.stopped.is_some(),
        });
        let source = Source::actor(actor.clone()).taking(takes.as_deref());
        let written = row.clone();
        self.inner
            .journal
            .write(move |writing| {
                written.write(writing.transaction())?;
                writing.say_here("code.ran", source, data)?;
                Ok(())
            })
            .await?;
        let who = self.who(&actor).await;
        Ok(json!({ "run": kept::said(&row, &who) }))
    }

    async fn allow(&self, actor: &str, words: Vec<String>) -> Result<()> {
        let (actor, at) = (actor.to_string(), self.inner.journal.now_ms());
        self.inner
            .journal
            .write(move |writing| {
                for word in words {
                    if kept::allow(writing.transaction(), &actor, &word, at)? {
                        let source = Source::actor(actor.clone()).taking(Some(&own(&actor)));
                        writing.say_here("code.allowed", source, json!({ "who": actor, "what": word }))?;
                    }
                }
                Ok(())
            })
            .await?;
        Ok(())
    }

    async fn shown_of(&self, project: Option<String>) -> Result<String> {
        self.inner.journal.db().call(move |connection| kept::shown(connection, project.as_deref())).await
    }

    /// How `project` keeps the last run of each block: `all` or `own`.
    pub async fn shown(&self, project: &str, by: &Principal) -> Result<Value> {
        by.require("projects:read")?;
        self.inner.studio.projects.get(project).await?;
        let shown = self.shown_of(Some(project.to_string())).await?;
        Ok(json!({ "project": project, "shown": shown }))
    }

    /// Sets how `project` keeps the last run of each block.
    pub async fn set_shown(&self, project: &str, shown: &str, by: &Principal) -> Result<Value> {
        by.require("projects:write")?;
        if !kept::SHOWN.contains(&shown) {
            return Err(Error::invalid(format!(
                "A project keeps the last run of each block for `all` who read its pages, or for who ran it alone \
                 (`own`); not `{shown}`."
            )));
        }
        self.inner.studio.projects.get(project).await?;
        let answer = json!({ "project": project, "shown": shown });
        let (project, shown_now, actor) = (project.to_string(), shown.to_string(), by.actor());
        let said = answer.clone();
        self.inner
            .journal
            .write(move |writing| {
                if kept::set_shown(writing.transaction(), &project, &shown_now)? {
                    writing.say_here("code.shown", Source::actor(actor), said)?;
                }
                Ok(())
            })
            .await?;
        Ok(answer)
    }

    /// Writes the block into a scratch folder of its own, builds it there
    /// where its runner builds, runs it, and takes the folder away.
    async fn execute(
        &self,
        runner: &Runner,
        gpu: &Gpu,
        limits: &Limits,
        code: &str,
        place: &Place,
    ) -> Result<Outcome> {
        let name = kernel::id::new("run", self.inner.journal.now_ms());
        let folder = self.inner.scratch.join(&name);
        let (work, own_home) = (folder.join("work"), folder.join("home"));
        std::fs::create_dir_all(&work)?;
        std::fs::create_dir_all(&own_home)?;
        std::fs::write(work.join(&runner.file), code)?;
        let done = self.steps(runner, gpu, limits, &work, &own_home, place).await;
        let _ = std::fs::remove_dir_all(&folder);
        done
    }

    async fn steps(
        &self,
        runner: &Runner,
        gpu: &Gpu,
        limits: &Limits,
        work: &Path,
        own_home: &Path,
        place: &Place,
    ) -> Result<Outcome> {
        let walled = matches!(place, Place::Walled(_));
        // Behind a wall its own home is where the home of whoever runs the daemon is; with none, it is told its own.
        let home = match (walled, &self.inner.home) {
            (true, Some(home)) => home.clone(),
            _ => own_home.to_path_buf(),
        };
        let mut env: Vec<(String, String)> = hosting::wall::INHERITED
            .iter()
            .filter(|name| !name.to_lowercase().contains("proxy"))
            .filter_map(|name| std::env::var(name).ok().map(|value| (name.to_string(), value)))
            .filter(|(name, _)| name != "HOME")
            .collect();
        env.push(("HOME".into(), home.display().to_string()));
        // What the tool is told of the folders it needs beside it, as they are on this machine.
        if let Some(folder) = found(runner.tool()).as_deref().and_then(Path::parent) {
            for (name, beside) in &runner.env {
                let whole = folder.join(beside);
                let whole = kernel::whole::whole(&whole).unwrap_or(whole);
                env.push((name.clone(), whole.display().to_string()));
            }
        }
        let shown = self.view(runner, gpu, work, own_home);
        // Its building and its running share that home, and what the one left there is not followed for the other.
        let readied = || match walled {
            true => shown.readied(own_home).map_err(|why| {
                Error::unavailable(format!(
                    "A block is run behind a wall, and this one could not be held: {why}."
                ))
            }),
            false => Ok(()),
        };
        let wall: Option<Vec<OsString>> = match place {
            Place::Walled(walls) => Some(walls.held(&shown).map_err(|why| {
                Error::unavailable(format!(
                    "A block is run behind a wall, and this one could not be held: {why}."
                ))
            })?),
            Place::Open(_) => None,
        };
        let held = |seconds: u64| Held {
            seconds,
            memory: limits.memory,
            files: limits.files,
            output: limits.output,
        };
        let mut outcome =
            Outcome { runner: runner.name.clone(), stage: "run".into(), walled, ..Outcome::default() };
        if !runner.build.is_empty() {
            readied()?;
            let built = limited::step(
                &runner.build,
                work,
                wall.as_deref(),
                &env,
                &held(limits.build),
                self.inner.hosting.memory(),
            )
            .await
            .map_err(Error::unavailable)?;
            outcome.built_ms = Some(built.ms);
            if built.timed_out || built.exit != Some(0) {
                let stopped = match built.timed_out {
                    true => format!(
                        "Building it was stopped after {} seconds, the most building a block may take here.",
                        limits.build
                    ),
                    false => format!(
                        "It did not build: `{}` ended {}, and what it said is under it.",
                        runner.tool(),
                        ending(&built)
                    ),
                };
                return Ok(Outcome {
                    stage: "build".into(),
                    stopped: Some(stopped),
                    ..taken(outcome, built)
                });
            }
        }
        readied()?;
        let ran = limited::step(
            &runner.run,
            work,
            wall.as_deref(),
            &env,
            &held(limits.seconds),
            self.inner.hosting.memory(),
        )
        .await
        .map_err(Error::unavailable)?;
        let stopped = stopped(&ran, limits);
        Ok(Outcome { stopped, ..taken(outcome, ran) })
    }

    /// What a run of `runner` is shown behind its wall.
    fn view(&self, runner: &Runner, gpu: &Gpu, work: &Path, own_home: &Path) -> Shown {
        let mut shown = Shown::starting_in(work);
        shown.offline();
        shown.never(&self.inner.data);
        if let Some(home) = &self.inner.home {
            shown.never(home);
            shown.put(own_home, home);
        }
        shown.change(own_home);
        shown.change(work);
        // The tools it is built and run with, where they were found, and what each says it needs beside it.
        for tool in [runner.build.first(), runner.run.first()].into_iter().flatten() {
            let Some(file) = found(tool) else { continue };
            let Some(folder) = file.parent() else { continue };
            shown.read(folder);
            shown.without_credentials(folder);
            for beside in &runner.beside {
                let beside = folder.join(beside);
                shown.read(&beside);
                shown.without_credentials(&beside);
            }
        }
        if runner.gpu {
            for device in devices(gpu) {
                shown.device(&device);
            }
            for folder in &gpu.reads {
                shown.read(Path::new(folder));
            }
        }
        shown
    }
}

/// An outcome with what a step printed and how it ended.
fn taken(outcome: Outcome, ended: Ended) -> Outcome {
    Outcome {
        output: ended.output,
        errors: ended.errors,
        exit: ended.exit,
        signal: ended.signal,
        ms: ended.ms,
        cut: ended.cut,
        ..outcome
    }
}

/// How a step ended, in words.
fn ending(ended: &Ended) -> String {
    match (ended.exit, ended.signal) {
        (Some(code), _) => format!("with {code}"),
        (None, Some(signal)) => format!("by signal {signal}"),
        _ => "without saying how".into(),
    }
}

/// Why a run was stopped, where it was: its time up, or a limit the system
/// holds it to (the processor's time, a file's size).
pub fn stopped(ended: &Ended, limits: &Limits) -> Option<String> {
    if ended.timed_out {
        let seconds = match limits.seconds {
            1 => "1 second".to_string(),
            many => format!("{many} seconds"),
        };
        return Some(format!(
            "Stopped after {seconds}: that is the most a block may run here, as the package that runs it says \
             (`limits.seconds`), or less where the run asked for less."
        ));
    }
    match ended.signal {
        // What the system sends a program over its processor's time, and over a file's size.
        Some(24) => {
            Some(format!("Stopped when it had used {} seconds of the processor.", limits.seconds + 1))
        }
        Some(25) => Some(format!("Stopped as a file it wrote grew past {} megabytes.", limits.files)),
        _ => None,
    }
}
