//! What the command line says of stopping the daemon: at once, once what
//! is in hand is done, or at a step; and of stopping a project's work while
//! the daemon goes on.

/// Help for one of these topics, or `None` if it is not one of them.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "down" | "drain" => format!(
            "{cli} down                          stop the daemon now
{cli} down --drain [--within 10m]     stop it once what is in hand is done
{cli} down --at STEP [--of BLUEPRINT] stop it as a decision of that name begins (`help play`)

Plain `down` stops the daemon at once. What it runs is left running, and
`{cli} up` takes it up again: a step where it was, an agent's turn begun
again, or taken up where its program goes on without the daemon (`help
outlives`). On this machine `down` ends once the stop is over: when the
daemon has put its databases away and let go of its folder, and what kept it
running (`{cli} up`) has ended with it, which takes a moment as a rule. It
says what it waits for after two seconds, and after ninety fails, saying what
still has the folder; the daemon's own last line says where the stop's time
went.

`--drain` stops it once what it has in hand is done. From the moment it is
asked the daemon begins nothing new: nothing is applied (an apply is refused,
saying so), no handler's run is begun (what it hears waits for the next start),
and no agent is given a turn that no run asked for (what is said to one in a
channel waits for the next start). It then waits for the turns in hand and
the runs under way to end, and stops. What waits for a person (a review, a
question, a held card) has nothing in hand and holds nothing up.

It waits ten minutes at most, or as long as `--within` says (`90s`, `1h`), and
then stops anyway, saying what was still in hand and what becomes of each:
a turn whose agent's program goes on without the daemon is taken up where it
is, and any other is begun again, or left for a person where whoever asked for
it said so. `{cli} status` says that it drains and what it waits for, and so
does the client. `down` asked meanwhile stops it at once."
        ),
        "work" => format!(
            "{cli} work show [<project>|--all]                          how its work stands, and what is at work
{cli} work stop <project>|--all [--terminate|--safe] [--for 1h] [--no-wait]
{cli} work start <project>|--all                            go on from where it was stopped, or back on
{cli} work quiet <project>|--all [--for 10m]                 turned down while an application is in use

`work stop` stops the background work of one project, or of every project you
open, while the daemon goes on: to give the machine back, or to change what
is planned while nothing runs. From the moment it is asked nothing new begins:
no blueprint's handler, no next step, no step tried again, no agent's turn
that work asked for.

Where something is at work, it is said, and nothing is stopped until you
choose. `--terminate` cuts it now: an agent's turn and a step's command are
ended and kept, and `work start` takes each up once. What may not be cut half
way (a merge, a push, a deploy, a migration, a step that says `finish`) is let
finish first, and is said. `--safe` lets everything at work finish, agents'
turns among it, and begins nothing new. `--terminate` given while a safe stop
waits cuts at once. With nothing at work, it stops with no question.

The services its work started are stopped with it, and started again as it
goes on, unless `std/pause` is told `services: keep`. What is never stopped:
what a person asks an agent themself, messages, the board, pages, tables,
files and the API. It stays stopped over a restart of
the daemon. `--for 1h` starts it again after an hour; `--no-wait` answers
once nothing new begins, without waiting for what finishes. `work start` asked
while it is being stopped cuts nothing more, and goes on; `work stop` asked
while it is being started waits for the start, and then stops it.

`work quiet` turns its work down instead: it goes on, but a step that runs a
command waits, its programs run at a low priority, and one of its agents'
turns is begun at a time. It lasts
ten minutes unless asked for again, which is what an application does while
it is in use, and then it is back on by itself. How long, how low, how many
turns at once and whether a command waits are `std/pause`'s parameters.

Stopping takes `projects:stop`, starting `projects:start`, and turning down
`projects:quiet`, each held by its name alone. What a press begins is the blueprint `std/pause`, to be
changed as any is; should that not stop the project within ten seconds, it is
stopped without it. A project from before each had a journal of its own is
refused, saying how to give it one (`{cli} help apart`)."
        ),
        _ => return None,
    })
}
