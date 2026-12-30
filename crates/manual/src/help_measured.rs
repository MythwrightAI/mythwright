//! `help measure`, `help insights` and `help otlp`: a command run and measured, said as an event of the project's own;
//! the ready-made tables a project switches on to keep what is said; and the OpenTelemetry an application sends.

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

For an agent whose package uses the slot’s list, the factory must answer
before the command starts, on `edit` and on `read`. On `read` nothing runs,
and on `edit` only a named command runs, said with no commit and no branch.
On `full` anything runs, as for a person. Ask a person on the card for
a refused command. A program with its own sandbox keeps its own rules.

For a person or script, a factory that does not answer is said so once on the
standard error, and the command's own code is kept: a build is never failed
for being measured."
        ),
        "otlp" | "opentelemetry" | "otel" | "telemetry" => format!(
            "POST /api/otlp/<project>/v1/traces
POST /api/otlp/<project>/v1/metrics
POST /api/otlp/<project>/v1/logs
GET  /api/otlp/<project>
PUT  /api/otlp/<project>
GET  /api/projects/<project>/telemetry/captured?signal=spans&from=&to=
POST /api/projects/<project>/telemetry/captured/again
{cli} telemetry <project>
{cli} telemetry on|off <project>
{cli} telemetry service <project> <service> [--withdraw]
{cli} telemetry setting <project>
{cli} telemetry set <project> [--written N] [--received N] [--events N] [--level L|usual] [--tables N] [--capture on|off] [--capture-days N] [--capture-bytes N] [--redaction <json>]
{cli} telemetry captured <project> --signal spans|metrics|logs [--from MS] [--to MS] [--out FILE]
{cli} telemetry replay <project> [--from MS] [--to MS]

Where an application sends its OpenTelemetry over HTTP: its spans, metric
points and log records, in protobuf (`application/x-protobuf`) or JSON
(`application/json`), as they are or with gzip (`Content-Encoding: gzip`).
Give an exporter `<factory>/api/otlp/<project>` as its endpoint and a key as a
bearer token: `{cli} key shop-traces --scope emit:otel.spans.shop --scope
emit:otel.metrics.shop --scope emit:otel.logs.shop` says every signal of
`shop` and nothing else.

Each request's items are said as events of the project's own, on
`otel.spans.<project>`, `otel.metrics.<project>` or `otel.logs.<project>`, in
one write: at most 1,000 items and 64 KiB an event, each saying `project`,
`items`, `part` and `of`, the first also `left` (what was left out, counted).
A pipeline that fills a table hears them (`{cli} help pipeline`): where a
project's telemetry is turned on, its Spans, Metrics and Logs tables are kept
so, each item a row known by its `id`, so an item sent again changes its row
and never adds one. Their contracts are parts of the factory
(`telemetry/spans.toml` and its two siblings in the application project),
changed as any part is. A project's telemetry is switched on by a person who
holds what its key holds: `{cli} telemetry on shop` sets its three pipelines from the parts, and makes the key
`otel-shop`, which holds the three scopes above and nothing else, and is shown
in that answer once (`token`): nothing keeps it, so give it to the application
then, or roll it later (`{cli} keys`, then `{cli} key roll <id>`). Off (`{cli} telemetry off shop`) pauses the
three, keeps their rows, and withdraws the key, and every service key with it.

One key a project is the usual. A project whose telemetry is on may also have
a key for each of its services, which sends its signals as that
`service.name` and nothing else, made by a person who holds the project's
signals and shown once (`token`):

  {cli} telemetry service shop checkout
  {cli} telemetry shop
  {cli} telemetry service shop checkout --withdraw

It is `otel-shop/checkout`, holding `emit:otel.spans.shop/checkout` and its
two siblings, so a key made with `{cli} key --scope` holding those three is
one too. A service is 1 to 100 letters, digits, `-`, `_` or `.`; one a
service is out at a time, rolled as any key is. `{cli} telemetry shop` says
the switch, each table and its pipeline, the key, and lists each with who
made it, when, and when it last sent something kept (`used`). A request it
sends with an item of another service, or of none, is refused whole (403),
nothing of it written: send each service's with its own key, or a
collector's with the project's, which sends as any. Withdrawing one leaves
the others and the project's key; withdrawing the project's key
(`{cli} key revoke`) leaves the service keys.

Their rows are kept a week
after each was last written, then a day in the Trash (`[keep]`, {cli} help
pipeline). A project whose telemetry is off is given no table and
no pipeline: what it sends is its events alone. They are told
to whoever holds both `records:read` and `blueprints:read`, and handed only to
a follower that asks for them (`{cli} events --follow --topics 'otel.**'`),
never to a page.

What a request may be: 4 MiB as sent and as it inflates (413 past it); at
most 4 MiB of items written, the first item past it ending the request and the
rest counted as rejected in the answer's partial success. A log less severe
than the least any of the project's logs tables asks (each its `where` of
`severity` `at_least`, or where it says none the project's own level, `warn`
unless said) is left out, and never under the project's own level where it
says one: `{cli} telemetry setting` says it as the least kept as it comes.
`--level usual` lets the project's own go.

What a project's signals may write, each on its own: 256 KiB a minute, holding
4 MiB; 8 MiB a minute received, holding 8 MiB; and 60 events a minute, holding
a minute's, since each event is a round of the pipelines that hear it and a
run kept, however small it is. A request is let in only while all three hold
something, and is answered 429 with `Retry-After` while any is empty. As it is
let in it holds back the most it may write, 4 MiB, and is given back what it
did not write: so one request that writes its whole 4 MiB leaves its signal
refused for some 16 minutes at the default rate. Its events are counted once
said. The buckets are kept in memory: a daemon started again starts them full.

The rates, the level and how many tables may fill from each signal
(`tables_per_signal`, 5 unless said, 1 to 50: each is a pipeline of its own and
a round of every event) are the project's setting, read by whoever may read
the project and set by whoever may change it, said as `otlp.set`:

  {cli} telemetry setting shop
  {cli} telemetry set shop --written 1048576 --level info
  {cli} telemetry set shop --events 600

Everything a request says is redacted as it is read, before an item, an event
or a row is made of it. Each of the project's own secrets (those its
environments keep, `{cli} help secret`) is `‹secret›` wherever it appears in a
value, but one shorter than 6 characters. And, each on unless the project
turns it off: bearer tokens (`‹bearer›`), the values of `Authorization` and
`Cookie` headers, known by their keys (`‹header›`), private key blocks
(`‹private key›`), card numbers that pass Luhn's check (`‹card›`) and emails
(`‹email›`). A project may keep only the attribute keys it names, the rest
dropped (`service.name`, `service.instance.id` and `http.route` are always
kept), and keep the values of keys it groups by as a hash made with a key of
the project's (`hash:` and 16 hex digits), never the value. A request's first
event says how many values each rule masked, dropped and hashed, never what,
and the setting's `redacted` says the last of each signal:

  {cli} telemetry set shop --redaction '{{\"patterns\": {{\"emails\": false}}, \"allowed\": [\"user.id\", \"region\"], \"hashed\": [\"user.id\"]}}'

A project may also capture what it receives: each request kept as it came,
redacted as above (what was read of it, written again as OpenTelemetry's JSON,
so that what a decoder passes over, a log record's attributes among it, is
never kept), compressed, in its own folder of the factory's archive, beside
its rows. Off unless said; switched on in its setting, kept 7 days unless said
(1 to 30), and at most 64 MiB a day, compressed, unless said (past it what
comes is received as ever and not captured until the next day). Its
attributes carry what the application sent, so keep it short. Its setting's
`captured` says how much is kept, from when, and today's bytes. The project's
night deletes a day's captures once its every request is older than the
days, and they go with the project deleted for good; a copy of the factory
does not carry them.

  {cli} telemetry set shop --capture on --capture-days 3

Whoever may read the project's records downloads a window of one signal, a
request a line of OpenTelemetry's JSON in the order they came (`from` and
`to` in milliseconds, to the second; all that is kept where neither is said),
the file a tool that replays OTLP's JSON reads, or what is posted again a
line at a time to another factory's `/api/otlp/<project>/v1/<signal>`. It is
printed, or written to a file here with `--out`; where an agent held to its
commands may write one: `{cli} help commands`.
Whoever may write them has a window read again (`--from` and `--to`,
each if wanted): each request made into items by the setting as it is now
(its hashing aside), said again on its signal's topic for the pipelines to
make rows of by their contracts as they are now, an item's row written again
and never twice; `otlp.captured.read` says when it is done and how much:

  {cli} telemetry captured shop --signal spans --out spans.jsonl
  {cli} telemetry replay shop

Every refusal is an OpenTelemetry `Status` in the request's own encoding: 401
with no key or a key that is no longer good, 403 for a key that may not say
the signal or a service key sending as another service, 404 for a project there is not, 415 for another encoding, 400 for
a body that cannot be read. An event on an `otel.` topic said through
`{cli} emit` is told to the same readers, has its texts masked the same way,
and is not decoded, split or counted."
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
