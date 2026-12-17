//! What the command line says of the folders of this machine whose files
//! a table opens in a tab of their own.

/// Help for one of these topics, or `None` if it is not one of them.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "folders" | "folder" => format!(
            "{cli} folders [list]
{cli} folders add <folder> [--reader <scope>|group:<id>]
{cli} folders remove <folder>
{cli} folders read <file> [--tail N] [--from N] [--upto N]

A column of a table whose words say where a file is (its menu's \"Opens a
file\", or `file: true` where the table is declared) shows an Open beside
each: the file opens in a tab of its own, its last part first, searched,
and followed as it is written. A file in a project's folder is the
project's; anything else on this machine is read only from a folder said
here, and only by whoever that folder's reader takes: a scope
(`records:read` for everybody who reads tables), or the members of a group
(`group:<id>`). Left out, it is whoever manages the factory, who reads
every folder's files.

A path outside every folder said here, one that goes up by `..`, and one
through a link that leads out of its folder are refused, and so is a
folder that holds the factory's own data or where this command line keeps
its sessions. What is sent is a window of the file, a megabyte at most; a
file that is no text is said to be one. `folders read` writes that window
out as a tab shows it: its last part unless `--from` and `--upto` say which
bytes, or `--tail` how many of its last; where it is, on standard error.

Saying a folder, or who reads it, takes managing the factory and
confirming it's you (`elevated:grant`, help elevate): it shows a place of
the machine to people who did not see it. Taking one off takes managing
the factory only. System, under Files of this machine, does the same."
        ),
        _ => return None,
    })
}
