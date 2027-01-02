//! What the command line says of the limits a person changes while the
//! daemon runs: how often work is tried again and how much an agent is
//! shown, and how much memory what the factory starts may use, each a
//! setting with what ships as its default.

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "memory" => format!(
            "{cli} memory
{cli} memory all <amount | usual | none>
{cli} memory each <amount | usual | none>
{cli} memory on-failure <refuse | warn>

How much of this machine's memory what the factory starts may use, so that
one agent's work cannot take all of it and the machine down with it. `all`
is for everything it starts together; `each` is for each thing it starts (an
agent's turn, a step, a service, a page's block of code), with everything
that thing starts in turn. Shared memory is counted. The daemon itself is in
neither. The same is in System, under Memory. It is for whoever manages the
factory, holds at once for what runs already, and is kept over a restart.

  {cli} memory all 12GB       at most 12 GB for everything together
  {cli} memory each 800MB     at most 800 MB for each thing started
  {cli} memory all usual      what is worked out from the machine again

The factory reads back each limit it writes. If a limit fails, new work
is refused by default. Choose `warn` to let it run without a verified
limit. `{cli} memory` says why and the event is `memory.unheld`.

The usual for everything is half of the machine's memory, less where that
would leave the system under 4 GB; for each thing it is half of that.
Where whoever started the daemon holds it to a limit of their own, neither
is above that one.

Past a limit the system ends what uses the most of what is under it: for
`each`, a program of that one turn, step or service, and nothing of another.
Its step or turn says so where it fails, the inbox of the factory's owner
says it once an hour, and `{cli} memory` lists the last ones. That line is a
kind of notice, `memory.ended`: `{cli} inbox off memory.ended` turns it off
for you, and `{cli} inbox kind memory.ended --whom agent:<name>` tells
somebody else in the owner's place (`{cli} help notices`). An agent is
told its limit in its brief. Nothing is swapped to the disk to get round a
limit.

Limits are held on Linux, by the service manager every user has there
(systemd, with the `memory` controller handed to its users). On macOS and
Windows, and on a Linux without that, nothing is held, and `{cli} memory`
says so and why. A limit is against accident: a program with no wall runs as
whoever runs the daemon, and could leave it."
        ),
        "limits" | "limit" => format!(
            "{cli} record set <project>-stages-<n> again_most=2 | {cli} settings apply <project> boards
{cli} apply --process <the board's std/cards> --param history=60 --param comments=80
{cli} channel limits <channel> [--turns N|usual] [--shown N|usual]
{cli} channel limits --usual [--turns N|usual] [--shown N|usual]

How often work is tried again and how much an agent is shown are
settings, each with what ships as its default where nothing is said, and
each changed while the daemon runs, holding from then on.

A stage's row (`stages`, also its line in the board's settings file):
  again_most       1    how often a card whose agent said it was nearly
                        done, or whose time ran out, is given again
                        before it is left for a person; 0 never. From
                        the card's next round. A row of `segments` that
                        names std/turn says it in its own cell.
  regather_most    3    how often a card is gathered onto `into` where
                        that branch moved meanwhile
  rerun_most       3    how often a check that never exited is begun
                        again: the row's `after`, and a train's `gates`
  train_most       12   how often a train is gathered in one run
  conflicts_named  20   how many files that conflict are named to whoever
                        works a card whose branch no longer merges
  merge_as         merge  how a card's branch goes into the project's:
                        `merge` (a merge commit), `squash` (one commit
                        saying `message`) or `rebase` (its commits
                        replayed onto the project's branch, which then
                        moves on to them); a conflict either way is put
                        to its worker as a merge's is
  message          ${{item}}: ${{title}}  what the commit that puts it there
                        says (a merge's or a squash's)
  branch           lane/${{item}}  what a card's branch is called, said by
                        the stage that works it as its place is first
                        made (`${{title}}` made fit for a branch's name);
                        a card begun keeps the branch it has
The merge cells hold from the next merge, or the next train; `into` and a
train gather with merges whatever `merge_as` says.

A row of `segments`:
  tail             1200 how many characters of the end of what a failing
                        command printed its card goes back with

A row of the team (`agents`, also its line in the team's settings file):
  count            1    how many agents it brings up, from 0 to 1000; more
                        is refused where it is written, and another row of
                        the same role brings up more, who work as one with
                        these

The board's `std/cards` (`{cli} processes --all` lists it), applied
again with them changed, from the next comment on a card:
  history          30   lines of what happened to a card an agent asked
                        on it is shown
  comments         40   of what was said on it, the newest

A channel (help channel), from the next message, its own over the
factory's usual over what ships:
  turns_an_hour    30   turns its agents' messages, and apart from them
                        its bots', may start in an hour before they wait
                        for a person
  shown            12   earlier messages an agent is shown with a new one

A blueprint of your own may say how often what is done as one of its
steps fails sends the step back for another go with `retry`
(`recoveries` of a decision, 2 where it says nothing), and std/design and
std/visualise take how long their agent's turn may last (`within`, 30m),
and std/design how often a refused answer is sent back (`retries`, 2)."
        ),
        _ => return None,
    })
}
