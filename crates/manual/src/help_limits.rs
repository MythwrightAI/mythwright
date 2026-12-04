//! What the command line says of the limits a person changes while the
//! daemon runs: how often work is tried again and how much an agent is
//! shown, each a setting with what ships as its default.

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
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
  merge_as         merge  how a card's branch goes into the resource group's:
                        `merge` (a merge commit), `squash` (one commit
                        saying `message`) or `rebase` (its commits
                        replayed onto the resource group's branch, which then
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
