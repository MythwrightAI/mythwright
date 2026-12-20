//! What the command line says of elevated access: what is held only for a
//! few minutes after somebody confirms it's them, and the record of it.

/// Help for one of these topics, or `None` if it is not one of them.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "terminals" => format!(
            "{cli} terminals [close <id>]\n\nList your open terminals or close one by its id. Opening a shell takes a signed-in client page."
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
