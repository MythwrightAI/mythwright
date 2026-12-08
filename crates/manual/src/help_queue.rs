//! What the command line says of what waits for an agent: what stopping
//! it does with that, and the order it takes it in, each a setting of its
//! slot with what was always done as its default (card 721); and one turn
//! called off, its agent kept (card 715).

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "queue" | "queues" => format!(
            "{cli} agent add <name> [--on-stop fail|keep|hand_on] [--order oldest|people_first|cards_first]
{cli} agent stop <name> [--queue fail|keep|hand_on]
{cli} agent turn stop <turn>
{cli} record set <project>-agents-<n> on_stop=keep order=people_first

What an agent is asked waits in its queue until it has finished what it has
in hand: a message said to it in a channel, a topic or on a card, and the
work a step gives it on a card. Two settings of its slot say what becomes of
that, each changed while the daemon runs and holding from then on.

  on_stop   fail      what stopping it does with what waits for it: each is
                      failed, saying its agent was stopped
            keep      each waits, and is taken when the agent is added back
                      (`{cli} agent add <name>`, or its fleet applied again);
                      a daemon started meanwhile keeps them waiting still
            hand_on   each goes to another agent of the same role in the same
                      project that is at work, the one with least in hand
                      first; one that no other may take is kept
  order     oldest    the oldest first
            people_first  what a message asked for (in a channel, a topic or
                      on a card) before card and task work, each the oldest
                      first
            cards_first   card and task work before what a message asked for

`{cli} agent stop <name> --queue <word>` says it for that one stop, over the
slot's; what the agent has in hand is stopped where it is, whichever is
said, and it says what became of each. `--idle` lets it finish all of it
instead. In a fleet each is a cell of the agent's row in the project's
`agents` table, and the agent's setup in the client says them under What
waits for it; its Stop asks which where something waits.

`{cli} agent turn stop <turn>` calls off one turn, its agent and the rest of
its queue kept (`{cli} agent turns <name>` lists each by its id): one in
hand is stopped where it is, its program with it, and ends failed, saying
who called it off, where it was asked; the next that waits is begun as after
any turn. One waiting is ended where it waits. It is called off by whoever
may stop the agent (`agents:write`), or by whoever asked it in a channel, who
needs nothing more; nobody else. A daemon stopped as it is called off does
not begin it again. The client's Stop on an agent at work does the same."
        ),
        _ => return None,
    })
}
