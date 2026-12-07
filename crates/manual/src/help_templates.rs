//! What the command line says of agent templates (card 870): where a new
//! agent starts, since one made from nothing holds nothing.

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "template" | "templates" => format!(
            "{cli} agent templates
{cli} agent template show <template>
{cli} agent template save <template> --from <agent> [--title T] | --file <file>
{cli} agent template vouch <template>
{cli} agent template remove <template>
{cli} agent add <name> --template <template> [--yes]

A new agent holds nothing until it is given something: it answers what it is
asked in a channel or on a page, and asks nothing of the factory itself (on a
card it is asked only where it may read the card). A template is where one starts instead: what it holds, its role, what
it is told and how much it may do unasked. `agent add --template` prints what
the template gives before it adds the agent, and asks at a terminal unless told
`--yes`; what else is said on the line goes over it. Nothing follows a template
once the agent is made: to change agents together, change a fleet's rows or a
group they are in.

Five ship: Project worker (`worker`) and Reviewer (`reviewer`), of the project
you say; and Visual maker (`visual-maker`), Channel assistant
(`channel-assistant`) and Helper (`helper`, what an agent added by hand held
before templates), of no project.

Each is a file of the application project, `agents/<template>.toml`, read
first as the factory's own once it is changed there; an upgrade carries a
change as it carries any part's (`{cli} help part`). A template says
`title`, `says`, `project` (`ask` or `none`), `offered`, `first`, `works`,
`role`, `rank`, `told`, `permission` (`read` or `edit`), `holds`, `groups`,
`git`, `steps`, `on_stop` and `order`. `groups` names groups its agents are
put in, in place of scopes or beside them: each is asked of whoever adds an
agent from it as putting it in that group is (`{cli} help group`). It never says what lets a program past its
wall, at a secret or beyond the factory (`wall`, `reads`, `changes`,
`outlives`, `web`, `secrets`, `signins`, `permission = \"full\"`), which the
door says, nor its name, program, model or channel; and `holds` never names
`shell`, `secrets:use`, `environments:secrets` or `admin`.

A template is used only as somebody vouched for it: what ships, by shipping;
one saved with `template save`, by whoever saved it; one written any other
way (in an editor, by an agent), by `template vouch`, which shows it whole
first. Each is the factory's owner's or whoever manages it (`admin`), and
takes `agents:write` and holding everything the template gives, its
groups' scopes among it.
One whose file changed since is refused at every door until it is vouched
for again, so an agent that may write files cannot have the next person
give more than they read."
        ),
        _ => return None,
    })
}
