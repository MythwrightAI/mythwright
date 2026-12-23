//! `help packages`: what runs agents beyond the built-in assistant, how a package is installed from a folder or
//! an archive checked by its hash, and what is kept of where it came from.

pub fn packages() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} package list | check <folder> | add <folder>... [--sha256 <hex>]... | add <name>... | update <name>...|--all | remove <name> | models <name> [--fresh] | modes <name> | create <name> --agent <agent> [--workspace W]

Out of the box an agent runs on the built-in assistant, which needs no model
and understands only a few requests. A real agent is somebody's command-line
program, and this product does not know any of them: each comes as a
package, a folder with an `extension.yaml` that says which program
it is, how a turn is put to it, how what it prints is read, and how to ask it
which models it offers.

  {cli} package check <folder>  read and check a package as installing would, here, installing nothing
                                (it says its version and SHA-256; an archive is read alike)
  {cli} package add <folder>    install a package (it is checked first); `--sha256 <hex>` refuses it
                                unless its files hashed as one are that (`check` says how it is hashed)
  {cli} package add <archive> --sha256 <hex>
                                install a package from its archive (.tar, .tar.gz, .tgz or .zip),
                                refused unless the archive's SHA-256 is the one given
  {cli} package add <name>      install one that came with this installation; over one of
                                that name, it replaces it and keeps the old copy beside it
  {cli} package list            what is installed, whether its program is here, and which are
                                not the ones that came with this installation
  {cli} package update <name>   take the one that came with this installation in place of the
                                installed copy of that name, and say where the two differed
  {cli} package update --all    the same for every installed package that is not the one that came,
                                as one step (several names are taken the same way)
  {cli} package models <name>   the models it offers, as the program itself lists them
  {cli} package modes <name>    its program's own approval modes, in the program's words: what
                                each lets it do unasked, which is its default, and which of
                                `read`, `edit` and `full` each stands for. The program enforces
                                them, not the factory, and they differ from program to program;
                                an agent is given one with `agent add --permission <mode>`
  {cli} package remove <name>
  {cli} package create <name> --agent <agent> [--workspace W]
                                open a channel to make a package in with an agent that runs here:
                                the factory's conductor says there how one is made, with the guide,
                                and tells the agent what the channel is for. Nothing is installed:
                                what the agent writes is added with `package add` once looked at

A package may say its version (`version: 1.2.0`) and what it needs: a version
of the program, and other packages at their versions (`requires`). One whose
needs are not met is refused, each need in a sentence, and a package another
installed one needs is not removed until that one is, nor replaced by a version
that does not meet that need.

Several packages are installed as one step: `add` given several, and `update`
given several names or `--all`. Their needs are checked against each other as
if all were in place, so two that need each other's new version go together.
All of them are installed or none, and every unmet need is said at once.

A package is installed as a copy, kept with where it came from: the program,
a folder, a file or an archive, with its version, its SHA-256 and its manifest
as it came. `list` says each. An installation that is upgraded goes on with the
copy: what a newer program's package says is not said here until the one that
came is taken. Nothing takes it unasked. `list` says where the two differ, and
whether the copy is as an earlier program left it, was changed since, or came
from elsewhere. `update` replaces the copy whatever was changed in it, and
keeps it beside the new one (`extension.was.yaml`).

Nothing is fetched from anywhere: a package is a folder or an archive on this
machine. No signature is checked yet; the SHA-256 is checked where it is given.

Then `{cli} agent add <name> --adapter <package> [--model <id>]`, or pick
both when bringing an agent into a channel. The program must be installed and
signed in on the daemon's device, as whoever runs the daemon.

An agent of a fleet runs on what its row of the project's `agents` says, in
the cell `adapter`, and is changed there:

  {cli} record list <project> agents                       the rows, each by its id
  {cli} record set <project>-agents-2 adapter=<package>  the agents of that row, from their next piece of work

A row that says none has its agents run on what could run an agent when
they were first brought up: a package that was installed with its program
there, else the built-in assistant. Installing a package later does not
move a fleet that is up, so its rows are told.

A package may bring blueprints as well as, or instead of, an agent: how
somebody's product is kept in step. While it is installed they are started by
name, `{cli} apply <package>/<name>`, and `{cli} package list` says which
there are. One of them has no more authority than whoever starts it.

It may bring actions too: each a way its program is run, which a blueprint
decides as `<package>.<name>`. The program is run directly, with no shell, and
doing one takes `extensions:<package>` rather than `shell`. `{cli} package
list` says which there are, and `{cli} actions <package>.<name>` shows one.

Writing one, step by step, is `{cli} help extension`; the client's Create
extension opens a channel to write one in with an agent of the factory."
    )
}

pub fn extension() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} extension list [--actions] [--project P]
{cli} extension show <name> [--project P]
{cli} extension try <name> [--project P]
{cli} extension set <name> <setting>=<value> [--project P | --workspace W]
{cli} extension on <name> [--project P | --workspace W]
{cli} extension off <name> [--project P | --workspace W]
{cli} extension changes <name>
{cli} extension update <name>... [--accept-changes]
{cli} extension update --all [--accept-changes]

List puts extensions needing attention first. Add --actions for the actions
they bring. Show includes settings, permissions and visible agents, projects
and triggers. Try checks local requirements without starting a program.
A sign-in file can be present even when its credentials have expired.

An administrator can set enabled, agent, actions, views, blueprints or
runners to on or off where the extension provides them. On and off change
enabled. A project can restrict what the factory allows. Turning it on
there leaves factory restrictions in force. Use --workspace to change all
its current projects together. Work already started can finish.
No installed files or agents are removed.

Changes compares the installed copy with the local bundled copy. Read it
before updating. When declared access changes, repeat the update with
--accept-changes to take it. Nothing is fetched.

Use --json for structured results. Apps can read the same list with
GET /api/packages?whole=true and add &name=NAME for one extension.
An app manages its own extensions, such as moon glass's listed by ArgoFab.

The older `{cli} package` commands still work. The same forms follow here.

{}",
        packages().replace(&format!("{cli} package "), &format!("{cli} extension "))
    )
}
