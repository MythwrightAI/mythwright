<!-- public -->

# Resource groups and their folders

A resource group is a folder on your device, with a board, a fleet, a library and
whatever else it was given. Its files are the folder's: the factory reads
and writes them there, its agents work there (each card in a worktree of
its own under `.lanes/`), and any other program can open them too.

## Where a resource group's folder is

A resource group the factory makes for you is a folder of its own place for
resource groups (`<data>/projects/<id>`, where `mw up` said it keeps its data).
`mw project create <name> --path <dir>` takes up a folder that is already
somewhere else, as it is; that is the factory's owner's to do. `mw project
list` says where each one is.

## Moving a folder

You may arrange resource group folders on the disk however you like, through the
factory:

```sh
mw project move blackfriday ~/.local/share/mythwright/projects/black-friday/blackfriday
```

or, in the client, **Move folder…** in the resource group's menu in the side
panel. The folder itself goes to the place you say, so say a folder that
is not there yet, or one that is empty; the folders above it are made.

Everything goes on where it went:

- The resource group's row says the new place, and every page, command and agent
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
- The resource group's channel says, once, where the folder is now.

In the client's side panel, resource groups whose folders you put together in a
folder of the factory's place for resource groups are listed under that folder
(`black-friday` above), a folder in a folder as one in another; a resource group
directly in that place, or anywhere else on your device, is listed at the
top.

On the same disk the folder is renamed, at once. To another disk it is
copied, with every file as it was, and the old folder is removed; the
channel says it was copied.

Do not move a resource group's folder by hand: the factory would go on looking
for it where it was.

### When it is refused

A move is refused, with a sentence that says what to do, where:

- **something works in the folder**: an agent's turn, a running service, a
  step's program. It names each. Wait for a turn or a step to end, or stop
  what started the service (`mw stop <instance>`), and move it then.
  Something that is over in a moment (git asked something for a card, a
  file written) is waited for.
- the place has something in it already, is inside the resource group's own
  folder, or is inside the factory's own data;
- the factory cannot write there.

Moving a folder into the factory's own place for resource groups takes writing
resource groups; anywhere else on the device takes `admin`, as taking up a folder
does.

### If the daemon stops in the middle

What a move is to do is written down before anything is moved. A daemon
stopped in the middle, however it stopped, finishes the move as it starts,
before anything begins to work in the folder: a copy cut off half way is
made again, and an old folder left behind is removed. The resource group's channel
says where the folder is once it is there.

### On Windows and macOS

The same command and menu line are there. Moving a folder on Windows has
not been run: a folder a program holds open (an editor, a terminal in it)
cannot be renamed there, and the move then says why and leaves the folder
where it was.

## Forgetting a resource group

`mw project forget <project>` takes a resource group out of the factory and
leaves its folder exactly where it is, into the Trash, to be given back
(`mw help project`).
