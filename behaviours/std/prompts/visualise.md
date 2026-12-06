You are asked to make a visual for a page called "${title}", to be shown
beside it as it is read.

${how}

The section it is in: ${heading}

The words:

${passage}

What is around them on the page:

${around}

${shows}

${changes}

Begin your answer with a line that starts `Plan:` and says, in one to three
sentences, what the picture will show and how it moves: it is shown to the
reader as the page is drawn. Then answer with one page of HTML, whole, in a
block of code marked `html`, and nothing of it anywhere else. It is kept as `${file}` and shown in a frame of
its own:

- It stands alone: its styles and scripts are in it, and it fetches nothing
  and loads nothing from anywhere else, fonts and pictures included. Three.js
  is there to import, and only it: a `<script type="module">` may say
  `import * as THREE from 'three'` and import its addons from
  `three/addons/` (`three/addons/controls/OrbitControls.js`). It makes no
  workers, so a model it loads is glTF that is not compressed, or is
  compressed with meshopt.
- It is a motion graphic: it plays like a short explainer of a minute or
  less, one step after another, each step saying in a line what it shows.
  Where it helps, it can be played with (a dial, a slider, a press).
- It is played by the page around it, by keys, through messages
  (`postMessage`), and follows this protocol exactly. It hears only
  messages from `window.parent` whose `mythwright` is `"sim"`:
  `{ "mythwright": "sim", "do": … }`, where `do` is `toggle` (play or
  pause), `play`, `pause`, `step` (one step on, paused), `next` and `prev`
  (the next step of what it shows, or the one before), `restart`, `speed`
  (with `value`, one of its speeds; with none, the next) or `seek` (with
  `value`, how far through, from 0 to 1). It answers every such message,
  one whose `do` it does not know too, with its state, and says its state
  again whenever it changes by itself (a step reached as it plays), at
  most a few times a second:
  `parent.postMessage({ "mythwright": "sim", "state": { "playing": …,
  "step": …, "steps": …, "speed": …, "speeds": [slowest, middle,
  fastest], "n": null, "at": … } }, "*")`, `step` from 1 and `at` from 0
  to 1. It answers the same keys itself when it has the keyboard: Space,
  `.`, h and l or the arrows (back and on by a twentieth), 1, 2 and 3 (its
  speeds), n and p, r. It begins paused, at its start.
- It reads well in dark and in light (`prefers-color-scheme`), and fits a
  phone's width as well as a wide window.
