<!-- public -->

# Projects and their folders

A project is a folder on your device, with a board, a fleet, a library and
whatever else it was given. Its files are the folder's: the factory reads
and writes them there, its agents work there (each card in a worktree of
its own under `.lanes/`), and any other program can open them too.

## Where a project's folder is

A project the factory makes for you is a folder of its own place for
projects (`<data>/projects/<id>`, where `mw up` said it keeps its data).
`mw project create <name> --path <dir>` takes up a folder that is already
somewhere else, as it is; that is the factory's owner's to do. `mw project
list` says where each one is.

## Where a project is in the side panel

A project can be shown under another project, or in a group with a name,
wherever its folder is on the disk. Everybody sees it there. Drag its line
onto another project's line, choose **Move to…** in its menu, or say it
from a terminal:

```sh
mw project place village --under research
mw project place village --group Games
mw project place village --top
```

It stays a project of its own, with its own board, channels and library,
and its folder does not move. When the project above it goes to the Trash,
it is shown at the top again. A project is shown under another only where
both are in one workspace and you can open both.

## Moving a folder

You may arrange project folders on the disk however you like, through the
factory:

```sh
mw project move blackfriday ~/.local/share/mythwright/projects/black-friday/blackfriday
```

or, in the client, **Move folder…** in the project's menu in the side
panel. The folder itself goes to the place you say, so say a folder that
is not there yet, or one that is empty; the folders above it are made.

Everything goes on where it went:

- The project's row says the new place, and every page, command and agent
  goes there from then on. Its id, its board, its tables, its channel and
  its history are as they were.
- Its repository and every card's worktree are told where they are (`git
  worktree list` there says so), so a card waiting in review is passed and
  merged where it is now.
- Its settings files are followed where they are, its library and its Git
  page read from there, and its environments are as they were.
- An agent's next turn is begun in the new place, behind a wall around it.
  A conversation an agent's program kept in the old place is begun again,
  since the program would not find it there.
- The project's channel says, once, where the folder is now.

In the client's side panel, projects whose folders you put together in a
folder of the factory's place for projects are listed under that folder
(`black-friday` above), a folder in a folder as one in another; a project
directly in that place, or anywhere else on your device, is listed at the
top. Once the workspace is arranged by hand (`mw tree`, **New folder**),
it is listed as it was arranged instead.

On the same disk the folder is renamed, at once. To another disk it is
copied, with every file as it was, and the old folder is removed; the
channel says it was copied.

Do not move a project's folder by hand: the factory would go on looking
for it where it was.

### When it is refused

A move is refused, with a sentence that says what to do, where:

- **something works in the folder**: an agent's turn, a running service, a
  step's program. It names each. Wait for a turn or a step to end, or stop
  what started the service (`mw stop <process>`), and move it then.
  Something that is over in a moment (git asked something for a card, a
  file written) is waited for.
- the place has something in it already, is inside the project's own
  folder, or is inside the factory's own data;
- the factory cannot write there.

Moving a folder into the factory's own place for projects takes writing
projects; anywhere else on the device takes `admin`, as taking up a folder
does.

### If the daemon stops in the middle

What a move is to do is written down before anything is moved. A daemon
stopped in the middle, however it stopped, finishes the move as it starts,
before anything begins to work in the folder: a copy cut off half way is
made again, and an old folder left behind is removed. The project's channel
says where the folder is once it is there.

### On Windows and macOS

The same command and menu line are there. Moving a folder on Windows has
not been run: a folder a program holds open (an editor, a terminal in it)
cannot be renamed there, and the move then says why and leaves the folder
where it was.

## Forgetting a project

`mw project forget <project>` takes a project out of the factory and
leaves its folder exactly where it is, into the Trash, to be given back
(`mw help project`).

While it is in the Trash, its name, its id and its folder are kept for it.
Nobody makes another project with them, the factory's owner included. The
owner is told that it is in the Trash, and how to use the name:

- `mw trash restore <id>` gives the project back, with its files, cards,
  tables, secrets and whoever was on it.
- `mw trash forget <id>` deletes it for good, and the name is free again.

Deleted for good, everything the factory kept of it goes, but its folder
stays on your disk. A new project of the name would be given that folder
with the files in it. So only somebody who holds `admin` may make it, and
it says that it took the folder up as it stood. To have the name begin
empty, for anybody, move the folder away or delete it first.

Anybody who does not open everything is told only that the name is taken.

### Two projects that had one name

Before this was so, a second project could be made over one in the Trash.
It was given what the first had: files, cards, tables, runs and secrets.
The factory cannot tell the two apart, so it changes nothing of either.

`mw project list --who` says it to the owner, under the list. What to do:

- See who opens that project (`mw member list`), and take away whoever
  should not: `mw member unname <project> <who>`, and `mw member close
  <project>` where its whole workspace opens it.
- Change the secrets the first one had.
- Delete the first for good if you do not want it back. That takes nothing
  of the second's away.
