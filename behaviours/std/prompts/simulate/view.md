Write the view of the simulation "${title}" in `${file}`: one page of HTML
that plays the model in `${model}` and draws its measures as it plays,
with a dial or a slider for each of its parameters.

- It stands alone: the model's text is put into the page as it is, and
  nothing is fetched or loaded from anywhere else.
- It keeps the state and calls the model's `init`, `step` and `measures`:
  the view draws, and the model decides.
- It is played by the page around it through messages (`postMessage`). It
  hears only messages from `window.parent` whose `mythwright` is `"sim"`
  (`do` is `toggle`, `play`, `pause`, `step`, `restart`, `speed` or
  `seek`), and answers every one with
  `{ "mythwright": "sim", "state": { "playing": …, "step": …, "speed": …, "n": … } }`
  sent to `window.parent` with `"*"`, and again whenever it changes by
  itself, at most a few times a second. It begins paused, at its start.
- It reads well in dark and in light, and fits a phone's width as well as a
  wide window.
