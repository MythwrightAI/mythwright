# Design: libraries, and what the canvas will stand on

This file says how a project's design is kept and drawn: the files of its
design library, the tree of nodes a component (and later a screen) is,
how tokens and trees are checked, the one renderer, the Design page, and
what the pieces after the library (D2 to D8) build on. Read it before you
change anything under `design/` of a project, the `design` crate, or the
client's `design*.ts` files.

## Three decisions

- **What is designed is a web page, not a drawing.** A component is drawn
  by the browser from HTML and CSS, so what is designed is what ships.
- **One structured file per thing.** A component is a tree of nodes in a
  JSON file of its own; its style names tokens wherever it can. HTML and
  CSS are made from the tree and never read back from them. A person on
  the Design page and an agent at the file change the same file.
- **Nothing new to fetch.** Everything is drawn by the browser's own
  layout, in frames of the page; no library is added for it.

## The files

All are files of the project, in its git like the rest, read and written
through the routes every file is (`/api/projects/<id>/file`, `mw file`).

- `design/tokens.json`: the tokens, in the W3C design-tokens form. Groups
  hold groups and tokens; a token is a mapping with `$value`, its `$type`
  (its own, or a group's, the top's included), a `$description`, and its
  value in other modes than the first under `$extensions.modes`
  (`{ "dark": "#818cf8" }`). The first mode is light. A value may be a
  reference to another token, `{color.accent}`, of the same type. The
  types are `color`, `dimension` (space, radii, sizes, breakpoints),
  `fontFamily`, `fontWeight`, `number`, `duration` (`300ms`, `0.3s`),
  `cubicBezier` (an easing, `[x1, y1, x2, y2]`, each `x` from 0 to 1),
  `shadow` (a mapping of
  `color`, `offsetX`, `offsetY`, `blur`, `spread`, `inset`, or a list of
  them) and `typography` (`fontFamily`, `fontSize`, `fontWeight`,
  `lineHeight`, `letterSpacing`). A name is letters, digits, `-` and `_`,
  so that it is a name in CSS as it is.
- `design/components/<name>.json`: a component. `name` (its file's, small
  letters, digits and `-`), `title`, `notes`, `props` (each a `name`, a
  `type` of `text`, `flag`, `choice` (with `of`) or `number`, a `default`
  and what it `says`), `variants` (each a `name` and the `props` it sets:
  what the library page draws) and `root`, the tree it is drawn from.
- `design/screens/<name>.json`: a screen. `name` (its file's), `title`,
  `notes`, `device` (`phone` 390×844, `tablet` 834×1194, `desktop`
  1440×900, or `{ "width": …, "height": … }`, whole pixels from 120 to
  4000) and `root`, a tree with no props: a screen is no component.
- `design/canvas.json`: `{ "pages": [{ "id", "name", "frames": [{
  "screen", "x", "y" }] }] }`, where each screen is laid out: a page is a
  board, a frame a screen at a place on it (a screen once a page), or a
  main component (`{ "component": "card", "x", "y" }`, once a page), where
  it is edited and every instance of it follows. What a frame looks like
  is its screen's or its component's; the canvas says only where it is.
  A page may also say its `flows` (*Prototypes*, below).
- `design/site.json`: the site made of the screens (*Websites*, below).
- `design/blocks.json`: what a page's `/` menu offers (*Layout blocks*, below).
- `site/`: the site published (written, never edited).

## The tree of nodes

A node is `id` (unique in its tree), `kind`, and what it says beside:

- `kind`: `frame` (a box that lays out what is in it; `tag` says which
  element: `div` unless said, or `section`, `nav`, `button`, `a`, `ul`,
  `label`, `input`, `textarea` and the rest of `design::tree::Kind::tags`),
  `text` (`text`, `tag`), `image` (`src`, `alt`), `instance` (`component`,
  the `props` it gives it, the `variant` it picks and its `overrides`:
  *Components and instances* below) or `slot` (`name`: where what an
  instance is given goes; what it holds is drawn where it is given
  nothing); or a form's: `form`, `input`, `select`, `checkbox`, `submit`
  (*Websites*, below).
- `props`: what the kind takes (`design::tree::Kind::props`).
- `style`: CSS properties from one list (`design::tree::PROPERTIES`,
  the classic client's `src/designtree.ts` `PROPERTIES`), each with what it takes: tokens of
  a type or literals (`background` a colour, `padding` dimensions, and
  `"{space.2} {space.4}"`, literal parts and references together), one of
  some words (`display`, `align-items`), literal CSS with no token
  (`grid-template-columns`), or `typography`, one typography token that
  sets the font's five properties. A number is pixels where the property
  is a measure. A literal never holds `;`, `{`, `}`, `<`, `>` or `\`, so
  that what is drawn stays one value of one declaration.
- A border (card 812) is said as CSS says it: the whole box's
  `border-width`, `border-style` and `border-color`; each side's own
  longhands (`border-bottom-width`, `border-bottom-style`,
  `border-bottom-color`, and the same of `top`, `right`, `left`); and
  CSS's shorthand, `border` or a side's `border-bottom`, a width, a style
  and a colour in one value (`"1px solid {color.border}"`). Each corner's
  radius is its own too (`border-top-left-radius` and the three others).
  Both forms, because each is best at something: the shorthand is what a
  person or an agent writes for a separator and reads at a glance (it is
  what the designer wrote in the storefront test, refused then); the
  longhands are one value each, so each is checked as its type and edited
  as one field, which is what the inspector writes. A shorthand
  (`design::border`, `designborder.ts`) is read as parts split at spaces
  outside brackets, each a width (a dimension, `thin`, `medium`,
  `thick`, or a `dimension` token), a style (`none`, `solid`, `dashed`,
  `dotted`, `double`) or a colour (a colour, a name of one, or a `color`
  token), each at most once and in any order, and a style always, since
  a border with none is not drawn: `1px {color.accent}` is refused in
  that sentence, `1px 2px solid` as saying its width twice. A token of
  another type, or one that is none, is refused as anywhere else.
  Nothing in the form says a version: a program from before reads a
  file that says a side's border as it reads any style property it does
  not know, refusing a write of it through the file route and drawing
  the frame on its canvas as the sentence (`` `line` sets
  `border-bottom`, which is no style property here. ``); what it
  publishes of such a file draws the side's declarations, but in plain
  name order, where `border-color` would come after `border-bottom`.
- `when`: a list of `{ "if": { <prop>: <value> }, "style": { … } }`,
  laid over the style in order where the component's props match: how a
  button's tone, size and disabled state are said.
- `if`: the props the node is drawn under; `binds`: which of its own props
  are the component's (`{ "text": "label" }`).
- `name`: what a list of layers calls it (D2's layers panel).
- `slot`: on a child of an instance only, the name of the slot of the
  instance's component it goes in; one that says none goes in the first.
- `interactions`: what it does as the design is played (*Prototypes*,
  below).
- `at`: what is laid over its style at each breakpoint, by the
  breakpoint's name (`{ "tablet": { "padding": 8 } }`, *Websites*).
- `repeat`: the table it is drawn once for each record of (*Websites*).

## Checking

The rules are written twice, in Rust (`crates/design`: `values`, `tokens`,
`tree`, `component`) and in TypeScript (the classic client's `src/designvalues.ts`,
`designtokens.ts`, `designtree.ts`), and held to one table of cases,
sentence for sentence (`crates/design/tests/cases/designcases.json`, read by both suites).
Each refusal is one sentence naming the token or node and why: a reference
that names no token or a group, a cycle (`` `c.a` comes back to itself:
`c.a` → `c.b` → `c.a`. ``), a value that does not fit its type, two
tokens that would be one name in CSS, a style property or a value a node
cannot have, a prop or variant that names nothing. Things are looked at in
the order of their names' letters, so the first refusal is the same each
time and on both sides.

The daemon checks a design file as it is written through the file routes
(`api` `routes/files.rs`, `written`): a component with the project's tokens
where they read; the tokens alone, and then against every component
(`design::leaves`, `leaves` in `designtree.ts`): tokens that would leave a
component wrong that was right with those there (a token it names taken
away, or made another type) are refused, naming the component and the
token: `These tokens would leave the component `chip` wrong: ... Change
`chip` first, or keep the token.` A component that was wrong already does
not hold the tokens up. What does not check is refused (400) and the file
is left as it was; the Design page says the same before Save.

Refusing, and not warning, keeps the rule that a file that is written
checks: a rename is then the new token added, the components moved to it,
and the old one taken away, each a write that checks. Renaming a token
across the components in one step is for the editor (D3) to offer as that
sequence, not a reason to let a library be left naming what is gone. A file written straight to the disk (an
agent in its place, an editor) is not refused; the Design page says what
is wrong with it instead.

A screen is checked as a component is (`design::screen`, `designscreen.ts`),
against the tokens; the canvas (`design::canvas`) is checked against the
screens the project has, as it is written: a page placing a screen there
is none of is refused. A screen taken away later leaves its frame drawn as
a sentence saying so.

## The renderer

the classic client's `src/designrender.ts`, small and pure, text in and text out:

- `tokensCss(tokens, place)`: every token a custom property
  (`--color-accent`), a reference the variable it names (so a token that
  stands for another follows it in every mode), a typography token a
  variable for each of its five properties; dark the same variables again
  under `:root[data-theme="dark"]` and under the system's dark where a
  page says no theme. `place` puts them under any selector with any prefix
  (the Tokens panel's samples use `--dt-`).
- `drawTree`, `drawComponent`: a tree and props to HTML and the rules of
  each node's own class (`nN`); each element says `data-node` (and an
  instance's root `data-instance`), which is how a page or a check finds
  it. Text is escaped; nothing drawn runs.
- `screenPage(root, library, theme)`: a screen as its page, as tall as its
  device; a node picked from the layers is outlined (`[data-picked]`), and
  `nodeElement(doc, id)` finds a screen's node in it (an instance by
  `data-instance`, anything else by `data-node` outside every instance).
- `page(tokens, drawn, theme)`: a whole document, with a reset;
  `variantsPage`: every variant of a component under its name
  (`data-variant`).

The daemon draws too, for a site published or served live
(`design::render`): the same marks and rules, held to this renderer by the
cases of `designsitecases.json` (`drawn`, and the tokens' CSS). A node's
declarations are written in the order of the properties' names on both
sides, but that a side's or a corner's border comes after the whole box's
(`design::border::order`, `drawnOrder`: `border`, `border-color`,
`border-radius`, `border-width`, then `border-bottom`,
`border-bottom-color` …), so that a shorthand comes before what it is
short for and `border-color` never undoes `border-bottom`.

## The library, and the page

`mw design init <project>` (or `--with design` as a project is made, or
`mw apply std/design-library --project <project>`) writes the library that
ships (`crates/design/starter/`: tokens with light and dark (among them a
text size scale under `text` and colour schemes under `scheme`, which a
page's blocks are styled with, *Layout blocks*, and three font families,
sans, serif and mono, which a page's own look chooses among with its scheme
and text size, `page_typeface`), a button with
primary, secondary and destructive tones and three sizes, an input, a card
with a slot holding a button, a nav bar, the template a topic is drawn in
on the site, `article-page`), each file only where it is not
there: the action `design.init` (`design::actions`), decided by the
blueprint `std/design-library`. The agents' is `std/design` (*Agents*, below).

The Design page (the classic client's `src/views/design.tsx`, a project's line `design` in
the side panel where it has `design/tokens.json`; address `/<project>/design`)
has one bar across its top (`views/designbar.tsx`, card 811; Figma's top
bar is the model): what the page is called at its left, the switch between
**Canvas**, **Library** and **Site** in its middle (a row of tabs to the
keys, `role=tablist`, the arrows moving along it and choosing; drawn as
pills in one rounded holder, the chosen one filled grey), and the page's
own buttons (its address, its pin, its menu) at its right. The switch is
in the bar's middle while both its sides have the room; where one side
needs more than its half it takes it and the switch gives way, so nothing
is ever drawn over anything (`minmax(max-content, 1fr)`). The page is a
CSS container: at its width (not the window's), under 1,100 pixels the
canvas's tools used less go into the bar's "…", and under 600 the bar is
three lines (what it is called and its buttons; the switch; the tools).

**The Library** is the project's components and its tokens:

- the components as a grid of small pictures (`views/designcomponentgrid.tsx`),
  each a component drawn with its props' defaults in the client's look and
  its name under it; one pressed opens it in place of the grid, with its
  notes, its props and every variant drawn in light and in dark by
  `variantsPage`, and a way back to them all. Every frame has
  `sandbox="allow-same-origin"` and no scripts (the page measures them;
  nothing in them runs).
- the tokens (`views/designtokens.tsx`), **read first and changed on
  demand**, as Figma's variables are: each group the file has at its top
  (`color`, `space`, `font`, `type`, …, `groupsOf` in `designedits.ts`)
  a section with a small heading (Colours, Spacing, Fonts, Type styles,
  …), each token one line of its name within its group (`accent`; its
  whole name in its tip and in what Copy reference copies), its value in
  light and its value in dark, the modes headed once. A value is drawn as
  what it is, not as a field: a swatch and its hex, a bar or a corner and
  its length, a family in itself, a type style's sample in itself with its
  few words (`typeSummary`: "Sans · 16 / 1.5 · Regular"), a shadow, a
  curve; a reference is a chip naming the token it points at; dark is said
  only where it differs from light (a faint dash otherwise). Sections are
  chosen over Figma's list of collections at the left: they read as one
  page at a desk's width and a phone's alike, with nothing hidden behind a
  choice, and the Library has few enough groups for that.
- A value pressed (each is a button: Tab reaches it, Enter opens it)
  opens its editor over the page (`views/designtokenedit.tsx` in
  `views/popover.tsx`): the value a token's, chosen by name, or one of
  its own in the form its type takes (a colour by the browser's picker
  beside its hex, its alpha kept; a length or a duration as a number and
  its unit; a weight from its names; a family as names with commas; a
  Bézier as four numbers); a type style or a shadow field by field, each
  again a token or a value (an optional one may be None); in dark, Same
  as light, which writes nothing for dark. Each change is drawn at once
  everywhere and checked as the daemon checks it (`designtokens.ts`, and
  `leaves` for what it would leave wrong in a component); what does not
  check is said in its sentence in the editor and nothing is drawn with
  it. **Enter** (or Save) writes the file, which the daemon checks again;
  its refusal is said there too, and the editor stays. **Escape** (or
  Cancel, or a press outside) puts back what is written.
- A group ends in a quiet **+ Add**: a name in place (`new`, or within
  the group the last token is in, `weight.new`), the token made as its
  group's last one is to be changed. Each line's ⋯ offers **Rename** (in
  place; every token that referred to it refers to it by its new name,
  `renamed`), **Copy reference** and **Remove**. A rename or a removal a
  component would be left wrong by is refused, its sentence by the name or
  in a toast; a removal is put back by the toast's Undo (a token is part of
  a file, not a thing the Trash keeps: the file's versions keep it too).
  Every one of these is the whole file written, through the same checked
  route.

Every page with the library open reads it again as it hears it changed
(`project.file.changed`, the store's `fileVersions`), whoever changed it.
Nothing of the Library is in the accent: what is chosen is grey.

## The canvas

The Canvas is shown first where the project has a canvas
(`views/designcanvas.tsx`, `views/designlayers.tsx`, `canvasview.ts`,
`canvascommands.ts`). It is the whole of the page under the bar, edge to
edge, the layers at its left and the inspector at its right flush with its
edges (card 811); at a phone's width the board, the layers and the
inspector are one under another. Its tools are quiet drawings in the bar
with no box, each saying its name and its keys when pointed at: at the
left, add a frame (one menu: Phone, Tablet, Desktop, At every breakpoint,
Page), Prototype, the minimap, and the theme drawn; at the right, Comment,
Comments, Versions, the designer's pill and Ask designer (which, with
nodes selected, asks whether for something new or a change to them), Play,
and the zoom (− and +, the percentage a menu of Fit, Selection and 100%).
What is chosen on the board is the editor's blue (`--pick`), a main
component the component purple, and nothing is in the accent.

- The pages are chosen at the top of the layers (`views/designpages.tsx`):
  a button saying the page shown, opening the list of them with New page
  at its end, each renamed in place or removed (put back by the toast's
  Undo; its screens are kept). The board shows the page's frames, each its screen
  drawn by `screenPage` in a frame of its own (`sandbox="allow-same-origin"`,
  no scripts, no pointer: the board takes every press), at its device's
  size, under a label of its title and size that stays one size whatever
  the zoom.
- The view is `{ x, y, zoom }` (`canvasview.ts`, with its cases): a board
  point `p` is drawn at `p * zoom + (x, y)`. Zooming keeps the point under
  the pointer where it is (`zoomAt`); `fit` shows a rectangle in the
  middle; the minimap is the frames and what is seen, smaller (`mapped`,
  `onMap`), and a press on it centres the view there (`centredOn`).
- While the board moves nothing is drawn again: the view is a ref, painted
  onto the board's one transform, the minimap and the zoom's words. Twenty
  frames dragged across keep to the screen's pace (`designcanvas.mjs`
  measures each frame; the middle one at most 25 ms, the slowest 150 ms).
- Pan: Space and a drag, the middle button, a drag on the empty board, the
  wheel, two fingers. Zoom: Ctrl (or ⌘) and the wheel, a pinch (which the
  browser sends as Ctrl and the wheel), `+`/`-`, Shift+1 to fit, Shift+2 to
  the selection, Shift+0 to 100%.
- A frame is selected by pressing it and moved by dragging it, or by the
  arrows (Shift: ten); where it is left is saved (`design/canvas.json`).
  The layers list the pages, the page's frames and each frame's tree by
  its nodes' names; a node chosen there is outlined in its frame.
- Alt+1, Alt+2, Alt+3 add a phone, tablet or desktop screen
  (`design/screens/<preset>-<n>.json`, a page with a heading naming only
  tokens the project has) after the last frame; Alt+N adds a page.
- **Every action is a command** (`canvascommands.ts`, `CANVAS_COMMANDS`):
  `canvas.zoom-in`, `canvas.zoom-out`, `canvas.zoom-fit`, `canvas.zoom-selection`,
  `canvas.zoom-actual`, `canvas.left`/`right`/`up`/`down` and their `-far`
  (Shift: ten), `canvas.next-frame`/`previous-frame` (Alt+arrows),
  `canvas.deselect`, `canvas.remove`, `canvas.next-page`/`previous-page`
  (PageDown, PageUp), `canvas.add-phone`/`add-tablet`/`add-desktop`,
  `canvas.add-page`, `canvas.toggle-minimap`, `canvas.toggle-theme`,
  `canvas.focus-layers`, each with its title and keys as the keymap writes
  them. That list is the one source of their keys: the factory's command
  registry (card 663) takes it up whole in the `canvas` context
  (`commandspecs.ts`), so a key pressed on the board is heard by the keymap
  (`keyed.ts`), which runs the command on the canvas the keyboard is in
  (`actOn`, done by name by the canvas's `act`); each is in the palette
  (Ctrl+Shift+P) and in System › Hotkeys to be bound again, and the buttons
  say the keys bound now. Space held to pan is the board's own. A letter by
  itself does nothing, but C (Comment, *Designing together*).

## The visual editor

What is selected on a frame and what is done to it (`views/designedit.tsx`,
`views/designinspector.tsx` with its fields in `views/designfields.tsx`,
`designedit.ts`, `snapping.ts`):

- **Selecting.** A press on what a frame shows selects the node under the
  pointer at the level of what is selected: the root's children first,
  then the siblings of what is selected. A double press, or Enter, goes
  one deeper; Shift+Enter to the parent; Alt+↓ and Alt+↑ to the siblings;
  Shift and a press adds to the selection. What a press would select is
  outlined as the pointer passes, with its name. The node under the
  pointer is found in the frame's own document (it is same-origin):
  `elementFromPoint` at the board point less the frame's place, then the
  outermost `data-instance` (what an instance drew is the instance), else
  `data-node`. A frame is selected and dragged by its name above it.
- **Moving.** A node is dragged among its siblings where its parent lays
  them out (a flex row across, anything else down: `placeAmong`), a line
  where it will go; to a place of its own (`left`, `top`) where it is
  placed absolutely, brought onto its siblings' and parent's edges and
  middles. The arrows move it one place among its siblings, or one pixel
  (Shift: ten) where it is placed absolutely.
- **Resizing.** Eight handles; the side dragged is brought onto what is
  near (`snapped`, six pixels of the screen), with a guide where the edges
  meet and the room to the nearest neighbour on each side said in pixels
  (`gaps`). In flow, a side dragged onto the parent's inner edge is Fill
  (`100%`), onto what its content needs Hug, and anywhere else pixels; a
  node placed freely is resized by pixels alone (`designauto.ts`).
- **Auto layout first** (card 910, C10). Flow is the default, and placing
  at a point is asked for by name: Place freely writes `position:
  absolute` and its edges where it is drawn, against what it is placed
  against already, so nothing drawn moves; Place in flow takes them away.
  Wrap in auto layout (Shift+A) puts the selected siblings in a new frame
  at the first one's place, a row that wraps where they sit across and a
  column where they sit down, its gap what was between them; Remove auto
  layout (Ctrl+Alt+Shift+A, since Alt+Shift+A asks the designer) puts a
  frame's children in its place; Stack here makes a row a column at a narrower breakpoint
  alone. Each is a command of the canvas, in the palette and System ›
  Hotkeys (`designautoact.ts`). In a breakpoint's frame, a drag or a resize
  writes into `at.<breakpoint>` as the inspector does, and taking a value
  away writes one where a wider style says it: Hug `auto`, Place in flow
  `position: static` (`styleAt` lays every wider style over the
  narrower's); a move among siblings reorders at every width, which the
  canvas says. A new image fills its parent (`width: 100%`,
  `aspect-ratio: 4 / 3`). The inspector notes, never refuses, a node
  placed freely and a width in pixels wider than the narrowest
  breakpoint. Every screen that exists is drawn as it was: only new
  nodes and new drags take the new defaults.
- **Text** is written in place: Enter, F2 or a double press on a selected
  text puts a field over it in its own type; Enter keeps, Escape leaves.
- **The inspector** (right) is built from `PROPERTIES`: size (Hug, Fill,
  Fixed), layout, spacing, position, type (a typography token), fill,
  border, effects; an instance's props as its component says them. A field
  offers the tokens of its type (a `datalist` of `{path}`), and a value is
  checked by `styleWrong` before anything is written: refused, the field
  says the daemon's sentence. A colour of its own is let through with a
  word that a token would keep it the same everywhere. Every field is one
  height and one look, its label a plain word in a column of one width
  (Width, Radius, Style and Colour under Border; Shadow and Opacity under
  Effects; the CSS property's name only in `data-property`), its whole
  name what is read out and what its Reset says (Border width, Text
  colour, Fill); two side by side where Figma has them (Gap and Columns,
  Padding and Margin, X and Y, Size and Weight, Width and Radius); a
  colour's swatch inside its field; an opacity shown and typed as a
  percentage and written as the number from 0 to 1 it is (card 811).
  Design and Prototype are pills in a holder, as the page's switch is.
- **Border** (`views/designborderpart.tsx`) edits every side or one, as
  Figma's per-side stroke: beside its title a row of five small marks,
  All, Top, Right, Bottom and Left (a radio group: a press or the arrows
  choose; each a square with its side drawn strong; a dot under each that
  says something of its own). All edits `border-width`, `border-style`
  and `border-color`; a side its own longhands, its fields read out whole
  (Bottom border width), each showing what every side is where the side
  says nothing itself (a placeholder, `solid (all sides)`). Width sits
  beside Radius, which is the whole box's, and after them Figma's
  independent corners: a small toggle that, pressed, shows the four
  corners' radii two by two in the rows every field has
  (`border-top-left-radius` and the rest, a corner's mark where a label's
  word is, each read out whole, Top left corner radius), each showing the
  Radius as its placeholder where it says nothing itself. It is pressed
  already where a corner says something of its own; pressed again, every
  corner's own radius is taken away in one edit, and a Radius typed in is
  every corner's (the corners' own taken away with it; Mixed where they
  say something and the Radius nothing). A side said in its shorthand is
  shown in its three fields, and the first edit of one says the side as
  its three longhands (`sideWrites`), so the file then says each.
- **Insert** puts a frame, a text, an image or any component of the
  library (as an instance) into what is selected where it holds others,
  else after it: a grid of small tiles, a mark and the name under it,
  wrapping within the panel.
- **Every edit is the screen's file changed** (`designedit.ts`: `withStyle`,
  `withProp`, `moved`, `inserted`, `removed`, each with its cases), checked
  as the daemon checks it (`checkedScreen`), drawn at once and saved at
  once through the file route, one save of a screen after another. While
  a save is under way the screen is drawn as it was changed here; once
  every save is in, as the daemon says it is, so that what an agent writes
  meanwhile is drawn and what is selected (by id) stays selected.
- **Undo and redo** (Ctrl+Z, Ctrl+Shift+Z or Ctrl+Y) take back or make
  again one's own edit of a screen, over whatever others did to it since
  (`Undoing`, kept per screen on the page, the last 200: *Designing
  together*); with nobody else's edit since, the file's text is exactly as
  it was before or after. Copy, cut, paste and duplicate
  (Ctrl+C, X, V, D) put in what was copied with fresh ids.
- While something is dragged nothing is drawn again: the element in its
  frame and the marks move, and the edit is made once, as it is let go.
- **Taking a frame away** (Delete, with no node selected) asks whether its
  screen goes too: its frame off every page, then its file into the Trash.

Every action is a command of the same list as the canvas's
(`CANVAS_COMMANDS`, the `design.*` ones): `design.undo`, `design.redo`,
`design.copy`, `design.cut`, `design.paste`, `design.duplicate`,
`design.select-child`, `design.select-parent`, `design.next-sibling`,
`design.previous-sibling`, `design.edit-text`, `design.insert-frame` (Alt+F),
`design.insert-text` (Alt+T), `design.insert-image` (Alt+I),
`design.focus-insert` (Alt+C), `design.focus-inspector` (Alt+E); and the
canvas's own arrows and Delete act on the selected nodes first. The
canvas's light and dark moved to Alt+D.

The Tokens panel edits a shadow and a typography as their fields, each
offering the tokens of its type, where they were one line of JSON.

## Components and instances

An instance of a component can be anywhere a tree is: in a screen, and
inside another component (nesting), as Figma has them. What it is and
draws is `design::instance` and the classic client's `src/designinstance.ts`, held to the
same cases (`designcases.json`: `resolve`, `loops`, and the trees and the
canvas with overrides, slots and component frames).

**What an instance says** (an agent writes this; a person changes it on
the canvas):

```json
{
  "id": "hero-plan",
  "kind": "instance",
  "name": "Hero plan",
  "props": {
    "component": "card",
    "variant": "Flat",
    "props": { "title": "Pro" },
    "overrides": {
      "title": { "text": "Pro plan", "style": { "color": "{color.danger}" } },
      "open": { "variant": "Large" },
      "open/label": { "text": "Buy now" }
    }
  },
  "style": { "width": "100%" },
  "children": [
    { "id": "hero-picture", "kind": "image", "slot": "media", "props": { "src": "/img/pro.png", "alt": "Pro" } }
  ]
}
```

- `component`: the component it is of, by name.
- `variant`: one of the component's named `variants`; its props are laid
  over the component's defaults, and the instance's `props` over those.
  A component's `choice` and `flag` props are its variant properties
  (`tone=primary|ghost`, `size=small|large`): the inspector offers each,
  and the named variants, per instance.
- `overrides`: what is changed of nodes inside it, each by the **path** of
  its node: its id in the component, and below an instance inside the
  component that instance's id and the id inside it, joined by `/`
  (`open/label`). An override says any of `text`, `src`, `alt`, `href`
  (set where the node's kind takes them, over what its `binds` give),
  `style` (laid over the node's, checked as a node's style is, refused in
  the sentence of `` `hero-plan/title` `` as its node), and, for an
  instance inside, `props` and `variant`. An override is never a copy of
  the tree, so a change of the main component reaches every instance and
  each keeps its own. One whose path names no node of the component now is
  kept, never dropped, and is said to be unused (`Resolved::unused`; the
  inspector marks it, with its Reset).
- The instance's own `style` is laid over the component's top node: where
  it is placed and how large.
- `children`: what is put in the component's slots. Each child names its
  slot with `slot`; one that names none goes in the first slot. A child
  whose slot the component has not is not drawn and is said so
  (`unplaced`). `slot` on a node that is no child of an instance is
  refused.

**What it comes to** (`resolve`): the component's tree with the props
worked out (`if`, `when`, `binds`), each override laid over its node, each
slot holding what it was given (or what it holds where given nothing) as a
frame; the top node takes the instance's id, name and style. An instance
inside the component stays an instance, carrying the overrides said of the
nodes below it. This is what the renderer draws, and what **Detach**
writes in the instance's place (`detached`, with ids made fresh in the
screen), as one edit that undoes.

**A component may not hold itself**, directly or through others: a
component written (by the file routes, by the canvas) that would is
refused naming the loop, components looked at in their names' order:
`` The component `badge` would hold itself: `badge` → `card` → `badge`. An instance cannot be inside the component it is an instance of. ``
The renderer still draws such a loop as a sentence where one comes from a
file written straight to the disk.

**Drawing.** What a screen (or a component on its own) draws of its own
nodes says `data-node`; an instance's top element says `data-instance`
too; every element drawn from inside an instance says the instance it is
in (`data-of`, the screen's instance) and its path (`data-path`), so that a
node inside is found and never taken for the screen's own. What is given
to a slot is drawn as the node it was (`data-node`), inside the slot.

**On the canvas** (`designcomponents.ts`, `views/designinstance.tsx`):

- A main component is a frame of the canvas, marked ◆, drawn as large as
  what it draws (`componentPage`), and edited there as a screen is: what
  is changed is its file, and every instance on every frame follows at once.
- A press on an instance selects it; a double press goes inside, to the
  node under the pointer, selected as `<instance>/<path>` (Enter: its first
  node; Shift+Enter: back to the instance). The inspector shows a node
  inside as it is drawn, says it is inside, and each field the instance
  overrides is marked with its Reset; what is changed there is an override.
  Text inside is written in place as anywhere else.
- An instance's inspector: its component, Variant, each variant property
  and prop (marked where set, each with its Reset), its overrides (an
  unused one marked), Reset all (`design.reset-overrides`, Alt+R: every
  override and prop, its variant and its own style kept), Detach
  (`design.detach`, Ctrl+Alt+B) and Go to main component
  (`design.go-to-main`, Alt+G: its frame, put on the page shown where no
  page has it). A child of an instance has a Slot field.
- **Create a component from the selection** (`design.create-component`, Ctrl+Alt+K): the
  selected nodes (side by side) become a new component's file
  (`design/components/<name>.json`, named from the first node; several are
  held in a frame), with an instance of it in their place keeping where
  they were placed (`position`, margins, flex and grid placing), and its
  frame on the canvas.

A component as an agent writes it, with two named slots:

```json
{
  "name": "panel",
  "title": "Panel",
  "props": [{ "name": "tone", "type": "choice", "of": ["plain", "raised"], "default": "plain" }],
  "variants": [{ "name": "Raised", "props": { "tone": "raised" } }],
  "root": {
    "id": "root", "kind": "frame",
    "style": { "display": "flex", "flex-direction": "column", "gap": "{space.2}" },
    "when": [{ "if": { "tone": "raised" }, "style": { "box-shadow": "{shadow.md}" } }],
    "children": [
      { "id": "top", "kind": "slot", "props": { "name": "top" } },
      { "id": "bottom", "kind": "slot", "props": { "name": "bottom" } }
    ]
  }
}
```

## Prototypes

A design is played as the prototype it is (D5, as Figma's prototyping):
what a node does as it is tapped, hovered, pressed, waited on or keyed,
how one screen gives way to another, and where a flow starts. All of it
is in the files: a node's `interactions` in its screen's or component's
file, a page's `flows` in `design/canvas.json`. The rules are
`design::prototype` and the classic client's `src/designprototype.ts`, held to the same
cases (`designcases.json`: the trees, `prototypes`, and the canvas).

**An interaction** is a mapping on a node's `interactions` list:

- `on`: `tap` (a tap or a click), `hover` (while the pointer is on it),
  `press` (while it is pressed), `after` (with `delay`: milliseconds, a
  duration like `800ms`, or a duration token, after the screen is shown)
  or `key` (with `key`: one letter, figure or sign, or `Escape`, `Enter`,
  `Tab`, `Space`, `Backspace`, `Delete`, the arrows, `Home`, `End`,
  `PageUp`, `PageDown`).
- `do`, and what each takes:
  - `navigate` to the screen `to`, with a `transition`;
  - `overlay`: the screen `to` opened over this one, at its own device's
    size, `position` `centre` (the default) or `anchored` (under the node),
    on a `backdrop` (a colour, a colour token, or `none`) that closes it
    when pressed unless `closeOutside` is `false`, with a `transition`;
  - `close` the overlay on top, `back` (the overlay on top, else the screen
    before, through the transition it came by played backwards), each with
    a `transition`;
  - `scroll` to the node `to` of the same file;
  - `swap` to the `variant` named: on an instance of a screen, its own
    variant; on a node of a component, the variant of the instance it is
    drawn in. With `hover` and `press` the swap lasts while the pointer is
    on it or it is pressed, which is how a hover state is made;
  - `link`: the address `url` (`https://`, `http://`, `mailto:`) opened in
    a tab of its own.
- `transition`: `type` `instant`, `dissolve`, `move-in`, `move-out`,
  `push`, `slide-in`, `slide-out` or `smart` (smart animate: each node of
  the new screen with the id of one on the old is moved and sized from
  where it was, its opacity and colours with it; what only the new one has
  fades in); `direction` (`left`, `right`, `up`, `down`: which way it
  moves) for those that move; `duration` (milliseconds, `300ms`, or a
  `duration` token; 300 where it says none) and `easing` (`linear`,
  `ease`, `ease-in`, `ease-out`, `ease-in-out`, four numbers, or a
  `cubicBezier` token; `ease-out` where it says none). The library that
  ships has `motion.duration.*` and `motion.easing.*`, and `color.scrim`
  for a backdrop.

An interaction on a node **inside an instance** is said as an override of
it (`overrides.<path>.interactions`), and replaces what its component says
there; one on a **component's** node is every instance's (an instance's
own `interactions` replace its component's top node's). `resolve` carries
them, so a detached instance keeps them.

**Checked** as everything else is: its form with the tree, each refusal
naming the node and which interaction (`` `submit`'s interaction 2 says
`url`, which an interaction that does `navigate` does not. ``); and what
it names against the project as the file is written: a screen gone to or
opened that the project has not (`` `submit`'s interaction 1 goes to
`nowhere`, which is no screen of the project. ``), a node scrolled to that
the file has not, a variant its component has not, a swap on a node of a
screen that is no instance. A screen written for the first time may name
itself. Two screens that go to each other are written one, then the other
with its interaction, then the first again with its own.

**Flows** are a page's named starting points: `"flows": [{ "name": "Sign
up", "start": "sign-in", "description": "…" }]`, each `start` a screen
framed on that page, each name the page's once.

An agent's flow, whole: the sign-in screen's button goes to a welcome
screen by smart animate, its link opens a menu over it, and the menu's
button closes it.

```json
{ "id": "submit", "kind": "instance", "props": { "component": "button", "variant": "Primary" },
  "interactions": [
    { "on": "tap", "do": "navigate", "to": "welcome",
      "transition": { "type": "smart", "duration": "{motion.duration.normal}", "easing": "{motion.easing.standard}" } },
    { "on": "hover", "do": "swap", "variant": "Secondary" }
  ] }
{ "id": "forgot", "kind": "text", "props": { "text": "Forgot your password?" },
  "interactions": [{ "on": "tap", "do": "overlay", "to": "menu", "position": "anchored", "backdrop": "{color.scrim}",
                     "transition": { "type": "move-in", "direction": "up" } }] }
```

with `design/screens/menu.json`'s button `{ "on": "tap", "do": "close" }`,
`{ "on": "key", "key": "Escape", "do": "close" }` beside it, and in
`design/canvas.json` the page's `"flows": [{ "name": "Sign in", "start": "sign-in" }]`.

**On the canvas** (`views/designlinks.tsx`, `views/designprotopanel.tsx`):
the inspector has two tabs, Design and Prototype (`canvas.toggle-prototype`,
Alt+P). With Prototype on, each node that goes to or opens a screen of the
page is drawn with an arrow to that frame, and each flow's start is marked
on its frame; an arrow said in the frame's own file ends in a handle that
is dragged onto another frame to go there instead (one a component gives
is dashed, and changed on the component's frame). The tab lists the
selected node's interactions, each its trigger, action, destination,
transition, duration and easing (the tokens of their types offered),
added (`design.add-interaction`, Alt+A), changed and removed there, each
an edit of the file checked as the daemon checks it before it is written;
and the page's flows, named, their start chosen, added from the selected
frame (`canvas.add-flow`, Alt+S), played or removed.

**Play** (`views/designplayer.tsx`; the pure part `designplay.ts`, with its
cases): `canvas.play` (Ctrl+Alt+Enter) or a flow's ▶ plays it over the
canvas, or in a tab of its own (`?play=<flow>` on the Design page's
address, `player.new-tab`). The flow's first screen is drawn at a phone's,
a tablet's or a desktop's size (its own device's first), smaller where the
window is, beside the screens it reaches; each screen and overlay is the
renderer's page in a frame that runs nothing, and a layer over them takes
every press, hover and wheel, finds the node under it in that frame's
document, and does what it says (`boundIn`: each drawn element's key, its
interactions, and the instance a swap of it swaps). Transitions animate the
frames (`layered`); smart animate tweens each matched node (`tweened`).
Every control is a command of the `player` context (`PLAYER_COMMANDS`,
`people::keymap::CONTEXTS`): `player.restart` (Alt+R), `player.back`
(Backspace), `player.close` (Escape), `player.phone`/`tablet`/`desktop`
(Alt+1, 2, 3), `player.next-screen`/`previous-screen` (PageDown, PageUp),
`player.next-flow`/`previous-flow` (Alt+↓, Alt+↑), `player.toggle-theme`
(Alt+D), `player.focus-screens` (Alt+L), `player.new-tab` (Alt+O). A key
an interaction is on is the prototype's before it is the player's.

## Agents

The project's designer makes screens and flows from a request, with the
project's own library, and changes what a person selected as they ask
(D6). It is the JavaScript blueprint `std/design`
(`behaviours/std/design.js`, its cases in its meta), in the words of
`behaviours/std/prompts/design.md` and the parts under `design/`.

**Asking.** A request is `words`, and for a change `selection`: each node
by its file and path, `design/screens/sign-in.json#submit` (inside an
instance, `#cta/label`). It comes from the canvas (*Ask the designer…*,
`design.ask`, Alt+Shift+A; with nodes selected *Change selection with the
designer…*, `design.change-selection`, Alt+Shift+C: both commands of the
canvas list, so in the palette and bound again in System › Hotkeys), from
the command line (`mw design ask <project> <words> [--select …]`) or from
anything that applies the blueprint. The agent asked is the project's in
the role `designer` (`role`, a setting of the blueprint with that default),
or the one named (`agent`). It is shown (`design.brief`, `design::asked`)
each component with its props, variants and slots, the tokens, the screens
by name, title and device, the canvas, the files the request is about
whole, each node selected whole, and the file formats
(`prompts/design/formats.md`).

**Its answer is files**, each in a block of code marked `json` and its path.
They are checked together (`design.check`, `design::library::Library::
check_all`): each laid over the library first, then each in the order it
would be written (tokens, components, screens, the canvas, the site) by
`Library::check`, which is what the file route holds every write to: the
tokens alone and against every component (`leaves`), the tree and the
tokens (`checkedScreen`'s rules), what interactions name, a component that would
hold itself. The tokens, screens, components, the canvas and the site are
taken; a blueprint checking a token change may pass `design/tokens.json`
alone. A refusal is said in its output, not as a failure of the step: the
blueprint sends the sentence back to the agent (`prompts/design/refused.md`)
for another turn, twice at most, and then the card fails with the sentence.

**A card to review, as a held change.** The request is a card of the
project's `designs` table (declared by the blueprint, written only by it,
on a board by `status`: making, review, accepted, rejected, failed). What
checks is held on the card beside what each file was when it was asked
(`files`: each `path`, `before`, `after`), and nothing is written until it
is accepted. A branch was not chosen: what lands has to be merged by node
id (below), which a merge of git's lines does not do, and the project's
board's `review` column is the fleet's, where a card is reviewed by
agents and merged as a branch. The card says how it stands as it is made
(`stage`, `turns`, and while it is asked again the refusal in `why`), who
is making it (`agent`), and the frames it makes (`screens`).

Applied again on the card (`ask`) with a `verdict`, which is what the
card's buttons and `mw design accept|changes|reject` do:

- `accept`: each file merged and landed (`design.land`), as whoever
  accepts. The merge (`design::merged`) is three-way, from `before`, the
  file now (the person's) and the designer's `after`: a tree **by node
  id**, a node only one side changed taken from that side, one both changed
  the person's (said on the card: `You and the designer both changed
  `heading` in design/screens/sign-in.json: your change was kept.`), one a
  side added kept, one a side took away gone unless the other changed it;
  the fields beside the tree one by one; the canvas by its pages, frames
  and flows. What it comes to is checked again together, and a landing
  refused leaves the card in review saying why.
- `changes`: the agent asked again with the person's words and what it
  answered (`prompts/design/changes.md`); `before` stays what it was when
  first asked, so a person's edit since is still theirs as it lands.
- `reject`: nothing is written.

**What is long is passed on, never carried** (version 2, card 813). The
answer of a designer asked for a whole shop is hundreds of kilobytes, and
`next` is asked again after every step. Version 1 read the answer's files
itself and wrote them back for the card on every asking, and an answer of
some 79,000 tokens ran it out of fuel after a ten-minute turn (the
storefront, 2 December 2026). Now every big text goes from the step that
gave it to the action that takes it by name (`{ $output: "turn-1", at:
"reply" }`, `behaviour::passed`): `design.check` reads the answer whole
(`reply`, `design::answered`) and gives the files as the card holds them
(`held`), which the card's `files` is given; `design.land` takes the
card's `files` as they are (`held`); `design.brief` shows the files asked
to be changed again (`earlier`, `again`); the agent's prompt is the
`text.put` step's text. Measured with an answer of 16 screens (550 kB
as the view holds it), version 1's asking after the turn spent 850
million instructions (the files read out of the answer in JavaScript and
written back once a call); version 2's costliest asking spends 356
million, of 30 screens 718 million, all but some 5 million of it reading
a view of 1.9 and 3.9 MB, which the engine gives fuel for beside a
call's own (*Errors, fuel, time and
memory* in behaviours.md). An instance version 1 began is answered by
version 2 under its version, and takes a check that gave a list of files
as version 1 did.

**Taken up again.** Applied with `ask` and `turn` and no verdict (`mw
design recover <card> --turn <turn>`), a card still making (or failed)
is taken up from a turn of its designer's that ended: `agent.answer` reads
what that turn answered, and it is checked and held as if it had just
come. The designer is asked again only for a file refused.

**On the canvas** (`views/designagent.tsx`, `designagent.ts` with its
cases): the cards being made mark their frames (`.canvas-making`: who is
making it and where it stands), and a request for new screens has a frame
of its own after the last until it is answered; the latest cards are listed
in a pill in the canvas's bar beside Ask designer (`views/designasks.tsx`:
"Designing… turn 2" with a spinner while one is made, "1 to review", "Not
made"), which opens a small panel of them: each one's request whole, where
it stands, a refusal it is being asked again over as a plain sentence (red
only once it failed for good), and Open card. Nothing of it lies over the
board or the inspector.
A card of `designs` in the drawer (`DesignReview`, above its fields) draws
each screen or component changed before and after by `screenPage`, the
nodes changed outlined (`changedNodes`, `outlined`: a node new or saying
something else, its children aside), says what the canvas places or moves,
and offers Accept, Ask for changes and Reject while it is in review. An
accepted change is drawn on the canvas as any outside edit is, and what is
selected, by id, stays selected.

## Websites

A project's screens are its website (D7, as Webflow and Framer have it):
breakpoints, pages at routes, forms, pages drawn from its tables, a live
preview and a site published as plain files. The rules are
`design::breakpoints`, `site`, `bound`, `forms`, `render` and `publish`,
and the classic client's `src/designbreakpoints.ts`, `designsite.ts`, `designbound.ts`,
`designforms.ts`, held to `crates/design/tests/cases/designsitecases.json` case for case
(the tree's new keys and kinds are in `designcases.json` with the rest).

**Breakpoints** are the tokens under `breakpoint`, in pixels, each where it
begins (the library that ships: `phone` 390, `tablet` 768, `desktop`
1280). Overrides cascade **from the widest down**, as Webflow and Framer
have it: a node's own `style` is the widest's and every width's; what it
says `at` a narrower breakpoint is laid over that below the next wider
one's width (`@media (max-width: 1279.98px)` for `tablet`), and a
narrower one's over that again. Chosen because a site is drawn first on
the desktop frame, which then edits the style itself, and a phone is where
things are stacked and taken away, said as little as it is; and because a
breakpoint added wider or narrower than the rest changes nothing drawn.
`at` names only breakpoints the tokens have (refused in its sentence
otherwise), each its style checked as the node's is. An instance's own
`at` is laid over its component's top node's; an override has none (it
is for every width).

**On the canvas** a screen is framed again at a breakpoint (`{ "screen":
"home", "breakpoint": "tablet", "x", "y" }`, once a page at each),
as wide as the breakpoint and as tall as its device, known by
`home@tablet` (`breakpointKey`, `fileKeyOf`); `canvas.add-breakpoints`
(Alt+B) frames the selected screen at each breakpoint after it. Every
frame draws the same page; the media queries pick what applies at its
width. Selected in a breakpoint's frame, the inspector says which
(`.inspect-breakpoint`), shows the style as it is there (`styleAt`), writes
what is changed into `at.<breakpoint>` (`withStyleThere`) and marks each
field said there with its Reset; the screen's own frame edits the style.

**The site** is `design/site.json`:

```json
{ "title": "Shop", "lang": "en", "url": "https://shop.example",
  "pages": [
    { "route": "/", "screen": "home", "title": "Shop", "description": "What we sell.", "image": "design/images/cover.png" },
    { "route": "/blog", "screen": "blog", "title": "Blog" },
    { "route": "/blog/:slug", "screen": "post", "title": "{{title}}",
      "data": { "table": "posts", "by": "slug", "filter": { "published": true }, "sort": "-date" } }
  ],
  "nav": [{ "label": "Home", "to": "/" }, { "label": "Blog", "to": "/blog" }],
  "notFound": "missing" }
```

Checked as it is written (`File::Site`, against the screens there are):
routes are `/` or parts of letters, digits, `-`, `_`, `.`, `~` and one
`:param`, each a page's once (`/blog/:a` and `/blog/:b` are one route),
each screen there, a param's page picking its record `by` a field and only
such a page saying `by`, the navigation going to a route with no param or
an `https://` address. An address finds its page with fixed routes first
(`matched`). A link (`href`) to a route is written from where its page is
(`../blog/`); a prototype's `navigate` may name a `route` instead of a
screen `to`, which Play follows through the site, and on the site a tap that
navigates or opens a link is kept (`data-go`).

**Forms**: `form` (`name`, `url` where a published page sends it, `table`
where the factory keeps it, `sent`), holding `input` (`name`, `label`,
`type` of an input's or `textarea`, `placeholder`, `required`, `minLength`,
`maxLength`, `pattern`), `select` (`name`, `label`, `options`,
`placeholder`, `required`), `checkbox` (`name`, `label`, `required`) and
`submit` (`text`). Each field is drawn in its label, with a `[data-says]`
under it. What is wrong with what is sent is one sentence naming the field
by its label (`Fill in Email.`, `Email is no email address: write it like
name@example.com.`, `Code is 3 letters at least.`, `Tick the terms.`), the
same from `design::forms::validate`, `designforms.ts` and the published
page's script (`design::publish::SCRIPT`).

**Tables**: a node's `repeat` (`table`, `filter`, `sort`, `limit`) draws it
once for each record, the rules of the first shared; a page's `data` draws
one record, the one its param names by `by`, else the first. Text, a
picture's `src` and `alt`, a link's `href`, a label and a placeholder say
`{{field}}`. The records are read as whoever reads the page, through
`studio::Records::list`, the API's own check: a table they may not read
draws nothing, and a page picked from it is not there.

**Live preview** (`served::sites`): `POST /api/sites/way` (the Site tab's
Live preview, `design.preview-site`) gives a way in of its own
(`/sites/in/<name>/`, `ways::Kind::Site`), each page drawn as it is asked
for, in a place of its own whose forms may post to it alone
(`policy_sending`); a form posted there (`_forms/<screen>/<form>`) is held to
its fields and kept as a new record of its `table` as the reader, then
back to its page, which says so; refused, a page of its sentences. That
post is the one change the guard lets a page that says it comes from
nowhere make, by its path.

**Publish** (`design::publish`, `served::sites::publish`): the Site tab's
Publish, `design.publish` on the canvas (Ctrl+Alt+P), `mw design publish
<project> [--to <folder>]` and the action `design.publish` a pipeline
calls (`to`: a folder of the project) write each page as
`<route>/index.html` (a param's page once for each record), `404.html`,
`site.css` (the reset, the tokens as variables with dark, the site's
sheet), each picture shown under `assets/`, `sitemap.xml` and `robots.txt`
into `site/`; what was there from before and is gone goes to the Trash.
Links and pictures are written from where each page is, so the folder is
the site wherever it is put. No framework and no script but the one a
page needs (a form, a tap kept). What is not right is said, not refused:
a heading that skips a level, a picture with no `alt` (written `alt=""`),
a form with no `url`, a record whose field is no part of an address.

## A topic as a page of the site

A page of the site may draw a topic of the factory's, or a wiki, in place
of a screen (card 713, the first of "publish a topic as a web page"):

```json
{ "route": "/about", "topic": "@-topics-82", "template": "article-page", "description": "Who we are." }
{ "route": "/guide", "wiki": "@-topics-80", "template": "article-page" }
```

- **Checked** as the rest of the site is (`design::site`, `designsite.ts`,
  the cases of `designsitecases.json`): a page says one of `screen`,
  `topic` and `wiki`; a topic or a wiki by its id (`@-topics-<n>`), or a
  library's page by its documents' ids (`shop-docs`, `shop-docs:guides:install`;
  card 735: a library is a wiki and its documents pages, `served::sitetopics`
  reading its tree from its files as `topics::shelf` does); a
  `template` only on a page of words, naming a component of the library
  that has a slot (refused as the file is written, the components known);
  no `data` and no param on such a route.
- **A wiki's tree is the section's routes and its navigation**
  (`topical::wiki_placed`): its top page at the route, each page under
  another at that page's address and its title's slug (`/guide/setting-up`,
  a second of one title `-2`), read as whoever draws the site may read the
  topics (`served::sitetopics`). `matched` finds an address under a wiki's
  route after every fixed route and every route with a param, so a page of
  the site of its own there is drawn (and the wiki's page there is not
  published, which the publish says).
- **The template** (`topical::page`) is a component with a slot for the
  words: its slot `content` (or its first) holds the topic, `nav` the
  site's navigation (drawn over the page where it has none) and `pages` a
  wiki's tree (put over the words where it has none); its props `site` and
  `title` are given the site's title and the page's. What a slot is given
  is HTML drawn elsewhere, put into the frame given it by its id
  (`render::Context::held`). The theme is the tokens, as every page's is.
  The library that ships has `article-page` (a header with the site's name
  and navigation, a slot `hero` for a page's cover across the page, the
  words at a reader's width with a wiki's pages beside them, a footer), so
  a new project has one to choose. Which template draws a page is, in
  order: the route's own `template`, then the topic's page settings'
  (*A page's settings*, below), then none.
- **One renderer.** The topic is drawn by the client's renderer of a
  topic's blocks (the classic client's `src/prosedrawn.ts`): each kind of block and mark
  drawn into elements a `Maker` makes, Preact's in the client (`Prose` in
  `ui.tsx`, the boxes in `views/boxes.tsx`, a table in
  `views/prosetable.tsx`) and HTML as text on a site, what each place draws
  its own way being the maker's `Own` (a mention, a card, a file's link, a
  picture, a block of code, a page run among the words). The site's entry
  (the classic client's `src/topicsite.ts`: the article as `views/topicarticle.tsx` has it,
  its note, title, summary, post with its boxes apart, series, References
  and the pages under it) is built with what it uses into one script,
  `crates/design/drawn/topic.js`, by the client's build (`npm run build`;
  `topicsite.test.ts` fails while it is not what the build makes), and the
  daemon runs it in its JavaScript engine kept warm (`modules::drawn`,
  `modules::warm`), handed to the site's drawing as a
  `topical::Drawer`. A site is drawn in the daemon (published by a
  pipeline or the command line, with no browser anywhere), so the one
  renderer had to run there too; a second written in Rust and held to the
  first by cases, as the screens are, would have had every kind of block
  twice. What the site draws its own way: a link to a page leads to where
  it is on the site, or is its words; a link to the factory's own address
  is its words; a picture is the topic's attachment written beside the page
  (`assets/_topics/<attachment>/<name>`); a source's marker leads to the
  References; a block of code is its text. A diagram (`mermaid`) is its
  code on the site: drawing one takes the diagram library, which runs only
  in a browser.
- **What plays keeps playing.** A line that is nothing but a link to a page
  of a project (a visual put in its page, a simulation, a page run among
  the words) is a frame of its own on the site as in the factory
  (`sandbox="allow-scripts allow-forms allow-modals"`, never
  `allow-same-origin`), as tall as its link says (`?h=`). The page around
  it holds no script. Its file is written beside the site
  (`_frames/<project>/<path>`) with its whole folder, subfolders included,
  up to 400 files and 64 MB; where its folder is the project's top, the
  design's or where the site is published, only what its HTML names, and
  the notes say so (`served::exported`). The live preview serves it from
  the project as the reader may read it, in a place of its own as every
  page of the way in is.
- **A model on a page** (card 910, C8): ```` ```model ```` with `file:`
  (a glTF, binary glTF, OBJ or STL of the page's project), `alt:` and
  `height:`, read alike by the client and the site (the classic client's `src/modelblock.ts`,
  `modelcases.json`). In the factory it is the model viewer itself; on
  the site a frame of the program's own viewer, `_app/model/` (the
  client's drawing part built again with three left to the page's map
  and no decoder, the classic client's `src/model/site.ts`), reading the model and what a
  glTF names beside it from `assets/_files/<project>/`, where the live
  preview serves them and an export writes them (`served::modelled`;
  what is beside a glTF by `kernel::gltf`, case for case with the
  client's `gltfcases.json`). A model compressed with Draco, or whose
  pictures must be KTX2, needs a worker a frame may not make: the
  factory draws it and says under it that a site will not, and the
  site's frame and the publish notes say why.
- **three in a frame** (card 910). Every page a way in sends that has a
  script is given one import map, laid under the page's own, naming
  `three` and `three/addons/` under that way in's `_app/three/`, which
  serves three as the client's build copied it (the classic client's `threeshipped.mjs`, from
  the client put beside the factory, decision 0050:
  three, its core and its addons, less what needs WebGPU, fetches from a
  CDN or decodes in a worker, and what imports one of those). `_app/` of a
  way in is the program's. An exported site whose frames import three is
  given it once at its top, only what they import, with three's licence
  and notices, each frame's map naming it by a path from where it is; the
  notes say a site with module frames is served over http by a host that
  answers `Access-Control-Allow-Origin: *`. A frame makes no workers
  (`worker-src 'none'`), so a scene's models are glTF not compressed, or
  compressed with meshopt.
- **Not here yet**: drafts, preview links, scheduling, who may see a page
  published, a published mark, hosting. A topic the reader may not read is
  drawn as a page saying there is nothing there, and the publish says why.

## A page's settings

How a topic's page is drawn where a site shows it is its author's to say
(card 714), kept with the topic as four fields of its row
(`kernel::topics::page`, the classic client's `src/pagesettings.ts`, case for case:
`crates/kernel/tests/cases/pagesettingcases.json`), never the reader's Aa:

```text
page_template      article-page                    a component of the library with a slot
page_width         width.wide | full               a dimension token, or the whole width
page_hero          band | title | none             how its cover is shown (band where nothing is said)
page_backgrounds   header=color.accent; root=color.surface-raised
```

Every door that writes a record holds them to their form (`Model::fits`,
`kernel::topics::fits`); what they name is the library's, which the daemon
does not know as the topic is written: the site says what names nothing
(published, in its notes) and draws it as nothing said. They are chosen in
the **Page** tab of the topic's drawer, beside Details
(`views/topicpagetab.tsx`), whose every choice is the topic's project's
library's: the templates are its components with a slot, the widths its
dimension tokens under `width` (the library that ships has `narrow`,
`reading` and `wide`), the colours its colour tokens, and the parts a
template is coloured by are its top node and each frame directly in it
(`partsOf`). A page of no project is offered none, and its settings are
said by the site that shows it.

On the site (`design::laidout`): the template as above; each part's
`background` its token, as overrides of the template's instance (the top
part's as the instance's own style); the width as the `max-width` (and
`margin` auto) of the node that holds the slot the words go in, and
`none` on each node above it that says a `max-width`, so that nothing
round the words holds them in; the cover (`kernel::topics::cover`) as the
page's hero, drawn by the topic's renderer (`topicsite.ts`, `heroOf`): a
picture the site writes beside it (`assets/_topics/…`, or a library's
under `_frames/<project>/…`) or a gallery's gradient or colour
(`topical.css`), in the template's slot `hero` where it has one and over
the words where it has none; with `title` the title is over it and not
said again. A part, a token or a template that names nothing is a note of
the publish, never a refusal.

## Layout blocks

A page is laid out by blocks typed with `/`, as every block is, with no
free placement (card 714). Each is a block of code in a language of its
own, as an article's boxes are, so that a page stays text an agent writes
and a person diffs: a few `key: value` lines at its top, then blocks as
any text has them, a column or a card ending at a line `---`. What holds
blocks of code is fenced by four marks (`codeblocks.ts` reads a fence of
four or more at a line's start first; the editor's Markdown writes one as
long as it needs).

`````text
````columns            two or three columns, each blocks
## Still
Words.
---
```button
text: See prices
to: /pricing           a route of the site, or an https:// or mailto: address
tone: secondary        (primary where it says none)
```
````

```section            a band across the page
background: color.surface-raised
## Who we are
```

```cards              a grid of cards, each blocks, apart by ---
```gallery            a picture a line: ![A pond](attachment:ratt_…)
```component          name: card, then variant: and each prop as key: value
```form               name:, table:, url:, sent:, a field a line
                      (field: Email | email | required; field: Plan | select | Free, Pro),
                      submit: Send
`````

The grammar is the classic client's `src/layouts.ts` (`layoutOf`, `layoutText`, `fenced`;
every block reads and is written back line for line, `layouts.test.ts`);
one that cannot be read is drawn as its code with its sentence under it in
the factory, as its code on the site with the sentence among the publish's
notes. They are drawn by the one renderer of a topic's blocks
(`prosedrawn.ts`, through `layoutdrawn.ts`), so the same in reading, in
the block editor (`drawn.ts`, by `RENDERERS`) and on the site; what a
place draws its own way is its `Own`: a colour token (a variable of the
site's tokens; in the factory `--page-…`, the page's project's tokens put
on `.page-themed` by `PageTokens`, the theme's ground where it has none), a
route (relative from the page on the site; nothing in the factory, where
the button says where it leads), and a component or a form, which is a
tree of nodes (`embedOf`: an instance, or a form of `input`, `select`,
`checkbox` and `submit`) drawn by the design's renderer: the client's in a
frame that runs nothing (`DesignEmbed`), the daemon's on the site into the
element the topic's renderer left for it (`data-embed`), its classes going
on from the page's (`Context::first`). A form on the site is the site's
(*Websites*): sent to its `url` once published, and in the live preview
to `_forms/<topic>/<form>`, held to its fields (`topical::forms_of`, which
draws the topic again to find them) and kept in its `table` as the reader.

**A block's style is tokens** (card 1221, spec 1246 q5 and q10): a
section, columns and cards say `background`, `spacing`, `align`, `width`,
`columns`, `text` and `scheme` at their top, and each again at one of the
library's breakpoints (`at.phone.columns: 1`). Read alike by the client
(`blockstyles.ts`) and the daemon (`kernel::topics::styled`), case for case
(`blockstylecases.json`): first as written, then against the library (a
colour where a colour is wanted, a dimension for `spacing` and `width`, a
typography or a dimension for `text`, a group of colours saying
`background` and `text` for `scheme`, a breakpoint for `at.<width>`). A
block wears what reads as custom properties (`--laid-space`,
`--laid-space-phone`) and lists it in `data-keys`; one sheet written from
the library's breakpoints (`laidSheet`, `styled::sheet`, the shipped
breakpoints where there is no library; in the factory also for the Design
panel's previews) says which holds at the width the page is read at
(`--laid-space-now`), the narrower over the wider as a screen's nodes are,
and resets what a block does not say so that nothing is inherited from
the block it is in; each place's sheet (`layoutblocks.css`, `topical.css`)
reads those with its own default where nothing is said. A key that does
not read is drawn as if it were not there and said: by the Design panel,
`GET /api/pages/{id}/blocks` (held to the page's project's library,
`topics::laid`) and a publish's notes (the daemon hands the site's drawing
the library's token types and widths, `topical::style_library`). A
library made before the scales shipped keeps its own tokens: `design.init`
writes a file only where none is, and a project's library is no part the
factory carries across an upgrade (`shaped`), so its blocks are offered
the text sizes and schemes it has, and the panel offers to add those that
ship.

**What the `/` menu offers is data**: `design/blocks.json` of the page's
project's library, each its `title`, what it `says`, other words for it
(`also`) and the Markdown it puts in (`text`), checked as it is written
(`design::blocks`, `layoutoffered.ts`, `layoutofferedcases.json`); where
the project has none, or the page is of no project, what ships
(`crates/design/shipped/layoutblocks.json`, which `design.init` writes too). So a
project offers its own (a pricing table made of columns and buttons, say)
or another wording with no change of code. What is code: the kinds of
block and how each is read and drawn, the form of a page's settings, and
which parts of a template are offered for colours.

## Designing together

A design is worked on by several people and agents at once (D8), as Figma
has it: who is on the canvas and where, edits merged, one's own undo,
comments pinned to a spot, and a history with named versions. The rules
that are plain values are `design::merged` (`TOGETHER`, `UNDOING`) and
`design::pinned`, and the classic client's `src/designtogether.ts`, held to
`crates/design/tests/cases/designtogethercases.json` case for case; the daemon's side is
`topics::designs`, the routes `/api/projects/<id>/design/…`
(`docs/api/routes.md`), the client's `views/designlive.tsx`,
`designpins.tsx` and `designversions.tsx`.

**Who is here.** The canvas's page goes through the rooms of
`topics::live` (card 648), one room for the design of each project
(`design:<project>`), never a room of its own kind: each page says its
page of the canvas, its pointer in the board's coordinates (and the frame
it is over), what it has selected, the middle of what it sees and its
zoom, and whom it follows (`canvas`), passed on as `design.live.here` to
whoever may read the design and never kept; a page unheard from for a
minute is gone. The pointer and the view are said a few times a second at
most (`POINTER_EVERY_MS`, the last always said), the rest as it changes.
Each other person is a face at the canvas's head (`LiveFaces`, as on a
topic's page, each in their colour by `inksOf`); their pointer is drawn
on the board with their name and their selection outlined in their
colour, both in the board's coordinates so that they follow the pan and
the zoom. An agent making frames (a card of `designs` being made) is a
face too, and its frames are marked as D6 marks them. A face pressed
follows them (`following`): the view goes to the middle and zoom they
look at, until the board is moved here.

**Editing together.** A save of a design file says what the file was when
it was changed here (`base` on `PUT /api/projects/<id>/file`). Where
somebody else saved it meanwhile, the daemon merges the two
(`design::merged::together`): a tree by node id, a node only one changed
taken from that one, a node both changed field by field and its style
property by property, the later save's where both changed one property;
one changed by the later save comes back though the other took it away,
one the later save took away is gone. One save of a design file at a time
is merged and written (`api` `routes/files.rs`). What it came to is said
back (`merged`), and every page draws it as any outside edit, each
keeping what it has selected by id. A page's own echo is only the last
text it wrote once its saves are all in, so that an older text said again
(another's undo, a version restored) is drawn. Only a save by somebody
else ends that (`savedByAnother`): a change the factory found by looking
at the folder (`system`, a scan) is as often the page's own save seen
again as it lands, and taken for another's it could have the page draw
the text from before that save until the save was read back.

**An arrow moves what the file says** (`nudged`): one place among its
siblings, or by its edges where it is placed by them, as it is drawn,
and as its style says where its frame is being drawn again after the
change before. It once asked the frame for the node and did nothing
where the frame was being drawn again, so an arrow pressed soon after
another came to nothing and was never saved (card 677: `designedit.mjs`
failed so seven runs in a hundred and twelve with eight at once on two
processors, and once alone; none in fifty-one after). `designedit.mjs`
presses down, up and down at once, and waits on each save by the
daemon's word that the file changed.

**Undo is one's own.** Each screen's history on a page is its own edits,
each what the file was before and after (`Undoing`). Undo takes the last
back over the file as it is now (`undoneOver`, the daemon's `undone`):
the merge from what it made to what was before, what is there now kept
where anybody changed it since; one that comes to nothing (another put it
back already) is passed over for the one before. Redo is the same the
other way.

**Comments pinned to a spot.** Comment (`design.comment`, C) and a press on
a frame pins a comment there, on the node under the pointer (a node of
the frame's own tree, an instance as itself), kept by the node's path and
where on the node (`x`, `y`), and where on the frame that was (`px`,
`py`). Each is a record of the project's `design-comments` table (made as
the first is pinned, `POST /api/projects/<id>/design/pins`), its first
comment what was said; its thread is the record's comments, drawn by the
comments of the rest of the factory (`comments.tsx`: @ names, replies,
Markdown), with Resolve (`resolved`). The table's rows are written by what
keeps it (`by_hand: false`, `typed::kept`): the same route, the page's own
door (`Records::keeping`), puts a pin, resolves or opens one again (`pin`
with `resolved`) and keeps where one was last seen (`pin` with `px`,
`py`), and every other door is refused. A pin is drawn with how many comments
it has on its node at its offset, held inside the node where it grew
smaller (`placedOn`), so that it follows the node wherever it moves; a
pin whose node is gone (`pinned`: `Gone`) stays where it was last seen
on its frame and says so. The page that moved a pinned node keeps where
the pin is now as its last place. The Comments panel
(`canvas.toggle-comments`, Shift+C) lists every pin, the resolved shown
or not, a press going to one and opening it. All are commands of the
`canvas` context, so in the palette, bound again in System › Hotkeys, and
heard with Vim mode on as any canvas key is.

**History and versions.** The project's files are on the disk and in its
git as they always were; what the factory keeps beside them
(`design::history`, in the factory's journal beside a topic's revisions:
`kernel::topics::STEPS`, its third step) is each change of a design file
saved through it, whole: the file route's writes, a designer's card
accepted (`design.land`, through the blueprint's instance, so that the
history names the card and its agent), `design.init`, and a restore. One
person's saves of one file within a minute of each other, nobody else's
between, are one change. What another program writes into the folder is
not in it: nobody knows who did it. `mw design history <project>` and the
Versions panel (`canvas.toggle-versions`, Ctrl+Alt+H) list it.

A version (`mw design name <project> <name>`, the panel's Name version,
`design.name-version`) keeps every file of the design whole as it is, so
that it stands whatever the history does since (`design.versioned`). It is
opened on the canvas read-only (the Design page draws its files in place
of the project's, nothing offered to change), compared with now (each
screen and component that differs, the version's beside now's, the nodes
changed outlined by D6's `Side` and `changedNodes`), and restored (`mw
design restore <project> <name>`, the bar's Restore): the design as it is
named `Before restoring “…”` first, each file the version has written back
and checked together as any write is, each design file it has not put in
the Trash, and what that comes to named `“…” restored`
(`design.restored`). Nothing is lost.

## What D2 to D8 build on

- **D2, the canvas**: built (above).
- **D3, the visual editor**: built (above).
- **D4, instances**: built (*Components and instances*, above).
- **D5, prototypes**: built (*Prototypes*, above).
- **D6, agents**: built (*Agents*, above).
- **D7, websites**: built (*Websites*, above).
- **D8, together**: built (*Designing together*, above).
- **A topic as a page of the site** (card 713): built (above).
- **A page's settings and layout blocks** (card 714): built (above). Not
  built: drafts, preview links, scheduling, who may see a page, a published
  mark, sitemap or feed of pages, hosting, domains, analytics: the
  publishing workflow waits for a discussion.
