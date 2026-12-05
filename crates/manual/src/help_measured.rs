//! `help measure` and `help insights`: a command run and measured, said as an event of the project's own, and the
//! ready-made tables a project switches on to keep what is said.

pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    let env = brand::env_var("MEASURE_KEY_FILE");
    Some(match name {
        "measure" | "measured" => format!(
            "{cli} measure <name> [--kind build|test|deploy] [--project <project>] -- <command>...

Runs the command after `--` as it would run alone, its output passed through
byte for byte, and exits as it did. Then it says how it went, as one event of
the project's own: `<kind>.ran.<project>` (`build.ran.shop`), so that a key
may say one project's measurements and nobody else's. `--kind` is `build`
unless said.

  {cli} measure client --kind build -- npm run build
  {cli} measure suite --kind test -- cargo test
  {cli} measure prod --kind deploy --project shop -- ./deploy.sh

What it carries: `name`, `kind`, `project`, the `command`, `seconds`, `result`
(`passed` where it ended with 0, else `failed`), its exit `code` (and the
`signal` that ended it, where one did), `date` and `began` (UTC), the
machine's `load` as it began where the system keeps one, `cpus`, `peak_mb`
(the most memory it and everything it started held at once, read every tenth
of a second), the `commit` and `branch` where the folder is in a repository,
the folder's name (`worktree`), and the agent that ran it (`whose`), where one
did. For `--kind test`, `passed` and `failed` too, where its output says them
as cargo, Go's `-v`, pytest, Node's runner, Jest or Vitest do.

The project is `--project`, else the one an agent works in, else the one whose
folder holds where it runs. It is said with the project's measuring key where
one is here: the file an agent is handed (`{env}`), or, on the factory's own
machine, the one its data folder keeps (`{cli} help insights`); else as
whoever this command line is, which takes `emit:<the topic>`.

A factory that does not answer, or that refuses it, is said so once on the
standard error, and the command's own code is kept: a build is never failed
for being measured."
        ),
        "insights" | "insight" => format!(
            "{cli} insights <project>
{cli} insights on <project> [builds|tests|deploys]...
{cli} insights off <project> [builds|tests|deploys]...

A project's ready-made insights: a Builds, a Test runs and a Deploys table,
each filled by a pipeline from what `{cli} measure` says of the project, with
no contract to write. `on` switches on those named, or every one: each
pipeline is set from its contract, its table is made the first time and is
offered two charts (Time over days, and Passed and failed). `off` pauses
them, and the rows stay. Its Pipelines and Insights pages have the same
switch.

Each contract is a part of the factory, `insights/<table>.toml` of the
application project, changed as any part is: the project's id is put where it
says `{{project}}`, and what is said from then is kept the new way.

Switched on, the project has its measuring key: a key made as whoever switched
them on that may say `build.ran.<project>`, `test.ran.<project>` and
`deploy.ran.<project>` and nothing else. It is kept in the factory's data
folder, where `{cli} measure` on the factory's own machine finds it, and is
handed to the project's agents as a file (`{env}`). With every insight of the
project off, it is withdrawn and its file taken away. Switching them on takes
a signed-in person who holds `emit`, `blueprints:run` and `records:write`."
        ),
        _ => return None,
    })
}
