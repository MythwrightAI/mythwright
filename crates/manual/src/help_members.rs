//! What the command line says of who opens which project and workspace
//! (decision 0012): members, their reach, a project closed to its
//! workspace, an agent narrowed to its own project, and what an invitation
//! gives whoever it lets in.

/// Help for one of these topics, or `None` if it is not one of them.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "member" | "members" | "reach" | "narrow" => format!(
            "\
{cli} member [list]
{cli} member put <workspace> <who> [--named | --reach whole|named]
{cli} member take <workspace> <who>
{cli} member name <project> <who>...
{cli} member unname <project> <who>...
{cli} member open|close <project>
{cli} agent narrow <name>
{cli} agent wider
{cli} invite [email] [--workspace W [--reach whole|named] [--project P]...] [--group G]... [--channel C]...

Who opens a project is who it is open to, and nobody else: what they hold
says what they may do there, and not where. A person, an agent or a group
opens a project when it is named on it (`member name`), or when it is a
member of the project's workspace whose reach is `whole` and the project
is open to its workspace. A member whose reach is `named` opens only the
projects it is named on. A project closed to its workspace (`member close`)
is opened only by who is named on it. What a project holds (its board,
tables, pages, files, channels, environments, processes and what they say
as they run) is not there for whoever does not open it: a list leaves it
out, and asked for by its name it is answered as nothing there.

<who> is a person's handle or email, `agent:<name>` or `group:<id>`. A
group's members open what the group opens, and joining or leaving a group
is held to the same rules as naming somebody.

The factory's owner and whoever manages it (`admin`) open everything:
they are no boundary, and saying so is the point of saying it here. So
does a blueprint run by the factory's conductor; one run for a project
opens that project. A device opens what whoever linked it opens.

An agent works for the members of its project. It is not put to work on a
card, asked in a channel or given a process by somebody who opens less than
it does: the refusal names `{cli} agent narrow <name>`, which takes it out
of every workspace and off every other project, so that it opens its own
project alone and any member of that project may have it work.

An agent opens no more than whoever makes it. One made before that was so
is left as it is: `{cli} agent wider` lists the agents that open more than
whoever made them does now, for whoever manages the factory to narrow.

`{cli} invite` makes an invitation for a person to register. With
`--workspace` it says what they open once they are in: that workspace
alone, `whole` or `named` (`named` when `--project` is said, `whole` when
not), and the projects `--project` names, each of that workspace. Said with
nothing, it lets them in `whole` in every workspace, as everybody was before
invitations said where. Whoever invites gives nothing they do not open.
`--group`, said once for each, puts them in that group as they accept it,
asked of whoever invites as putting somebody in a group is (`{cli} help
group`). A group that is gone by then, or holds more than it did when the
invitation was made, is not joined, and that is said. `--channel`, said once
for each, brings them into that channel as they register, or asks them to
join it where it asks first (`{cli} help channel`): only a channel whoever
invites may write in, and one gone by then is passed over.

Each of these is for whoever manages the factory, and each change is an
event that says who made it."
        ),
        _ => return None,
    })
}
