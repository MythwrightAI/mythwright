//! What the command line says of an agent's steps: the list of tasks its
//! program keeps as it works, read where it publishes one, and the
//! setting that asks an agent to keep one.

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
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
application resource group (`{cli} help part`), and a resource group may
have its own, `prompts/steps.md` among its own files, read first: changed,
they are told from the next turn, with nothing started again, and emptied,
nothing is added. That changes what the agent is told, and so may
change how it works, which is why it is off unless said. `--no-steps` turns
it off again: nothing is added. In a fleet it is the cell `steps` of the
agent's row (`on` or `off`), and the agent's setup in the client says it
as Ask it to list its steps before it starts."
        ),
        _ => return None,
    })
}
