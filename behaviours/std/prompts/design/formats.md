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
- A border: on every side, `border` (`"1px solid {color.border}"`: a
  width, a style and a colour, a style always) or `border-width`,
  `border-style`, `border-color`; on one side, `border-top`,
  `border-right`, `border-bottom` or `border-left` the same way, or
  that side's own `border-bottom-width`, `-style` and `-color` (a
  separator, a list's rows, a tab). A side's is drawn over every
  side's. `border-radius`, or a corner's own: `border-top-left-radius`,
  `border-top-right-radius`, `border-bottom-right-radius`,
  `border-bottom-left-radius`.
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

## A website

Where the project is a site, its screens are its pages:

- `design/site.json`: `{ "title", "lang", "url", "pages": [{ "route",
  "screen", "title", "description", "image", "data" }], "nav": [{ "label",
  "to" }], "notFound" }`. A route is `/`, `/pricing`, or one param,
  `/blog/:slug`, whose page says `data`: `{ "table", "by": "slug" }`.
- A node's `at`: its style at a breakpoint, laid over its own there and
  narrower (`"at": { "tablet": { "padding": 8 }, "phone": { "display":
  "none" } }`); the breakpoints are the tokens under `breakpoint`, and
  the style itself is the widest's.
- A node's `repeat`: `{ "table", "filter", "sort", "limit" }`, drawn once
  for each record; text, `src`, `alt` and `href` say a field as
  `{{title}}`.
- Forms: `form` (`props.name`, `props.table`, `props.url`) holding
  `input` (`name`, `label`, `type`, `required`, `minLength`, `maxLength`,
  `pattern`), `select` (`name`, `label`, `options`), `checkbox` (`name`,
  `label`) and `submit` (`text`).
- A link's `href` and `navigate`'s `route` name a page by its route.
- Headings go down one level at a time from one `h1`, and a picture says
  what it shows in `alt`.
