You are asked to make a visual for a page called "${title}", to be shown
beside it as it is read.

${how}

The section it is in: ${heading}

The words:

${passage}

What is around them on the page:

${around}

${changes}

Answer with one page of HTML, whole, in a block of code marked `html`, and
nothing of it anywhere else. It is kept as `${file}` and shown in a frame of
its own:

- It stands alone: its styles and scripts are in it, and it fetches nothing
  and loads nothing from anywhere else, fonts and pictures included.
- It is a motion graphic: it plays like a short explainer of a minute or
  less, one step after another, each step saying in a line what it shows.
  Where it helps, it can be played with (a dial, a slider, a press).
- It is played by the page around it, which sends it a message
  (`postMessage`) of `{ "visual": "play" }`, `{ "visual": "pause" }` or
  `{ "visual": "seek", "at": 0.5 }` (how far through, from 0 to 1), and to
  which it says where it is, every so often while it plays and whenever it
  is told something, with `parent.postMessage({ "visual": "time", "at": …,
  "playing": true|false }, "*")`. It begins paused, at its start.
- It reads well in dark and in light (`prefers-color-scheme`), and fits a
  phone's width as well as a wide window.
