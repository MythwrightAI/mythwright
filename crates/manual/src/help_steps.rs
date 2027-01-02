//! What the command line says of an agent's steps: the list of tasks its
//! program keeps as it works, read where it publishes one, and the
//! setting that asks an agent to keep one; and of the commands an agent
//! may run unasked under `edit` (card 483).

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "working" => format!(
            r#"{cli} working set "Read the spec" "Choose the stack" "Write the plan"
{cli} working set <lines...> [--turn ID | --card ID]
{cli} working doing 2
{cli} working done 2
{cli} working clear
{cli} working <agent>
{cli} working after [duration|usual]

For several steps or work lasting past the time set with `working after`
(usually 5m), give your list and mark each line as you go. Skip short
answers. Give 1 to 20 lines of at most 160 characters each. A new list
starts with every line waiting. Your program can supply the same list.
The latest change wins. Clearing it sends an empty list.

Only an agent can change its list. When working outside, use your joined
identity. Add --turn ID to each change if several seats wait for you.
With no turn, set uses your one card in Doing in your project. Add --card ID
to choose a card assigned to you in Doing. With neither, clear your list
when you finish.

Read a live list by agent name. It shows how long the current line has
stood and marks it unchanged after the same interval. Whoever manages
agents can set the interval. A card's path keeps the last list after
the work ends. A list sends no message."#
        ),
        "steps" => format!(
            "{cli} agent add <name> --steps | --no-steps

Some agents' programs keep a list of the tasks they set out to do in a
turn, and say it as they go: a to-do list, a task list or a plan, each
task with its words and whether it is waiting, being done or done. Where a
program's package says how its program tells it, the factory reads that
list as the turn goes and shows it beside the agent wherever it is said to
be at work: a bar of a segment for each task, each saying its words. A
program that keeps none, or keeps one and does not say it, is shown at work
with what it last did. Nothing of this asks a program for anything: it is
read from what it prints anyway.

With `--steps` the agent is asked to keep one: the words of the prompt
`steps` are added to what it is told before each turn (as it ships, one
sentence asking it to write the steps it will take as a to-do list before
it starts and to keep it current as it goes); and where its program keeps
such a list only when told to, its package turns that on for its turns.
The words are a part of the factory, the file `prompts/steps.md` of its
application project (`{cli} help part`), and a project may have its own,
`prompts/steps.md` among its own files, read first: changed, they are told
from the next turn, with nothing started again, and emptied, nothing is
added. That changes what the agent is told, and so may
change how it works, which is why it is off unless said. `--no-steps` turns
it off again: nothing is added. In a fleet it is the cell `steps` of the
agent's row (`on` or `off`), and the agent's setup in the client says it
as Ask it to list its steps before it starts."
        ),
        "commands" | "command" => format!(
            "{cli} agent add <name> --command \"npm test\" [--command \"node --test\"]... | --no-commands

(`{cli} help` lists every command of {cli}; this is the commands an agent
may run.) An agent's program is held to its approval mode. On `edit` it
changes files where it works, and any command it would ask about is
refused, since in a piece of work nobody is there to answer: so it cannot
run the project's own tests. On `full` it runs anything unasked.

Its commands sit between the two: each is a program and its first words
(`npm test`, `cargo test -p shop`, `node --test`), which its program may run
on `edit` with nobody asked, as written and with anything after it, and
nothing else is let through. Name as much of a command as you mean: `npm`
alone lets it run anything `npm` runs. A command is letters, digits, spaces
and `-_./=:+@%`, with nothing that joins, redirects or expands commands
(`;`, `&&`, `|`, `>`, `$(`, backticks, `*`); one that has any is refused,
saying which, so that a command allowed cannot be widened into another.

`{cli} measure` follows the same list. On `read` it runs nothing, and on
`edit` the command after `--` must match a named command. Ask a person
on the card for any command the slot refuses. The commands of `{cli}` that
start a server or write files here without asking the factory
(`{cli} site`, `{cli} store`, `{cli} docs` and the like) take `full`.

A command named with no folder (`rg`, `cargo test`) is the program that was
first on the `PATH` as the turn began. `{cli} measure` starts that file, with
that `PATH`, or it starts nothing and says why. Where it was installed again
meanwhile, it goes with the next turn. A whole path is the surest name.

Behind a wall the agent can put no other program in its place. Its `PATH`
there has only folders that it can put nothing in. A folder is left out where
it is not written from the top, is not on this machine, is not shown to the
agent, or is the agent's to change. So a tool the agent installed in its own
home, in `~/.local/bin` say, is not found by its bare name: `{cli} measure`
says so, and the agent's own shell says `not found`. Name it with its path.

A program in a folder of the `PATH` may be a link to a place the agent is not
shown, as `npm` often is. It does not run then. Let the agent read the folder
it leads to (`--reads`). Where it leads to a file the agent may change, name
that file with its path if you mean it.

Some of this stays open. With no wall an agent may write what you may, the
program itself too. What a named program starts itself, it finds by its own
rules. An agent may also set a `PATH`, or another variable, for a command it
has its own program run, or in the files its shell reads as it starts. Whether
that program then still lets a named command pass is not known.

A few more write what they answer to a file or a folder here, where they are
told one: `{cli} attachment --out`, `{cli} page preview --out`,
`{cli} telemetry captured --out`, and `{cli} design versions --out` with
`{cli} design publish --to`. An agent on `edit` has them write in the folder
it works in and nowhere else: not by a link that leads out of it, nor at or
below a name that begins with a dot. One on `read` has them write nothing
here; each can be asked without that flag. An agent on `full` and a person
have them write anywhere.

An agent on `read` or `edit` can also not change what its program goes by,
where the program's package says how it is held (`docs/extensions.md`,
`held`). Such a program is told the agent's instructions and the project's
own guide, and reads no settings the agent could have written. Of your own
settings only what its package lists goes along, such as how you sign in;
`{cli} agent try <name>` names the keys that stay behind.

A command that runs the project's own code runs whatever the agent wrote
there, and can then do whatever the wall allows. So naming one it may not
yet run takes `shell`, as `full` does; taking one away takes nothing more.
They are used only on `edit`: on `read` and `full` they are kept and have no
effect, and saying so is what changing the agent answers. Whether a program
can be held to such a list is its package's to say (`{cli} package modes <name>` says it, and the agent's
setup in the client says it under the box). An agent on a program that
cannot be held to one is refused a list, never run more or less freely
than it was told.

In a fleet it is the cell `commands` of the agent's row, a list, which a
team file says as `commands = [\"npm test\", \"node --test\"]`
(`{cli} help settings`); the agent's setup in the client says it as
Commands it may run unasked on edit, a line each."
        ),
        _ => return None,
    })
}
