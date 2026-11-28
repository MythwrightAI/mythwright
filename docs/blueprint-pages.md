<!-- public -->

# Blueprints in the app

The blueprint language has been removed ([blueprints.md](blueprints.md)),
and the pages the app had for it went with it: the editor, the graph,
the summary and checking a text. What runs is a behaviour, and each one
opens on a page of its own that says what it says of itself (what it
takes, hears, may do and ends with) and what its runs decided, a step a
decision ([behaviours.md](behaviours.md)).

From the command line the same is:

```sh
mw behaviour list                  # the behaviours there are
mw behaviour show std/board        # its versions, and what the current one says of itself
mw apply std/board --project shop  # start it, or apply it again
mw runs                            # what ran
mw run <run>                       # what a run decided, step by step
mw logs <run>                      # what each step printed and gave
```
