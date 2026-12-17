//! Help on a project's environments (`help environments`), apart from the
//! other topics of who does what (`help_who`) for its length.

/// What `help environments` says.
pub fn environments() -> String {
    let cli = brand::CLI;
    format!(
            "{cli} project environment <project>                    its environments
{cli} project environment <project> <env>              one, with its variables
{cli} project environment <project> <env> add          made
{cli} project environment <project> <env> remove       taken away, with its variables
{cli} project environment <project> <env> remove --look   what removing it would stop, and nothing removed
{cli} project environment <project> <env> secrets      its secrets, set or not, and what each is handed to
{cli} project environment <project> <env> set K=V... [--agents | --not]
{cli} project environment <project> <env> unset K...
{cli} project environment <project> <env> agents K... [--not]
{cli} project environment <project> <env> deploy <blueprint>|--none
{cli} project environment <project> <env> approve <who>...|--none
{cli} project environment <project> <env> branches <branch>...|--any
{cli} project environment <project> <env> run <branch>
{cli} project environment <project> <env> builder [<name>|--none]
{cli} project environment <project> <env> builder new <shape> <name> FIELD=value...
{cli} project environment <project> <env> members [add|remove <who>...|--none]
{cli} project environment <project> members [add|remove <who>...|--none]
{cli} project branches <project> [--fetch]

An environment is a project's own: a named set of variables, such as `dev`,
`staging` and `prod` (lowercase letters, digits and `-`), one of which the
project's instances are started under, so that one blueprint does the
right thing in each. Each project says its own; one may have none. It is
not the profile, which is a copy of the whole factory (`help profile`).

A variable is a name (letters, digits and `_`) and a plain value: text, a
number, or true or false; a value that reads as one of those is that, and
anything else is text. `set` sets those it names and leaves the rest.

An agent that works under an environment is handed only the variables
marked for agents, under their own names, and is shown nothing of the rest:
`set ... --agents` or `agents K...` marks them, and `--not` takes the mark
off. Nothing is marked unless somebody says so, and a name the application
sets itself (`PATH`, `HOME`, `FACTORY_...`) is never handed on. An agent
works under the environment of what brings it up, or the one said as it is
added by hand (`{cli} agent add <name> --project P --environment E`); its
program is handed the marked variables, the marked secrets as the variable
each is marked with, and the keys its slot names from that environment
first, never the factory's in place of one it lists and does not hand on.

Reading them takes reading the project. Changing them takes writing the
project, `shell` and `secrets:use`, since what is said there reaches the
commands and the secrets of what is applied. Every change is said by name,
never by value (`project.environment.*`). They go with the project into a
copy of the factory and when it is moved to a journal of its own.

A variable is not for secrets: it is shown to whoever may read the
project. An environment has secrets of its own, set by name and never
shown (`{cli} secret set <name> --project P --environment E`, `help
secret`); taking away an environment that lists any takes what setting one
takes, and their values go with it.

What is applied for a project that has environments is applied under one
of them, which is said (`{cli} apply <name> --project P --environment E`),
or it is refused naming them; a project with none runs as it always did.
What a decision starts is under its parent's, and an instance runs under the
one it was applied under for its life: applied again saying another, it is
refused. Its programs are told `FACTORY_ENVIRONMENT`, and `{{ secret: stripe }}` is the environment's `stripe` where it lists one
and the factory's otherwise. They start from a clean environment, with
nothing of the one the factory was started in but where things are and how
text is written: a token kept in that shell reaches none of them, and what
one needs is given to it here, as a variable or a secret. What an agent applies reads, and is handed,
only what is marked for agents. An environment is not taken away while
anything runs under it.

An environment may say how it is loaded from a branch: `deploy <blueprint>`
names a blueprint, the factory's own or one that ships, and `run <branch>`
starts it for the project under the environment, as you, handed the branch
as its setting `branch` (and the commit as `commit`, where it takes one).
It is started under the key `deploy-<env>` and decides from the start each
time; one that does not take `branch` is refused. What it does is the
blueprint's. What the
environment was last loaded with (the branch, the commit, who and when) is
kept with it and said with it, and how that went is its run's to say. Where
nothing was loaded so, its last run is the latest run of anything applied
under it, said as what was applied.

An environment is built and run by its builder: `builder <name>` chooses
one of the project's blueprints that take a branch (`builder` lists them,
and the shapes `new` makes), and `builder new <shape> <name> FIELD=value...`
writes one as a blueprint of the project's own and chooses it. The shapes:
`command` (`command=`), `service` (`build=`, `start=`, `port=`), `site`
(`build=`, `folder=`, `port=`, served by `{cli} site serve`) and `image`
(`dockerfile=`, `image=`, `program=`). Each checks the branch out as a
worktree in `.builds/<env>` first, and is the project's to change.

Who sees them is open to whoever may read the project until somebody is
named: `members add <who>...` of the project's environments as a whole keeps
the page, the list and every environment to its members; of one environment
it keeps that one (its variables, its secrets and what runs under it) to
its own. A member is a person by their name or email, or an agent by its
name; an agent that is not one is handed nothing of it and its turn does
not start under it. Whoever may change environments' secrets
(`environments:secrets`) manages them: sees every one and says who the
members are. `members --none` opens it again.

An environment may say who approves what goes under it: `approve <who>...`
names people, each by their name or email, and `--none` nobody. A run that
waits for a person to let it go on (`approval.ask`) and names the
environment, or runs under it, is let go on by one of them and by nobody
else, whoever started it among them only where they are named; with nobody
named, anybody who may apply lets it go on but whoever started it. Saying
who approves takes what changing its secrets takes (`environments:secrets`).
A run that waits is decided from the line it tells each of them in their
inbox, or with `{cli} approve <ask>` and `{cli} decline <ask>`.

Who approves is held where something comes to run under it: anything
started under it by somebody it does not name (Run, an apply, a step of a
pipeline that says `environment: <env>`) is refused unless it is started
by a run that holds a go-ahead one of them gave (a step of `approval.ask`
with `environment: <env>` before it). And `branches <branch>...` says
which branches may be run under it, each by its name (`main`,
`origin/main`) or a beginning ended by `*` (`release/*`), `--any` for any:
what is handed another (Run's branch, a step's `branch`) is refused.
Saying it takes what saying who approves takes.

`{cli} project branches <project>` lists the branches of the project's
repository, its own and as each remote holds them (`origin/dev`); a project
that is no repository has none. `--fetch` asks its remotes what they have
now, as whoever runs the daemon and prompting nobody, and says what came;
that is the network, and takes writing the project and `shell`, since a
repository's settings may name a program git starts to reach a remote."
        )
}
