# 0054: Storage's figures by project, from a try that could not read everything

## Status

proposed

## Date

2026-12-18

## Context

Storage's figures are one whole count of the factory ([0053](0053-storage-is-counted-when-asked-and-freeing-is-held.md)).
A try that cannot read everything keeps nothing: the last whole count stays with its age, and where there was none,
no project has figures. One folder nobody can read (a build run as another user, a cache closed to all) then holds
back every project's figures until somebody mends its permissions.

The analysts differed on this in round 2 of card mythwright-1629. One asked that each project be known as read whole
or not, so that one closed folder holds back only its own project. The other would keep the whole-count rule, and
decide figures by project apart, since it is more than a mend. Both agreed it is for the owner, and that it is not
built in the round that mended the count.

## Decision

Not yet decided: this entry asks the owner. What is proposed, if figures by project are wanted:

- **A separate view of the latest try**, beside the last whole count, never in its place. The last whole count stays
  what Storage shows, with its age.
- **A figure from a try that was not whole is a lower bound**, said as "at least", with how many folders could not
  be read; whoever manages the factory is told which.
- **A project is called whole only where everything of it was read**: its folder and place, and the parts of the data
  folder that are its own (its journal, what is attached to its records and posted in its channels, its entries in
  the Trash). A part of the data folder that could not be read leaves every project it may hold things of in doubt.
- **Nothing is summed across tries.** A project's figure is from one try, never one try's folder added to another's
  journal.

## Reasons

- One closed corner of one project should not switch the figures off for every other project.
- A lower bound said as such is true; a partial figure said as a whole is not.
- What the data folder holds is shared by many projects, so one unread folder there can leave several in doubt, and
  only a per-thing owner list (already said in bulk before the walk) can tell which.

## Alternatives considered

- **Keep the whole-count rule only** (as built in 0053). Kept for now: it is simple and never wrong, and it costs
  every project its figures while one folder anywhere cannot be read.
- **Count the unread folder as nothing.** Lost: it says a whole figure that is not one (round 2's 8,192 bytes said
  as a complete zero).
- **Sum the newest figure of each part across tries.** Lost: it makes a total no try ever saw.

## Consequences

If accepted, a count keeps for each project whether it was read whole, the route serves the latest try's lower
bounds beside the last whole count, and the tests hold a closed folder of one project to leaving the others whole.
Until it is decided, while any folder a count must read cannot be read, no project has figures, and Storage says so:
whoever manages the factory is told which folder, everybody else that the count waits on something only they can mend.

## Where it lives

Nothing yet. It would be `weighed` (the walk and what it keeps) and `api::routes::weighing`, with
`docs/working/storage.md`.
