//! What the command line says about itself.
//!
//! Written to be read by agents as much as by people: short, and with the
//! detail a command away rather than loaded up front.

use crate::guides::{body, guide};

pub fn overview() -> String {
    let (cli, product) = (brand::CLI, brand::DISPLAY);
    format!(
        "{product}: a software factory you run yourself.

usage: {cli} <command> [arguments] [--json] [--config DIR]    --config or ${prefix}_CONFIG sets the folder for settings and sign-ins.

running it
  up [--data DIR] [--listen ADDR]     start the daemon and keep it running (help workers for --workers N)
     [--note TEXT] [--profile NAME]   why, kept with its start; and which profile's factory it is (--env before 0.1.0)
     [--from FOLDER]                  with --profile: a new factory, started from a snapshot of another (help profile)
  serve | open | desktop | install    the daemon itself, in the foreground | open the client in a browser, signed in | the window (help desktop) | check and install a release (help install)
  down [--drain [--within T]] | work [show|stop|start|quiet] <project>|--all [--terminate|--safe] [--for T] [--no-wait]   stop the daemon, at once or once what is in hand is done (help down) | a project's background work, or every project's: how it stands, stopped with what is at work cut or let finish, started again, or turned down while an application is in use (help work)
  repack [--look] | apart [<project>] [--look] | storage [<project>] | storage count|counting ...     a stopped factory's database written out as one is made now | its projects from before moved to journals of their own | what each project takes on disk, and when it was counted (help repack, help apart, help storage)
  status | names [add|remove <name>] | memory [all|each <amount>|usual|none]   what is running here | the names this daemon answers to besides its address | how much of this machine's memory what it starts may use
  profiles | folders [add <folder> [--reader R] | remove <folder> | read <file>] | factory [<setting> ...] | clock [<zone>] [--hours 12h|24h] | about [guide <name> | releases]     the factories here that have a profile, as prod and dev1 (help profile) | the folders of this machine whose files a table opens in a tab, and who reads each (help folders) | the factory's own settings, each set once (help factory) | your time zone and clock (help clock) | what the program is, its guides and releases (help about)

signing in
  register | login | logout [--everywhere] | whoami | elevate [<code>] [--end] | terminals [close <id>] | elevations [--all] [--limit N] | key <name> [--scope S]... | keys | key revoke <id> [--leave] | key roll <id> | give <email> <scope> [--not] | grant give|list|show|withdraw ... | group list|make|add|remove|hold ... | invite [<email>] [--expires 3d] [--workspace W [--reach R] [--project P]...] [--group G]... | member [list] | member put|take <workspace> <who> [--named] | member name|unname <project> <who>... | member open|close <project> | keymap [set|unbind|reset <keys> [<command>] [--context C] | vim [on|off]] | theme list|make|change|remove|wear|offer ... | appearance [set <setting>=<word>...|usual]   who you are | what is held only for minutes, confirmed again, and the record of it (help elevate) | keys for scripts | more than a role holds (help key) | an agent's leave to say something for you in one channel (help grant) | people and agents given scopes together (help group) | a person invited to register, and where they are let in | who opens which project and workspace, and how far (help member) | the keys you bound to the client's commands yourself (help keymap) | the themes you wear and how what you read looks (help theme)

projects
  project list | project trust|distrust <name> | project environment <project> [<env> [add|remove|set K=V...|unset K...|agents K...|deploy B|approve WHO...|branches B...|run BRANCH]] | project branches <name> [--fetch] | project git <name> [--branch B] [--parts] | git show <project> <commit> | flag list|set|unset|ways <project> ... | settings list|show|versions|export|apply|follow <project> [<kind>] [--from FILE] [--force] [--off] | pipeline list|show|set|on|pause|remove <project> ... | pipeline round <run> | connect <project> <file> [--names-only] [--agent A] | connect list|show|accept|refuse ...     whether its own files may stand in for what ships | where they are (help project) | its environments, as dev and prod, each loaded from a branch | the branches of its repository (help environments) | its repository as it stands, with what its packages show (help git) | one commit of it, with its message and what it changed (help git) | its feature flags in each environment (help flag) | its team, board, pipelines, pages and hosting as TOML files of its folder, each written from the other (help settings) | its pipelines that fill a table, each with its steps, and what a round wrote (help pipeline) | a file of it made a table once, from a contract an agent proposes and you approve (help connect) | each being connected, what it proposes, and your answer (help connect)
  project create <name> [--path DIR] [--workspace W] [--channel C] [--setup NAME] [--bare | --without board|fleet|docs | --with ab|pipelines|environments|flags|design]... | project add <project> <row>... | setup list|starts|save ...   a new project with a board, a fleet and a library, or an existing directory (the owner's to adopt; not trusted at first); its fleet reporting in a channel there is, and none made for it | rows of the usual setup given to it later | the setups kept, and one saved (help setup)
  project tree <project> | project rename <project> <name> [--id ID] | project aliases | project move <project> <dir> | project place <project> --under P|--group G|--top | project outline <project> [--folder F] [--put KEY... [--in F|--top]] [--link-to channel:C|page:P] ... | project forget <project> | workspace list|create|rename|remove|put|take|graph     its files | what people call it | where its folder is | where it is drawn in the side panel | how its things are arranged in the side panel (help project) | take it out of the factory, its files left where they are | projects that belong together, and the graph of their pages, cards and records (help workspace)
  fleet init <project> | fleet channel <project> [<channel> | --own] | file write|read|remove|mkdir <project> <path> [--from FILE] | design init|ask|accept|changes|reject <project or card> [<words...>]     give the project the fleet that ships, which works its board | where its fleet reports: its own channel, or one several projects' fleets share (help fleet) | one of its files, byte for byte from standard input, to standard output, or to the Trash, or a folder made (help file) | its design library: tokens, light and dark, and components as files, and its designer asked for screens or changes, to review (help design)

what runs
  apply <name> [--project P [--environment E]] [--param k=v]... [--label k=v]... [--key K] [--force] [--no-wait]     start a blueprint, or apply it again (help apply)
  processes [--all] [--limit N] [--label L] | process <id> | process label <id> [+L]... [-L]... | process versions <id> | process steps <id>   what is alive, each called for what it does, with the blueprint it runs | one process, its runs and children | add labels to it and take them away | every definition it was applied with, by whom | its steps laid out, with what each came to in its latest runs
  apply --process <id> | stop <id>   apply one again as it is | stop it and what it holds
  runs [--process ID] | run <id> | logs <run> [step] | logs [--keep DAYS|always] [--folder DIR|usual] [--received-kept BYTES|usual] [--stuck-after TIMES|usual] [--runs-whole DAYS|always|usual] [--runs-deleted DAYS|never|usual]     a run decision by decision: what each was handed and gave (help play) | how long what was printed is kept, where, how much of what each step received, and when a step is stuck (help logs)
  actions [name] | example list | example add <name>     what a blueprint can `do` on this device | blueprints to read and try that came with the program, and one loaded into the factory (help example)

working together
  channel list | channel create <name> [--project P | --workspace W] [--kept] | channel keep|open|add|leave|alone|from|archive|unarchive|rename|docs|end|limits|running|discussing <channel> ... | channel belongs <name> ... | channel remove <name> [--force] | channel speaker [name]     (help channel)
  bots [history|holds|off|on ...] | conductor [<project>|@] | conductor apply [<project>|@] | offer [show] <message>|@ | offer take <message>|@ <key> | tour | begin a project     every bot: the factory's own, and each bot of a channel you read, where it is, what it answers to, whether it runs, and its blueprint; what the factory's bot did lately, may ask at most and takes in a workspace's channels (help bots) | what looks after what runs, each project's and the factory's (help conductor) | what a conductor's message offers to begin, and one taken as you | the tour, and a project begun, that the factory's conductor offers (help conductor)
  read <channel> [--limit N] | read <channel> --thread <message> | inbox [--all] | inbox read <line>|--all | inbox away <line> | inbox parts|pass|fail <line> ... | to <who>[,<who>...] [--subject S] <words...> | inbox kinds | inbox on|off|usual <kind> [--project P] [--everybody] | inbox kind <kind> ... | saved [--after <id>] | save <message>|<line> | unsave <message>|<line> | react <message> <emoji> | react <record> <number> <emoji> | unreact ... | reactions <message> | reactions <record> <number> | reactions --mine <emoji> | decide <message> [<block> <choice>...] [--comment W] | decide --settings | decide --set NAME=VALUE | emoji list | emoji add <name> <file> | emoji remove <name> | note <who> [words...] | note <who> --clear     recent messages | a message and what was said under it | what was addressed to you | a conversation written to somebody (help inbox) | which news of what happened your inbox is told (help told) | messages and inbox lines you saved to come back to (help saved) | an emoji put on a message or a comment, taken back, and who reacted (help react) | a question asked in a message answered there, and the settings of every question (help decide) | the factory's own emoji, a name and a picture each, beside the built-in ones (help emoji) | a private note on a person or an agent, which only you see (help note) | page list|make|show|write|revisions|linked|discussion|reply|answer|move|follow|icon|cover ...: pages beside the channels, each a wiki's, each with a discussion or without (help page) | follow <kind>:<thing> [--with-pages] [--often once|hourly|daily|off] [--at HH:MM] | unfollow <kind>:<thing> | following: be told when a page, a wiki, a board, a table, a library, a channel or a project changes, and how often (help follow)
  post <channel> <message...> [--thread <message> | --top] [--attach FILE]... [--copy] [--grant <id>] | attachment <id> [--out FILE] | attachment remove|keep ...     say it, under a message or in the channel itself; a project's file attached is posted as that file (help channel) | what is attached to a message or a record, as you may read it | taken off a message, or a copy kept as a project's file (help channel)
  board <project> [--query LINE] | board columns <project> [<column>...] [--colour <column>=<colour>]... | board add <project> <title...> [--body TEXT] [--status COLUMN] [--label L]... [--field name=value]... | board decide <card> [<block> [<choice>...] [--comment TEXT]]   a project's cards by column | its columns, and the colour each is drawn in (help columns) | a card added to it | list or answer questions in its details (help decide)
  board kinds <project> | board kinds add <project> <name> [--description D] [--colour C] [--icon I] | board kinds take|decline <project> <name>... | board parts <card> | board hierarchy <project> [<kind>=<kind>,...] [--preset tasks|none]     the kinds its cards may be, and those that ship offered to it; which kinds may be part of which; what a card is part of and its parts, with how many are done (help kinds); the releases its cards go out in (help releases)
  board move <card> <column> [--note TEXT] [--give N] [--closed-as completed|not-planned|duplicate] [--duplicate-of <card>] [--seen <commit>]   with what is said as it is moved; from review to doing sends it back; --give: N more rounds than its stage allows; to the last column, why it is closed; --seen: only while its branch is at the commit you looked at (help record)
  board give <card> <agent>|<person>|nobody | board route <card> <stage> [--why W] | board train cancel <project> <stage> [--why W] | board set <card> <field=value>... | board remove <card> | board history <card> | board press <card> <action> [--back] | board cost <card> | board path <card> [field=value]... [--log] | board review <card> | board approve <card> [--seen <commit>] | board asks <card> | board diff <card> [--whole] | board talking <card> | board members <card> [add|set|remove <who> --role R --follows F --may M --model M --turns N --cost X --notify N] | board holding <project> | board rules <project> | board activity <project> [--by WHO] [--kind K] [--since 7d] [--views] [--counts] [--times] | board across|elsewhere|column|file ...     who works a card; what it holds; it into the Trash, refused while an agent has it in hand (help trash); what has happened to it; what its column offers, pressed (help record); what each round of it cost (help cost); where it has been and is expected to go (help path); what its review is under, what its worker handed back and what its work changed; passed by you where it waits on a person (merged where its stage says so), with --seen the commit you looked at and nothing after it; where what its worker asks goes; what its work changed on its branch; which agents follow what is said on it (help record); who is on it and what each does there (help record); who has each card just now; what the factory's bot does with each column's cards, a rule a sentence (help rules); everything that happened to its cards, who looked, who did what (help analytics); cards of other boards it waits on, one column a window at a time, a file of its branch (help across)
  record list <project> <collection> | add ... | show <record> | set ... | remove <record> | title <project> <collection> <words>|--usual | views|filter|share|unshare|draft <project> <collection> [<view>] | batch <project> <collection> <records> ... | trash [restore <id> [--beside] | forget <id>] [--keep DAYS|always] | table remove <project> <table> | table columns add|remove <project> <table> <label>|<column> | table column <project> <table> <field> [--label W | --file on|off|declared | --show-on on|off | --icon I | ...] | table rows|counted|commented|talked|activity <project> <table> ... | record named <record> | automation list|add|try|set|on|off ...     what else a project keeps, what a table is called for people, and its views, shared or yours alone (help record) | what was deleted, given back or deleted for good, and how long it is kept (help trash) | a table, a library or mockups into the Trash whole; a column of it added, removed, or said or changed as its menu does; its rows a window at a time, what a view counts, comments and who spoke on each row, its history, and what names a row (help table) | a table's automations, listed, made, tried, changed and switched (help automations)
  record comment <record> <words...> | earlier <record> <number> | attach <record> <file>... | attachments <record> | detach <record> <id> | ask <record> <field=value>... [--to WHO] [--why W] | asked [<ask>] | approve <ask> | decline <ask> [--why W]     say something on a record or a card; on a card that asks something, the answer | what is attached to it (help record) | a change you may not make, asked of whoever could (help ask)
  study <project> <table> [--filter field=value]... [--answer FIELD] | form read|send|sent|senders <project> <form> [field=value|members|user:<id>|group:<id>]... [--before <seq>]     its rows that are due, a card at a time: what each is called, Enter for its answer (`answer`, else `body`), then 1 to 4 to grade it again, hard, good or easy; the schedule applied to the table (std/spaced) gives it its next day | a form of a table: what it asks, a row sent through it, what you sent, who may send it (help form)
  agent list | agent adapters | agent try <name> [--channel C] | agent stop <name> [--idle|--queue W] | agent turns <name> | agent turn stop <turn> | agent remove <name> [--look] | agent move <name> <project>|--none | agent wider | agent invite <name> [--template T] [--program P] | agent join --url U [--program P] | agent root <project> [<name>] | agent hears <name> [<kinds>|every] | agent role <name> [<role>|none] | agent program <name> [<program>|none] | agent connect [--waiting|--wait S] | agent grace <name> [<duration>] | agent active-for [<duration>] | agent seats | agent answer <turn> [<choice>] [<words>...] | working <agent> | mcp --as <name>     try: start its program where it will work, and ask it nothing; --idle: when it has finished what it has in hand; --queue: what becomes of what waits for it (help queue); turns: what it was asked, each by its id; turn stop: call off that one, the agent kept (help queue); remove: take it away for good (help agent); invite, join, connect, grace, active-for: an agent this factory does not start, asked as with --as <name>, and what waits for it as it is told (help invite); root: who leads a project from outside, or another made to (help invite); hears: which kinds of line of its inbox such an agent is delivered (help hears); role, seats, answer: the role a seat of a review or a council is given it by, the seats waiting for it, and its answer to one (help seat); program: the program it works with, which keeps it off that program's work where a review says so (help seat); working: an agent’s current steps (help working); mcp: only for an app that cannot run commands, this command line as one MCP tool on standard input and output, while anything with a shell runs `{cli}` itself (help mcp)
  agent add <name> [--template T [--yes]] [--adapter A] [--project P [--environment E]] [--channel C] [--model M] [--permission MODE] [--scope S]... [--no-scopes] [--group G]... [--signin S]... [--secret VAR=NAME]... [--role R] [--no-wall] [--outlives] [--web] [--steps] [--command C]... [--no-commands] [--on-stop W] [--order W] [--works own|asked] [--activates B]... | agent set <name> ... | agent templates | agent template show|vouch|remove|save <template> [--from <agent> [--title T] | --file <file>]     a new agent holds nothing unless given scopes, put in groups or made from a template, where it starts; set: the same, of one that is there; --activates: the blueprints it activates, `usual` or `none` (help agent, templates, wall, outlives, web, steps, commands, queue, activates)
  signin list | add <name> ... | remove <name> | restore <name>     what agents' programs sign in with (help signin)
  extension list [--actions] | extension show|try|changes|on|off <name> | extension set <name> <setting>=<value> | extension update <name>...|--all [--accept-changes]   inspect and manage installed extensions (help extension)
  package list | check|add <folder> | update <name>|--all | remove <name> | create <name> --agent A | code [on|off] | code block <page> <n> | code page <page> | code shown <project> [all|own] | code tests <page> [<name>]     what agents can run on, and blueprints for other products | a page's blocks of code run behind the wall (help code)
  package models <name> [--fresh] | package modes <name> | part [show <path>] | part take|keep|leave|hand <path> | part set-up [--internal <project>]|decline | part css [on|off] | part start | part tools     the models it offers | its program's own approval modes | the parts this factory runs, as files of its application project: how each stands | what becomes of one whose new version waits | the workspace offered | its own stylesheet, worn by every page, or switched off | the start screen a window shows with no tab open | the tabs every channel's Tools panel comes with (help part)

finding and measuring
  search <words...> [--kind KIND] [--project P] [--in P] | search --settings | search --set NAME=VALUE | search --index | search --reindex   everything you may read, held to the filters it says (kind: project: by: label: before: after: field:value) | its settings | how far its index is, or everything read for it again
  events [--topics PATTERNS] [--limit N] [--follow] | events --kinds [topic] | emit <topic> [k=v]... | history [--project P] [--workspace W] [--by WHO] [--kind K] [--words W] [--since 7d] [--limit N] [--before AT]   what happened | what can | say one | the history of everything you may read, newest first (help history)
  api <METHOD> <path> [--body JSON|-] | resource <address> [--open] | tree <workspace> [folder|name|move|link|unlink ...] | type list|show|save|remove|use|update ...   one request of the HTTP API, as you are signed in, and what it answered (help api) | what an address names (`table:shop/notes`) and the page that opens it (help resource) | how a workspace is arranged (help tree) | resource types, tables with a shape kept once and used in any group (help type)
  metrics <name> [--since 1h] [--by label,label] [--label k=v]... [--project <id>] | metrics --labels | telemetry <project> | telemetry on|off|service|setting|set|captured|replay <project> ...   measurements | the labels runs were given, to split and narrow by | a project's OpenTelemetry: its switch, keys, what it is held to and what it captured (help otlp)
  compare [list] | start <name> --of <name> --way <way>... | show | share | rule | end <name>   one blueprint started several ways, counted side by side (help compare)
  blueprint list | load <file> | show <name> | current <name> <version> | try <name> --view <file>   what decides what happens next: those that ship, and your own loaded as JavaScript (help blueprint)
  services | services log <name> [--tail N] [--after LINE] | secret list | set <name> | remove <name> | agents <name> VAR|--not [--project P --environment E] | caller list | set <name> ... | remove <name> | issuer list | add <name> --key K --vouch W | remove <name> | cut <name> <account>   hosted, and what one printed | handed to programs (help secret) | let in by signature (help caller) | signed in by an issuer's word (help issuer)

more than one device
  device list                         this device's fleet, and its hub if it has one
  device invite <name>                on the hub: an invitation for a device, with its join command
  device join <invitation> | device leave | device remove <name> | device hub --link 1     on the device: join that hub's fleet | leave it | take one out | link in version 1 again, for a hub put back on an older program

  help views                          how to show a chart or a page in a channel
  help stores                         keeping a table in a database of a project's own
  help <command> | help --json | version | docs export <folder>     this, for one command | every command, its flags and topics | this program | all of this written out as pages (help docs)

Add --json to any command for exactly what the daemon answered.
The daemon is found at --url, ${prefix}_URL, the saved session, or http://127.0.0.1:7700; or, by its profile, with --profile NAME.",
        prefix = brand::ENV_PREFIX
    )
}

/// Help for one topic, or `None` if there is no such topic.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        // How to show a page in a channel, and keeping a table in a
        // database of a project's own: the guides of those names, as they
        // are written out.
        "views" | "view" => body(guide("views")).to_string(),
        "stores" | "store" => body(guide("stores")).to_string(),
        // Making a package of one's own, step by step: the guide a channel to make one in links to (card 1123).
        "extension" | "extensions" => format!("{}\n\n{}",crate::help_packages::extension(),body(guide("extensions"))),
        // The program a static site's builder hosts, which asks no daemon.
        "site" => format!(
            "{cli} site serve <folder> [--listen ADDRESS]

Serves a folder as plain files and prints where: a folder's address is its
index.html, and an address that is nothing is its 404.html where it has
one. Nothing outside the folder is read. Hosted as a service it listens on
the port it is told in PORT. It is what a static site's builder runs: one
made with New beside an environment's Builder, in the client."
        ),
        // The command that sends one request, then the guide to all of them.
        "api" | "http" => format!(
            "{cli} api <METHOD> <path> [--body JSON|-]
{cli} api requests <project>
{cli} api run <project> <request> [--environment E] [--as me|KEY]
{cli} api answers <project> <request>
{cli} api save <project> <METHOD> <path> [--title T] [--query Q] [--header H]... [--body B] [--check C]... [--sent-as me|KEY] [--folder F] [--environment E] [--notes N]
{cli} api change <project> <request> [--method M] [--path P] [--title T] [--query Q] [--header H]... [--body B] [--check C]... [--sent-as me|KEY] [--folder F] [--environment E] [--notes N]

Sends one request of the daemon's HTTP API as this terminal is signed in,
and prints what it answered: `{cli} api GET /api/meta`, `{cli} api PATCH
/api/board/items/shop-1 --body '{{\"status\": \"ready\"}}'`. `--body -` reads
the body from standard input. A refusal is said as the daemon says it. The
client's API page (Factory, in Resources) lists every route and tries one,
and copies what it tried as this command.

A request saved there, from Try, is kept in its project, in a folder:
`requests` lists them, `run` sends one (by its id or its title) and prints
what came back, which the factory keeps, and `answers` lists what each
sending of it was answered. `save` keeps one, as Save in Try does, a
header or a check a line each; `change` changes what it says and keeps
the rest. `{{{{name}}}}` in one is filled as it is sent
from the environment it is sent under (`--environment`); a secret is
filled by the daemon and never printed. An agent sends one as itself,
handed what its environment marks for agents.

A saved request may check each answer, a check a line: `status is 200`,
`status is 2xx`, `$.data.title equals \"Shop\"`, `$.data.id exists`,
`$.id matches ^shop-`, `within 500 ms`. What came of each is kept with the
answer and printed after it, and `run` fails where one failed. A request's
path may be an address outside the factory (`https://example.com/health`),
which the daemon sends there itself, only for whoever holds `http:send`. One
that answers with a certificate this machine does not trust is sent nothing.
A pipeline runs a folder of them with the step `requests.run`.

{}",
            body(guide("api"))
        ),
        "docs" | "version" => crate::help_more::docs(),
        "page" | "pages" => crate::help_pages::pages(),
        "blueprint" | "blueprints" => crate::help_more::behaviours(),
        "follow" | "unfollow" | "following" => crate::help_more::following(),
        "bots" | "bot" => crate::help_more::bots(),
        "conductor" | "conductors" | "offer" | "offers" | "tour" | "begin" => crate::help_conducted::conductor(),
        "resource" | "resources" => crate::help_resource::resource(),
        "tree" => crate::help_resource::tree(),
        "type" | "types" => crate::help_resource::types(),
        "packages" | "package" => format!("See `{cli} help extension` for the full guide.\n\n{}",crate::help_packages::packages()),
        "record" | "records" => format!(
            "{cli} record list <project> <collection> [--follow [--view <view>]]
{cli} record add <project> <collection> <field=value>... [--file field=PATH]... [--override] [--literal]
{cli} record show <record>
{cli} record set <record> <field=value>... [--file field=PATH]... [--override] [--literal]
{cli} record comment <record> [--public] [--reply-to <seq>] [--on <quote> [--before W] [--after W] [--under H]... [--article <url>] [--resolve | --reopen]] <words...>
{cli} record comment edit <record> <number> <words...>
{cli} record comment redact <record> <number> [--note <why>] <words...>
{cli} record comment delete <record> <number> [--note <why>]
{cli} record attach <record> <file>... [--says <head>] [--mark <line>=<why>]...
{cli} attachment mark <id> <line> <why>
{cli} attachment unmark <id> <line>
{cli} attachment <id> --marked | --lines <first-last>
{cli} record comment <record> --line <attachment>:<line> [--resolve | --reopen] <words...>
{cli} record attachments <record>
{cli} record detach <record> <id>
{cli} attachment <id> [--out <file>]
{cli} record remove <record> [--override]
{cli} record earlier <record> <number>
{cli} record title <project> <collection> <words...> | --usual
{cli} record kept <project> <collection> by-hand|kept
{cli} record press <record> <button> [<which>]
{cli} record views <project> <collection> [remove <view>]
{cli} record filter <project> <collection> <view> [<filter> | --none]
{cli} record share|unshare <project> <collection> <view>
{cli} record draft <project> <collection> <view> [keep <view-json> | save | reset]
{cli} record batch <project> <collection> <record>[,<record>...] <field=value>... | remove [--override]

A project keeps the tables its blueprints declare with `collection.ensure`:
its board, and whatever else, such as its sprints. These are the records of
anything but the board; a board's cards are read here and written with
`{cli} board`, because moving a card is an event of its own. What a card
holds is set with `{cli} board set <card> <field=value>...`, in the words
`set` takes here; where it is and whose it is are `board move` and
`board give`, which takes an agent by its name, a person by their handle
or email, or `nobody`.

With `record add`, `record set` and `board set`, use `--file field=PATH`
to read a text file or `field=-` to read standard input for one field.
For example, `{cli} board set shop-1 --file body=details.md` keeps every line break.
`board add` takes `--file body=PATH` or `--body -` the same way.
Use `--literal` to keep a single dash as written or a list value as one
item, commas and all. Values beginning with `@` need no flag.

Give a list as words between commas (`reads=/a,/b`) or a JSON array
(`'reads=[\"/a\",\"/b\"]'`). Use JSON to keep a comma inside an item.
Both forms work for several record ids (`after`) and for lists read
from a file or standard input.

`record batch` puts several rows of one table in the Trash together, given
back by one restore, or gives them the same values together, as the
client's chosen rows do: nothing is done to any row unless every one may be.

`record views ... remove <view>` removes a saved view you see, never the
last one everybody sees. `record draft` is what you changed of a view and
kept to yourself, as the client keeps a filter or an order changed and not
saved: said as JSON, `keep` keeps one you give as JSON (as saving a view
says it), `save` saves it for everybody, and `reset` throws it away.

`record list --follow` goes on as the rows change: each row the view shows
(`--view`, as it is saved; every row where none is said) is written with a
`+`, then each row that changes as the view shows it now, `+` where it shows
it and `-` where it no longer does, until the table is taken away (the live
table, `/api/live/<project>/<table>`). A view held to a day said by a word
(`today`) or to a time back from now, and a table whose rows are files, are
not followed.

What a field of words (a card's body, a record's text, a document field)
said before a change is kept with the change, as a wiki page's revisions
are: its line of history (`{cli} board history <card>`) is numbered, and
`{cli} record earlier <record> <number>` says what each field it kept said
before and after it, after being what the next change found or what it
says now. The client's Earlier text on the line shows the same, with what
changed marked.

A card may carry its own review policy, over its column's, a field at a
time: `{cli} board set <card> seats=3 needed=2 seating=each` has three look
at it, two of whom have to approve, each taking it when ready, whatever
its column's row says; any field it leaves out is the column's (`seats`,
`needed`, `picks`, `seating`: `together` or `each`, `decides`: `enough` or
`all`). It may be set at any time, in work or in review, and is taken from
then. `{cli} board review <card>` says what its review is under and where
each field comes from, what its worker handed back (What I did, How I
checked it, What is left) and what its work changed; where it waits on a
person (nobody of its stage's role to look at it), `{cli} board approve
<card>` passes it as Approve on the card does, moving it to where its
stage hands what passes, which merges its branch where the stage says so.
In a project no stage of which reviews, it is approved, as `{cli} inbox
pass` approves one, and goes where the message asking about it says. One
that is in no column where cards are reviewed waits for nobody, and is
refused, saying where it is.

`{cli} board diff <card>` ends with the commit it read and the command that
passes exactly that: `{cli} board approve <card> --seen <commit>`. Where the
card's branch has been given another commit since, nothing is approved, and
the refusal says both. One made after the approval is not merged either: the
card goes back to where it was passed from, saying which came after. `{cli}
board move <card> <column> --seen <commit>` moves it, as when it is sent
back, only while its branch is at that commit. With no `--seen`, what is
merged is whatever the branch has.

What a card's worker asks or reports for a person (its question, why the
card is left for a person, what it did) is said on the card first, as the
worker's comment naming the card's lead (the agent that follows its
comments, else an agent it is given to), and where nobody answers there
within an hour, where the fleet reports with a link to the card. Its
column's row says otherwise for every card there, and a card for itself,
a field at a time: `{cli} board set <card> asks_first=channel` (`card` or
`channel`), `asks_wait=2h` (a time, or `never`), `asks_then=nowhere`
(`channel` or `nowhere`), `asks_lead=off` (`on` or `off`). `{cli} board
asks <card>` says what applies to it, where each field comes from, and
who leads it now.

A card may say where its change can be tried, for whoever is to approve it:
`{cli} board set <card> try=https://staging.example/cart`, with what to
call it after a space if it is to be called something. The client shows it
as Try it, right above Approve and Send back and in what asks about the
card. It is one web address; `try=` takes it away.

A card's `after` is the cards it waits on (Waits on, in the client), and
its `fixes` the cards it is a fix for: each takes the ids of cards of the
same board, between commas. `{cli} board set shop-3 after=shop-1,shop-2`
has shop-3 begun only once shop-1 and shop-2 are done, `after+=shop-4`
names one more, and `after=` none; `{cli} board set shop-5 fixes=shop-2`
says shop-5 is a fix for shop-2, which a comparison counts. A card named
there has to be on the board, and whoever names it has to be able to read
it. A feature's plan fills the `after` of each card it makes.

`after` may also name a card of another project's board that whoever
names it may read (`{cli} board set shop-3 after=office-7`): it waits
until that card is in its own board's last column, and the fleet reads it
so. The other card keeps nothing of it; what waits on it from other boards
is read as it is asked for, and a card one may not read is said only as
that. A ring across boards is refused. Where the board says so (`{cli}
table column shop board after --freed ready`), a card in Backlog (or the
board's first column) whose last such card is done is moved to Ready by
the factory's bot, as whoever chose that may, asked again each time.

A board held to a line of issue trackers' search: `{cli} help query`. Why a closed card was closed: `{cli} help closed`.

A card sent back as often as its stage's `rounds` allows is left for a
person. `{cli} board move <card> doing --give 1` gives that card alone one
more: it goes back to whoever worked it, told what `--note` says, or with
none what it was last sent back with, and it may be sent back once more than the
stage allows before it is left again. The move is not counted as a
sending back, and its history says what was given. An agent that moves
such a card to be worked or looked at again is refused, and told why; it
may still pass it, close it or put it aside.

What a card's column offers to be pressed (a row of a fleet's `actions`:
`Signed`, say, which a person presses before a card in ready is worked)
is pressed with `{cli} board press <card> <action>`, by its name, as
whoever this terminal is signed in as, and taken back with `--back` while
the card is where it was pressed. Who may is what the row says; one that
holds keeps the card where it is until it is pressed.

A table is called something for people with `title`, for everybody who
opens it: what the blueprint that declared it calls it (`title` of `collection.ensure`)
until somebody calls it something else, and `--usual` goes back to that,
or to its name. Its name is what blueprints, scripts and its address
know it by, and never changes. It takes writing the project's files, and
changing the table; a board, a library and mockups keep their words.

`kept` says a table's rows are written only by what keeps it: the
blueprint that declares it, or a pipeline that fills it (a row for each
build, say, from what a script says with `{cli} emit`). Anybody else is
then refused adding, changing or taking away a row (`{cli} record`, the
client, the API, an agent), in a sentence naming what keeps it; the
client offers no new row, no cell to change and no column to add, and
says so at its head. What is said on a row and attached to it is taken
as on any row. `by-hand` has people write them again. It takes
changing the table's columns. A table its blueprint declares
`by_hand: false` stays kept for as long as it is declared so, and is
refused `by-hand` in a sentence naming that blueprint. A board, a
library and mockups have pages of their own and are neither.

A row of such a table that came out wrong is mended through what keeps
it, or by hand with `--override` of `record add`, `set` or `remove`
(`?override=true` of the API), which takes changing the table's columns:
an agent has it only where somebody gave it `columns`. It is yours: the
row says you last edited it, and its history names you and says it was
by hand, over what keeps it. Giving such a row back from the Trash, or
deleting it for good, takes the same.

A column may be a button, which holds nothing and is pressed from each
row: it opens the file a column of the row says, the row or page a column
names, a web address made from the row's cells, or the row (in the
drawer, in place of the page, or in a new tab), or it does one of the
things an automation does, for that row, as whoever presses it and with
what they may do. A column may hold several buttons side by side, each
its words, its icon, or both (`button` a list, each with its `label`,
and `icon` and `shows` where it is drawn with an icon). `press` presses
one that does something, the first of its column's or the one `which`
counts to from 1; one that opens something is opened in the client. A button is added, as any
column is, in the client (Add a property, kind Button) or with `{cli} api
POST /api/collections/<project>/<collection>/fields` and a body that says
its `label`, `kind` `button` and `button` (what a press does, as
docs/api/routes.md says), by whoever may change the table's columns, to a
kept table too: it changes no row by being there.

`views` lists the ways of looking at a table that you see, each shared or
private, and whether you changed it and kept that to yourself. A view you
make in the client is private: only you see it, not the factory's other
people and no agent (it is private from them, not from whoever runs the
machine). `share` makes one of yours shared, for everybody who may read
the table. `unshare` makes it private again. Both take permission to
change the table. A change you make to a shared
view is yours until you save it for everybody in the client.

`filter` says what a view is filtered by, as JSON, or writes it whole: a
list of parts every one of which holds, each a condition (`{{\"field\":
\"ms\", \"is\": \"ge\", \"value\": 20}}`) or a group of them, any one to hold
(`{{\"any\": [...]}}`) or all (`{{\"all\": [...]}}`), groups in groups three
deep at most. `[{{\"any\": [A, B]}}]` is where any of A, B holds. `--none`
takes the filter away. Saving it takes what saving the view takes.

Something is said on any record, a card included, with `comment`: it is
kept in the record's history (`{cli} board history <card>` for a card) and
changes nothing of the record. On a card whose agent asked something
instead of guessing, what someone else says is the answer, and the card
goes round again with it. What is said is private unless it is said with
`--public`, which marks it: the mark is kept and shown in the history, and
is what a blueprint that keeps the record somewhere outside the factory as
well goes by, to tell nobody there what was not marked. Words after `--`
are words, whatever they look like. `--on <quote>` says the comment is
about those words of a document and not the whole of it, with `--before`
and `--after` the few words either side of them and `--under` each heading
over them, the outermost first: the document's page marks them where it
finds them, and where they are no longer there, says what it was about.
`--reply-to <seq>` replies to the comment said at that number (`{cli}
board history` says it after the time each thing was said, `...Z#41`): it
is kept under that comment, in its thread, and the history says whom it
replied to. `--resolve` with `--on` marks what was said on those words
resolved, and `--reopen` open again, the words then needing saying no
more: the last that says either is how they stand, the page marks resolved
words no more, and nothing said before is changed.

`comment edit` changes the words of a comment you said, by its number: it
is then marked edited, asks no agent, and tells only a person it newly
names. `comment redact` writes anybody's comment again, an agent's among
them, and `comment delete` deletes it, its place staying with who said it,
that it was deleted, by whom and why (`--note`): both take `admin` and are
done elevated, and take what it said before out of everything the factory
holds and can change (its history, events, search, inboxes, what runs and
agents' turns kept). Copies already made, what an agent's own program
remembers and pages already open may still show it, and so may what a
blueprint, a channel or a question on a card passed it on to, and a file
attached with it. No agent does any of the three, whatever it holds.

Naming an agent the factory starts in a comment on a card (`@assistant what is left here?`)
asks it there: it is given the card, what happened to it, what was said on it and what its
work changed on its branch, and its answer is said on the card under the comment that asked
it, or in its thread where that is a reply. From then it follows what people say on the card
without being named again, until the card is finished, somebody says `@<agent> stop`, or
another agent is named there (`follows` of the board's `std/cards`: `on`, or `off` for
agents that answer only where named). Each thread is a conversation of its own: one named,
told to stop or handed on in a reply is so in that thread, which whoever followed the card
as it began follows too. It changes the card with this command as itself, as far as it may,
and says what it may not: each change is its own in the card's history. It is asked only
where it may read the card, and only by whoever holds what it holds. A blueprint that names
it in what it says on a card with nobody asking (a gate sending the card back) asks it as
the project's conductor, on the leave the blueprint runs on and no further than it holds,
once between two comments by people. `{cli} board talking <card>` says which agents follow a
card; `{cli} board diff <card> [--whole]` shows what its work changed on its branch,
or, once that is gone, the commits that name the card.

`{cli} board members <card>` lists everyone on a card: whom it is given
to, whoever the fleet has given it to now, its reviewers and the seats of
its review, whoever said something on it, the agents following it, and
whoever was brought onto it, each with what they do there and where that
comes from. `board members <card> add|set <who>` brings somebody onto it
or sets, for this card only, `--role worker|reviewer|watcher|asked` (a
reviewer sits in its review in place of whoever its stage picks; its
worker is whom it is given to), `--follows on|off` (an agent answers
without being named, or only when named), `--may read|change` (an agent
only reads and comments, or also moves, sets and splits it, never beyond
what it holds), `--model <model>` (what an agent's turns here run on),
`--turns <n>` and `--cost <dollars>` (past either an agent stops here and
says so) and `--notify all|mentions|none` (what a person is told);
`unset` leaves one to the board's or their own. `board members <card>
remove <who>` takes them off it. Whoever may change the card may, and
each change is a line of its history.

A file is attached to any record, a card included, with `attach`, by
whoever may change it: a screenshot, a short video or a log that shows
what was done, or what is wrong. Each is a line of its history where its
table keeps one, `attachments` lists them, `detach` takes one away, and
`{cli} attachment <id>` writes one out (`--out <file>`, else standard
output), for whoever may read the record; the same reads what is attached
to a message, for whoever may read the channel. An agent working a card
is told what is attached to it, by name and size, with that command. Where
an agent held to its commands may write the file: `{cli} help commands`.

On a UTF-8 log, give the result in one short line and mark the evidence.
Count from 1. A range includes both ends. The uploader or anyone who may
change the record can add or remove a mark by its exact line or range.

  {cli} record attach shop-1 check.log --says '717 passed, none failed' --mark 446='A still adds a row'
  {cli} attachment <id> --marked
  {cli} attachment <id> --lines 440-450
  {cli} record comment shop-1 --line <id>:446 '@worker Why did this change?'

The marked view shows the head, numbered lines, reasons, folds and comments.
A named agent sees the line and its neighbours and answers in that thread.
Resolve or reopen it with the same line. With no flag the file comes whole.

  {cli} record add shop sprints title=November size=5
  {cli} record set shop-sprints-1 size=8 goals=ship,rest
  {cli} record set shop-sprints-1 size=          `field=` with nothing after it clears the field
  {cli} record set shop-sprints-1 'goals+=Look at it, then say'

A record is named by its id, `<project>-<collection>-<number>`, which `add`
and `list` print. Each `field=value` is made what the field keeps: a number
for a number, `true` or `false` for a flag, either list form above for a
list, and the words as they are for anything else, an id for a field that
names a record of another collection. `field+=value` adds one thing to a
list, as it is written, commas and all: after what the same command said of
the field, and where it said nothing, after what the record holds (a card's
`labels+=` in `board set` too). What is written is checked as the
collection declares it, and what is wrong with it is said. `--json` gives a
record as the daemon keeps it."
        ),
        "apply" => format!(
            "{cli} apply <name> [--project P [--environment E]] [--param k=v]... [--label k=v]... [--key K] [--force] [--no-wait]

Starts an instance of a blueprint by its name, or applies the one that
already exists under the same key again. A name is looked up among what ships
(`std/...`), what the packages installed bring (`<package>/...`), and the
factory's own (`{cli} blueprint load`), by its name alone for its current
version, or `name@version`. A file is refused: a blueprint of your own is
loaded first (`{cli} help blueprint`), and then applied by its name.

  --project P     the project it belongs to (default: ${prefix}_PROJECT)
  --environment E the project's environment it runs under, needed only where
                  the project has several (`{cli} help environments`): its only
                  one is taken without being named
  --param k=v     a setting; the value is read as JSON if it parses, else as
                  text, so a map is given as `--param 'vars={{\"api\":\"https://api.example\"}}'`
  --label k=v     a label that everything measured under the instance carries,
                  as a decision's `labels` gives to what it calls: `--label variant=b`
  --key K         the instance's name (default: the blueprint's); a different
                  key starts a second instance beside the first
  --force         decide again from the start even if nothing changed
  --no-wait       return as soon as it has started

A blueprint runs as whoever started it, and is the version that is current as
it starts (`{cli} blueprint show <name>`): one of yours loaded since is what
begins after, and what is running goes on with the version it began with
until it is applied again by name.

{cli} apply --process <id> [--param k=v]... [--force] [--no-wait]

Applies an instance that is running again as it is, with the settings, the key
and the place it was started with: for one that something else started (a
card's round, started when a card became ready), which nobody can start by
name. Each `--param` changes one setting over what it has, the rest as they
were: a board's `std/cards` told `comments=80` (help limits).

Exits 1 if the run fails.",
            prefix = brand::ENV_PREFIX
        ),
        "cost" | "costs" | "spent" => crate::help_more::cost(),
        "path" | "paths" => crate::help_more::path(),
        "analytics" | "activity" => crate::help_more::analytics(),
        "kinds" | "kind" | "parts" => crate::help_more::kinds(),
        "releases" | "release" => crate::help_more::releases(),
        "group" | "groups" => crate::help_more::group(),
        "flag" | "flags" => crate::help_more::flag(),
        "settings" => crate::help_more::settings(),
        "pipeline" | "pipelines" => crate::help_pipeline::pipeline(),
        "connect" => crate::help_pipeline::connect(),
        "part" => crate::help_more::part(),
        "keymap" => crate::help_more::keymap(),
        "code" => crate::help_code::code(),
        "search" => crate::help_more::search(),
        "rules" | "rule" => crate::help_more::rules(),
        "workers" | "worker" | "threads" => format!(
            "{cli} up --workers N        {cli} serve --workers N        {env}=N

How many threads the daemon's work is done on. Told nothing, it is one for
each processor of the device, and eight at most: nearly all a daemon does
is wait (on its database, which has a thread of its own; on the programs
it started; on the network), and a thread that waits for work is a stack
and a share of memory all the same. Say more for a device with many
processors and a great deal going on at once; say fewer to hold it to less.
`{cli} up` hands the number on to the daemon it keeps running.",
            env = brand::env_var("WORKERS"),
        ),
        "logs" | "retention" => format!(
            "{cli} logs [--keep DAYS | always] [--folder DIR | usual] [--received-kept BYTES | usual]
          [--stuck-after TIMES | usual] [--runs-whole DAYS | always | usual]
          [--runs-deleted DAYS | never | usual]
{cli} logs <run> [step]

With no run, how long the detail of runs' steps is kept, where it is
written, and how much of what each step received is kept; with `--keep`,
`--folder` or `--received-kept`, that changed. Each is the owner's.

`--keep 30` has what runs' steps printed (their logs), and what the runner
said of each step as it went (`step.*`, `run.started`, `run.resumed`), let
go of once it is older than 30 days: at once, as the daemon starts, and once
an hour after that. What each run came to stays: its row, how each
of its steps ended and what it gave, `run.finished` and `run.failed`; so do
records, their history, channels and what was said there, and measurements.
Nothing goes that something alive has not been handed yet (a handler that
hears those events, a `wait` for one, a comparison that counts one), and
nothing of a run under way. `{cli} run <id>` of a run whose detail went says
so. `--keep always`, as it is unsaid, keeps everything for ever.

`--folder /srv/factory-logs` has runs' steps write their output there from
then on, under `runs/`: it is made where it is not there, and refused where
it is not said whole or nothing can be written in it. What was written before
stays where it is and is read there; `--folder usual` goes back to the data
folder. The databases stay in the data folder. A snapshot of the factory
takes how long and not where (`help profile`), and holds no logs.

`--received-kept 4096` keeps 4096 bytes of what each step was handed (its
Received on a run's page) once the step has ended; 16384 unless said, as
`--received-kept usual` says again, and 0 keeps none of it. Where what it
was handed comes to more, its largest values are cut first, each said as
`… cut: <n> bytes`. A step in hand keeps the whole of it, which is what it
is taken up as after a stop. Steps that ended before keep what they kept.
What is kept stays with the run's row: `--keep` does not let it go.

`--stuck-after 5` has a run's page say a step still running is stuck once
it has taken five times as long as it usually does (the middle of its last
runs that ended well, once there are five), and never sooner than ten
seconds; 3 unless said, as `--stuck-after usual` says again. A step whose
blueprint says by when is stuck past that, and one that waits for a person
or for something to be said is never stuck for how long that takes.

`--runs-whole 30` keeps a run whole for 30 days after the day it ended;
after that, each night its project's conductor packs its steps and what
set it off into the project's archive (`archive/runs/<project>/` in the
data folder, gzip that `zcat` reads), and its page, `{cli} run` and its
log read them back from there; its row stays where it is. 90 unless said,
as `--runs-whole usual` says again; `always` keeps every run whole. The
first pack is told once in your inbox: the factory's files do not shrink
by themselves, and `{cli} repack` gives the room back.

A project says its own in its `runs` settings (`{cli} settings show
<project> runs`, then `apply`): `whole_days` (or `always = true`); `at`,
the time of day its runs are packed with its zone, whose days are the days
counted (`03:00 Europe/Zagreb`; three in the morning in your own zone, or
UTC, unless said); and `within`, the minutes a night's packing goes on at
most (60), what is left being packed the next night. The process that
packs them is the conductor's (`std/runs-kept`, `{cli} conductor
<project>`), and nothing else may pack them. A comment removed is cleared
from packed runs too.

`--runs-deleted 400` deletes a packed run 400 days after the day it ended,
each night after packing, into the Trash, where only you see it and can
give it back until the Trash is emptied (its logs come back with it); 365
unless said, as `--runs-deleted usual` says again, and `never` keeps every
run. It is more than `--runs-whole`. Nothing a process still needs is ever
deleted: the latest run of each, the latest that ended well, and those of
a process called by one under way. The first night that finds runs due
says in your inbox from which day, fourteen days on, and how many; none goes
before. A project says a longer span in its runs settings (`deleted_days`,
or `never_deleted = true`); a shorter one counts where you said it."
        ),
        "play" | "handed" => format!(
            "{cli} up --profile NAME --handed          a factory to one side whose steps say what they were handed
{cli} --profile NAME apply <name>         play a blueprint in it
{cli} --profile NAME runs                 its runs, the newest first
{cli} --profile NAME logs <run> [step]    a run decision by decision
{cli} --profile NAME down --at STEP [--of BLUEPRINT]

To see what a blueprint does with what it is given, play it in a factory of
its own (`help profile`): what it does there reaches nothing of the one you work
in. To ask it what it would decide without anything being done, `{cli}
blueprint try <name> --view <file>`. Started with `--handed`, every decision
writes down what it was handed before it is done: its `with`, and for one that
calls or starts another blueprint, which one, as what, and the settings it was
given. `{cli} logs <run>` then says the run decision by decision:

  greet (ok)
    # handed: {{\"greeting\":\"hello, Ada\"}}
    gave: {{\"greeting\":\"hello, Ada\"}}
  child (ok)
    # handed to hello as child: {{\"said\":\"hello, Ada\",\"who\":\"Ada\"}}
    gave: {{\"instance\":\"in_1m7gm1c0h511x8qr\"}}

What a decision printed is between the two. What a decision started has runs
of its own: `{cli} runs --process <id>` lists them, and `{cli} process <id>`
its children. Without `--handed` the same command says what each printed and
gave. A value longer than a line of a log holds is cut; a secret is never
there, since a secret is named in `env` and is not what a `with` comes to.

`down --at STEP` stops the daemon as a decision (a step) of that name next
begins, in whichever instance, or only in an instance of the blueprint `--of`
names. The journal keeps that step's beginning and nothing said after it,
which is what a daemon that went at that instant would have left. `{cli} up`
on the same factory then goes on from there, and `runs` and `logs` say how:
the blueprint asked again and the step taken up (`step.started` says
`resumed`), or refused because what it does is not safe to do twice. A step
that never begins stops nothing; plain `down` stops the daemon as ever."
        ),
        "actions" | "action" => format!(
            "{cli} actions [name]

Lists what a blueprint can decide (`do`) on this device, each with what it
does. With a name, that one: what it takes, and under that what an argument
says is written inside it, what it gives back and what it needs of whoever
starts it. `{cli} events --kinds [topic]` says the same of the events a
blueprint can hear, and `{cli} blueprint show <name>` what one may decide."
        ),
        "events" => format!(
            "{cli} events [--topics PATTERNS] [--limit N] [--follow]
{cli} events --kinds [topic]

Shows what has happened, newest last. `--topics` takes comma-separated topic
patterns, where `*` is one word and `**` any number: `step.*`, `board.**`.
`--follow` keeps going as things happen.

`--kinds` lists every kind of event this program emits, and with a topic what
that one carries: the fields a blueprint's `hears` may hold equal (`where`) and reads as
`view.heard.data.<name>`. What blueprints say to each other with `emit` is
not listed: what such an event carries is what the `emit` decision says."
        ),
        "secret" | "secrets" => format!(
            "{cli} secret list [--where]
{cli} secret set <name> [--file FILE]
{cli} secret remove <name>
{cli} secret list | set <name> | remove <name> --project P --environment E
{cli} secret agents|builder <name> VAR|--not --project P --environment E

A value a program needs and nothing else should see: the key of a payment
service, a password for sending mail. The factory keeps it under a name,
sealed with a key of this installation's, in a file only its owner can read,
in a folder that no copy of the factory carries.
`set` reads it from standard input or from a file, never from an argument, and
it is never shown again: `{cli} secret set stripe < key.txt`. No command and no
page reads one back; a value that is lost is set again. On standard input it
is one line, and a line's end after it is taken off: more than one line that
is not empty is refused, not kept (a key made with `{cli} key` into a pipe
is one line, `{cli} key ci --scope emit | {cli} secret set ci`). A value
that really is several lines is given with `--file`. Setting and taking
away are the owner's; `list` shows the names. The client has the same under
System, Secrets.

`list --where` is the owner's: who set each, and what names it (the agents
handed it, the services started with it, the running instances whose
blueprints name it in an `env`), so that what would fail is seen before one is taken
away. A name something uses and nobody has set is listed there as not set.
`remove` says what still names what it took away.

With `--project P --environment E` it is one of that environment's own,
kept apart from the factory's and listed with the environment, not here.
Setting, taking away and marking one takes `environments:secrets`, which
the factory's owner holds without being given it and anybody else is given
as any scope is; seeing their names takes `secrets:use`. `agents` says the
variable an agent under the environment is handed it as, `builder` the one its
builder's commands and service are handed it as; `--not` is none, as each begins.
A copy of the factory lists them and carries no value: each is set again there.

A blueprint names it where a program reads it, in the environment of what it
decides (a decision's `env`, or its meta's for every decision), and lists
`secrets` among what it `holds`:

  {{ key: \"serve\", do: \"service.start\", env: {{ STRIPE_KEY: {{ secret: \"stripe\" }} }},
    with: {{ name: \"checkout\", cmd: [\"./checkout\"] }} }}

An agent is handed one the same way, said of the agent and not in a blueprint:

  {cli} agent add builder --secret REMOTE_TOKEN=remote-bot     the variable its program reads, and the secret's name

(In a fleet it is the `secrets` cell of its row.) That is how an agent comes
by a key of another service's: behind its wall it has none of yours. What the
key lets it do there is that service's to say, so make one for the agent that
allows what its work needs and no more: a token for the one repository, a
deploy key. Its program can send what it holds anywhere, since a wall does not
hold the network. What the agent prints is written down without the value.
`--no-secrets` hands it none.

What the fleet itself does at a repository's remote (`fetch`, `push`) it
does as whoever runs the daemon, unless it is told a key to go by:

  {cli} apply std/fleet --project shop --param project=shop --param channel=shop --param push=true --param key=shop-bot

The remote is then asked and sent to as that secret, a bot's token, and as
nobody else. It is given only to the remote's own address, which has to be an
https one. A package that acts at a hosting service takes a `key` the same way.

The value goes from its file into that program's environment as the program is
started, and is in no event, log, database or argument. What is kept of a
service is the name, read again each time it is started. A secret is not
in what a blueprint is shown, so nothing a blueprint decides can put one
anywhere else. What the program does with it is the program's: it can
send it anywhere it can reach.

What it prints is another matter. A program that prints what it was handed (its
environment, the key it was refused with) has that written down as
`[the secret `stripe`]` and never as the value: in a step's log and what the
step gives, in a service's log, in an error, and so in every event and message
made of them. It is taken out before anything reaches the disk. A value of
fewer than six letters is left as it is, being too short to tell from a word;
one a program prints changed (in base64, a letter at a time) is not known.",
        ),
        "emit" => format!(
            "{cli} emit <topic> [key=value]... [--data '{{\"key\": \"value\"}}'] [--from <name>] [--operation]

Says an event of a topic of your own, from outside: what a blueprint that
hears that topic then does, it does. What it carries is the pairs given, or the
mapping after `--data`. A value that reads as a number, true or false is that.
Say whose it is with `project=<project>`: whoever opens that project is told of
it, and so is what they run. One that says none is told only to whoever opens
every project, and the answer says so.

Whoever says it holds a key for the topic. `{cli} key payments --scope
emit:shop.paid` makes a key that can say `shop.paid` and do nothing else, for a
script (`{env}=<the key> {cli} emit shop.paid project=shop order=o-17`) or for
another program: `POST /api/emit/shop.paid` with the key as a bearer token and the
mapping as JSON. A service that can only be given an address to call is given
`/in/<the key>/shop.paid`, which takes only a key that holds nothing but
`emit:<topic>`. A service that signs what it sends needs no key in its address
at all: `{cli} help caller`. An application's OpenTelemetry has addresses of
its own: `{cli} help otlp`. What the system says of itself (`instance.failed`,
`board.item.moved`) cannot be said this way by anyone.

The event says who said it, in `event.source.actor`: `user:<id>` for a person
signed in, `key:<id>` for a key (the id is in the answer that made it), and
`caller:<name>` for a service that signed. Nothing a sender writes sets it.
`--from` says what is saying it (`--from build.sh`), kept beside who said it as
`event.source.from`: its own word, never checked, shown as the first step of a
pipeline that fills a table (`{cli} help pipeline`) with the device it was said
on, the device whose key it was or this one.

`--operation` (`?operation=new`) begins an operation: a new operation's id is
made as the event is taken in, said in the answer, and kept beside the event
as `event.source.operation`, where nothing you say reaches. A field of your
own called `operation` stays yours and means nothing to the factory. Whatever
the event sets off finds the id there, even while it waits its turn, and
whoever answers names it as `replies_to`. A blueprint's `wait` with
`replies_to: \"${{event.source.operation}}\"` and its `event` is then handed
that answer, said before it began waiting or after; an event said without
`--operation` has none, and such a wait fails saying so. An answer joined only by a word of your business (\"the
payment for O-1\") names no operation, and is heard by its topic and `where` as
before. An event said only in passing is never kept, and answers nothing.",
            env = brand::env_var("TOKEN"),
        ),
        "caller" | "callers" => format!(
            "{cli} caller list
{cli} caller set <name> --topic T --secret S --header H [--prefix P] [--encoding hex|base64]
       [--signed '{{time}}.{{body}}'] [--time-header H] [--time-prefix P] [--within 5m] [--key text|base64|hex]
{cli} caller remove <name>

A service outside that tells you when something has happened (a payment taken,
a build finished) calls an address, and signs what it sends with a secret the
two of you share. A caller is that service, described once. What it sends to
`/in/<name>` is said as the one topic named when the signature is one its
secret makes, and is refused when it is not. No key is in the address, so
reading the address lets nobody in. Describing one is the owner's.

The secret is set as any other is, and is named here, never given:

  {cli} secret set pay-signing < signing-secret.txt
  {cli} caller set payments --topic shop.paid --secret pay-signing --header X-Signature --prefix sha256=

Services differ only in where they put things, which their own pages say:

  the body, in hex after a word          --header X-Signature --prefix sha256=
  the body, in base64                    --header X-Hmac --encoding base64
  a time and the body, in one header     --header Pay-Signature --prefix v1= --time-prefix t=
  written `t=<time>,v1=<signature>`      --signed '{{time}}.{{body}}'
  an id, a time and the body, with the   --header Msg-Signature --prefix v1, --encoding base64 --key base64
  id and time in headers of their own    --time-header Msg-Timestamp --signed '{{header:msg-id}}.{{time}}.{{body}}'

`--signed` is what the service signed: `{{body}}` is what it sent, `{{time}}` when
it says it signed, `{{header:<name>}}` a header. `--key` is how the secret is
written, for a service whose secret is a key in base64. The signature is
HMAC-SHA256. A header that holds several signatures, as one does while a
service changes its secret, is taken when any of them is right.

A call that says when it was signed is refused once it is older than `--within`
(five minutes unless said, a day at most), and one that was taken is said no
second time while it could still be sent again, the daemon started again or not:
it is answered as it was. Each caller has a secret of its own. A service that
signs no time can have a call sent again by anyone who saw it pass, so what a
blueprint does on such a call should be safe to do twice.

The event says who said it: `event.source.actor` is `caller:<name>`."
        ),
        "metrics" => format!(
            "{cli} metrics <name> [--since 1h] [--by label,label] [--label k=v]... [--project <id>]
{cli} metrics --labels [--since 1h] [--project <id>]

How often something happened, how often it failed, and how long it took.
Names include `step`, `run`, `http`, `agent.turn`, `service.health`,
`router.connection`, `store.request`, `snapshot`, and whatever a service or a blueprint measures of its
own (a line `::measure {{\"name\": \"checkout.done\"}}` in a service's output, a
`measure` decision). `--by` splits the result: `{cli} metrics step --by action`,
`{cli} metrics http --by route,caller`. `--project` counts only what ran for
that project: `{cli} metrics run --project shop`. Requests to the daemon and
a device's own numbers belong to no project. A run that was cancelled, its
instance stopped or applied over, is counted and is not one that failed, and
neither is an agent's turn that somebody called off.

`agent.refused` counts what an agent was refused, never with what it asked: `{cli} metrics agent.refused
--by source,adapter,kind`, where `source` is `asked` (its program would have
asked leave), `scopes` (the factory refused its key) or `person` (it asked a
person for a change).

What a decision's `labels` said (or `--label` of `apply`) is split by and
narrowed to in the same way: `{cli} metrics agent.turn --by variant --label experiment=cart-12` sets
the variants of one experiment side by side. `--labels` lists the labels
there are, with the values of each."
        ),
        "compare" | "comparisons" => format!(
            "{cli} compare [list] [--project P]
{cli} compare start <name> --of <blueprint> [--project P] [--per <setting>] [--also <blueprint>]... [--asked]
        --way <way>[=<blueprint>[@<version>]]... [--share <way>=<n>]... [--with <way>.<param>=<value>]...
        [--prompt <way>.<file>=<other file>]... [--count cards | none | <name>=<topic>:<field>[:<field>+<field>[:<word>+<word>]]]...
        [--grows <way> --against <way> --holds <count>=<what it came to> [--at-least] --over <n> --step <n> --most <n> [--least <n>]]
{cli} compare show <name>
{cli} compare share <name> <way>=<share>... [--why <words>]
{cli} compare rule <name> --grows <way> --against <way> --holds <count>=<what it came to> [--at-least] --over <n> --step <n> --most <n> [--least <n>] | --none
{cli} compare end <name> [--goes <way>]

Has one blueprint started several ways, to see which does
better. Nothing is written in any of them: from when it is started, wherever
the project starts `--of`, the daemon starts it one of the ways.

  --way a             a way. Alone, it is the work as it is written
  --way js=council    a way that starts a blueprint the factory keeps in its
                      place, or one that ships by its version
                      (`std/review@12`); it takes what `--of` takes and ends
                      as it ends (`{cli} blueprint show`)
  --way b=my-round@<version>
                      a way that starts a version of another in its place
                      (`{cli} blueprint show my-round` lists them): two
                      versions of yours, the one before a change and the one
                      after, raced on the same work
  --with b.role=fast  a setting a way hands, over what the start hands: two
                      ways of one blueprint that differ in one setting
  --share a=3         its part of the things, against the others' (default 1)
  --per item          the setting that says which thing a start is for. Each
                      thing goes one way and keeps to it: the way that has had
                      least of its share is given the next new thing. Without
                      it a thing is the place in the tree it is started at
  --way before=std/lane-round@3
                      a way held to a version as the factory kept it.
                      Refused where that version is not kept, saying what is
  --prompt strict.std/prompts/review-seat.md=prompts/strict.md
                      for a text of the retired language: a way that reads
                      another file where one is linked
  --asked             its ways are named by the start: only a start whose
                      settings say `compared: <name>` and `way: <one of its
                      ways>` is its, and goes that way whatever the shares.
                      Any number of these may be in force for one blueprint,
                      and a blueprint starts one itself (`compare.start`)
  --also std/review   another blueprint that is started for the same things:
                      started as written, and measured with the thing's way
  --count moved=board.item.moved:id:from+to
                      an event to count for each thing: what the count is
                      called, the event, the field of it that says which thing
                      it is about, and the fields that say what it came to (the
                      last word of the topic, where none is said). Each is
                      counted under the thing's way, with how long since the
                      thing was given its way. `--count cards` is the usual
                      ones for a board's cards (each move by where from and
                      where to, what a review came to, a question asked, work
                      left for a person), and is what `--per item` counts
                      where nothing is said. `--count none` counts nothing
  --count verdict=review.passed:card::passed
                      what of what it came to says the thing was accepted
                      (the last of several fields): each thing once. `show`
                      then says how many of each way's things were, over how
                      many it was given, and what it added up over those

Everything started a way is measured with the labels `compared=<name>` and
`way=<way>`. `show` is one screen to decide from: a column for each way (and
each version it ran) with how many things it was given, and under it what came
of them and how long after, what was chosen (a turn by its decision), what
was added up in all and for each thing (what turns cost, the tokens they read
and wrote), how many were accepted and what was added up for each of those
(all that was spent, the work that was not accepted with it), and what else
was measured. `{cli} metrics agent.turn --by
way,decision --label compared=<name>` splits one further. It counts; which
way is better is yours to say.

`share` says the shares again, with why: from then each way is given its part
of what comes next by them, whatever went before. A rule says them again
itself, as what is counted says: a gradual rollout, as a service's canary is.

  --grows slate --against usual --holds verdict=failed --over 20 --step 10 --most 50
                      once `slate` and `usual` have each had 20 things whose
                      `verdict` was counted since the shares were last set,
                      `slate` is given 10 more of every hundred, up to 50, where
                      its things came to `failed` no more often than
                      `usual`'s (`--at-least`: at least as often, for what is
                      wanted); where they did not, its share stays, or with
                      `--least 10` goes back a step, to 10 at least. Either
                      way what comes next is read afresh, and `show` says
                      each time the shares were said again and why. The rule
                      is yours: the daemon counts, and decides by it alone

`end` stops it. With `--goes <way>` everything is started that way from then
on, unmeasured, until you end it again with another way or none: that is also
how a blueprint of your own stands in for one that ships, and how you go back.
A comparison is in force for an instance only where whoever started it holds
what that instance runs with.

  {cli} compare start models --project shop --of std/lane-round --per item \\
      --way one --with one.role=first --way two --with two.role=second

`first` and `second` there are two roles of the project's `agents`, a row
for each, with its own model: a card whose way names a role no row has
stays in doing, and the channel says that no agent is available."
        ),
        // A factory's data and its copies, and who works in a factory and
        // where they do, are files of their own.
        _ => {
            return crate::help_copies::topic(name)
                .or_else(|| crate::help_who::topic(name))
                .or_else(|| crate::help_channels::topic(name))
                .or_else(|| crate::help_asked::topic(name))
                .or_else(|| crate::help_elevated::topic(name))
                .or_else(|| crate::help_granted::topic(name))
                .or_else(|| crate::help_issued::topic(name))
                .or_else(|| crate::help_members::topic(name))
                .or_else(|| crate::help_folders::topic(name))
                .or_else(|| crate::help_pins::topic(name))
                .or_else(|| crate::help_board::topic(name))
                .or_else(|| crate::help_trash::topic(name))
                .or_else(|| crate::help_storage::topic(name))
                .or_else(|| crate::help_table::topic(name))
                .or_else(|| crate::help_history::topic(name))
                .or_else(|| crate::help_steps::topic(name))
                .or_else(|| crate::help_limits::topic(name))
                .or_else(|| crate::help_queue::topic(name))
                .or_else(|| crate::help_templates::topic(name))
                .or_else(|| crate::help_notices::topic(name))
                .or_else(|| crate::help_measured::topic(name))
                .or_else(|| crate::help_stopping::topic(name))
                .or_else(|| crate::help_factory::topic(name));
        }
    })
}
