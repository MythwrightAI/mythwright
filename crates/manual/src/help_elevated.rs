//! What the command line says of elevated access: what is held only for a
//! few minutes after somebody confirms it's them, and the record of it.

/// Help for one of these topics, or `None` if it is not one of them.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "terminals" => format!(
            "{cli} terminals
{cli} terminals close <id>

`{cli} terminals` lists your open terminals by id, project and starting
folder. To end one, use its id from the first column with
`{cli} terminals close <id>`. Use your own signed-in session with `shell`.

If you lose the opening page, you can still list and close its terminals
from another session. The sign-in supplied inside the shell cannot do this.

Start a terminal on a signed-in client page in a project you can access.
You need `shell` and, by default, elevated access each time you open one
(`elevated:terminal`, see `{cli} help elevate`). One confirmation covers
every terminal you open while it lasts.

The factory can accept one proof per session. The usual limit is eight
open terminals per session.

On Unix the daemon starts a login shell in the project or a folder you
choose. Only the owner runs without a wall. Everyone else needs a working
wall and a folder inside the project. The shell has `{cli}` on its path,
signed in as you for this terminal alone, without your elevated access.

The opening page alone can type, resize or read its terminal stream.
Reconnecting takes the same session and page key. By default the page has
30 seconds to reconnect, and a terminal closes after 30 minutes without
input or output. A warning comes one minute before the idle limit.

Ending elevation leaves the shell running. Exiting the shell, losing
`shell`, ending the opening session or stopping the daemon ends it."
        ),
        "elevate" | "elevations" => format!(
            "{cli} elevate [<code>] [--end]
{cli} elevations [--all] [--limit N]

What cannot be put back, what hands power on and reading what is kept from
you are held only for a few minutes after you confirm it's you: deleting
for good from the Trash, removing a channel for good, starting a profile
over, giving a scope, changing a group, trusting a project's own files,
letting an agent past its wall, and reading a kept channel you are not in
(the scopes `elevated:erase`, `elevated:grant` and `elevated:read`). A key,
an agent and what a blueprint runs with never hold them.

`{cli} elevate` confirms it's you from this terminal: by proving it can
read the factory's data folder, which only whoever runs the factory on its
machine can, or else with your password. It lasts ten minutes unless the
factory says otherwise (System), and `{cli} elevate --end` ends it
sooner. A command refused for want of it is asked again by itself, elevated
for that one request by the same proof, and says so; nothing is left
elevated by that.

`{cli} elevate <code>` confirms it for the page that shows that code: the
client shows one where it asks you to confirm it's you and you have no
password, or would rather not type it.

`{cli} elevations` is the record: who was elevated, when, how, how it
ended, and everything they did while it lasted. `--all` is everybody's,
for whoever manages the factory; otherwise yours. Nothing changes or
removes it."
        ),
        _ => return None,
    })
}
