# What is left of the tools made for blueprints

**This describes what is being retired.** The daemon runs no blueprint
text (card 526, *As built* in [behaviours.md](behaviours.md)): the routes
the client's blueprint page and editor asked (`/api/blueprints/*`, the
text path of `/api/apply`) are gone, and so are the words of the
language, their examples and every action's example. What is left below
is the client's, and goes with the client's blueprint page. Preview
and its player, the Testing menu, the Reference with its scenarios,
sandbox tests (the `sandbox` crate, `/api/sandboxes`, `mw sandbox`, the
bot's `sandbox`), side by side and the side panel's Blueprints list were
taken out before the language: the owner found them confusing, and a
behaviour is tried another way (its cases, run at every load; `mw
behaviour try`; a race through a comparison; its instance's page). What
is left here goes with the language. The language itself and the
plain-words summary are in `blueprints.md`.

What replaced the Blueprints list is a project's **Behaviours** page
(`views/behaviours.tsx`, `behaviourlist.ts`, `GET
/api/projects/{id}/behaviours`): a row a behaviour the project runs, with
its version, what it is written in, its settings as the project has them
and its latest run, and one opened in the drawer with what it says of
itself, its instances and its runs. It is read once and follows
`/api/events` (instances of the project beginning, ending or changing,
their runs, a behaviour loaded or made current). Its line is under a
project in the side panel for whoever may read what runs, where something
runs in the project (`listsRuns`); its outline key is `behaviours`, and
`blueprints`, the line it replaced, is still read and names nothing drawn.
A blueprint applied as a text is no behaviour and is not listed: the page
says how many run so (`texts`). `ui/scripts/behaviours.mjs` checks it.

## A blueprint's page beside an open drawer

- What starts a comparison from a blueprint's page is one head button,
  **Compare…** (`compareWays` in `views/compared.tsx`), closed until the
  text checks and there from the first drawing, so that nothing comes
  into the head under a pointer. Stop, Fork and Apply stay beside it.
- While a drawer is open, a blueprint's page lays itself out in the room
  left of it (`useBesideDrawer` in `views/besidedrawer.ts`, over
  `clearOfDrawer` in `ui/src/drawer.ts` with cases), so that Compare… and
  Apply stay pressable with what it is applied with open. The page sets
  its own `padding-right` and its single column (`.blueprint-page`) is
  that wide, so its head wraps as on a narrow screen.
- The drawer's position is read from its laid-out box (`offsetLeft`), not
  as drawn, so the page is laid out once as the drawer opens and once as
  it closes, never while it slides. It follows the drawer with a
  `MutationObserver` and a `ResizeObserver`.
- Where less than `LEAST_BESIDE` would be left (a phone) the drawer lies
  over the page as before.
- `blueprint.mjs` checks it by the boxes (`ui/scripts/besidedrawer.mjs`).
  Another page with something to press at its right while a drawer is
  open calls `useBesideDrawer` the same way.

## What is said under a graph

- Text under a graph and the buttons that move it are a band of their own
  under the map (`.canvas-band` under `.canvas-map` in `graph/view.tsx`),
  for every graph, so they never cover tiles or group names. The map is
  what is fitted and dragged, measured by its own box (`box`).
- Something new said of a graph, or a button for it, goes in the band.
  `legendCrossed` (`ui/scripts/legended.mjs`) checks it by the boxes in
  `blueprint.mjs` and `pipelines.mjs`.

## Examples

The words of the language and the examples each word and action was
shown by (`blueprint::vocabulary`, `ActionSpec::example`) went with the
language. An action is described by what it takes and gives, and a
page of each is written out of the program (`docs export`).
