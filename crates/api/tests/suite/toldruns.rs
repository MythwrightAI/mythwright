//! A run leaves the daemon only through what asks whether its reader may
//! be told what set it off (`api::handed`), and may read the rows it
//! wrote: a test reads the source of every crate but the runner's own for
//! a line that reads a run and neither hands it out there nor is listed
//! with why nothing of it leaves the daemon unasked. The runs themselves
//! are played in `told.rs`, `filledkept.rs` and `connected.rs`.

use std::path::Path;

use crate::told::{held_to, lines_of};

/// What reads a run, or a step's log, from the runner.
const READS_A_RUN: &[&str] = &[
    "engine.run(",
    "engine.run_for(",
    ".recent_runs_for(",
    "engine.runs(",
    ".recent_runs(",
    ".wait_run(",
    ".step_log(",
    "logs().tail(\"runs\"",
    "RunInfo",
    "StepInfo",
];

/// Where a run is read from the runner and not handed, on that line,
/// through `handed::run` or `handed::runs`: and why nothing of it leaves
/// the daemon unasked.
const READ_AND_NOT_HANDED_THERE: &[(&str, &str, usize, &str)] = &[
    (
        "crates/conducting/src/fleets.rs",
        "if engine.wait_run(&run).await?.status == runner::RunStatus::Ok",
        1,
        "the conductor checks only whether applying the fleet succeeded before checking its parts again. No run data leaves the daemon",
    ),
    (
        "crates/conducting/src/told.rs",
        "let run = engine.runs(&row.id, 1).await?.first().map(|run| run.id.clone());",
        1,
        "the last run of a failure a conductor looks after, read for its id alone, which its line in the \
         project's channel opens (`about_run`): the run itself is read through `handed::run` by whoever opens it",
    ),
    (
        "crates/conducting/src/unsaid.rs",
        "let run = engine.runs(&row.id, 1).await?.first().map(|run| run.id.clone());",
        1,
        "the last run of a failure whose word a conductor kept as owed, read for its id alone, which its line in \
         the project's channel opens once it is said (`about_run`): the run itself is read through `handed::run` \
         by whoever opens it",
    ),
    (
        "crates/served/src/named.rs",
        "let older = app.engine.run_for(whole, who).await.ok();",
        1,
        "the run a search names whole, older than the latest it reads by what they are called \
         (`Engine::runs_called`, which reads nothing else of them): kept for its id and what it is a run of \
         alone, never what set it off or what its steps gave, and its page then reads it through `handed::run`",
    ),
    (
        "crates/api/src/routes/mod.rs",
        "readable &= app.engine.run_for(id, &who).await.is_ok();",
        1,
        "what was said lately, asked of one run: read only for whether there is such a run for this reader, so \
         that a hidden one answers as one that never was; nothing of the run is kept or handed on",
    ),
    (
        "crates/api/src/routes/work.rs",
        "let run = app.engine.run_for(&id, &who).await?;",
        1,
        "the run handed through handed::run after checking the process and read scope",
    ),
    (
        "crates/api/src/routes/work.rs",
        "(None, 0) => app.engine.recent_runs_for(limit, &who).await?,",
        1,
        "the reader's recent runs handed through handed::runs below",
    ),
    (
        "crates/api/src/routes/work.rs",
        "(Some(process), _) => app.engine.runs(&process, limit).await?,",
        1,
        "the runs of one instance, handed over by `handed::runs` in the line that answers",
    ),
    (
        "crates/api/src/routes/work.rs",
        "(None, 1) => app.engine.recent_runs(limit, named.pop()).await?,",
        1,
        "the runs there are, or one project's, handed over by `handed::runs` in the line that answers",
    ),
    (
        "crates/api/src/routes/work.rs",
        "all.extend(app.engine.recent_runs(limit, Some(project)).await?);",
        1,
        "the runs of each of several projects, put together and handed over by `handed::runs` in the line \
         that answers",
    ),
    (
        "crates/api/src/routes/work.rs",
        "let of = match app.engine.run_for(&run, &who).await {",
        1,
        "read to ask whether its step's log may be read (`tells_of`; one that cannot be read just now is no log \
         to read), and whether its log was let go of after so many days (when it ended), and handed to nobody",
    ),
    (
        "crates/api/src/routes/work.rs",
        "app.engine.step_log(&run, &step,",
        1,
        "a step's log, read once `tells_of` has been asked of its run, in the lines before",
    ),
    (
        "crates/api/src/routes/work.rs",
        "Some(tail) => app.engine.logs().tail(\"runs\", &format!(\"{run}.{step}\"), tail.min(10_000)),",
        1,
        "a step's log read from its end, once `tells_of` has been asked of its run, in the lines before",
    ),
    (
        "crates/setup/src/byhand.rs",
        "let finished = engine.wait_run(&run).await?;",
        1,
        "an agent's text applied for whoever asked, read for how it ended: why it failed is said to whoever \
         applied it, which is the run's own applier",
    ),
    (
        "crates/setup/src/usual.rs",
        "let finished = engine.wait_run(&run).await",
        1,
        "`std/project` applied as a project is set up: read for how it ended and what it gave out, which is said again in the answer to whoever applied it",
    ),
    (
        "crates/setup/src/given.rs",
        "let finished = engine.wait_run(run).await",
        1,
        "each row of what a project starts with being applied by `project.set_up`: read for how it ended, by the daemon itself",
    ),
    (
        "crates/setup/src/loaded.rs",
        "let read = hands.engine.wait_run(run).await?;",
        1,
        "how the run an environment was loaded by came out, said of the environment as whoever may read the \
         project is told: its status, when it ended, what its blueprint gave out as `address` and `cards`, and \
         why it failed, which `project.environment.ran` and the environment's page say already to them",
    ),
    (
        "crates/api/src/routes/laidout.rs",
        "for one in app.engine.runs(&id, MOST_RUNS).await? {",
        1,
        "a process's latest runs, read for which of its steps each decided and how each stood, to lay its steps \
         out with how often each ended (card 904): only keys and counts are answered, never what set a run off \
         or what its steps were handed or gave",
    ),
    (
        "crates/api/src/routes/laidout.rs",
        "if let Ok(whole) = app.engine.run(&one.id).await {",
        1,
        "each of those runs read with its steps, for their keys and how each stood alone, as above",
    ),
    (
        "crates/api/src/routes/behaved.rs",
        "let recent = app.engine.recent_runs(READ, Some(project.clone())).await?;",
        1,
        "a project's latest runs, read to be shared out among the blueprints they are runs of on its \
         Blueprints page: each a blueprint's is handed out through `handed::runs` where it is picked, and \
         the rest are read no further",
    ),
    (
        "crates/setup/src/followed.rs",
        "Some(run) => engine.wait_run(&run).await.map(|run| run.status.as_str().to_string()),",
        1,
        "a slot set again by its own instance as the daemon starts: read for how that run ended, which \
         `agent.slot.set_again` says as a word and nothing else of",
    ),
    (
        "crates/setup/src/rearranged.rs",
        "Some(run) => engine.wait_run(run).await.map(|run| (run.status, run.error)),",
        1,
        "a fleet arranged again by the factory as the daemon starts: read for whether that failed, which \
         `project.fleet_left` and the project's channel say with the run's id, and nothing of why; the words are \
         kept as a fingerprint alone, to tell one reason from another",
    ),
    (
        "crates/setup/src/rearranged.rs",
        "let runs = engine.runs(&was.id, LATEST).await.unwrap_or_default();",
        1,
        "the same fleet's older stages, each read for whether the run that carries it over is under way: only the \
         stage's title is said",
    ),
    (
        "crates/gateway/src/actions.rs",
        "finished = engine.wait_run(run) => finished?,",
        1,
        "a step that applies a blueprint and waits: the run of an instance's own steps, which no event set \
         off, and what it gave is that step's to give",
    ),
    (
        "crates/settings/src/ran.rs",
        "use runner::{Engine, ProcessFilter, RunInfo, RunStatus};",
        1,
        "the type named, for the runs `begun` finds, below",
    ),
    (
        "crates/settings/src/ran.rs",
        "let read = engine.runs(&one.id, MOST_READ - runs.len()).await?;",
        1,
        "a pipeline's runs, counted for its row of the Pipelines page (`/pipelines/ran`, which asks \
         `blueprints:read`): each one's id, how it went and when it began, and how many failed, which is what \
         `handed` hands whoever may read runs of a run kept from them; never what set it off or what it gave",
    ),
    (
        "crates/settings/src/ran.rs",
        "pub async fn begun(engine: &Engine, project: &str, asked: &str) -> Result<Vec<RunInfo>> {",
        1,
        "the runs a press of Run began, of which `/pipelines/begun` answers an id alone, and only of one \
         `tells_of` says its reader reads whole",
    ),
    (
        "crates/settings/src/ran.rs",
        "if let Ok(run) = engine.run(&run).await {",
        1,
        "the same: read for `/pipelines/begun` to ask `tells_of` of, and answered by its id alone",
    ),
    (
        "crates/settings/src/fills.rs",
        "fn whole<'a>(&'a self, rounds: &'a [&'a runner::RunInfo]) -> BoxFut<'a, HashSet<String>>;",
        1,
        "the question the route hands down for the rounds that are shown, all of them together \
         (`handed::ToldRounds`, which asks `Inner::told_of`, card 1909): the type named, nothing read",
    ),
    (
        "crates/settings/src/fills.rs",
        "let runs = self.engine.runs(&keeper.id, 5).await.unwrap_or_default();",
        1,
        "the keeper's runs, found so that a write of `fills` is answered once what it starts or stops for it \
         is started or stopped (card 937): read for whether each is under way, by the daemon, and handed to \
         nobody",
    ),
    (
        "crates/settings/src/fills.rs",
        "_ = self.engine.wait_run(&run.id) => {}",
        1,
        "the same runs waited for, and nothing of them read",
    ),
    (
        "crates/settings/src/fills.rs",
        "let finished = self.engine.wait_run(run).await?;",
        1,
        "the project's keeper of its pipelines applied for whoever asked: why it failed is said to them, \
         its applier",
    ),
    (
        "crates/settings/src/fills.rs",
        "runs.extend(self.engine.runs(&one.id, MOST_READ - runs.len()).await?);",
        1,
        "a pipeline's rounds, for its Pipelines page (`/api/fills`): what each gave (what it wrote, left out \
         and why it failed) is said only where its reader may read the table it fills (`reads_table`) and be \
         told what set it off (`told`, which the route gives as `handed::ToldRounds`), and to anybody else as \
         `handed` says a run: when, and how it went, `kept_from`",
    ),
    (
        "crates/settings/src/fills/rounds.rs",
        "runs.extend(self.engine.runs(&one.id, MOST_READ - runs.len()).await?);",
        1,
        "the same rounds a window at a time, each with the rows it wrote, for its Runs (`/api/fills/{project}/\
         {name}/rounds`, card 1099): said whole only as the list above says them, `kept_from` to anybody else",
    ),
    (
        "crates/settings/src/fills.rs",
        "let Ok(run) = self.engine.run(run).await else { return \"writes\".into() };",
        1,
        "a failed round read for which of its steps failed, whose name `handed` says to anybody",
    ),
    (
        "crates/settings/src/fills.rs",
        "let is_round = |run: &runner::RunInfo| match &retained {",
        1,
        "which of the pipeline's runs read above are its rounds (a retention pipeline's, card 887): its flow and \
         whether it said what it removed, read by the daemon; each is said as the rounds above decided",
    ),
    (
        "crates/settings/src/fills.rs",
        "pub fn round(run: &runner::RunInfo, whole: bool) -> Value {",
        1,
        "one round said, whole or not as the rounds above decided",
    ),
    (
        "crates/settings/src/reports.rs",
        "let finished = engine.wait_run(run).await?;",
        1,
        "a fleet applied again by whoever moved where it reports: why it failed is said to them, its applier",
    ),
    (
        "crates/automations/src/lib.rs",
        "let finished = engine.wait_run(run).await?;",
        1,
        "what does a project's automations, applied by whoever makes the first: why it failed is said to \
         them, its applier",
    ),
    (
        "crates/requests/src/lib.rs",
        "let finished = self.engine.wait_run(run).await?;",
        1,
        "what keeps a project's saved requests, applied by whoever saves the first: why it failed is said to \
         them, its applier",
    ),
    (
        "crates/topics/src/lib.rs",
        "let finished = engine.wait_run(run).await?;",
        1,
        "what keeps the factory's pages, applied by whoever manages it as they make the first: why it failed \
         is said to them, its applier",
    ),
    (
        "crates/told/src/read.rs",
        "shown(&info, engine.runs(id, runs.most).await?)",
        1,
        "a part of runs, read as `blueprints:read` (`told::read::runs`): each run's id, what it is a run of, \
         how it went, when it began and ended, which is what `handed` hands whoever may read runs of a run \
         kept from them",
    ),
    (
        "crates/told/src/read.rs",
        "listed.extend(shown(one, engine.runs(&one.id, runs.most).await?));",
        1,
        "the same, of every instance under a key",
    ),
    (
        "crates/told/src/read.rs",
        "let ran = engine.recent_runs(last::RUNS, Some(runs.project.clone())).await?;",
        1,
        "the same, of what ran under an environment: each run's id, how it went and when it began",
    ),
    (
        "crates/told/src/read.rs",
        "let finished = engine.run(&acted.run).await.ok().and_then(|run| run.finished);",
        1,
        "the same: when one of them ended, and nothing else of it",
    ),
    (
        "crates/told/src/read.rs",
        "fn shown(info: &runner::ProcessInfo, ran: Vec<runner::RunInfo>) -> Vec<Value> {",
        1,
        "the same: each run said by its id, what it is a run of, how it went, when it began and ended",
    ),
    (
        "crates/sources/src/door.rs",
        "async fn main_run(&self, process: &str) -> Result<Option<runner::RunInfo>> {",
        1,
        "the run that connects a file, shown by `/api/connect` only to whoever `reads_whole` lets (the person \
         who asked, or whoever may read the file and the table it made) and as not there to anybody else, and \
         read whole to decide it by the person who asked or one who holds `admin`; and by what begins a round of \
         the file, for whether it is still keeping its pipeline (`keeps`), handed to nobody",
    ),
    (
        "crates/sources/src/door.rs",
        "let runs = self.engine.runs(process, 5).await?;",
        1,
        "the same: its runs, read to find its own steps' run",
    ),
    (
        "crates/sources/src/door.rs",
        "Some(run) => Ok(Some(self.engine.run(&run.id).await?)),",
        1,
        "the same: that run, with its steps",
    ),
    (
        "crates/sources/src/sync.rs",
        ") -> kernel::Result<Vec<(runner::ProcessInfo, runner::RunInfo)>> {",
        1,
        "the rounds of a file kept in sync, read by the round that begins (`sync.contract`, as whoever began \
         it, who may read the file and the table) for the fingerprint, the columns and the time the last left: \
         handed to nobody, and what a round says is handed as `/api/connect` hands any connect",
    ),
    (
        "crates/sources/src/sync.rs",
        "let Some(main) = engine.runs(&one.id, 5).await?.into_iter().find(|run| run.flow == \"main\") else {",
        1,
        "the same: each round's runs, read to find its own steps' run",
    ),
    (
        "crates/sources/src/sync.rs",
        "let run = engine.run(&main.id).await?;",
        1,
        "the same: that run, with its steps",
    ),
    (
        "crates/sources/src/sync.rs",
        "fn ended<'a>(run: &'a runner::RunInfo, key: &str) -> Option<&'a Value> {",
        1,
        "the same: what a step of that run gave, read by the round",
    ),
    (
        "crates/sources/src/sync.rs",
        "fn complete(run: &runner::RunInfo) -> Option<Value> {",
        1,
        "the same: the fingerprint a round that left nothing undone read, read by the round that begins and by \
         what begins one as the file it follows changed while the daemon was stopped (card 822); handed to nobody",
    ),
];

/// The runner's own crates, which keep runs and run them: `runner`,
/// and `runs`, whose `handed` is what a run is handed out as. Every other
/// crate is read, so that a new one that reads runs is never missed.
const THE_RUNNERS: &[&str] = &["runner", "runs"];

#[test]
fn a_run_leaves_the_daemon_only_through_what_asks_whether_its_reader_may_be_told_what_set_it_off() {
    // Every crate but the runner's own, and the desktop window.
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let crates = std::fs::read_dir(top.join("crates")).unwrap().flatten();
    let crates = crates.map(|one| one.file_name().to_string_lossy().into_owned());
    let folders: Vec<String> = crates
        .filter(|one| !THE_RUNNERS.contains(&one.as_str()))
        .map(|one| format!("crates/{one}/src"))
        .filter(|folder| top.join(folder).is_dir())
        .collect();
    assert!(folders.len() > 40, "only {} crates are read: is this still where they are?", folders.len());
    let folders: Vec<&str> = folders.iter().map(String::as_str).collect();
    let mut lines = lines_of(&folders);
    // `api`'s own, and what a crate that came out of it hands a run through to that one (`deployed`'s).
    lines.retain(|(file, ..)| file != "crates/api/src/handed.rs" && file != "crates/deployed/src/handed.rs");
    let handed = |says: &str| says.contains("handed::run(") || says.contains("handed::runs(");
    let wrong = held_to(&lines, READS_A_RUN, handed, READ_AND_NOT_HANDED_THERE);
    assert!(
        wrong.is_empty(),
        "these read a run, or a step's log, from the runner, and do not hand it over through `handed::run` or \
         `handed::runs` (`crates/api/src/handed.rs`) on the same line. A run keeps the event that set it off \
         and what its steps gave, which whoever may read runs may not be told: hand it out through one of \
         those, read a step's log only where `tells_of` says so, and list what is read for the daemon's own \
         use in `READ_AND_NOT_HANDED_THERE` with the reason.\n{}",
        wrong.join("\n")
    );
    // And the routes that hand a run over are there to be held: a list
    // that found nothing would hold nothing.
    let asked = lines.iter().filter(|(_, _, says)| handed(says)).count();
    assert!(asked >= 5, "only {asked} lines hand a run over through `handed`: is this still how it is done?");
}
