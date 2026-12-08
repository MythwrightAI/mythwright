# Visuals and simulations: how a page in a frame is played by keys

A visual an agent made of a page (`std/visualise`), and a project's own page
drawn among a page's words (a sandbox, a simulator), each run in a frame
that is a place of its own (`sandbox` without `allow-same-origin`): the
client cannot reach into it. So the two talk by `postMessage`, and a page
that follows what is written here is played by the client's keys whether
or not it has the keyboard itself. A page that follows none of it is left
alone: no key tells it anything. Agents asked for a visual are asked to
follow it (`behaviours/std/prompts/visualise.md`); whoever writes a sandbox
by hand should too.

## The messages

The word they are known by is the product's id (`mythwright`, `id` in
`brand.toml`): the client reads it from `/api/meta`, as it reads the name.

To the page, from the page around it (`window.parent`):

```js
{ mythwright: 'sim', do: 'toggle' }               // play, or pause
{ mythwright: 'sim', do: 'play' } / { …, do: 'pause' }
{ mythwright: 'sim', do: 'step' }                 // one step on, paused
{ mythwright: 'sim', do: 'next' } / { …, do: 'prev' }   // its lesson's next step, or the one before
{ mythwright: 'sim', do: 'restart' }              // from its start
{ mythwright: 'sim', do: 'speed', value: 5 }      // one of its speeds; with none, the next
{ mythwright: 'sim', do: 'seek', value: 0.5 }     // how far through, from 0 to 1
{ mythwright: 'sim' }                             // said as it loads: answer with your state
```

From the page, to `window.parent`, with `"*"` as the target:

```js
{ mythwright: 'sim', state: { playing, step, speed, n, steps?, speeds?, at? } }
```

- `playing`: whether it plays. `step`: the step of its lesson it is at,
  from 1. `speed`: how fast, in its own measure. `n`: a figure of its own
  it says for whoever reads it (a fan-out says how wide), or nothing.
- `steps` (how many steps its lesson has), `speeds` (the speeds it has,
  slowest first: the client's 1, 2 and 3 name the first, middle and last;
  where it says none, they are sent as the figures 1, 2 and 3) and `at`
  (how far through, 0 to 1: without it, h and l do not scrub it) are
  optional.
- It answers **every** message with its state, one whose `do` it does not
  know too, and says it again whenever it changes by itself (a step
  reached while it plays), no more than a few times a second.
- It hears only messages from `window.parent`, and does nothing else with
  them.
- It may answer the same keys itself, for when it has the keyboard: Space,
  `.`, h and l or the arrows, 1, 2 and 3, n and p, r.

Visuals made before this said `{ visual: 'play' | 'pause' | 'seek', at }`
and `{ visual: 'time', at, playing }`; the client still speaks that to a
page that speaks it, which plays, pauses and scrubs.

## The keys

All are commands (`ui/src/simcommands.ts`, `simframes.ts`; the protocol's
pure part is `simproto.ts`, with its cases), in the palette and rebound in
System › Hotkeys.

- On a page: `visual.next` and `visual.prev` go to the next or the previous
  visual or simulation on it (a page drawn among its words, or the play
  mark beside a passage that has a visual, `write/visualmarks.ts`), as Vim's `]` motions go: `] v`
  and `[ v` in `vim` and `vim_normal`, and no keys of their own with Vim
  off. Enter (`visual.open`) opens one of the page's visuals in the
  drawer's Visual, its stage given the keyboard, or gives a sandbox's
  frame the keyboard to answer its own keys.
- Where the keyboard is on the drawer's stage or on a page drawn among the
  words (the `visual` context): Space plays and pauses, `.` steps, h and l
  or the arrows scrub, 1, 2 and 3 set the speed, n and p go through its
  lesson, r plays it again, f is full screen, and Escape goes back from the
  drawer to the stop it was opened from.
- `visualkeys.mjs` checks it with the pointer forbidden.
