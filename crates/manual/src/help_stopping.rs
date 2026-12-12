//! What the command line says of stopping the daemon: at once, once what
//! is in hand is done, or at a step.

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
        _ => return None,
    })
}
