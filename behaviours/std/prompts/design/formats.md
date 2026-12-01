## The files

- A screen, `design/screens/<name>.json`: `name` (its file's: small
  letters, digits and `-`), `title`, `notes`, `device` (`phone` 390×844,
  `tablet` 834×1194, `desktop` 1440×900, or `{ "width": …, "height": … }`)
  and `root`, a tree of nodes.
- A component, `design/components/<name>.json`: `name`, `title`, `notes`,
  `props` (each `name`, `type` of `text`, `flag`, `choice` with `of`, or
  `number`, a `default` and what it `says`), `variants` (each `name` and
  the `props` it sets) and `root`.
- The canvas, `design/canvas.json`: `{ "pages": [{ "id", "name",
  "frames": [{ "screen", "x", "y" }], "flows": [{ "name", "start" }] }] }`;
  a frame says where a screen is (or a main component, `{ "component",
  "x", "y" }`), each once a page.

## A node

`id` (once in its tree), `kind` and what it says beside:

- `frame` (a box that lays out what is in it; `tag` says the element:
  `div`, `section`, `nav`, `button`, `a`, `ul`, `label`, `input`,
  `textarea` …), `text` (`props.text`, `tag`), `image` (`props.src`,
  `props.alt`), `instance` (`props.component`, `props.variant`,
  `props.props`, `props.overrides` by the path of a node inside:
  `{ "title": { "text": "Pro plan" }, "open/label": { "text": "Buy" } }`)
  or `slot` (`props.name`; in a component).
- `style`: CSS properties, each a token (`"{color.surface}"`), a literal
  (`16`, `"1px solid {color.border}"`) or a word (`"display": "flex"`);
  `typography` names one typography token. No `;`, `{`, `}`, `<`, `>`
  or `\` in a literal.
- `children`, the nodes inside; on a child of an instance, `slot` names
  the slot it goes in.
- `name`, what the layers call it.
- `interactions`: each `on` (`tap`, `hover`, `press`, `after` with
  `delay`, `key` with `key`) and `do`: `navigate` to the screen `to`,
  `overlay` (`to`, `position` `centre` or `anchored`, `backdrop`),
  `close`, `back`, `scroll` to the node `to`, `swap` to the `variant`,
  `link` to the `url`; with a `transition` (`type` `instant`,
  `dissolve`, `move-in`, `move-out`, `push`, `slide-in`, `slide-out`,
  `smart`; `direction`, `duration`, `easing`). A screen gone to must be
  one there is, or one you answer with.
