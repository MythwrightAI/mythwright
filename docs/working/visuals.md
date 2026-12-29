# Visuals and simulations: how a page in a frame is played by keys

A visual an agent made of a page (`std/visualise`), and a project's own page
drawn among a page's words (a sandbox, a simulator), each run in a frame
that is a place of its own (`sandbox` without `allow-same-origin`): the
client cannot reach into it. So the two talk by `postMessage`, and a page
that follows what is written here is played by the client's keys whether
or not it has the keyboard itself. A page that answers nothing plays on
its own unless the host supplies the clock described below.
Agents asked for a visual are asked to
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

## Held clock and named controls (frame protocol v1.1)

Version 1.1 names an optional addition to the messages above. The greeting
stays the same and carries no version. Both sides ignore unfamiliar messages
and fields. A page that receives an unknown `do` still answers with its
unchanged state.

The frame keeps its sandbox. Check the message shape and the agreed word
(`mythwright` here). The host accepts replies only from that frame's
`contentWindow`, and the frame accepts commands only from `window.parent`.

### Who keeps time

A host can put a clock script before the page's scripts, even for a page
that knows nothing of playback. Only one clock drives the page. If the
page answers for itself, its own playback and answers take precedence.

The host sends the usual greeting. The supplied clock answers for the
page with the following fields alongside `state`. Here the page moves
and names no controls.

```js
{
  mythwright: 'sim',
  state: { playing: true, step: null, speed: 1, n: null, speeds: [0.25, 0.5, 1, 2, 4] },
  moves: true, params: [], values: {}
}
```

`moves` tells whether there is motion to play. A still page with
`moves: false` needs no playback bar. A missing `moves` leaves the
host's usual handling of a page's own state intact.

| Host command | What the supplied clock does |
|---|---|
| `pause` | Holds animation frames, timers and the time the page reads from `Date` and `performance.now()`. |
| `play`, `toggle` | Resumes from the held time, or switches between running and held. |
| `step` | Advances one frame and stays paused. With only timers pending, advances to the next timer. |
| `speed` | Takes a multiplier from `state.speeds` in `value`. At 4× it runs four frame steps per refresh. |
| `restart` | Reloads from the start, keeping speed and control values. The new page answers the greeting. |

The clock reports its current state after each command. While paused it
can redraw after a resize or control change without advancing time.

### What the page names

The clock supplies `window.simControls(params, changed?)`. The page reads
the returned object as it runs. This example also runs in an older host
where the function is absent.

```js
const params = [
  { name: 'count', kind: 'number', range: [1, 20, 1], default: 5, says: 'Dots' },
  { name: 'trails', kind: 'flag', default: false },
  { name: 'path', kind: 'choice', options: ['line', 'circle'], default: 'line' }
];
const values = window.simControls?.(params) ??
  Object.fromEntries(params.map(p => [p.name, p.default]));
```

Each `SimParam` has a unique name, a kind and a matching default.
Optional `says` explains it. A slider takes a finite minimum and a larger
maximum, with an optional positive step. A switch takes a boolean and a
choice takes one of the strings in `options`.

On registration the clock sends the same reply as above with `params`
and the current `values` keyed by name. The host checks each declaration
and offers only valid controls. It sends a change only for a named control.

```js
// Host to frame
{ mythwright: 'sim', do: 'set', name: 'count', to: 8 }
// Frame to host, with the same parameter declarations
{ mythwright: 'sim', state, moves: true, params,
  values: { count: 8, trails: false, path: 'line' } }
```

The clock clamps finite numbers to their range and ignores unknown names
or invalid values. On a change it updates the same object and calls
`changed(name, value)` if supplied. The host reads back the resulting
values even when the request changed nothing.

An older host can use the ordinary state and ignore the extra fields.
Without declarations a newer host sends no `set`. Neither side waits for
the addition before playing, including pages using the older `visual` messages.

## The simulation contract

A simulation whose model is checked and swept headless (`std/simulate`,
spec @-topics-1377) keeps its model apart from its view. The model is
plain JavaScript, with no TypeScript and no `export`:

```js
var meta = {
  params: [{ name: "arrive", kind: "number", default: 0.4 }],   // name, kind, default, and a range where it has one
  measures: [{ name: "waiting", unit: "requests", min: 0 }],     // name, unit, and min or max where it has them
};
function init(params, seed) { /* the starting state, plain values */ }
function step(state) { /* the next state, plain values; changes nothing else */ }
function measures(state) { /* { step, waiting, ... }: the step it is at, and each measure, a number */ }
function holds(state) { /* optional: a sentence for each thing that does not hold, none where all do */ }
```

- **A pure function of its state.** It touches no clock, no randomness but
  what it draws from its seed and keeps in its state, and no screen. The
  state goes in and comes back as JSON at every call, so nothing is lost
  when the engine is started afresh (every 20,000 calls, `warm::CALLS_KEPT`).
- **The player keeps the state.** It turns `{ mythwright: 'sim', do: 'step' }`
  and its siblings above into calls of `step`, and answers with `measures`.
- **Who owns what.** The contract, the headless checks and runs, the table
  and publishing are the factory's; the player is the visual layer's;
  heavy compute and video are the compute layer's; the model its author's.

**`sim.check`** (`modules::simmed`, card 1423) holds a model to it on the
engine kept warm (`modules::warm`), each failure a sentence:

| It checks | How |
|---|---|
| It loads and says its `meta` | its text compiled, `meta.params` and `meta.measures` read |
| Each call answers as the contract says | `init` and `step` give a state, `measures` its step and each measure a number |
| It reads no clock, no other randomness | `Date` (also reached through a date's `constructor`), `Date.now`, `performance.now` and `Math.random` watched as it runs |
| It keeps nothing of its own | a step asked twice of one state, and each seed run twice, answer the same |
| Its measures hold | each within its `min` and `max`, and `holds` says nothing |
| It stays within fuel, memory and time | each call held as every call of the engine is: stopped, it is said so |

The proof is the replay: the engine's clock always says the same, and each
seed run twice must answer the same. The watching says in words why a model
fails, and is no wall against one written to get round it.

It is handed the model's text (read with `fs.read`), its `params`, the
`seeds` (1 and 2), `steps` (100) and `fuel` each call may spend; it says
`passed`, `reasons`, `meta`, `params`, `ended` (the last measures of each
seed) and `calls`. Tested by the modules suite's `simmed.rs`.

## The keys

All are commands (the classic client's `src/simcommands.ts`, `simframes.ts`; the protocol's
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
