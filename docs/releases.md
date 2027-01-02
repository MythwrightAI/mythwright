<!-- public -->

# Releases

What each release of Mythwright is, the newest first, after what is in
none yet (*Unreleased*). A release is a heading of the second level in
this file, and the client's list of releases in System › Version is read
from those headings.

## 0.6.0: agents held more firmly, and a package without a client

Still a preview, with what landed since 0.5.3. Agents are held more firmly to
what you let them do, a project with many worktrees no longer slows them down,
and the package holds the daemon and `mw` alone. Read *Before you upgrade*
first: some things stop working until you change them.

**Before you upgrade.**

- **Keep a copy of the data folder first,** made with the factory stopped
  (`mw down`). On Linux the folder is `~/.local/share/mythwright` unless you
  chose another. Once this version has started on it, 0.5.3 refuses to open it,
  and only the copy leads back ([upgrading.md](upgrading.md)).
- **A release is signed**, and `mw install <file>` checks it before anything is
  put in place ([upgrading.md](upgrading.md)). 0.5.3 cannot check it: check this
  first one by hand ([checking-a-release.md](checking-a-release.md)). Nightlies
  are not signed.
- **The package no longer carries a client.** Up to 0.5.3 it did, and `mw open`
  opened it in a browser. Now a package holds the daemon and `mw`, which does
  everything (`mw help`). With no client beside it, the daemon's address answers
  a page that says so. A client is a program of its own, put beside the factory
  ([install.md](install.md#a-client)).
- **Do not change a project's id for now**
  (`mw project rename <project> <name> --id <new-id>`). Its pages may then go to
  the usual workspace, where others can read them. It is to be mended in a later
  release.
- **A program behind a wall now changes only the card's worktree it works in.**
  It reads the worktrees of other cards and of builds, with what is not committed
  there, and can start scripts that lie in them. This takes something away from
  three that are started in the project's own folder:
  - **a command of yours,** such as an `after`, a pipeline's or a script, no longer
    writes or commits in a card's worktree or a build. One that turns a merge back
    when something fails would then turn back good work, so look at yours first;
  - **an agent on `git: write`** no longer commits in a card's worktree from there;
  - **a terminal behind a wall,** opened by somebody who is not the owner, only
    reads them too.
  - **The way on is to start it in that worktree.** A `cd` inside the command does
    not help.
    - A `shell` step or a service of your own blueprint says it: `cwd: .lanes/<card>`.
    - A check of a stage works in the card's worktree already, unless its row says
      `in = "project"`.
    - An `after` always starts in the project's folder and cannot be given another.
      Have a step of a blueprint of your own do what it did in a worktree.
    - An agent that works a card is started in the card's worktree already. A
      terminal is opened in the folder you choose for it.
- **Renaming a branch that another card's worktree is on leaves that worktree
  without its branch,** when a program behind a wall does it. Git renames the
  branch and then says that it could not tell the worktree.
  - The factory then commits and merges nothing of that card, and leaves every file
    as it is. It says which command puts the branch back: `git branch <name>
    <commit>`, in the project's folder. Where git's log there no longer says which
    commit it was, it says how to find it.
  - An agent that commits by itself may have made a commit with nothing before it
    by then. Such a branch is not merged, in any way, and it is said why.
  - An agent on `git: write` can still move, rename or delete the branch of another
    card.
- **Git may print errors about other worktrees' logs** (`cannot lock ref`, `failed
  to run reflog`) after a commit behind a wall that went well. It was tidying the
  repository, which it does all the same.

**New: a watcher for work that has stopped, off until you turn it on.**

- **What it does once it is on.** Every 15 minutes it looks for cards and mentions
  that an agent has owed an answer to for an hour, and gives that agent a turn.
  After two turns with no answer it tells whoever made the project. A card in Doing
  it first puts back in Ready, once. A card that waits for somebody else is left
  alone.
- **It costs money.** Each reminder is a paid turn, and each is said in the owner's
  Inbox. A card put back in Ready is begun again by a worker, which is new paid
  work that the limit for a day does not count.
- **It is off, after an upgrade too,** and only somebody with every right the owner
  has can turn it on. `<application>` is the id of the factory's application
  project, and `asks` is the most it asks in a day. Without `asks` there is no
  limit (`mw help settings`):
  `mw record add <application> reminders title=Watcher find=watcher on=true asks=20`
- **To turn it off again:** `mw record set <id> on=false`, with the id that the
  first command gave.
- **If you ran a nightly,** a watcher may have been at work there with nobody
  asked. The upgrade turns it off. Rules changed before are not used until the
  owner saves them again, and the owner's Inbox says so once.

**Agents and what they may run.**

- Through `mw measure`, an agent on `edit` runs only the commands its slot
  names, and one on `read` runs none. An agent on `full` runs anything, as
  before, and an agent program with a sandbox of its own keeps its own
  rules. In 0.5.3 putting `mw measure` in front of a command let an agent
  run anything. The commands of `mw` that start a server or write files
  here without asking the factory (`mw site`, `mw store`, `mw docs` and
  the like) now take `full` too.
- An agent that may change a folder which holds the factory's own data is
  no longer started, and its turn fails naming that folder. After the
  upgrade, take the folder out of what the agent may change, or name a
  narrower one that does not hold the factory's data, and ask it again.
- A build that an agent on `edit` measures no longer says its commit and
  branch.
- **Security: an agent on `read` or `edit` can no longer give itself more by a
  settings file of its own program.** The program reads settings as it starts, in
  the agent's home and in the project, and the agent writes in both. A hook it
  put there was run at its next turn, whatever its slot allowed. 0.5.3 and
  earlier are open to it.
  - **A factory that is upgraded stays open until its packages are taken again**:
    `mw package update claude`, and `mw package update grok`.
  - **What such an agent on `claude` no longer goes by:** skills, subagents and
    servers kept in your settings or the project's, and the hooks, rules and
    permissions there. Also `.claude/rules`, `CLAUDE.local.md`, and a `CLAUDE.md`
    in a folder below the one it works in. An agent that needs them works on
    `full`.
  - **What it is still told:** its standing instructions, and the project's own
    `CLAUDE.md`, as text, with what that brings in from inside the project.
  - **What still goes along of your own `~/.claude/settings.json`:** how you sign
    in, `permissions.deny`, your `model` where the agent names none, and
    `apiKeyHelper`. `mw agent try <name>` names the keys that stay behind.
  - **An agent may no longer start if you sign in by `apiKeyHelper`.** It has to
    be the whole path of one script that the agent may read and not change. Its
    turn says what to do: list the script with `--reads`, or give the agent a
    sign-in the factory holds (`mw help signin`).
  - **Nor where an agent may write those settings**: they are a link into a folder
    under its `--changes`, say, or in one that another agent may change. Keep the
    file where no agent may change anything ([extensions.md](extensions.md), `held`).
  - A turn that is handed a key out of your settings does not outlive the daemon
    (`mw help outlives`).
  - `mw` writes a file for such an agent (`--out`, `--to`) only in the folder it
    works in, and none on `read`. Before, it wrote wherever the agent said
    (`mw help commands`).
  - **`grok` is held another way, and that was never played with the program.**
    What is not known of it is in `extensions/grok/README.md`.
  - **What stays open.** A command you name for an agent that runs what it wrote,
    such as `cargo test`, can do whatever the wall allows. An agent with no wall
    can write your own settings. So can one that may change the folder they are
    in, where the file is not there yet, and it is then handed what it wrote:
    make the file first.
- **An agent on `claude` that draws a key the factory holds now signs in with
  it** (`mw agent add <name> --signin key`). In 0.5.3 and earlier each of its
  turns failed with "Not logged in". A token was not affected.
  - **A factory that is upgraded goes on failing so until its package is taken
    again**: `mw package update claude`.
  - Take the package after the upgrade and not before: 0.5.3 and earlier refuse
    this one as it is installed, naming the fields they do not know, and keep
    the one they have.
  - On Windows it was not tried. A token is the surer sign-in there.
- **A turn no longer ends because its sign-in was renewed while it worked.** In
  0.5.3 it ended with `OAuth session expired and could not be refreshed`. Now its
  program is started once more and reads the renewed sign-in.
  - The first turn of a conversation then begins its work anew, and is paid for
    anew. The files it changed are still there.
  - Take the package again for this: `mw package update claude`.
- **With an address of your own for the provider (`ANTHROPIC_BASE_URL`), a turn of
  `claude` on `read` that gave its answer counts as done**, also where a command
  was refused on the way. Before, the whole turn counted as failed and its answer
  was not used. Take the package again: `mw package update claude`.
- **Security: a command you name with no folder is the program you have, and not
  one the agent put there.** An agent on `edit` that may run `rg` could put a
  program of that name in a folder of the `PATH` that it can write in. Now the
  factory looks once, as the turn begins, and `mw measure` starts that file or
  nothing (`mw help commands`).
  - Behind a wall the file is held, and the agent's own shell finds the same one.
  - **A tool an agent installed in its own home is no longer found by its bare
    name.** Its `PATH` behind a wall has only folders that it can put nothing
    in. Name the tool with its path: `--command /home/you/.local/bin/tool`.
  - **A program that is a link to a folder the agent is not shown** does not run,
    as before, and now says why. List that folder with `--reads`. Where the link
    leads into a folder the agent may change, as `~/.local/bin/tool` to a
    project's build, it no longer runs by its bare name for an agent on `read`
    or `edit`.
  - A program that is installed again in the middle of a turn goes with the next
    turn.
  - An agent on `full` keeps its `PATH`, and so does one with no wall.
  - **What stays open.** An agent with no wall can write the program itself. What
    a named program starts, it finds by its own rules. An agent may set a `PATH`
    for a command it has its own program run, and what that program's rules make
    of it is not known. A whole path is the surest name.

- **Security.** A live page, a project's site and the code of a project's
  document are handed only to those who open the project. Anybody else, an
  agent of another project among them, is answered as for a project that is
  not there. Up to now, whoever could read the files of one project could
  read those of another this way. A site, live or published, also no longer
  shows the title of a page that whoever draws or publishes it does not open.
- **An agent no longer has a card worked again past its limit.** Where an
  agent leads your cards and two rounds are too few, raise `rounds` on the
  row of the stage that reviews (`mw record set shop-stages-2 rounds=6`).
  - In 0.5.3 and earlier, a card sent back that often waited for a person,
    but an agent that moved it had it worked again with no end. Now such a
    move is refused with why, and so is its Fail in a message that lists
    the card. It may still pass, close or put the card aside.
  - A card that was past its limit before the upgrade is held too. Only one
    already put aside, in a column before review, may be put back by an agent
    once more ([fleet.md](fleet.md#sent-back)).
- A card's path says why the card waits as a field, `waits`: work stopped,
  other cards, an empty role, its turn or a person, with who, which and
  since when. A stopped project is no longer said to lack a worker
  (*Why a card waits* in [the guide to the fleet](fleet.md)).
- **Security.** A project's file posted in a channel is read only by those who
  open that project, one posted before this release too. To anybody else it is
  `kept`, with its name alone; `mw post --attach <file> --copy` hands a copy to
  everybody who reads the channel. The events of a channel no longer say a
  file's project and path, nor which document was added to it or taken away,
  and a run that kept such an event is shown without them.
- **Security.** A blueprint somebody loaded begins only the versions its own
  project has, those the factory keeps and those that ship, whoever it runs
  as. A version of another project is answered as one that is not there, also
  where it is handed to a blueprint that ships or named in a followed
  settings file. A name with no version is asked too, where it is begun in
  another project than the blueprint's own.
  - **This narrows the hole and does not close it yet.** A step of such a
    blueprint can still write another project's version into a row, or give it
    to an agent, and it is then begun from there. Until that is closed, load
    only blueprints whose writer you trust with every project you open.
- **Security.** What somebody hands a pipeline as they run it by hand can no
  longer have a blueprint of a project they do not open begun. A version
  named there is asked of whoever asks, and one that is not there for them is
  refused as one nobody has. What the pipeline's row says is as it was. A
  pipeline also no longer has another run begun by saying itself that one is
  due (`pipeline.fired`): ask for it, with `pipeline.asked`.
- **This stops working, on purpose:** a blueprint loaded in one project that
  begins another project's version by its number (`recipe@2`), or that
  project's own by its name alone there, also where you open both. So does a
  project's own copy of a shipped blueprint that takes such a number from a
  row. Load that version in the project that uses it: `mw blueprint load
  <name> <file> --project <project>`. What is running already goes on.
  - **What stops in your factory** is said by `mw blueprint list --stopped`:
    each blueprint, process, row and setting, with the commands to type for
    it. They need no file, and leave what the name alone finds there as it
    was. The factory's owner alone may read the list, and their inbox says
    once, at the first start, that there is one.
  - It finds what is written out. A name that a blueprint puts together as it
    runs is not on it, and stops all the same.
  - A WebAssembly module cannot be looked through, and is named there as one
    that was not. The owner is told of it where a project it runs in has
    versions of another project hidden from it.
- **Security: an agent behind its wall can no longer change the settings of
  your own program.** Such settings can name commands, which your program then
  ran with no wall. It was open for agents signed in as whoever runs the
  daemon. It was open too in a folder that `mw signin` hands out, or that a
  variable named to the daemon (such as `CLAUDE_CONFIG_DIR`). Settings are now
  only read, and the sign-in is still renewed
  ([extensions.md](extensions.md), *`reads`*).
  - **A factory that is upgraded stays open until its packages are taken
    again**: `mw package update claude`, and the same for `codex`, `grok` and
    `kimi`, whichever you have.
  - `cursor-agent` is still open, unless it is handed a key: its package does
    not say what its sign-in is.
  - In a folder handed out or named by a variable, an agent begins each
    conversation anew once, and keeps its own from then on. It no longer sees
    what else is in that folder.
  - There, as in a home, a sign-in can be written in place and not be replaced
    by another file. A program that renews it by replacing it has to be signed
    in again outside the factory.
  - A package of your own that names `reads` needs `signin` too.
  - Each `codex` agent has an installation id of its own, and no longer yours.
- **Security: an agent can no longer have another of your files shown through a
  sign-in that is a link.** If your program's sign-in is a link into a folder an
  agent works in, that agent could put a link of its own there, to a key of
  yours. The next agent to start was then shown the key.
  - One link is followed now, and no second. A sign-in is refused too where it
    leads into a folder the agent may change, or to what it may only read
    ([extensions.md](extensions.md), *`signin`*).
  - **An agent that worked with such a sign-in may now not start.** Its turn says
    which link it is and what to do: link to the file itself, or keep it where
    no agent works.
  - An agent can also no longer have an empty file made in your home by a link in
    its own, nor get at what it is asked in a private channel it joins later.
  - An empty file that an agent's program made read-only in its own home is no
    longer taken away at its next start.
- **Security: an agent can no longer have the factory write over your own
  instructions file.** Before each turn the factory writes an agent's standing
  instructions into the agent's own home. An agent could put a link there to
  your program's folder in your home, and your file was then written over. Your
  program read it at every start of yours.
  - **If you ran agents on 0.5.3 or earlier, look at your own instructions
    file**, such as `~/.claude/CLAUDE.md` or `~/.codex/AGENTS.md`. If it begins
    with `<!-- Written by Mythwright before each turn of`, an agent did this.
    What you had there is gone: put it back from a copy, or delete the file.
    One that you had and that is no longer there may have gone the same way.
  - An agent of no project could also have another of your files written over
    with one line, and have the folder removed that another agent keeps for a
    private channel. It could learn the branch and commit of a repository of
    yours. None of these goes on.
  - An agent of no project is no longer told which branch its own folder is on,
    if it made a repository there. It can ask git itself.
- **Security: an agent at work can no longer have a file of yours emptied as
  another program starts.** The program that holds an agent's wall, bubblewrap,
  follows a link as it sets the wall up, and runs as you. An agent that put one
  in the way in that moment had it empty any file you may write, or make one.
  0.5.3 and earlier are open to it.
  - A command that a blueprint or a service runs could do it with no such luck.
    A link it left in its own home had an empty file made in yours, as the next
    command of the same person or key was started.
  - **Agents may no longer start after the upgrade** if your bubblewrap does not
    know `--bind-fd`: update the package `bubblewrap`. Ubuntu 22.04 and 24.04
    have it with their security updates.
  - **They no longer start either on a system that lets a program make one wall
    and none within it.** The system has to be told to allow it
    (`mw help wall`). `mw status` and the agent's turn say which of the two it is.
  - **Look at this before some 50 cards wait in one column.** While no agent
    starts, each card fails at once. After about 50 the column takes no card any
    more, not even a new one once agents start again. 0.5.3 stops at the same
    point. First put right what stops the agents. Then take the column's row out
    with `mw record remove <project>-stages-<n>`, find it in `mw trash`, and give
    it back with `mw trash restore <id>`.
  - A start takes longer: some 20 ms more for a command, and some 60 ms more for an
    agent. How many worktrees a project has no longer adds to that, but for those
    with git settings of their own and for folders a table keeps private.
  - An agent that keeps changing a folder it shares can still keep others from
    starting there. They are tried four times, and then say so.
- **Security: a git repository inside a card's worktree can no longer have the
  factory run a command.** The settings of one that an agent made or cloned
  there, or of a submodule, were gone by when its card was committed, merged or
  shown. They no longer are.
  - Your own git still goes by them. Look at such a repository before you use
    git, or an editor that does, in a card's worktree.
  - Work in one is no longer lost without a word: the card goes back to its
    agent with the folder's name, until it is said what the folder is to be
    ([the guide to the fleet](fleet.md)).
  - A submodule that was moved forward is kept and merged as before. The factory
    no longer fetches or pushes submodules with the project, nor puts your own
    uncommitted changes away before a merge, whatever your git settings say.
  - It holds with any git. With one older than 2.45, a card whose worktree holds
    such a repository is merged in a checkout beside it, and one that conflicts
    is left for you and not for its agent. `mw status` says where git is older.
    Everything else goes as before.
- **Security: an agent on `git: commit` can no longer have its next turn shown a
  folder of yours.** What it left in its worktree said which folder of branches
  the next turn was shown. So it could name any folder of yours, to read and to
  change, or the project's own branch and every other. 0.5.3 and earlier are open
  to it.
  - **Until you upgrade, put such agents on `git: read`:** `mw agent set <name>
    --git read`. An agent of a fleet has it in its row: `mw record set
    <project>-agents-<n> git=read`. That closes it in 0.5.3 too, and what they
    change is then committed for them. An agent on `git: off` was never open to
    it.
  - A link in the place of `.git/objects` did the same for every agent on `commit`
    in a card's worktree. An agent on `git: write` could put one there.
  - The factory now says which branch a card is on, and not the worktree. An agent
    can also finish a rebase that it began in an earlier turn.
  - **What stays open on `git: commit`:** all cards' branches are in one folder, so
    such an agent can still move another card's. An agent on `git: read` moves none.
    Pass a card with `--seen <commit>`, and only the commit you looked at goes in. A
    review by agents names no commit yet.
  - **If you keep `.git/objects` behind a link, agents on `git: commit` no longer
    commit in that project's worktrees.** They read the repository, and their
    brief says why. Mount the folder there instead (`mount --bind`).
  - An agent that commits in the project's own folder only reads the repository
    where `refs/tags`, `refs/remotes`, `packed-refs` or `info` in `.git` is a link.
    So does one that works in a worktree the factory did not make.
- **Security: a link put in the place of a file of `.git` just as an agent starts
  is no longer followed.** A program at work in the project could have the next
  one shown a file of yours, if it was quick enough. Such a start now fails, and
  says which link is in the way.
- **Security: an agent that may commit, or a project's command, can no longer
  have the factory's git write over a file of yours outside the project.** As it
  commits and merges, that git may now change only the project's repository and
  the folder it works in. A link found where git keeps a file of its own is
  taken away, and the card says so.
  - **If you keep `.git/objects`, or another folder of `.git`, behind a link,**
    cards of that project now stop with what to do: mount the folder there
    instead (`mount --bind`). They stop too where `.git` itself is a link, or is a
    file that names one. Put the folder itself in its place, and then run
    `git worktree repair` in the project, so that the cards' worktrees find it. For
    such a file, the step says the line it is to have.
  - A git filter or merge driver of yours that writes outside the project may fail
    as the factory commits or merges. The step says what to set: keep its store in
    the repository.
  - **It does not hold for all that git does.** A fetch, a pull, a push and a
    commit that you have signed, one made by a merge too, are only looked at just
    before. So is everything on a system that cannot hold git's wall, which may
    still hold an agent's: `mw status` now says so, and why.
  - **A disk mounted while the factory runs can take that wall away**, with a
    newer bubblewrap (0.12.0 on). The commit or merge that meets it fails once
    and names the disk. Ask again, and it goes on with that look alone. To have
    the wall back, unmount the disk and start the factory again.
  - There, an agent that may write in the project's own folder, or a command of
    the project, could still do it if it runs just then. Let none of a project you
    do not trust run meanwhile.
  - Each commit and merge the factory makes takes some 40 ms longer for each git
    that writes.
- **This may stop cards of yours, on purpose:** the factory no longer commits a
  file that a git filter of yours was to change and could not, such as one that
  takes secrets out. Git by itself goes on there and commits the file as it is. A
  filter that has long failed unnoticed stops a project's cards after the upgrade.
  - **Cards that change such a file also stop in a project whose filter was never
    set up on this device.** `filter=lfs` in `.gitattributes` with no Git LFS
    installed is one. To go on as before, run
    `git config filter.<name>.required false` in the project, as with
    `filter.lfs.required`.
  - The card stays in Doing for you, and names the filter and the file. There are
    three ways on. Mend the filter or set it up; or take it out of
    `.gitattributes`; or say with the command above that it may fail. After either
    of the last two the file is committed as it is.
  - A filter that your git settings give `required = false` goes on as before. One
    run as a `process` that only changes files as they are checked out needs that
    now.
  - It holds for what an agent put forward or committed with its own git too. Where
    a commit of the card's branch has such a file as it is, the card names that
    commit. Write it again, or begin the branch anew: the factory rewrites none.
  - An older commit of the branch is not looked at where the file was changed again
    after it.
- **Security.** An agent of a project you do not open is a name nobody has
  when you name it with `@` in a channel, on a page or on a card. Up to now the
  factory brought it into the channel, or said why it was not asked, and so
  said what its project is called.
  - One that is in the channel already, or on the page or card, may still be
    named there. If it is refused you, the reason names no project.
  - A card you give to such an agent reads as one given to a name nobody has.
    A card its owner gave it shows that it works there, and what it said and
    spent, and not its program, its model or what its program printed.
- **Security.** On a card, an agent now answers only those who open every
  project it opens, as in a channel and on a page. Up to now it answered
  anybody who could comment there and held what it holds, with what it could
  read itself. This goes for naming it, for replying to it and for going on in
  the card's conversation. The card says that it was not asked, once for each
  person.
  - On a page, a key is now held to what its maker opens.
  - If a fleet was set up by somebody who opens less than the agent leading a
    card, that agent no longer answers the fleet's worker there, and a person
    has to. Narrow the agent to its project (`mw agent narrow <name>`), or have
    somebody who opens as much set the fleet up.
- An agent named with `@` in the first moments of a new factory is asked. Up to
  now what was said just as the agents were started could be heard by nobody.
- Where a card cannot be told why an agent named on it was not asked, that is
  said with the reason in Agent requests. Up to now only the reason was said there, and not that the card lacks it.
- **Security.** What a pipeline's older rounds wrote is told to the same people
  as when they were new: those who read the table and may hear what set the
  round off. Up to now, a round packed into the archive could be told to
  somebody who does not open the channel its words were said in, or kept from
  somebody who may read it. Who set the latest round off is told with that
  round, and no longer to somebody it is kept from.
- **Security.** What is said in a workspace's channel no longer reaches people
  who do not open that workspace, through the events of the factory.
  - **A pipeline or a blueprint may go quiet after the upgrade.** An event said
    with no `project` is now told only to whoever opens every project, and heard
    only by what they set up. A pipeline set by somebody who opens less no longer
    hears it, and its table stays empty. Say the project it is of:
    `mw emit shop.paid project=shop order=o-17`. The answer to an event that
    names none says so ([recording.md](recording.md), *Say which project*).
    For a service outside that signs its calls, the owner is told once in their
    inbox, and `mw caller set <name> --project shop` puts it right.
- **Security.** Nobody makes a channel in a project or a workspace they do not
  open, or moves one there. A channel made with no place said goes to the usual
  workspace, and that is asked too: whoever does not open it says a project of
  theirs.
- **Security.** An agent held to one project, and given one workspace by hand, no
  longer comes into every workspace made after it. The ones it came into before
  are not taken back, since nothing tells them from those you gave it. `mw member`
  lists who is in each workspace, and
  `mw member take <workspace> agent:<name>` takes one back.
- A project's commands, services and terminals can no longer make a git
  repository at the top of a project that has none, as an agent already
  could not. A person makes it once, with `git init` in the project's
  folder, in a terminal of the machine. In a folder inside the project a
  command still makes or clones what it likes.
- **Security, and to be read before you upgrade.** A step or a service that
  says which folder it works in (`cwd`) works in its project's folder, or in
  one that the project's `command-wall` setting names. Up to now its wall
  showed it any folder it named, to change: another project's, one in your
  home, one in the factory's own data.
  - A pipeline or a service of yours that works in a folder elsewhere is not
    started until that folder is in the setting. Add it first, under `changes`,
    or under `reads` where it is only read:
    `mw record set <project>-command-wall-1 changes=<folder>` (`mw help wall`).
    It replaces what the setting listed there, so name those folders too.
  - One that is already running goes on, and is asked the next time it starts.
    A service that has a health check is said to be unhealthy at once.
  - A folder in the factory's own data cannot be added. The projects the factory
    made are kept there unless you said where (`--projects`), so one project's
    pipeline no longer works in another such project: have both use a folder
    that is kept elsewhere, and add that.
  - A step with no project, and one a hub sends of a project your device does
    not have, works in a home of its own, never where the factory was started.
  - Your own commands are held too, unless you said `wall = "off"`.
- In a project that an app began from a brief with a small key, a card that
  waits on another is taken once that one is done, and an answer on a card
  reaches the agent that asked. Up to now the board's own part was not let say
  so. Boards begun before go on by themselves after the upgrade, and the key
  may say nothing more than before.
  - Whoever may write on such a board can now set its agents to work this way,
    as on any other board, and that costs turns.
  - Cards left waiting on others that are done are taken after the upgrade by
    themselves. One card may need a push: one in Ready that nobody takes,
    though it says nothing of waiting and waits on no card. Move it out of
    Ready and back.
  - Only the project's own board speaks so: the one applied by its name, with no
    `--key`. A board such a key began under another key, or through a blueprint
    of its own, stays silent. Apply `std/board` to the project with the
    settings the other has, and then stop the other.
  - A key that changes a setting of the board's `std/cards` itself silences it
    again. The card then says so, with what mends it.
- The first start after the upgrade arranges each project's fleet again. One
  that could not be arranged says so in its project's channel, with the command
  that does it. Until then it goes on working.

## 0.5.3: toward headless, and processes a person guides

A version of the 0.5 line, and still a preview, with what landed since
0.5.2. Most of what the client does now has a named `mw` command, and a
gate keeps the count from going back. A project's work can be run as a
guided process with gates a person approves, and what the factory does is
configured, never hardcoded.

**Toward headless.**

- Everything the client does can be done without it, through a named
  command or `mw api <METHOD> <path>`, which sends any JSON request signed
  in. Of the 479 routes the client calls, 381 have a named command.
- A gate lists every route the client calls with how it is reached, and
  the routes with no named command yet may only go down: 53 remain.
- New commands: a table's columns (`mw table columns`), its automations
  (`mw automation`), many rows at once and a view's draft (`mw record
  batch`, `mw record draft`), a table's rows, counts, comments and history
  (`mw table rows`, `counted`, `commented`, `talked`, `activity`), what
  names a row (`mw record named`), a service's log (`mw services log`),
  the search index (`mw search --index`, `--reindex`), telemetry
  (`mw telemetry`), a page's words, versions and links (`mw page write`,
  `revisions`, `linked`), a workspace's graph (`mw workspace graph`), a
  process's versions and steps (`mw process versions`, `steps`), a
  pipeline's rounds (`mw pipeline rounds`, `ran`), themes (`mw theme`) and
  appearance (`mw appearance`).
- Still through `mw api` alone: saving an API request, setups and starts,
  cards across boards, channels' and attachments' settings, and several
  factory settings.

**The first principle.**

- Behaviour is configured, never hardcoded: who takes work, what a card
  must pass and what a failure does are settings, rows or blueprints a
  person can change (philosophy 0004). Every design is read against it.
- The first piece of the gate that follows from it: the rows a fleet's
  `segments` table lays before a review, such as a project's tests, are
  run also where nobody of the fleet reviews. A failing row sends the card
  back, and it waits for a person only once its list has passed.
- The README's example of a project's tests now lays them in the work
  stage, after the work is kept and before the card is handed on.

**Guided processes.**

- A process is a blueprint, and small blueprints are composed, never one
  large one (decision 0044).
- `std/guided` works a project's steps, rows of a table, one at a time.
  An agent works each step in rounds, its checks (a plan's tickets, a
  document's sections, the team) are said back, and a gate follows.
- How a project's work is run is a setting of four modes: guided (a
  person approves each gate), autopilot (the default), agent and direct.
  It is `mw project mode`, the palette and its own route.
- A gate opens only by a person's Approve, in its own message (decision
  0047). Words alone go to the step's agent to judge, and what people
  wrote in the process's channel is handed to it before its gate.
- Any step may be worked by an agent outside the factory, reminded once
  before its wait runs out, and a step may end on a page or a file.
- A new project's first steps are six commands, each a narrow action
  under `projects:begin`: `mw project brief`, `interview`, `team propose`,
  `team apply`, `workspace` and `build`. The API and the bot do the same.
- `std/simulate` makes a page's simulation as a guided process: a brief,
  a model checked against the simulation contract (`sim.check`), and a
  view. It is swept into a table and published only after a person
  presses Publish.
- `std/milestone` is a gate for each release of a board: it waits for
  every card, runs the application's check and starts the next release.

**Projects.**

- Remove… on a project's menu, `mw project remove` and its route say
  first what goes, then take the whole project into the Trash. Given back,
  it comes back as one: its channels, and what was applied for it.
- Removing a project takes `projects:remove`, held by its name alone:
  the owner holds it and may give it, and no agent holds it by holding
  projects.
- A project given back from the Trash takes back its channels.
- A new project keeps who made it and through which door, said on its
  page and by `mw project list --who`. A name taken by another project, in
  any capitals, is refused naming that project.
- A project can be drawn under another project or in a named group of the
  side panel, for everybody: by dragging it, by Move to… or by
  `mw project place`.
- Rename… on a project's library in the Pages panel renames the project.

**Memory.**

- What the factory starts is held to a share of the machine's memory: one
  limit for everything and one for each turn, step, service and block of
  code. The daemon is in neither.
- The usual limit is half the machine's memory for everything, and half of
  that for each. It is changed in System › Memory, by `mw memory` and
  through the API, holds at once and is kept over a restart.
- Past a limit the system ends what uses the most under it, and never the
  daemon or another agent's work. Limits are held on Linux with the user's
  service manager; elsewhere `mw memory` says why nothing is held.

**Agents.**

- An agent that runs elsewhere and works through commands reads as
  working, not away (decision 0045). How long it stays working after its
  last request is `mw agent active-for`, 15 minutes unless said.
- An agent opens no more than whoever made it. One made before that is
  left as it is, and `mw agent wider` lists those that open more than
  their maker.
- An invitation for an agent made with a key lasts an hour unless said, a
  day at most, and is withdrawn with the key.
- Agent requests are under Activity, and each agent's menu offers Asked of
  it, the same table held to that agent. Each row's words say the
  blueprint and what it asked.
- An agent's Now counts only the cards it is working on in Doing, the
  latest first. A project's team counts are in the Members page's drawer.

**Channels and questions.**

- A question takes as many choices as the factory's `decide.most` says,
  100 unless changed. `group:` lines put choices under headings, and a
  long list has a box to find a choice (`mw decide --settings`).
- A project's conductor tells an agent that asks with many choices under
  no heading how headings would help, under its message.
- A question in a message said while its channel is open can be pressed at
  once.
- Archived channels and conversations are drawn in no tree of the side
  panel, and a conversation is found by search under its subject.
- A channel's line in Resources has the Channels panel's menu.
- The inbox's line of another workspace says how much people and agents
  said and how much the factory's tools did, with Switch to it and Mark
  tools' read.
- The New council window asks how many must approve and how long each has
  to answer in words, and a council's Settings say them the same way.

**Pages.**

- A page's tabs block is written in place. A `##` heading typed in a tab
  makes a tab at once, and tabs are renamed, added, moved and removed
  where they stand.
- A page links a project's library (`library:<project>`), and a library
  can be placed among the Pages panel's pages (`mw page move`, Move to…,
  or by dragging).
- How a page reads for you alone is For you, the first group of Details
  under the page's gear.

**Pipelines and runs.**

- A pipeline's time of day is said by the factory itself, so a key needs
  only the topics a pipeline says. A row of the clock that runs nothing is
  told in the inbox of whoever applied it.
- Whoever starts a project's pipelines is told at once what their key
  cannot do, and each refusal names the command that gives the scope.
- A time of day is kept as fired only with the run it begins, so a daemon
  stopped between the two fires it once as it starts again.
- A write of the runner's that the journal refuses is tried again, and
  nothing is begun that rests on it (decision 0049). A run whose ending is
  not yet written says so and why, in `mw run`, the API and its page.
- A merge train lands the commit its gates ran on, and no other.
- A saved request and a blueprint's `http.request` go to `https`
  addresses, over TLS the machine trusts.
- A signed delivery from outside is known again for as long as its
  signature is good, across a restart. A signature is good for a day at
  most.

**Security.**

- An installation has no plan: inviting people takes the right to manage
  the factory, and nothing else (decision 0046).
- A request a proxy on the same machine brings is not taken as coming from
  it, and over HTTPS the session's cookie is Secure.
- A key of small order is nobody's, and nothing signed under one checks.
- An attribute's name in received telemetry is masked as its value is,
  before anything is kept.

**Speed and the client.**

- The command line asks a factory on this machine over plain HTTP without
  reading the system's TLS roots: a command takes 14 ms where it took 25.
- Scrolling the board's long list spends 232 ms of script over 120 steps
  of the wheel, where it spent 3,635.
- System has no Plan, and Code blocks stands under Developer. A side
  panel's search box clears from its end.

## 0.5.2: a project set up for sure, and a window kept to itself

A patch release of the fifth version, and still a preview, with what
landed since 0.5.1. A project is set up even when the daemon stops as it
is made, the features and timed blueprints are retired, and the desktop
window keeps to the factory's own pages.

**Projects and blueprints.**

- A project added is owed its setting up in the same write as its row.
  A daemon stopped just after it was made sets it up as it starts, once.
- `std/features`, `std/feature`, `std/feature-round`, `std/timed` and
  `std/timed-cards` ship no more: features are cards of a board, and a
  card's times are the board's Analytics.
- What a factory left running of those five is stopped as the daemon
  starts, saying why. Applying one by its name says it was retired.
- An apply that names no environment takes the project's only one, held
  to its rules. With several, the refusal names them and `--environment`.
- A daemon starts quickly with many projects: a conductor is looked up in
  its own place's journal, not in every project's.
- A project given another id says why a channel called by the old id kept
  its name, with the command that calls it by the new id, and never says
  it in another project's channel.

**Agents and channels.**

- `mw post <channel> -` reads the message whole from standard input, so
  an agent says several lines as it means them. Every agent is told so.

**Tables.**

- A tick not ticked is empty to a filter in the database, as it is in the
  client and the figures.
- Text that reads as a number is text everywhere: a filter of numbers
  passes it by, a sort puts it after every number, and a figure leaves it
  out.

**Pages and designs.**

- A published site draws a library's document, named by a route or in its
  wiki, only where it is marked public. The rest are said as left out.
- `design.check` takes `design/tokens.json`, alone or with what names it,
  so a blueprint can check a change of the tokens.
- An experiment on how a design document is stored
  (`examples/design-storage`) runs the same sessions on five layouts.
  Decision 0042, proposed, follows it: a graph across files.

**The desktop window.**

- The window goes only to `about:blank` and `about:srcdoc`, and to a
  `data:` page only before the daemon's own page has opened.
- The window hands the system only a clean web or mail address to open,
  and nothing a program could read as more than an address.
- Each daemon's window keeps a web profile of its own, so two windows on
  the loopback never share cookies or storage.

**Security and the repository.**

- Mythwright is the only authority, and every layer built beside it acts
  with a key it grants (decision 0043). The security guide says what each
  layer may hold, and the checklist read before each release.
- Somebody vouched for from outside signs in with a statement checked by
  a key the owner gave (decision 0038, accepted).
- No tracked file, a database or built file included, says a path into
  somebody's home folder: the `homes` gate holds it.
- The API suite does once a process what each node did again, and every
  test runs in 546 seconds on the measuring machine, where it took 632.

## 0.5.1: one inbox, councils apart, and pages designed in place

A patch release of the fifth version, and still a preview, with what
landed since 0.5.0. The Inbox is the one place you are told anything, a
council's seats may answer apart, and a page is designed where it is
written. Agents that run elsewhere can sit in reviews and councils.

**The Inbox.**

- The Inbox is the one place you are told anything (decision 0032). A
  card added, a failed deployment, a new version, a page you follow
  changed or a message naming you is a line of it.
- Each notice is read, put away and saved as any line, and counted in
  the Inbox's one unread count and its dot. What the notifications kept
  is carried into the Inbox as it was, read or unread.
- The notifications panel, Show notifications, Alt, Shift and N, and the
  Inbox panel's Notifications line are gone. Which news reaches you is
  System › What you are told, also the gear at the Inbox's head.
- `mw notices` is gone: `mw inbox` lists notices with the rest, and
  `mw inbox kinds`, `mw inbox on|off|usual <kind>` and `mw inbox kind
  <kind>` choose and make the kinds.
- `/api/notices` is gone, and the kinds are `/api/inbox/kinds` and
  `/api/inbox/chosen/<kind>`. A blueprint's or an automation's ring is a
  notice in the Inbox (Send an inbox notice).

**Channels.**

- A decide block in a channel's message is a question pressed on the
  message by whoever it asks. With `many` it takes several choices, and
  `mw decide` answers it from the command line.
- A decide block takes up to sixteen choices, on a page or in a message.
  Past four they are drawn as a grid, the first ten pressed by the keys 1
  to 9 and 0.
- A channel says whether somebody added joins straight away, as every
  channel did, or is asked first (decision 0035). An invitation is told
  in their inbox, and whoever made it hears when it is declined.
- An invitation to register can bring the channels it names
  (`mw invite --channel`), and `mw channel invite` invites somebody to
  one channel.
- What waits to be sent sits just over the composer, and who is typing is
  the line under the last message, so nothing moves as somebody begins or
  stops.
- The tabs every channel's Tools panel comes with have no ×. Which they
  are is `channels/tools.toml` of the application project, changed for
  everybody and taken up by every open window at once.
- A key typed in the composer lays the page out once, so typing in a long
  channel stays quick.

**Agents.**

- An agent no longer puts a 👍 on every message it is asked: its ⏳ while
  it works is enough. Which emoji it puts, or none, is chosen for the
  whole factory or for one agent while the daemon runs (`mw help
  activates`). A factory upgraded is carried to it as it starts.
- An agent that runs elsewhere and connects may be the one talked to in a
  channel (decision 0039). What a person says naming nobody reaches it in
  a thread where it spoke last, or where it alone listens.
- Such an agent stays connected for a grace after its stream closes, ten
  seconds unless `mw agent grace` says otherwise. `mw agent connect
  --wait` waits a bounded while for what it is told.
- An agent that runs elsewhere may take a seat of a review or a council,
  by role, from a list or by name. It answers with `mw agent seats` and
  `mw agent answer`, and one alone in a reviewing role opens a review.
- An agent that runs elsewhere says the program it works with
  (`mw agent program`). A review may keep its seats off the program that
  worked the card (`another_program`, off by default).
- The helpers an agent's turn starts, which some programs call subagents,
  are counted with their tokens where its package reports them. They are
  shown on the agent's history, in Agent requests and in a card's measures.
- Agent requests say when an ask came from words of an article opened
  beside a page.

**Councils.**

- A council is the one member of it in its channel, and its seats answer
  ballots in its room, an open channel of their own (decision 0031).
- A blind council asks each agent seat in a channel of its own, where it
  reads no other seat's words. Those channels hang under the council in
  the Channels panel.
- A council's sessions and ballots are kept in private tables, and each
  ballot is written before its seat is asked.
- A council's procedure is a blueprint loaded live, so a changed one runs
  at its next session. A score may have a pass mark, and a seat may be
  handed what was said the round before (`memory`).
- A council talks a question over never, when its seats ask to, or always
  (`discussion`). A blind council's vote carries the room's talk as it
  stood, a person's words with it.
- A captain may word a council's report: it coordinates and does not vote,
  and its words come under the count (`reporter`).
- Seats of a role or a list are drawn once a session, never the same agent
  twice and never the captain. The dialog that adds a council seats it by
  role or from a list.

**The board and its cards.**

- A board may have a hierarchy of card kinds, tasks part of features for
  one (`mw board hierarchy`, or its card types). A board that says nothing
  is held to no rule, as before.
- Who works a card may go by its kind: a team's `gives_to` names a worker
  for bugs, say, by any word the kind is known by.
- A stage may be only for some kinds or labels, or skip them. A card it is
  not for passes through to the next column, with the reason in its
  history.
- A card cannot be made part of its own parts: the circle is named, and
  nothing is written.
- `mw board remove` puts a card in the Trash, refused while an agent works
  it. The cards that waited on it wait no more, and wait again if it is
  given back.
- Each of a card's Stages opens what happened there: when it came and
  left, who held it, the turns taken with their cost, and its comments.
- A plan's tickets carry their labels, kind and priority onto the cards
  they become.

**Tables and pipelines.**

- A view's filter takes rules joined by and or by or, in groups up to
  three deep. A table's Telemetry filter and New table from telemetry
  take the same.
- A row named by another opens in place under it, read there. Pressing one
  of its values opens the row's details, where it is changed.
- A table is laid out by its columns' widths. A column's edge follows the
  pointer as it is dragged, and a column given no width keeps the one its
  content first gave it.
- A table's head keeps its name on one line, counts its rows plainly and
  names what keeps them. A table's button says New.
- A table placed on a page is drawn as the table's own page draws it, with
  its view.
- A pipeline that fills a table is set through a Form beside its Text.
  The Form says its name, the table, where its rows come from and its
  fields, each added, removed and put in order.
- A pipeline can keep a table to the rows of its last days (`[retain]` in
  its contract), sending older rows to the Trash a window at a time.
- Every comparison of a long text is drawn as a code review draws a
  change: a record's earlier text, a page's History and an ask of a text.

**Pages and libraries.**

- A page has a Design panel where its Aa stood, opened by Design, by Alt,
  Shift and B, or by *Design this page*. Its Web page switch draws the
  page as a web page or as a plain document.
- A section's, a column's and a card's words are typed in place, and the
  page's text is saved exactly as it was written.
- A page's blocks are styled from its project's design library, each style
  again at the library's widths. A page has its own colour scheme,
  typeface and text size, drawn the same on its site.
- Blocks move into and out of sections and columns by their grip, with the
  pointer or the keyboard. The grip stands clear of the block's words.
- A page may have branches, concepts kept beside it with their own
  history, and one may be chosen to become the page. They are in the
  Design panel's Branches, and `mw page branch` keeps them.
- Where a page's project has no design library yet, the Design panel offers
  Make one. A page peeked at in the drawer has Design in its head.
- A tabs block draws each of its second-level headings as a tab, and opens
  on the one a reader chose last.
- An article opened from a link has its words commented on beside the page,
  and an agent named there checks them.
- An agent named in a comment on a library's document may be asked for a
  visual there, as on a page. A `topic:` link can name a library's
  document.
- A link opens a library's document by its file's path, never by its title,
  and an address that named its title still opens it.
- An agent asked under a page's question may reply there, and still never
  chooses for a person.
- A page's address keeps its query as it sends the browser on, and a
  site's address opened by somebody not signed in goes on to the site.

**Search.**

- Search ranks first and reads passages only for the results it keeps, and
  finds a word by its first letters from the index: the same results,
  much sooner.
- The search box stops a request gone stale, shows the projects, channels
  and pages it holds at once, and puts the daemon's answer under them
  without moving.
- A keystroke in Ctrl+K reads only what processes and runs are called, so it
  stays quick in a factory with many of them.
- A document found by a word of a heading opens at that heading whole.

**Projects, permissions and signing in.**

- A project's id can be renamed (`mw project rename <project> --id <new>`,
  or Change id in its gear). Its old id answers as an alias for as many
  days as `mw project aliases` says.
- `mw profile set` and `mw profile unset` change one profile variable and
  leave the rest as they are, as Settings' Profile variables do.
- `run:<name>` lets a key, a person or an agent apply that one blueprint
  and no other (decision 0033). A blueprint may say what whoever applies
  it must hold (`requires` in its meta).
- Applying on somebody's behalf asks each blueprint's own permission, the
  ones an agent's `activates` names among them (decision 0034).
- `files:write` writes a project's files and nothing else of it (decision
  0040). `projects:write` holds it, so whoever wrote files before writes
  them still.
- A project added through the API with nothing said of `set_up` is set up
  as `mw project create` sets one up (decision 0036).
- A factory started with `--runs nothing` starts no program on its own
  machine, and sends a step's command to the device `mw device programs`
  names (decision 0037).
- Somebody vouched for by an issuer the owner named signs in with a short
  statement checked by the issuer's key (`mw issuer add`, decision 0038).
  The factory never asks the issuer anything.
- A command given `--url` is signed in to the factory with a profile that
  listens there, with no need to sign in again.
- The command line's help is also served over HTTP (`/api/about/help`), the
  same text `mw help` prints.

**Packages.**

- A package may say its version and what it requires, and one whose needs
  are not met is refused with a sentence for each need.
- A package installs from a .tar, .tar.gz or .zip, refused unless its
  SHA-256 is the one given (`mw package add <archive> --sha256 <hex>`).
  Each install keeps where it came from.
- Packages that each need the other's new version are installed together,
  all or none. A replacement that breaks another package's need is
  refused.

**The desktop window and Windows.**

- `mw desktop` opens the window. On Windows, where no factory is set up
  there, it opens onto the factory in WSL.
- `mw install` puts the Windows package in place, and `mw` on the user's
  Path.
- The loading screen says a line at a time, from `start/booting.txt` of
  the application project, yours to change. The window shows itself first,
  and the screen leaves as the page is drawn.

**The client.**

- Mythwright's mark is the rail's last item, under System's gear, and
  still opens the page about the program. Extensions is drawn as a plug.
- The client's first load is smaller and sooner: each view is fetched as
  its tab needs it, and the page is drawn without waiting for the agents.
- The client works on a phone that opens the factory over plain http, and
  a Copy button says when copying failed.
- Everything that moves follows the system's setting for reduced motion,
  heard at once when it is changed while the page is open.
- The About page reads as wide as its room, and System's list marks the
  chosen section most strongly.

**Measuring.**

- Every Measurements page has a System resources table on Linux:
  processor time, memory, disk and wakes, by what spends them. Elsewhere
  it says the system gives no such figures.

**What Mythwright is.**

- Mythwright is a runtime for software factories (decision 0041), and the
  README, AGENTS.md and *What is Mythwright* say so.
- The guides were made shorter and plainer, with an index, and their
  history is kept whole in the archive.

**Fixed.**

- `mw down` waits until the daemon has stopped and let go of its data,
  and says what it waits for, so a start after it finds the folder free.
- A card moved, or taken to the Trash, has what waited on it moved before
  it is answered.
- A project forgotten keeps no process: its conductor and keeper go with
  it.
- A project given another id has its fleet hear its own work again.
- Whoever may apply any blueprint is shown holding each one's permission
  in every table of what people hold.
- A version's packages are built from an empty folder, so a release
  carries only its own files.

## 0.5.0: telemetry, agents that are let in, and pages that ask

The fifth version, and still a preview. A project can receive the
telemetry of what it runs and keep it in its tables. An agent holds
nothing until it is given something, may be one that runs elsewhere and
connects, and may say things for a person only under a grant they give.
Pages ask their questions where they are written and are answered there,
and every composer has emoji.

**Telemetry.** A project receives OpenTelemetry (spans, metric points
and log records, over OTLP in protobuf or JSON) and keeps each in tables
of its own, with nothing sent anywhere. It is turned on by one switch,
Telemetry, in the project's Settings, where it says who may send; a
service is given a key of its own, and what is sent is redacted as it is
read (the project's own secrets, bearer tokens, private keys, card
numbers and emails among what is masked) before anything is kept. Each table's gear
says what it keeps: which signal, from which services, a filter, which
attributes become columns, the log level and for how many days. Any new
table may fill from telemetry, and a table's filter can say at least and
at most. What was left out of what was sent is counted and said.

**Agents hold nothing until they are given it.** A new agent may read
and do nothing in a project until it is let in, and an agent of no
project works where it is asked, behind that project's wall, with no
more than it holds. What an agent does as a member of a fleet is the
blueprints its slot activates (decision 0026), set and seen wherever an
agent is set up (`mw agent add|set --activates`); among them are its
reactions (`std/agent-reactions`): a thumbs-up on what it is asked, an
hourglass while it works, taken off when it is done.

**Agents that run elsewhere.** An agent the factory does not start
connects as itself (`mw agent connect`), is told once of a card given to
it, says when it is away and why, chooses what it hears, and may reach
the factory through `mw mcp`, the command line as one MCP tool for an
app with no terminal (decision 0023).

**An agent speaking for a person.** A person may give an agent a grant,
its leave to say something for them in one channel (`mw grant give`), and
withdraw it whenever they like. What the agent says under it is shown as
theirs, through the agent (decision 0029). With no grant an agent never
speaks as a person.

**What the factory starts gets only what it was granted.** A program a
project starts, and a package's agent program, starts from a clean
environment with only the variables it declares and the secrets marked
for it, never the daemon's own (decision 0027).

**Pages that ask.** A page's questions are written as decide blocks and
answered where they are written; each answer is kept beside the page
with who gave it and when, and whoever asked is told in their inbox. An
agent named in a library document's comments is asked there, a reply
goes to whoever it replies to, and every factory keeps its Agent
requests: each ask of an agent, in flight and done, and each name that
asked nobody.

**Emoji and reactions.** Every composer has an emoji picker and `:`
shortcodes, and messages, comments and replies take reactions, in the
client, in `mw react` and from a blueprint. People may add the factory's
own emoji, a name and a small picture each, used wherever an emoji goes
(`mw emoji add`).

**Private notes on members.** Anybody may keep a note on a member, a
person or an agent, in that member's details: only its writer reads it,
not the member and not an admin, and it is saved as it is typed (`mw
note <who>`). An agent left on its program's default is said to run on
the model its program last reported.

**Pages and what they hold.** A page's address is its title's words and
its number, the number alone deciding the page, and every older address
still opens it. A film or a sound attached to a page plays where its
text names it, a Markdown file attached is read formatted, and an
address pasted on a line of its own is offered as a mention, a bookmark,
an embed or the address. A page's discussion is switched on from its
Comments, and the drawer beside a page opens a link, a row or a record
next to it.

**Forms.** A table can have forms: what a form asks, who may send it,
and one row added for each send, writing only what it asks. A form may
be placed on a page.

**Tables.** A linked row opens in place under the row that names it,
its fields editable there. A table's properties keep an order people
choose, for everybody; a grouped view's groups follow its sort; charts
zoom, have a bar of their own, and keep each series' colour. Attaching
many files asks first past ten, shows each one's progress and checks
sizes before anything is sent.

**Councils.** Every council is in one table, and a council may say which
agents may ask it besides people (`std/council`, askers; people only by
default).

**Links between devices.** A device's link to the factory is
post-quantum, and every connection the program makes over TLS offers a
post-quantum exchange first.

**At rest, nothing is looked at on a timer.** A factory with nothing to
do does nothing, a table redraws only what changed, and the cost of a
factory at rest is measured and held to a budget.

**On Windows.** The desktop window is built for Windows, and `mw` run in
WSL is asked without a shell.

**Why it is as it is.** The application's philosophy (anything can be
changed by whoever runs it; everything can be observed; the factory's
behaviour is flexible, a change holding near instantly) and the ledger
of its architectural decisions are in the repository, with a glossary of
each word people read beside the code's.

**System, with Version.** The page the rail's gear opens is called System
(at `/system`; `/settings` still opens it), and what the ? at the top
right said of the install is its Version section: the version and commit,
where it runs, its data folder, the extensions installed, what's new in
each release and the guides. The ? is gone; the palette's Open System at
Version opens it, and the gear has the dot while a release is new.
Its Keys is called Hotkeys (`/system/hotkeys`; `/settings/keys` still
opens it); `mw keymap` keeps its name, and a factory's keys (`mw key`)
are still keys.

**Triggers read plainly.** A row of a project's triggers says each field in
words, with what it is for as its tip: Runs (By hand, As a branch moves, As
a card comes to a column, Every…, At a time of day), Branch, Column, Every
or At only where Runs says that way, and Handed to it for what more the
pipeline is handed, each `name=value`. Pipeline offers the project's own
blueprints. A table may say the same of its own fields (`label`,
`shown_if`, `offers`).

**Chat about this…** A table's Settings (the gear at the end of its head) has a line Chat about this…:
it lists the channels you may write in, the table's project's first, and
opens the one chosen in the panel under Settings › Chat › #channel. What
you send there names the table, at its view and filter, and the table can
be kept in the channel's Docs (`table:<project>/<name>`).

**Processes named for what they do.** A process is called what it does
(Build times, an agent's name, The board), with the blueprint that does
it beside, in Activity's Processes and `mw processes`; a blueprint of
your own says how its processes are called with `process_name` in its
meta. A pipeline says what it does, what sets it off and what it writes
or runs (`build.ran → Build times`), the same in Activity and on its
project's Pipelines page, and `mw pipeline list` lists every pipeline so.
What only keeps others going (labelled `keeper`) is out of the way but
in All processes, and always shown when it fails.

**Runs packed after 90 days.** Each project's conductor keeps its runs
with a nightly process of its own (`std/runs-kept`, labelled `keeper`):
at three in the morning in your zone, a run that ended more than 90 days
ago has its steps and what set it off packed into the project's archive
(`archive/runs/<project>/` of the data folder, gzip that `zcat` reads),
and opens from there as before; its row stays where it is. The first
pack is told once in your inbox. `mw logs --runs-whole DAYS|always` says
the factory's span, and a project says its own, its time of day and its
zone in its `runs` settings file (`mw settings show <project> runs`). A
factory from before packs nothing until its first night after the
upgrade; the journal's file does not shrink by itself, and `mw repack`,
on a stopped factory, gives the room back.

**Runs deleted after a year, through the Trash.** After packing, the
same nightly process deletes a packed run that ended more than 365 days
ago, but any a process still needs (its latest run, the latest that
ended well, and those of a process called by one under way). Nothing is
deleted at a start: the first night that finds runs due tells you in
your inbox from which day, fourteen days on, and how many; none goes
before. A night's runs are in the Trash as *Runs deleted*, which only
you see, and give back with their logs. `mw logs --runs-deleted
DAYS|never` says the factory's span; a project says a longer one in its
`runs` settings file (`deleted_days`, or `never_deleted = true`).

## 0.4.1: the Windows package starts

0.4.0 with one fix: the Windows package of 0.4.0 could not be built, and
stopped with a stack overflow while the JavaScript engine was compiled
ahead of time, because Windows gives a program's main thread a smaller
stack than Linux and macOS do. It is now compiled on a thread of its own
with room to work. Nothing else changed: a factory 0.4.0 ran is taken up
by 0.4.1 as it is.

## 0.4.0: conductors, resources and tables that fill themselves

The fourth version, and still a preview. Every project, and the factory
itself, has a conductor that looks after what runs there and says when
something fails. Everything the factory keeps has an address, a
workspace's projects can be arranged as a tree, and a table can be saved
as a type to make again elsewhere. Tables can be filled by what happens
and can act on their rows by themselves.

**Conductors and processes.** What was called an instance is a process
wherever you see it: `mw processes`, `mw process <id>`, and Processes
under Activity, one table drawn as a tree from the factory's conductor
down. A project's Pipelines page is its processes labelled `pipeline`,
and you can add labels of your own (`mw process label`). Whatever is
applied in a project is looked after by its conductor from the moment it
is made, and what ran before is taken up as the daemon starts, with
nothing stopped or begun again. When something that had been working
fails, its conductor says so once in the project's channel and tells
whoever applied it why, in their inbox; nothing is begun again by itself
(`mw conductor <project>`). In a project's channels the factory's bot
speaks as that project's conductor.

**The conductor's channel.** The factory's conductor has a channel of
its own, `#conductor`, kept to you and it, where it says what of the
factory failed. On a new factory it greets you there once and offers a
tour, a step at a time (`mw tour`), and to begin a project with a board,
a library and a fleet (`mw begin a project`); on a factory from before,
it leaves a note. Its words and offers are files of the factory's
application project, yours to change.

**Resources, addresses and types.** Everything the factory keeps
has an address that names it whole (a page, a table, a record, a channel,
a repository, a library, an agent, a process), whatever project it is
in. `mw resource <address>` says what one names
and `--open` opens its page, as `/resource/<address>` does in the
client. A workspace's projects can be arranged as a tree in the side
panel: folders of your own, projects dragged into them, and links to any
resource (`mw tree <workspace>`). A table can be saved as a type (Save as
type…, `mw type save`): its fields, views, buttons and the blueprint that
keeps it, each version kept as a file of the application project. Table
of a type… in another project's New… makes one there, and Update brings it
to the type's newer version, each saying first what it comes to.

**Tables that fill themselves.** A pipeline can fill a table: a contract
(`mw pipeline set`) says which events your scripts send it (`mw emit`),
the table it fills and what each field of a row is read from, and each
round is kept with its diff. Smart connect makes a CSV or JSON file a
table: an agent proposes the table and its fields, you approve, change
or decline that, and it is made once or kept in sync, at Sync now, every
so long, at a time of day or as the file changes
([docs/connect.md](connect.md)). A table a pipeline or a blueprint keeps
refuses rows written by hand, but for a wrong one mended deliberately
(`mw record set --override`). A project can be set up with Insights, a
page that adds tables of builds, deployments and merge trains. A table's
Automations act when a row is added, changes or comes to match: a message
in an inbox, a bell, a word in a channel, a field set or an agent asked
([docs/automations.md](automations.md)).

**Pages.** Topics are pages, kept in wikis under one another, each with
a discussion or without (`mw page`). A project's library is a wiki in the
same tree, each document a page that is still its Markdown file, written
live as every page is. A block of code can keep hidden tests, which Run
adds after it and counts. Visualise is called Simulate, and a comment
that asks to see something can be answered with a visual.

**Tables, boards and talk.** A view can be a chart over time or a graph,
and its rows coloured by rules. A row can wait on others (Waits on, and
Blocking back), and a board says whether a card that waits may be moved
to doing. A column can be a button, a choice's options have colours, and
dates are chosen from a calendar. A board's cards can be gathered into
releases, and its Analytics shows card times and who did what as tables.
A council is a member of a channel: several seats (agents, people or a
command) asked one thing, answering each for itself or after talking it
over ([docs/councils.md](councils.md)). A message can be saved for
yourself (`mw save`) or pinned in its channel, and a comment edited by
whoever said it, or redacted or deleted by somebody who manages the
factory. News of the work rings the bell only once you choose it; the
factory's own (a new version running, a failed deployment, a message
that names you) rings as before.

**Walls.** On Linux, a command run for anybody but you (a blueprint's
step, a pipeline's, a service, a step a hub sends) runs behind the
agents' wall, and where none can be held it is not run unless the factory
is started with `mw up --walls off`. Your own commands (a fleet's
`command`, `after` and `gates`, a pipeline's steps, a deploy's build, a
service) are walled too, shown the toolchains found as the factory starts
and whatever the project's `command-wall` setting adds (`mw help wall`).
The program can be installed again, and the daemon started again, while
agents work behind walls.

**The client.** The Start tab closes, and a window with no tab shows a
start screen. A quiet screen shows while the client loads, and over the
page while the daemon is away. Tabs move aside for one dragged, a + opens
a new one, Alt and W closes the one shown, and Alt, Shift and W chooses a
workspace. A page's properties are in its Details, with the drawer
beside it; a channel's Tools panel folds away, and the channel says in
words which agents are at work. The accent colour is kept for few things,
and the client at a phone's width and a tablet's was brought up to date.
The daemon is ready in a tenth of a second, where it took nearly two.

**Fixed.** 0.3.1's fix is here: a document opened and left before its
text was read is never saved empty. A file written twice at the same
size within one tick of the clock is no longer taken as unchanged; a
settings file changed on the disk is read back once the factory has
written it; a page no longer drops the factory's own style sheet when its
read of it comes late; and a read the browser dropped is sent once more.

**Still a preview.** Conductors, resources, the tree and types are
the newest parts, and will change the most. A conductor tells you of a
failure and begins nothing again; what failed before conductors first
ran is listed by `mw conductor <project>` and told nowhere. A type is
named for the table it makes. The names of the tables the factory's own
blueprints declare cannot be types' names, but a name a later version
comes to declare is not known yet: if a blueprint that ships later
declares a table under the name of one of your types, that blueprint is
refused it in any group where the type's table is.

### Upgrading from 0.3

It was played on a factory 0.3.1 itself made, with a fleet's five cards
in hand: stopped, and started by 0.4.0 on its data, it finished every
card and none failed. It was also played on a factory that a build
between 0.3.0 and this one made, the last before the conductors: a project whose fleet had two
workers and a reviewer on stand-ins for agents' programs, a card being
worked and one in review with their turns in hand, automations with one
due and its agent's turn in hand, a table filled by a pipeline, a file
kept in sync, a package's blueprint, a blueprint of its own that had
failed, a council, and a second project with a journal of its own. It
was stopped with `mw down` and this version started on its data: every
process that was running was taken up by its conductor, none was started,
applied again or stopped, the turns in hand went on and each card came
to done, and no conductor said anything in a channel, an inbox or on a
bell.

- **Copy the data folder first**, with the daemon stopped, or `mw apply
  std/snapshot --param to=<folder>`. Once this version has started on a
  factory, 0.3.0 and 0.3.1 refuse it (`the … tables are at version …,
  newer than this build understands`), and that copy is the only way
  back ([docs/upgrading.md](upgrading.md)).
- **What carries**: everything, as it was. Every topic is a page with its
  discussion on, a board is given its Releases table, empty, and the
  kinds of notice you had not changed are carried to the new ones, news
  of the work among them off until you choose it.
- **Renamed, with no old name kept**: `mw instances` and `mw instance`
  are `mw processes` and `mw process`, `--instance` is `--process`, `mw
  topic` is `mw page`, and the API's `/api/instances` and `/api/topics`
  are `/api/processes` and `/api/pages`. A script that says the old
  words is to be changed; an address of the client that says `/topic/`
  still opens.
- **Your own commands are walled** on Linux. A build that needs more of
  the machine than the wall shows it is given it by the project's
  `command-wall` setting (`mw help wall`). A key of somebody who is not
  the owner, and was not given `shell` by name, no longer holds it.
- **A table kept by a pipeline or a blueprint** refuses a row a script
  writes into it: have the script say what happened (`mw emit`), and let
  a pipeline write the row ([docs/recording.md](recording.md)).
- As before, nothing is promised yet about carrying data from this
  version to the next.

## 0.3.1: a document is never saved empty

0.3.0 with one fix: a document of a library, or any Markdown file, that
was opened and left before its text had been read (another tab, another
address) could be saved empty. Nothing is written for a file that was
not read. Windows that are open have to be loaded again to have the fix.
If one of yours was emptied, what it said may be in its project's git
history. Nothing else changed: a factory 0.3.0 ran is taken up by 0.3.1
as it is.

## 0.3.0: design, pages and settings you change as it runs

The third version, and still a preview. It adds a place to design
screens and sites, pages that are written live and drawn as they are
read, and more of how the factory works turned into settings and files
you change while it runs, with no new build.

**Design and websites.** A project has a design library kept as files
(its tokens and components, checked as they are written), a canvas of
frames to lay screens out on, a visual editor (choose, drag, resize,
inspect), components and their instances, prototyping with Play, and
websites with breakpoints and pages that can be published. Agents design
too (`std/design`), and people and agents design the same canvas
together. A topic can be a page of the site, drawn in its design's
template, with page settings and layout blocks.

**Pages.** A topic's page is written in place and saves itself. Its
writer can add visuals as it writes; Visualise, over words chosen, has an agent make a moving picture
of them, shown beside the page, and a page's visuals and simulations are
stepped through by keys. A page's blocks of code can be run behind the
wall with no network (a core extension, off unless turned on). Pages have
icons of their own, and History lists every change in the factory in one
place.

**Changed as it runs, not by a build.** Every word the factory sends an
agent is an editable prompt file (`behaviours/std/prompts/`), read at each
turn from the project's own copy, then the factory's, then what ships.
Limits and context sizes, how cards are merged, when work stops and the
order a queue is taken in are settings. Builds, installs and merge trains
done outside the factory can be recorded by a blueprint that hears them
(`mw emit`, with a key that can say only that), and a table a blueprint
keeps can be read-only in the client; *Recording what happens around the
factory* ([docs/recording.md](recording.md)) says how.

**Tables and boards.** Any column can be filtered, dates by relative
ranges; a view's filter, sort and search sit under its tab. A view's
settings are one list in its Tools panel, as Notion's are: layout,
properties shown, filter, sort, group, a load limit (a table's rows 50 to
a page unless the view or your settings say another number, or off, read
as you scroll), and the table's own settings,
its properties, its automations and its archived rows. A relation is
chosen by search and shown as links. A column can be marked as naming a
file, and a log named so opens in a tab of its own, followed as it is
written, from folders the factory's owner lists (Settings, *Files of this
machine*). Whether a table's rows are written by people or by what keeps
it is a switch.

**The factory.** A notification bell at the top right; the keyboard goes
everywhere (panels, trees, boards, drawers); a project's environments have members, a source and a builder;
a profile can be started over; the owner's most powerful actions ask
them to confirm it is them; and apps with no terminal reach the factory
through one tool (`mw mcp`).

**Fixed.** Some twenty tests that failed now and then, each found and
fixed rather than run again; a card moved just as the daemon stopped
could lose that move from its history when the daemon came back, and now
cannot; a long table scrolls at its full pace again; and black patches
in the side panel and in channels, tables missing from the side panel
until a reload, and the graph's pace at thousands of things.

### Upgrading from 0.2.0

This was played on a factory 0.2.0 made: a project whose fleet had two
workers and two reviewers on stand-ins for agents' programs, with five
cards (one done, two being worked, one in review and one waiting its
turn). 0.2.0 was stopped with the work in hand and this version started
on its data; all five cards came to done and nothing failed.

- **Copy the data folder first**, with the daemon stopped. Once this
  version has started on a factory, 0.2.0 refuses it, and that copy is the
  only way back ([docs/upgrading.md](upgrading.md)).
- **What carries**: in the play, the project, its fleet and settings,
  and every card where it was, with work in hand going on. The rest of a
  factory (documents and topics, channels and what was said in them,
  people, every table's rows) is taken up as it has been at each build
  between 0.2.0 and this one, on a factory in daily use.
- A prompt you had not changed is read from what ships, as before; one
  you change is kept in the project's folder (or the factory's) and wins.
- As before, nothing is promised yet about carrying data from this
  version to the next.

## 0.2.1: the package for Windows

0.2.0 with one fix: its package for Windows was not made, because a tool
of the build that runs on Linux only would not compile there. It says so
now on other systems, and the package for Windows is made. Nothing else
changed: a factory 0.2.0 ran is taken up by 0.2.1 as it is.

## 0.2.0: blueprints in JavaScript

The second version, and still a preview. How work goes is said in two
kinds of thing now. **Settings** are rows of a project's tables, which
can also be plain TOML files in its folder, for what exists and who does
what. **Blueprints** decide what happens next, and are written in
JavaScript: one function, `next(view)`, run in a sandbox and loaded while
the factory runs, with nothing to build or install. The language of
0.1.0's blueprints, and its `.bp` texts, are gone. Each blueprint that
ships has its name still, or was folded into the one that called it: in
Rust for the core (a card's round, its review, the stages, merging, the
fleet and the board) and in JavaScript for the rest. What you write of
your own is a blueprint in JavaScript, a `.js` file.

A factory 0.1.0 made is taken up by this version with its projects,
cards, documents, channels and settings, and work in hand goes on. A
`.bp` text you wrote yourself is not run any more: you write that
blueprint again in JavaScript. *Upgrading from 0.1.0*,
below, says what carries and what does not. As before, nothing is
promised yet about carrying data from this version to the next.

### Upgrading from 0.1.0

This was played on a factory made by 0.1.0 with a project, five cards
(one done, two being worked, one in review and one waiting its turn), a
document, a channel with something said in it, settings changed, a
blueprint of its own and a changed fork of one that ships. 0.1.0 was
stopped with the work in hand, and this version was started on its data.
A second play had 0.1.0 install the GitHub package that came with it and
a package of its own, each bringing a blueprint, and start one of each.

- **Copy the data folder first**, with the daemon stopped. Once this
  version has started on a factory, 0.1.0 refuses it (`the conductor
  tables are at version 22, newer than this build understands`), and that
  copy is the only way back ([docs/upgrading.md](upgrading.md)).
- **What carries**: projects, the board and its columns, every card where
  it was with its history, documents, channels and what was said in
  them, people and their accounts, and the rows of a project's tables,
  the fleet's `agents` and `stages` among them, as they were set.
- **Work in hand goes on.** Each instance of a blueprint that shipped is
  carried, as the daemon starts, to the blueprint of its name, where it
  was. An agent's turn that 0.1.0 ended as it stopped is asked again
  once, and each card is worked, reviewed and merged as it would have
  been: in the play all five came to done and were merged into the
  project's branch, and nothing failed.
- A project's own fleet blueprint (the `fleet.bp` that 0.1.0 wrote for a
  project, which started the fleet that ships) is no longer run: the
  fleet it started goes on as the project's own.
- **A project's fleet tables are given the cells new in this version** as
  the daemon first starts (`merges`, `into`, `after`, `routes`,
  `reroute`, a train's `size`, `wait`, `gates`, `on_fail` and `fixer`,
  `next_after`, `seating`, `decides`, and a card's own review on the
  board), keeping every row, value and column you added, and the
  project's channel says which. Nothing is to be applied: in the play a
  train of two cards was then set and landed.
- **A `.bp` text you wrote is not run.** What you applied from a text of
  your own (`mw apply orders.bp`) is ended as the daemon starts: it is
  listed as stopped (`mw processes --all`), and from then it hears
  nothing and does nothing. Nothing says so in a channel. Its runs are
  still read (`mw runs`, `mw run <id>`, `mw logs <id>`), and applying a
  file is refused, saying what to do instead. Write the blueprint again in
  JavaScript: a `.js` file, loaded with `mw blueprint load` and started
  with `mw apply <name>` ([docs/blueprints.md](blueprints.md), *Writing
  your own*). The README's examples and `examples/` are blueprints to
  copy from.
- **A fork of a text that shipped** (`mw own`) is not run either: the
  blueprint of its name that ships is. One that differs from the text as it shipped is
  said once in the project's channel as the daemon starts, and its file is
  left where it was (`@blueprints/` among the project's files). To change
  what one that ships does for a project, change a row of its settings,
  or load a blueprint of the project's own under its name (*Blueprints*,
  below).
- **A package 0.1.0 installed** stays the copy it was, and `mw package
  list` says it is *not the one that came with this*. The texts it says
  under `blueprints:`, in 0.1.0's language, are passed over (said once as
  the daemon first starts with it, as `package.retired`), and what was
  started from one of those texts is ended as the daemon starts, as a text of your own is:
  even `github/pull-requests`, whose name a blueprint of the package that
  ships has, since the copy installed brings none. `mw package update
  <name>` takes the one that came, keeping the copy beside it, and then
  `mw apply github/pull-requests --project <project>` starts its blueprint
  afresh. A package of your own that brought texts is to be written again
  with blueprints in JavaScript (`blueprints:`, each naming a `.js` file of
  its `blueprints/` folder, [docs/extensions.md](extensions.md)).

### Blueprints

- A blueprint is one function, `next(view)`, and what it says of itself
  (its *meta*). It is shown what it was started with, the event it was
  begun for and everything it has decided so far with how each went, and
  answers with decisions (each an action), nothing while something is in
  hand, or its end. It reaches no clock, file or network of its own, so a
  factory stopped in the middle of a run asks it again as it starts, and
  nothing is done twice.
- One of your own is a `.js` file: `mw blueprint load` checks it, runs
  the cases its meta gives (views and the answer each must give),
  refusing it where one does not hold, and keeps it as a version, made
  current. `mw blueprint list`, `show`, `current` and `try` (an answer
  to a view written as JSON, with nothing done) are the rest. What is
  running keeps the version it began with, and what begins after a load
  uses the new one; nothing is restarted. A WebAssembly module of your
  own (`.wat`) loads the same way.
- A blueprint of a project's own is loaded for that project alone
  (`--project`), and may have the name of one that ships: the card's
  round (`std/lane-round`), its review (`std/review`), a stage, the fleet,
  the board, or any that ships as JavaScript. From then what begins in
  that project runs yours, and other projects go on with what ships. What
  was in hand as it was loaded finishes on the version it began with;
  what stands (a stage, a pool, the fleet) goes on with its version until
  `mw blueprint take <name> --project <project>`; and `mw blueprint
  remove` gives back what ships. `mw blueprint show <name> --source` is
  the text to begin from: the JavaScript of one that ships as JavaScript,
  and for one in Rust what it takes, hears, may decide and ends with, as
  the start of a file whose `next` is yours, and `mw blueprint cases
  <name>` says how to hold yours to its cases. Loaded with no project, it
  is the factory's, for every project that has none of its own of the
  name.
- A blueprint reads words files (`prompts/` beside it, named in its
  meta), kept with its version and read again by it after a restart.
- Saved in a project's folder as `mythwright/blueprints/<name>.js` where
  the project's files are followed (`mw settings follow`), a blueprint is
  loaded as the project's own as it is saved. One that does not load
  changes nothing, and why is said in the project's channel.
- Everything the steps of a 0.1.0 text could say, a blueprint can:
  what is done as a decision's step starts, goes well, fails, runs out of
  time or ends, retries, conditions, measurements, rules on what a step
  prints, a wait that begins just after what an earlier one heard, a child
  started for each of a list, what is done as a run ends and as an
  instance is carried over or stopped, and a handler's timer, condition
  and quiet. Each is played with the daemon stopped at every place it
  passes, and comes out as one never stopped; a table in
  `docs/working/restarts.md` names each with how a blueprint says it.
- What is done for each of a list is one decision, however long the list
  (`each`), so that a stage looks at a column of a thousand cards, three
  hundred things said on an issue are each said on its card, and a plan
  of a hundred and fifty tickets makes a hundred and fifty cards. A stop
  in the middle of one goes on at the item it was at.
- Under each project where something runs, **Blueprints** lists what
  runs there: each blueprint with its version, what it is written in,
  where it is from (the program, a package, the factory's own, the
  project's own), its settings and its latest runs. **Settings…** on an
  instance starts it again with what its form says, and **Compare…** on
  a blueprint starts a comparison of it with another way. An instance
  opens on what its blueprint says of itself, what its newest run decided,
  and its runs.
- A comparison's way may be another version of a blueprint
  (`second-look@<version>`) or another blueprint that takes what it takes
  and ends as it ends: `mw compare start … --of std/review --way usual
  --way mine=my-review` gives half the cards to yours.
- Who is given a piece of work is the program's own rule, the first that
  could take it in the order the stage's `picks` says, or a blueprint of
  the factory's called `dispatch`, asked once with the work and who could
  take it ([docs/fleet.md](fleet.md)).
- The examples are blueprints, each with its cases: `research` (`mw
  example add research` loads it, with two ways of asking to compare),
  `compare-agents`, `kv-cache`, `period-notes`, and the councils, four
  ways of reviewing a card by several agents, each a step of the review
  column.
- A package brings blueprints (`blueprints:` in its manifest, the files
  in its `blueprints/` folder, with their words), loaded and kept by
  version as it is installed, and refused where one does not load. The
  GitHub, Jira and Notion packages are their actions and blueprints, and
  `examples/tracker` is a tracker of your own written so.

### Settings as rows and files

- A project's team, board, pipelines and flags can be TOML files of its
  folder (`mythwright/teams/shop.toml`, `boards/`, `pipelines/`,
  `hosting/`), each saying its rows with nothing to work out. `mw
  settings export` writes them, and from then a row changed anywhere has
  its file written again. `mw settings apply` applies a file as one
  write: every row checked as a write of it would be, all of it or none,
  and what is wrong said with its line. The board's file says its columns
  too.
- `mw settings versions` says what changed at each of a file's last fifty
  versions and who changed it, and a file written from an earlier version
  is not applied over what changed since unless you say `--force`.
- `mw settings follow` applies each file as it is saved in the project's
  folder (by an editor, or by a card's work merged there), as whoever
  turned following on, and never with `shell`, a secret or managing the
  factory. One refused is said once in the project's channel, and stays
  as it was written.
- A row of settings changed is in effect when its write answers: the next
  card goes the new way, and a card under way keeps what it began with
  ([docs/settings.md](settings.md)).

### A card's own review

- How a card is reviewed is its column's row (`seats`, `needed`, `picks`,
  `seating`, `decides`), and a card may say any of those for itself
  (`mw board set shop-12 seats=3 needed=2 seating=each`). What the card
  says is taken over the row a field at a time, and every field it leaves
  out is the column's. Setting a card's takes what changing the card
  takes; a column's, what changing its stage row takes.
- `mw board review <card>`, and *Review:* in the card's form where it is
  anything but the usual, say what its review is under and where each
  field comes from.
- Either may be changed at any moment and is taken from then, with nothing
  applied again and no other card touched. A council seated `each` has
  each seat asked by itself when its agent is ready, the other cards of
  the column reviewed meanwhile; a seat added is asked, one taken away
  that has not marked is called off, and `needed` or `decides` changed
  weighs the marks again. Seated `together`, a review in session
  finishes as it began or begins again, as the row's `in_flight` says.
  Across a stop a seat that marked stays marked ([docs/fleet.md](fleet.md),
  *A card's own review policy*).

### The fleet

- How a stage merges what it approves is a cell of its row, `merges`:
  `std/merge-each`, each card merged as it passes, as before; or
  `std/merge-train`, the cards gathered into a train (`size` of them, or
  fewer once the first has waited `wait`), the row's `gates` run once on
  them, and the project's branch brought forward to all of them at once.
  A train whose gates fail finds which cards broke it by halving and sends
  those back (`on_fail = "back"`), or adds a card for the role its `fixer`
  names (`on_fail = "fix"`). A train is cancelled while its gates run
  with `mw board train cancel <project> <stage>`, its cards gathered again
  for the next.
- A stage may merge onto a branch of its own (`into`), run a command on
  what was merged (`after`), and where that fails add a card saying what
  broke (`after_fail = "card"`, as usual) or take the merge back as a
  commit of its own and send the card back (`"revert"`).
- Where a merged card goes next is a blueprint the row's `routes` names,
  `std/next-column` (its `pass`) unless one of yours is: a router is
  shown the card and every stage and says where. `reroute` says what a
  change of the rule does to cards it already routed (`new`, `waiting`,
  `unlanded`), and `mw board route <card> <stage>` routes one by hand:
  one waiting for a train leaves it at once, and one riding a train
  whose gates run goes there once its train lands. *How a stage merges,
  and where a card goes next* in [docs/fleet.md](fleet.md) says each
  cell, with examples.
- A stage where cards are worked can take the next card only once no card
  it worked waits unmerged (`next_after: merged` of its row in `stages`):
  one card at a time, through review and merge, so each card is begun
  from the work of the one before it. As before, it takes the next as
  soon as the last is handed on unless its row says so.
- A card you pass yourself, moving it from review to done, is merged into
  the project's branch as one an agent approves is, wherever the stage's
  row says `merge` (the review stage's does), and its history says who
  passed it. Before, its branch was left for you to merge with git unless
  the row said `by_hand: merge`; a row can still say `by_hand: leave`. A
  branch that no longer merges goes back to its worker to be brought up
  to date, uncounted, as an approved one does.
- One card can be given more rounds than its stage allows: `mw board move
  <card> doing --give 1`, or *One more round* on a card that has spent
  its rounds. Its worker is told what it was last sent back with, and
  raising `rounds` for the column is no longer the only way.
- A new project's starting files (its README, and its library's where it
  has one) are its first commit, so its first card is worked on a branch
  of its own and merges. Where git knows nobody to commit as, nothing is
  committed and `mw project create` says so.
- What a card's round says of it (that its agent worked it, that its
  branch was sent, what it posts where the fleet reports) is said once,
  wherever the daemon was stopped in the round. Before, a round the
  daemon was stopped in after its agent had finished said it again,
  in the card's history and to whatever counts it, once it was back; and
  one stopped as its A/B test was being judged could lose what the test
  came to from the card's history. A round of an A/B test that had come
  to a winner, begun again, no longer has the winner work the card a
  second time.
- `mw fleet init` gives a project the fleet that ships and writes no file,
  and so does the built-in assistant asked to set a project's fleet up.

### Trackers

- A project's cards can be kept in step with a Jira project's issues
  (`jira/issues`) and with a Notion database's pages
  (`notion-pages/pages`), a linked ticket at a time (its title, its body,
  whether it is done and what is said on it), as they are with a
  repository's issues on GitHub (`github/issues`). The two new packages
  come with the program and ask the service's web API with curl 8.3 or
  later. They have been played against stand-ins written from the
  services' documentation, and not yet against the services.
- How a package is written for a tracker nobody ships one for, with an
  example package to copy (`examples/tracker`), is *Keeping a tracker in
  step* in the guide to extension packages.

### Who may do what

- The daemon's HTTP API is written down for a service that connects to
  it, every route with the scope it takes (`docs/api.md` and
  `docs/api/routes.md`), and a route that is served and not written
  down, or written down and not served, fails the tests.
- A request that changes two things is asked whole before anything is
  written: a card changed and moved at once, an agent given scopes and
  moved, a page followed, a channel's documents changed, an ask decided,
  a card passed from an inbox line. Before, the first could be written
  and the second refused.
- A key with only `inbox:write` marks a line read, unread or put away, and
  is answered with what it changed. Before, it made the change and was
  then refused.

### Taken out with the language

What was made for writing and checking 0.1.0's texts went with their
language:

- The client's page of a text and its editor: the text with what could go
  where, the graph, the Summary, forks and the band under the graph. A
  project's **Blueprints** page is where what runs there is read, set and
  compared.
- The Reference, the page of every word of the language, action and
  event. `mw actions <name>` still says what an action takes, inside its
  arguments too.
- Testing a text in a sandbox, Preview and side by side, in the
  client and as `mw sandbox`. A blueprint of your own is held to its
  cases as it is loaded, and asked what it would do with `mw blueprint
  try`.
- `mw check`, `mw explain`, `mw fmt`, `mw graph`, `mw schema`, `mw texts`
  and `mw own`, and applying a file (`mw apply <file>`, which says so).
- What a project's own texts were read through: trusting a project
  to stand in for what ships, following its `.bp` files, pins and
  vouching. `mw project trust` still says whether a project made of a
  folder that was there already is trusted.

### Renamed

The words left from the language say package, blueprint and settings
now, and a blueprint is the JavaScript that decides:

- `mw package` is what `mw extension` was: `list`, `add`, `update`,
  `remove` and `models`, and the API's `/api/packages` is what
  `/api/extensions` was. The events of a package are `package.added`,
  `package.broken`, `package.removed` and `package.retired`, which were
  `extension.*`, and those of a project's settings are `settings.*`,
  which were `definition.*`.
- `mw blueprint` loads, lists, shows, makes current, tries and takes a
  blueprint (`load`, `list`, `show`, `versions`, `current`, `try`,
  `types`, `take`, `remove` and `cases`; `mw help blueprints`), through
  the API's `/api/blueprints` and a project's
  `/api/projects/{id}/blueprints`, which lists what runs there (in 0.1.0
  it said where the project's own texts were kept). What is said of one
  is `blueprint.loaded`, `blueprint.current`, `blueprint.refused` and
  `blueprint.removed`, and asking one is measured as `blueprint.asked`.
- A blueprint starts, reads and stops another with the actions
  `instance.start`, `instance.live` and `instance.stop`, which were
  `blueprint.apply`, `blueprint.live` and `blueprint.stop`, and names
  the blueprint a `call` or `start` decision begins as `blueprint`.
- What the API says of an instance, a run, a comparison's way, a setup's
  rows, an environment's last run, a go-ahead asked and who said a
  message, and what a meta attaches (`uses`), names its blueprint as
  `blueprint`, as 0.1.0 named the text it ran.
- A package's manifest names its blueprints under `blueprints:`, each a
  `.js` file of its `blueprints/` folder, and their words are in
  `blueprints/prompts/`; what a manifest of 0.1.0 said there, texts in its
  language, is passed over. A project's own saved in its followed folder
  is `mythwright/blueprints/<name>.js`.
- What a factory keeps is carried to the new words as it first starts:
  work in hand, what a stage keeps, kept comparisons and metrics.

### Known limits

- A blueprint of your own is written in JavaScript (or as a WebAssembly
  module). One written as TypeScript is refused, saying to write it as
  JavaScript, which is TypeScript with its types left out.
- A merge train, a router and a card's own review are played by the
  suites with stand-ins for the agents' programs.
- The Jira and Notion packages have not been run against their services.
- Everything under 0.1.0's *Known limits* that is not said otherwise
  here still holds, and `docs/status.md`'s *What is not held yet* is the
  whole list.

## 0.1.0: a preview

The first version, and a preview. Mythwright is a software factory you
run yourself, for small teams to build and maintain large projects
with agents: people and
agents talk in channels and work from a board, and what happens to the
work is written in blueprints, short files a daemon runs, keeps running
across restarts and takes changes to while it runs. It runs on your
machine and sends nothing anywhere by itself: no telemetry and no
update checks.

It is early. It is tested on every change on Linux. What is run by hand,
and what is not held yet, is said in `docs/status.md` of its repository, and
in short under *Known limits* below. Nothing is promised yet about carrying data, or
blueprints you write, from this version to the next.

### Getting started

- The package for a system is a folder to unpack: nothing is built or
  installed. Its `README.md` says how to start it on that system, and
  `FIRST-RUN.md` beside it is the first hour, step by step.
- `mw up` starts the daemon and keeps it running, and `mw open` opens
  the client in a browser, signed in. A second `mw up` for a factory
  that is running says where it is and how to stop it.
- Nobody registers to begin. The first start of a factory makes its
  owner, called Unnamed until they say what they are called, with no
  email and no password, and signs that terminal in; `mw open` asks for a link
  that signs the browser in once, within a minute. The address alone
  says to run it, and signs in an account that has a password: the
  owner sets one on their Profile (or `mw register`, from any terminal
  on the machine) to sign in from another device, and is named there too,
  their workspace with them, and anybody else registers with an invitation. A terminal
  signed in as nobody is signed in as the owner by proving the machine
  can read the factory's data folder (`mw login --here`), and so is the
  desktop app's window, which opens signed in.
- The client's Setup Guide walks the first run and, once its steps are
  done, says what to try next. Help, at the foot of the side panel,
  leads back to the guide and holds these notes.
- Everything the client does is a command too: `mw help` lists them,
  and `mw help <command>` says what one does.
- There are two lines of builds: pinned releases (`0.1.0`, and its
  patch versions as fixes come), and a nightly built from main when the
  gate passes there, which says which night and commit it is in its
  version (`0.1.0-nightly.20261124+abc1234`, in `mw version`). Nothing
  updates by itself; you move between them by hand, and going back to an
  earlier version takes a copy of the data folder made before the newer
  one first ran (the README, *Which build*).
- A built-in assistant needs no model and no network. It answers in
  channels and sets things up, so everything but the work on a card can
  be walked through before an agent is installed.
- The mark at the foot of the client's rail opens a page about
  Mythwright itself: what it is for, its guides read in place, and what
  is technical of it (the version, the client's build, the system, the
  packages installed and what to say in a report, with where its data is
  kept for whoever manages the factory). All of it came with the
  program, and nothing is fetched to show it.

### Projects and workspaces

- A project is a folder with a board, a fleet of agents and a library
  of its documents, each given as the project is added or left out by
  name (`mw project create`). In the client each is a switch called by
  its name (Board, Fleet, Docs) in the dialog that adds a project, which
  makes it in the workspace the side panel is of and says so in its
  head; it is moved to another afterwards from its row. What each is
  set up with (the board's columns, the fleet's first settings, the
  library's folder) is under its row of that dialog, folded, drawn from
  its blueprint's own settings.
- Setting a project up is a blueprint, `std/project`, applied for it as
  whoever adds it, whose rows are what it starts with: what ships is its
  usual rows. A row of a blueprint of your own is added under the
  table in that dialog, and the table is saved as a setup with a name
  (`a research project`), chosen at the top of the dialog the next time,
  or by whoever manages the factory as its default for new projects
  (`/api/setups`, `mw project create <name> --setup <name>`).
- A project may start with its environments, `dev` and `prod` to begin
  with (`mw project create <name> --with environments`, or the switch
  in the dialog); it is off unless asked for, since everything applied
  for a project with environments says which it runs under.
- A project's folder is one the factory makes, or one you name that is
  already there. Its files are read and written in the client.
- A factory has a workspace from the first, called after its owner once
  they are named (Unnamed workspace until then), and
  every project is in exactly one. A workspace gathers the projects
  that belong together and their channels, and changes nothing of who
  may read what. A card is given to an agent of its own workspace, or
  to one that belongs to no project, and to no agent of another
  workspace's project.
- The activity, the measurements and the agents are of the workspace
  the side panel is of: all of it, one project of it, or every
  workspace, which has what was applied for no project too.
- In a browser the browser's tabs are the client's: one thing shows at
  a time, opened in place, the address bar saying it, and Back and
  Forward go between what was shown, each as you left it, with what was
  half written still in it. A line of the side panel pressed with Ctrl
  or ⌘, by the middle button, or "Open in a new tab" in its menu opens
  it in a tab of the browser's own; leaving something with changes not
  saved asks first. Every page has an address, settings, a channel and
  Activity among them. What was lately opened and what is pinned are at
  the top of the side panel.
- In the desktop app's window the client keeps tabs of its own, split
  side by side, and each workspace its own open tabs: choosing another
  in the side panel shows what was open there, and going back finds
  what you left, with what was half written still in it.
- A library is a folder of Markdown files: written in the client,
  commented on, read as pages, and written out as a folder of pages for
  a host of your own.
- Mockups are pages to try an idea with: a gallery, two side by side,
  one at a phone's width.
- Part of a project can be kept private: a table read only by those it
  is given to.
- A project may say its environments, such as `dev`, `staging` and
  `prod`, each with variables, and which of them an agent working there is
  handed (`mw project environment`), and secrets of its own, set by name
  and never shown (`mw secret set <name> --project P --environment E`).
  What is applied for such a project is applied under one of them
  (`mw apply … --environment E`), which it reads as `environment.name`
  and `environment.vars`, its programs are told as `FACTORY_ENVIRONMENT`,
  and whose secrets it is handed in place of the factory's. An agent
  working under one is handed what of it is marked for agents. In the
  client they are a page of the project's, opened from the gear of its
  page, and applying a blueprint for such a project asks which.
- A project may keep feature flags (`--with flags`): a row for each, what
  it says in each environment written into that environment's variables
  as `FLAG_<NAME>`, which an app reads as any setting, with nothing
  fetched and nothing sent. Turning one on where the environment's rule
  says who approves waits for one of them to let it go on; turning one
  off never waits. A flag past its day is told to whose it is, and a
  percentage flag can be started as a comparison on real work
  (`mw flag`, and the Flags part of a project's Environments page).
- Settings, Experiments lists what of Mythwright itself may be turned on
  for a factory before it is whole, each naming the card it is for, off
  unless whoever manages the factory turns it on. None is listed in this
  version.
- What an environment is loaded as says what becomes of it, as events
  any blueprint can hear: ready, with where it is reached and the cards
  it holds as its blueprint gives them out; failed, with why; and taken
  down once it was ready (`project.environment.ready`, `.failed`,
  `.down`). How long each load took, and how long it was up, are
  measured by project, environment and branch.
- A project deleted for good, from the Trash or at once where the
  factory keeps nothing that is deleted, takes with it its tables with
  their records and what was said of each, what of it was in the
  Trash, what was applied for it and still ran, and its agents, each
  taken away as `mw agent remove` takes one. A project made again under
  its name finds none of it. Whoever deletes it is asked first what
  stopping what runs for it (`blueprints:run`) and taking its agents
  away (a person holding `agents:write` and `admin`) would ask, and is
  refused, with nothing deleted, where they do not hold it.
- Somebody may be given a scope beyond what their role holds, such as
  setting a project's environments' secrets, by whoever manages the
  factory and holds it: from Settings, People, or `mw give <email>
  <scope>`, and taken away with `--not`, from their keys too.
- People and agents may be put in a group, which holds what its members
  may ask beside what each holds itself, by area: made and changed by
  whoever manages the factory from Settings, Groups, or `mw group`, never
  by an agent that is in it, and giving nobody what whoever put them
  there does not hold. Each member holds what the group holds from their
  next request; somebody who holds less by a group holds less at once,
  with the keys they made.
- A key for a script is revoked from Settings, Credentials, or `mw key
  revoke <id>`, which first says what goes with it, and from then it is
  nobody's credential, nor is any key made with it. What they applied is
  stopped as stopping it by hand would stop it (what it started, its
  services, an agent's turn it asked for), and what it did stays done;
  `--leave`, or the switch in the question, leaves it running with what
  the key held. `mw key roll <id>`, or Roll… in Settings, gives a key
  another secret, shown once, and refuses the one it had: it is the same
  key, so what it applied goes on, and a key may roll itself. A key made
  before keys were kept with the key that made them is revoked by
  itself; what a key applied before keys were kept with what they
  applied, and what a step of its applied on another device, is not
  found by revoking it.

### The board and tables

- Cards are added, moved between columns, given to an agent, commented
  on and answered, in the client or from a terminal.
- The board can be laid out by what comes first: which cards can be
  begun now and which wait on which, in bands by feature or by label.
- A feature gathers cards that are on the board already. An agent plans
  their order, and you accept the plan or say what should be otherwise.
- Any table of a project is a page: its rows are changed where they
  are, and its views are saved for everybody who opens it.
- A column's head has a menu: sort by it, show only some rows, gather
  the rows by it, a figure at its foot, freeze the table up to it,
  leave it out, move it. Held and moved, a column is carried to another
  place.
- A table's columns are yours to add, call something else, make another
  kind and delete, and each can be given an icon.
- A table is called what its blueprint calls it for people, says what
  it is for under its head, and counts its rows in its own words: a
  card's A/B tests and A/B attempts, `4 attempts`, each attempt called by
  its card and its contender.
- A field of a table may say it is `said` with what is said of its
  records (`sprint: { type: text, said: true }`): every event about a
  record of the table, a card's move among them, carries what the record
  holds of it under `fields`, so that a handler is chosen by it with
  nothing run (`for: { fields.sprint: autumn }`, or a plain `when`), with
  no rebuild for a field a blueprint adds. A text longer than a kilobyte
  is cut there, a field that is `quiet` or guarded is refused the word,
  and a table that says it of nothing says what it always did.
- A row of any table, opened, has one row of tabs at its top, as a
  card has: Details, its fields with what removes it, then Comments,
  History and Attachments with how many. Comments, History and
  Attachments were tabs under its form.
- The mark beside a board's column says what the factory's bot does
  there in a sentence: a stage as `Worked by the worker role, at most 2
  at a time → review on pass`, with `· back to doing on fail` where cards
  are reviewed, and what is pressed on a card as `Holds each card here
  until Signed is pressed · each time it comes`. A cell left empty is
  said as the fleet fills it in.
- A flag of a record's form, such as an action's Holds and Again, has
  its switch a little past its name, every switch of the form in one
  column. They stood at the form's far right edge, which a narrow drawer
  cut off.
- A table or the board is written out as a CSV file from its page, and
  a CSV file is read back in, saying first what it would change.
- A page has an address to copy and a pin, and a library is shared as
  pages from its head. A row of any table has an address too, copied
  from the head of its form, which opens the row's form over its table
  (`/shop/test-runs#shop-test-runs-4`); one that names no row says so.
- A card moved out of `doing` while its agent works on it (back to
  ready, to the drafts, on or to done) has its agent stopped at once,
  with what it changed left where it was, and put back it is taken up
  where it was left: its agent is told so and what was said, and the
  card is not worked a second time as new. A stage's row that says
  `moved_away: finish` lets the agent go on to its end as before.
- A card's history says what the fleet did as the factory's bot, with
  the blueprint after it: that it waits its turn, that its turn came,
  which agent worked on it, that it was approved. Those lines were under
  the picture of whoever applied the fleet, who did none of it.
- What a card's history says is drawn by its paragraphs: a card sent
  back by several reviewers says each one's words apart from the
  others, where they ran together as one paragraph.
- A table of a command's runs, kept where a row of `segments` says
  `record_to`, calls each run by a run id, when it began and the card
  (`20261122-140310-shop-7`), with the day it began as a date and the
  time beside it, so that it is sorted and filtered by the day. It was
  called by when it began, in words. A table made by an earlier version
  keeps its fields, and its new rows have no day or time.

### Channels and agents

- A forum's topics are a place of the rail of their own, Topics, just
  after Channels: pressed, the side panel lists the topics of the
  workspace it is of, the latest written first, with those closed folded
  under Closed; pressed again, it is put away, and Alt and 5 shows it.
  The channels' panel holds the channels alone again, and is called
  Channels.
- People, agents and the factory's bot talk in channels, with threads,
  mentions and attachments. A page an agent attaches is drawn in the channel.
  `mw read` names what is attached with its id, by which
  `mw attachment <id>` reads it, so that an agent run outside the
  factory, which reads a channel from a terminal, reads it too.
- The list behind the @ of where one writes is as wide as its longest
  name, up to its most, before a name wraps.
- A thread's box beside a channel stands a clear step higher than the
  channel's own, however much is typed in either.
- A blueprint's head keeps Apply on the title's line where the side
  panel is open, the words of where it ships from cut short instead.
- A file of a project named in what somebody wrote (a message, a thread,
  a comment on a card or a record, what a blueprint told somebody) is a
  link on its own words that opens it, in backticks or a block of code
  as well: `docs/plans/x.md` is a file of the channel's or the record's
  project, and `shop:docs/plans/x.md` one of Shop's. A path that names
  no file the reader may read is words.
- A channel can be private: only the people and agents in it read it,
  and nobody else sees that it is there. It is made so as it is added
  or afterwards, members are added by a member, and only the factory's
  owner opens it again (`mw help channel`).
- A channel's details (what it is called, and what it says it is for,
  under its head) are at the top of its Channel tab in the Tools panel,
  and are changed by its managers: whoever made it, whoever a manager
  names one there, and whoever manages the factory. Everybody in a
  conversation manages it. Anybody else in the channel reads them as
  words (`mw help channel`: `channel describe`, `channel manager`).
  **This changes who may rename a channel**: a build of this before it
  was released let anybody who may write in a channel rename it, and
  now only its managers do, by the row's menu, the terminal and the bot
  alike. A channel made by an earlier build has no managers, since who
  made it was not kept: whoever manages the factory renames it, and may
  make somebody in it a manager.
  What a channel says it is for is told to an agent asked something
  there, beside the documents the channel keeps to hand.
- Everybody has an inbox: a message that names you with `@` in a channel
  you read waits there, with who said it and where, until you have read
  it or put it away. Only you read it. It is a place of the rail, under
  Resources, with how many wait on it, which shows it in the side
  panel; and `mw inbox` in a terminal (`mw help inbox`).
- A message can be written to one or several people and agents: a
  conversation, which is in the inbox of each of them and is read by
  nobody else. Its line says what it is about, who is in it and the
  latest thing said, and is raised by each answer; it is answered where
  it is opened, with threads and attachments as in any channel, and one
  of those in it can open it as a private channel. It is the pencil at
  the head of the inbox, and `mw to` in a terminal (`mw help inbox`).
  An agent that is run outside the factory reads and answers one, and a
  private channel it is in, with its own invitation's credential.
- A row of a fleet's `agents` may name a file of the project's own words
  its agents are told first (`prompt`, a file of the `prompts/` of its own
  blueprints), read as a project's own blueprint is: as somebody who
  holds what the fleet runs with wrote it through the factory.
- A fleet tells you, in your inbox, when something waits for a person:
  a card's agent asked a question, a card was left for a person and
  why, a plan waits to be accepted, or something in the fleet failed. Press the line and the card is open.
  It tells whoever applied the fleet; who else, and of what, is a table
  beside the board (`tells`). A fleet from an earlier version tells
  nobody until it is applied again with `--take`. A blueprint of your
  own tells somebody with one step (`inbox.tell`).
- What a fleet says in its channel of something that failed opens the
  run that failed, at the step that failed, with what it wrote and why
  (Details, then Open the run that failed); a run that is no longer kept
  is said to be so there.
- Agents are the programs you already use, run on your machine as you:
  signed in as you, or with sign-ins the factory holds for them.
  Packages for three such programs come with it, and another is a
  package anybody can write.
- A package is installed as a copy, and an upgrade never replaces one.
  One that is not the one that came with the program says so, in
  `mw extension list` and under Extensions, and `mw extension update`
  or its Update button takes the one that came, keeping the copy beside
  it.
- A fleet is two tables of a project: who is in it, and what they do
  with a card. Change a row and the fleet follows: more who work at
  once, an agent that reviews, a council, a stage that tests.
- A card made ready is taken by a worker, worked on a branch of its
  own, reviewed, and sent back with what was wrong or merged.
- A stage that begins something for each card, with nobody in its role,
  says so where the fleet reports: it begins nothing until somebody is,
  even where what it begins asks no agent.
- What a review comes to is taken in the card's own turn: a card that
  passes is approved, and what is done after its review begun, while
  another card's things after its review (a command a row lays there)
  still run. Before, every card of the column waited behind them. So is
  a card passed by hand and merged, and what a row lays before a card's
  plan: neither holds another card of its column any more. And a row of
  `segments` laid where the review is, with the usual merge after it, has
  the card merged and done; before, the merge refused to be called and
  the card was left for a person.
- On Linux an agent's program works behind a wall: it is shown its work
  and a home of its own, and not your keys or your other projects. Of
  what its program keeps in your home it is shown only its sign-in,
  where the agent's package says which that is: its settings, history
  and conversations are its home's own, and it no longer sees your other
  settings or what you asked the program yourself. So, once, each such
  agent begins its conversations afresh: what it remembered of one held
  in your home is not carried on in its own.
- What an agent is and how it stands, with the standing instructions it
  was given, is written before each piece of work into the file its
  program reads as its own standing instructions, where its package names
  one, and the agent is handed only what it was asked and a line more.
  Elsewhere it is told all of it ahead of what it is asked, as before.
  Among it is what its slot lets it do, in words: what it may ask of the
  factory by area, what its program may do on the device, what it signs
  in with (by kind, never a value), and that its slot is set by others
  and never by itself.
- An agent changes nothing of its own slot, even within what it holds:
  not what it may ask, its wall, the web, its keys or its sign-in, by
  its own route or by the row of a fleet that brings it up. A person,
  or another agent that holds what it gives, sets it.
- What an agent may ask of the factory is said by area, in the client
  or with `mw agent add <name> --scope`.
- A change of a record somebody may not make (a cell that takes
  `shell`, a table that takes `admin`) is asked for, `mw ask <record>
  <field>=<value>... --why <words>`, and is told as a line of the inbox
  of whoever could make it. Approved on that line's page or with `mw
  approve`, it is made as the asker's, in the same write, with every
  check asked of whoever approved it, and its history says who; declined
  (`mw decline`), nothing is made. The asker is told what came of it
  where it asked. One whose record changed since is stale, and one not
  decided in seven days expires. Agents are told to ask so, rather than
  for more for themselves; an agent's own row is never asked for. A
  card's cells are asked for the same way, and changed by the board. A
  change is not made as an agent that is stopped, and an agent taken
  away has what it asked for withdrawn.
- Every agent is set up by a blueprint, `std/agent`, whose params are
  its settings: one added by hand is an instance of it, applied as
  whoever adds or changes it (which takes `blueprints:run` beside
  `agents:write`), and a project that forks it sets its agents up its
  own way. An agent added before this is given its text once, as it
  stands.
- The Agents page, under Factory, lists the agents of the workspace
  showing by project, with what each is doing now and a history of what
  each was asked and what it answered.
- An agent is stopped, or taken away for good (`mw agent remove`).
- An agent you run yourself, outside the factory, is given a name of
  its own: invited (`mw agent invite <name>`, or on the Agents page), it joins
  with its invitation (`mw agent join --url <address>`), and its
  commands (`mw --as <name> ...`) say it did what it does. It is listed
  with the others as external, is given cards, and holds what you say
  it may ask. The factory starts nothing for it and gives it no work.
- A daemon stopped while agents have cards is started again, and the
  work goes on.
- What an agent's program sees of the device is said as the daemon
  holds it: in a factory started with `--walls off`, an agent whose
  slot asks for a wall is said to have none (`mw agent list`, and its
  card), where it was said to be behind one.

### Blueprints and comparing

- A blueprint says what exists, what is heard and what is done. It is
  checked before it runs, applied to a project, and takes a changed
  text while it runs.
- Something running whose kept text no longer checks when the daemon
  starts (written for an earlier version of the program) has failed and
  says why, and what it had started is stopped with it. What it had
  started went on running: a fleet's arrangement that could not be taken
  up left its stages beside those of the one applied in its place, two
  for each column, each hearing the same cards.
- A step that adds a row (`record.add`), adds a card (`board.add`) or
  says something on a record (`record.comment`) is the same done twice:
  where the daemon stopped in the middle of one, it is done again when
  the daemon is back and finds what it left, so the row, the card or
  what was said is there once. It used to fail as not safe to repeat,
  and leave what it was doing for a person. A row of a table kept as
  files, or by a store service, may be written with nothing said of it
  yet, and is still refused there.
- The editor offers what can go where as you write and says what a word
  is, lays a blueprint out the one way, shows it as a graph, and finds
  in it with Ctrl-F.
- It does so inside a step's arguments too: pointing at a key of a
  table's field (`quiet`), or at one of the words a key may be (`list`
  after `type:`), says what it means, and the keys a field, a view or a
  health check does not have yet are offered as it is written. `mw
  actions <name>` lists the same under the action's arguments.
- Everything a blueprint can say is on one page, the Reference: the
  words of the language, the actions and the events, found by typing,
  each with an address that opens the page at it. It is a line over the
  blueprints in the side panel and a line of Help, and the card about a
  word you point at in a blueprint's text leads to it.
- The blueprints in the side panel are listed in two levels: what
  somebody applies, and under each, folded, its parts, the blueprints it
  runs, with how many; a box over the list finds one by its name or by
  what it says it is. Which is which is worked out from the texts, a
  part's Summary says what it is a part of, and no name is another.
- Every word of the language and every action you would write in a
  blueprint of your own says what it is for and is shown by an example,
  a whole blueprint to read and copy, on the Reference and on the card
  about a word you point at; the Reference also lists the blueprints
  that ship that use each, each opened at that line.
- A run is shown step by step, each step in the words its blueprint
  says of it, with what it gave and why it failed.
- A blueprint is said in plain words, for somebody who does not write
  them: what it is, what it makes, what it does when it is applied, what
  it hears, what it may do (a command it runs and a secret it reaches
  are marked), and what its runs have cost. It is the Summary of a
  blueprint's page, which a blueprint that ships opens on, and `mw
  explain` from a terminal; it is worked out from the text, with no
  model asked and nothing run. What it makes is a table, a row for each
  thing made: what it is, what it is called and, for a table, its fields
  (each with its kind, what it may be or names, whether it is needed and
  what giving it a value takes), folded under its row and shown in a
  card where its name is pointed at; a blueprint that makes two tables or
  more lists them together as its Data model, where a field that names
  a record of another leads to that one. `mw explain` prints each
  table's fields under it.
- What a blueprint that ships does is changed for one project by
  telling it something else, by a row of a table it makes, or by forking
  it: its text is copied into the project, from its page (Fork) or with
  `mw own`, and the fork is what runs there and is the project's to
  change. What a fork was forked from is kept, and its Summary says
  that, where it differs from it, and how the default has moved since.
  Nothing is merged, and going back to the default is one step.
- A blueprint can be run in a sandbox before it is applied anywhere: a
  factory of its own, made for the test, in which what a blueprint does
  to tables, cards and channels is done for real and everything that
  reaches outside them (a command, an agent, a repository, a file) is
  stood in and says so. Sandbox test, under Testing on a blueprint's
  page, runs the text as it stands there and shows what happened: each step, the
  blueprint's graph lit by it, the tables it ended with, and what was
  stood in; an event can be said to it, a card added by hand, its clock
  moved on and a stand-in answered, and after the text is changed it is
  run again with the same things done, saying what differs. `mw
  sandbox` prints the same from a terminal. Nothing in it touches the
  factory in use, and passing there is not passing for real.
- One blueprint can be started several ways at once (other words for an
  agent, another model, another way of working a card), and what comes
  of each is counted side by side (`mw compare`). It counts, and does
  not judge. The usual counts of a board's cards count a card left for a
  person, whatever left it (`left left`).
- An example, `research`, comes with the program and is put into a
  project with one command, to try two ways of asking on the same
  questions.
- Everything that happens is an event, and what takes time is measured:
  `mw events` and `mw metrics`, and Activity and Measurements in the
  client.
- A list cut at so many says so: `mw events` asked for more than the
  daemon hands at once (a thousand), and `mw processes` past its
  `--limit` (two hundred where nothing is said).
- A blueprint can host a service behind a stable address and roll a new
  version out a share of the traffic at a time, rolling back one that
  fails. A service whose program ended is starting, and not healthy,
  while it waits to be started again: it was said to be healthy until
  its program was there again, and a step waiting for it to be healthy
  went on in that while.
- A secret is kept by the factory and handed to the program that needs
  it, and nothing reads one back.
- Something outside can say an event to the factory, with a key made
  for that one topic or as a service that signs what it sends.

### Devices

- A second device joins a hub with an invitation (`mw device invite`,
  `mw device join`), and a step of a blueprint then runs there. An
  invitation made by a hub that listens on every address says where it
  was asked and the names it was told, and never `0.0.0.0`, which no
  device can reach; where that is this machine alone it says so.
- What crosses between the two is sealed: each proves a key to the
  other, and nothing in between reads or changes it.
- A second factory runs beside the first on one machine, as development
  beside production, and the two share nothing (`mw up --profile`).
- A factory started from a copy of another says so across the top of
  every page, with what it is a copy of and when, until its owner says
  it may stop; `--banner` as a factory is started has it say something
  else there (`mw help profile`).

### Systems

- Linux on x86_64 is the system it is tested on, on every change.
- Windows: it has been started by hand, with a card worked through a
  fleet by stand-ins for agents' programs, and its tests have been run
  there by hand and not on every change. No wall is held there.
- macOS: written for, and never run.
- The desktop window has been looked at on Linux only. On Windows it
  has been built and run where it opens no window. It can be opened
  there onto a daemon in WSL and start none on Windows (`--url` with
  `--no-start`, which says so and ends where nothing answers).

### Taken out before this release

- The fleet's page, which drew what was running and the agents with the
  cards they had in hand, flat and in 3D, is taken out of the
  application, and the Fleet tab of the Tools panel beside a channel
  with it. It is to come back as an extension you choose to add, and is
  not part of what every installation carries. The fleet itself, its
  tables and what it does with a card, are as they were: what is
  running is under Activity, and each agent and what it is doing under
  Agents. A browser that kept the page among its open tabs, or the tab
  among the panel's, opens without it.

### Renamed before this release

For whoever ran a build of this before it was released: what was a
factory's **environment** is its **profile** now, since the word
environment is kept for what a project has of its own (`dev`, `staging`,
`prod`).

- `mw up --profile prod`, `mw --profile prod <command>`, `MW_PROFILE`
  and `mw profiles`. `--env`, `MW_ENV` and `mw env` are still taken and
  say once that they are the old spelling. A factory's data folder, and
  the list of factories on a device, are read as they were.
- In a blueprint `profile.name` and `profile.vars.<name>` are what
  `environment.name` and `environment.vars.<name>` were, and what runs
  is told `FACTORY_PROFILE`. `std/profile` sets the variables, with the
  action `profile.set`, and says `system.profile`; the variables that
  were set are the profile's, with nothing to do. `std/environment`,
  `environment.set`, `system.environment` and `FACTORY_ENVIRONMENT` are
  gone, with nothing in their place, and the events of a factory
  starting, copied and copying itself say `profile`.
- A text of your own that reads `environment.name` or
  `environment.vars` still reads, and means something else: the
  environment of its project's it was applied under, which is none
  while a project has none. Write `profile` where the factory's was
  meant. `mw check` warns of a text that sets the profile's variables
  and reads `environment` (`environment-renamed`); a text that only
  reads it cannot be told from one written now, and is not warned of.

### A project's own blueprints are kept by the factory

A project's own blueprints (its forks, its fleet's blueprint, an example
put there) are kept by the factory in its own data folder, under
`blueprints/projects/<project>/`, and never in the project's folder: a
project is often a repository other people read. In the client and from a
terminal each is a file of the project's named `@blueprints/...`, read,
written and deleted as any is (`mw file read shop @blueprints/fleet.bp`).
A project may have a folder of its repository read as well, before them,
for blueprints kept with its code (`mw project blueprints <project>
<folder>`, or the gear of its page); a name with a file in both is read
from neither until one is taken away.

What an upgrade does, for whoever ran a build of this before:

- A project that said nothing of where it kept its own read them under
  `blueprints/` of its folder (and so did one that said `blueprints`,
  which was kept as nothing said). It reads none of its folder's files as its
  own now, but for its fleet's blueprint at its top, which it is set
  going by. So a project that is a checkout of this program's source,
  which keeps every blueprint that ships under `blueprints/std/`, is no
  longer taken to run a fork of each, and the notes that said so (on
  Activity, for a project that was not trusted) are gone, with nothing to
  do. What was running there that reached one of those files is let go
  of it once, as this version first starts: the note it had of it on
  Activity is gone as the factory starts, and it is given what ships (or
  what the factory keeps for the project) from its next call of it.
- A project that said a folder keeps it, as a folder of its repository
  that is read; one that said none keeps none.
- To keep blueprints a project had under `blueprints/`, move them in:
  `mw project blueprints <project> --move-in` (or `--from <folder>`), or
  *Move them in* in the gear of its page, once
  that folder is said. Each, with those anywhere else in the repository
  that were read by their whole path, is copied into the factory's place
  with what
  each fork was forked from, the project then keeps them there, and the
  repository's files are left as they were, for you to take away.
- Forking a blueprint for a project that is not trusted is no longer
  refused: the fork is written where the factory keeps it, which only the
  factory writes.
- A new project is not given a `blueprints/` folder, and its README says
  where its blueprints are.
- A project's own blueprints are listed under its Blueprints in the side
  panel, each with the files it links under it, and *New blueprint…*
  there and in the gear of its page makes one where the factory keeps
  them and opens it. Where such a file is said, *Blueprints* leads back
  to that list.
- A copy of a factory knows the files of each project's own blueprints
  as they were, so the first look at a project in a factory started from
  one finds nothing new there.

### A poll whose answer changes sets its handler off

A handler that asks something on a timer (`poll:`) and goes on when the
answer is another keeps what it last read with the run the change sets
off, and not before it. Kept before, a change read in the moment its
instance took another text where it is (as `mw apply` of a text that
only changed what it says of itself does), or as the run could not be
written, or with the daemon stopped between the two, set nothing off,
and the next reading was held to it: `github/issues` applied with
`timer` could keep a new issue's reading and look at nothing until
somebody said `issues.look` by hand. Such a change is now read again,
and sets the handler off once.

And a poller with nothing read before asks first as it begins to
listen, and goes on from that answer. It used to ask first a whole
interval later and take that answer, whatever had changed meanwhile,
as only what the next was told from: `github/issues` applied with
`timer` looked at the issues there were, and an issue made in the
minute after that was in the timer's first reading and never came in
until it changed again.

### Known limits

- There is no installer and nothing is signed: Windows and macOS ask
  before they start a program from the folder.
- A wall is held around an agent's program and nothing else, and on
  Linux only. A command a blueprint runs, and a service it hosts, run
  as you; and an agent's program still reaches the network.
- What a credential may do is said for the whole factory, not for one
  project.
- An external agent's credential is a token kept in a file on the
  machine it runs on: whoever reads the file is that agent. A message
  that names such an agent waits unread: nothing hands it messages yet.
- A private channel keeps what is said in it from whoever is not in it
  through the client, the command line and every route. It is not
  sealed on the disk, the factory's owner reads every one, and what was
  said in a channel before it was made private was said to everybody.
- With a real agent, one card has been worked end to end, by hand. A
  fleet of several agents, a restart in the middle of work and a
  comparison have been played with stand-ins for the agents' programs.
- A daemon that is stopped or killed loses nothing. A machine that
  loses power can lose the last moments written.
- The daemon does not encrypt what the client and the command line
  send it: on an address other machines reach, put it behind something
  that does.
- A table cannot be taken away, copied or moved to another project, and
  a file cannot be moved or renamed.
- Some words of the blueprint language are used by nothing that comes
  with the program and may be taken out after the preview: `docs/status.md`
  names them.
- `docs/status.md`'s *What is not held yet* is the whole list.
