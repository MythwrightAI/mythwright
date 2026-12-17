# The web client: general rules

This file covers the web client in `ui/` as a whole: how it is built while pages are open, how
it draws times and themes, how tabs work in a browser and in the desktop window, how a view
keeps what it showed, how it reads and follows the daemon, the drawer and the panels that slide,
forms, and the rules the client's checks lean on. Read it before changing anything in `ui/src/`
that is not a single page. The side panel and page heads are in `client-panels.md`, tables in
`client-tables.md`, and the checks themselves in `client-checks.md`.

## Building while pages are open

- People have the client open while it is rebuilt. Its build (`ui/build.mjs`) writes the files
  itself, keeps the builds before it (those replaced within a week, twenty at most:
  `ui/scripts/generations.ts`), and replaces `index.html` last. Left to itself, esbuild deletes
  its previous output on every rebuild, under the pages still using it.
- An install keeps the builds the installed copy served by the same rule (`xtask::generations`;
  a test checks the two figures agree), so a page left open survives several installs.
- A build writes and tidies holding `dist.lock` beside `dist/` (`ui/scripts/publishing.ts`), so
  two builds at once in one checkout do not delete each other's fresh files.
- A build piped into something that stops reading early (`npm run build | head -1`) is stopped
  with it, and the previous build is served. Let it finish.
- What the page opens with (`data-opens` in `ui/index.html`) is loaded once more by the page
  itself where it does not arrive, because a browser drops every request in flight when the
  system reports a network change (`net::ERR_NETWORK_CHANGED`), loopback included. Where the
  retry fails too, the page says so (`couldNotStart`, which `main.tsx` also calls where the
  daemon could not be reached as the page opened). `update.mjs` checks it by dropping what the
  page opens with. A read made later (`GET` through `call`) that the browser dropped before any
  answer came is sent once more (`sentOnce` in `sent.ts`): a dropped read nobody caught was a page
  error, 1 in 100 runs of a check here (card 817). Nothing else is sent again, since the daemon
  may have done it; that, and a read dropped twice, is reported as any failure is.

## Global names and editors

- Class names in the client are global. A new class that is also a layout word (`row`, `column`,
  `panel`) picks up the styles already written for that word. Pick a specific name.
- The code editor reports its text and is handed it back a moment later. Handing it back must
  never insert it again: by then more may have been typed (`ui/src/editor/echo.ts`).
- A dialog starts listening for Escape a moment after it is drawn. A check waits before pressing
  it.
- A check that drives the block editor must not press a key in the same instant as a click: the
  editor learns where a click landed a moment later, as the browser reports it.
- Reading a file the daemon follows is itself reported as an event on that file.
  `hosting::Watch` drops those; anything that woke on them would read for ever.

## Preact without compat

- The client is Preact alone: nothing imports `preact/compat`, whose hook on every element drawn
  cost about a tenth of every drawing (cards 955, 957; `compatless.test.ts` holds it). What compat
  made of React's words is said as Preact says it: `onInput` on a box typed in (`onChange` is the
  commit, as the browser says it: Enter or leaving the box, and a checkbox, radio, file or select
  changed); `onFocusIn` and `onFocusOut` where focus is heard as it moves within a part, as
  compat made of `onFocus` and `onBlur`; `createPortal` from `preact`, which carries context
  (`Headed`, `LiveOf`, `VisualsOf`) as compat's did; and `memo` from `ui/src/memo.ts`.
- A number given as a style that is a length is in pixels, as compat made it: Preact 11 sets a
  style's value as it is given, so `ui/src/pixels.ts`, imported first, says it of an element given a
  style with a number in it, and nothing else (`width: 178` was no width at all without it).

## Finding in a text

- Finding is the code editor's, wherever that editor is: a file opened as code, a document's
  source (`ui/src/editor/find.tsx`). The block
  editor a document is written in has none. The searching is the library's; the bar is drawn
  here.
- **The bar moves no line.** The panel slot the library uses is taken out of the flow
  (`finder.css`), and the bar lies over the text's top right, placed from boxes (`placed` in
  `ui/src/editor/finding.ts`): clear of the line numbers, and beside a drawer that lies over the
  text. It sits under whatever lies over the page (`z-index` in `finder.css`). Only a match in
  the first lines gets room above the first line (`makeRoom`), which goes with the bar.
  Something new drawn over the editor is laid over it the same way.
- Nothing of the search is in an editor until its bar is first asked for: what marks matches is
  added by the first Ctrl+F.
- Who gets a key: in the text or the bar, the editor (its keymap; the bar hands what it does not
  answer to the `search-panel` scope, which is how Ctrl+S saves from there). A read-only text
  cannot hold the keyboard, so the page listens for Ctrl+F, F3, Ctrl+G and Escape while an
  editor's view is on it, and `answers` decides which are the editor's: none in a typing field,
  under a dialog, or in another pane; Escape only where nothing has the keyboard and no drawer
  is open. With no editor showing, the key is the browser's.
- Escape puts one thing away: in the bar, the bar; in the text, a suggestion first, then the
  bar; with neither, the drawer. Each press is stopped where it was used.
- The bar opens with a one-line selection, never with a match the search selected itself
  (`atMatch`), so reopened it holds the expression as written.
- Something new on the editor's page that takes Escape or Ctrl+F is a case of `answers`, with
  its line in `finding.test.ts`.
- What is searched for is kept by the tab (`editor/sought.ts`, by the tab's key, which a view's
  box exposes as `data-tab`) and goes when the tab closes. A bar button with nothing to do says
  so and stays (`aria-disabled`).
- A check that goes back a match presses `Control+Shift+G` (the capital letter): asked for the
  small letter, the editor reads it as the key without Shift. `ui/scripts/find.mjs` checks all
  of it.

## Where a dialog sits

- **In the middle of the window** (card 828; the owner, 2026-12-03: "move the modal higher + centered"). A dialog is as
  far from the window's left as from its right, and kept within the window by an equal margin above and below
  (`--dialog-margin`, 24 px): one as tall as that allows scrolls inside, its foot (`.modal-foot`) sticky and in reach.
  A short one is no lower than it was, its top at the least of 12% of the window's height and where it would be
  centred, a little above the middle where a lone dialog reads as centred. The scrim lays it out between two spacers
  that share the room left equally, the upper one held to that most (`.scrim:not(.plain)` in `style.css`); what fills
  the window (a file's viewer, the gallery, a diagram whole) is as tall as the margins allow. On a phone a dialog is in
  the middle as it was (`phone.css`), and signing in is a page (`plain`). `centred.mjs` checks the boxes.

## Things that float, and drags

- What floats over the page (a menu, a card about someone) must not push the page about, and
  must not vanish as the pointer crosses to it.
- Nor may what contains it clip it or lie over it. Anything that can be drawn inside a panel
  that clips, or under a row that overlaps, is put on the page's body and placed by the boxes of
  what it is beside (`Floating` in `views/offered.tsx`, over `offeredAt` in
  `ui/src/mentions.ts`): the names a composer offers after `@`, its tools' menus, the names
  offered on a record. `offered.mjs` (run by `carried.mjs` and `toolscard.mjs`) checks it.
- In such a list chosen from by the arrows of what it is offered for (`role="listbox"`), the one
  marked is kept wholly in sight, the list scrolled by as little as that takes and only as it would
  go past an edge (`inSight` in `views/offered.tsx`; only the list scrolls, never the page under
  it), and where it was scrolled to is kept as it is placed again at every drawing, which let its
  height go and put it back at its top (card 1278). `reactions.mjs` holds it.
- Nothing appears or moves under the pointer when a drag begins. Where something can be dropped
  is there before the drag. A channel leaves its group by being dropped on the Channels panel's
  head (outlined while one is over it), or among the channels in no group, listed above the
  groups (`outOfGroup` in `views/grouped.tsx`), or by No group in its menu.
- An edge that is dragged tells nobody until it is let go (`ui/src/held.ts`, used by
  `views/edge.tsx` and `views/sideedge.tsx`). While held, the width goes straight onto the
  layout as a CSS property set once a frame; whatever keeps the width is told at the end. The
  edge holds the pointer (`setPointerCapture`) until it is let go, and a capture taken from it
  lets it go where it was. While held (`holding`, the class `edge-held`) the pointer keeps the
  edge's shape over everything, nothing is selected, no `iframe` takes the pointer, and no tip is
  said (`hushTips`; nor is the page asked what is under a pointer with a button down, `tips.ts`).
  A table column's edge holds lightly instead (`holdingColumn`): the same by one element laid
  over the page, since a toggled `.edge-held *` restyles the whole page (card 1314,
  `client-tables.md`).
- **The side panel's edge lays out only the panel while it is held** (`views/sideedge.tsx`). At
  each frame the panel is given the width the pointer asks for (an inline `width`, and its own
  `--side-width` for its tree's steps), and the page beside it (`.main`) keeps the width it had
  and is moved across by a `transform`, a layer of its own while it moves (`side-sliding` in
  `edges.css`), so the panel's edge, the edge's line and the page are where the pointer is at
  every frame and nothing of the page is laid out. Let go, the shell is given the width and the
  page is laid out once. Where the panel is narrower than it was, the room at the window's right
  the page has not yet taken is drawn as its ground (a shadow of it), and the shell cuts off
  what is moved past the window (`overflow: clip`). What is at the window's top right is not moved
  with the page: the row of tabs there is laid out the narrower by as much as the page was moved
  (`--side-slid`, set on that row and on `.tabs-corner` only), so its end stays
  against the window's buttons, and the room kept for those is moved back; while it slides the
  page does not cut off what reaches past it, so they are drawn where the page has not yet come.
  Moved with the page, they once slid under the desktop window's buttons as the panel was made
  wider (`corner.mjs` checks every frame). Laying the page out at every frame was what
  a drag cost beside a board of three hundred cards: slowed eight times in Chromium its frames
  took up to 300 ms. Before, such a drag fell back, within a few frames, to a preview that moved
  only the edge's line with the width beside it, the panel left up to 290 px behind the pointer
  until it was let go; in the desktop window's WebKit, drawn without a GPU, that was every drag,
  and it read as the drag struggling. There is no preview now. What the panel itself costs at
  each width is contained: while an edge is held (`edge-held` on the document, `held.ts`), a line
  of its tree out of sight is not laid out (`content-visibility` on `.nav-line` and `.nav-row`,
  not while pointed at or focused, standing by the row's fixed height; not on a phone, where the
  panel has no edge and its rows are taller), which halved a layout of two hundred topics. Only
  while an edge is held, when nothing scrolls: left on always, a line coming into sight as the
  panel scrolled was drawn a frame after it got there, an empty patch (black in the desktop
  window's WebKit); `sidescroll.mjs` checks the frames. A check that reads the words of a line
  that may be out of sight while an edge is held reads `textContent`; and `--mark-in` and `--tree-in` are
  registered lengths, so a width that does not change them restyles nothing in the tree. The
  Tools panel's edge (`views/edge.tsx`) is still laid out live: the channel beside it lays out
  only what is in sight, and slowed eight times its panel is at the pointer at every frame
  (`tools.mjs`); the drawer's edge lays out the page beside it too, which narrows as it widens.
  `sideslow.mjs` checks the side panel's, frame by frame, beside a board and a long topic.
- The side panel's edge is a `separator` that says its width (`aria-valuenow`, with the least
  and most): its line is lit a moment after the pointer rests on it and not while it is held;
  the arrows move it a step, Shift a bigger one, Home and End to either end
  (`sideKeyed` in `side.ts`); pressed twice it is as wide as it usually is.
  `sideedge.mjs` checks it, frame by frame.
- Whatever is beside a panel must not redraw for a width that is still changing. The channel
  counts its drawings (`ui/src/drawn.ts`) and `tools.mjs` checks there are none while the edge
  is held. Something new laid out by a dragged width reads it from a CSS property, not from a
  signal set on every move. A property set at every step of a drag is not inherited
  (`--context-width` and `--side-width` are registered with `@property`, in `style.css` and
  `edges.css`), or
  every message has its style recomputed; what is laid out by one takes it from its parent
  by name (`--side-width: inherit` on the panel, its edge and the copy of it going out).
  Handed down to the whole page, the side panel's width took ten times as long to work out
  styles for at each frame of a drag as it does now.
- Each list is kept where it was scrolled while an edge moves (`keepPlace`); a new list that
  scrolls beside an edge must be one of those it looks for.

## Commands and keymaps

- **Every action is a command** (`ui/src/commands.ts`, the pure part with its cases; the client's list
  in `commandspecs.ts`; what each does in `commandlist.ts`, by the same id). A command has an id
  (`format.bold`, `tab.next`, `search.everything`), a name, and the context it applies in: `anywhere`,
  `page`, `side`, `board`, `table`, `canvas` (a design canvas, where the keyboard is on it and not in
  a box or on a button of it), `player` (a prototype being played: the canvas's keys are not heard
  there), `visual` (a visual or a simulation being played, where the keyboard is on it), `card`, `editor` (a box being written in) or `selection` (words chosen
  in one), `tree` (a line of a side panel's tree) and `drawer` (the keyboard in the drawer), from the widest to the
  narrowest, and Vim mode's four (below). A design canvas's commands are its own list
  (`canvascommands.ts`, `CANVAS_COMMANDS`, each with its keys), which `commandspecs.ts` takes up whole
  in `canvas`: the canvas does each by its name (`actsOn`, `actOn`), and a key pressed on it is heard
  by the keymap like any other, so that each is in the palette and rebound in System › Hotkeys. The
  player a prototype is played in has its own list the same way (`PLAYER_COMMANDS`, in `player`,
  done by `actOnPlayer`), heard after the keys the prototype itself answers. Its `run(on)` acts on what has the keyboard (`On`:
  the element, and the contexts that applied there) and says whether it did anything; where it did
  not, the key goes on to whatever else hears it. Something new the client does by a key or a button
  is a command first; a button that does what one does runs it by its id (`runCommand`), as the
  formatting bars' buttons do.
- **Keys bind to commands per context**, in layers (`keymapkept.ts`, `layered`): the client's
  (`CLIENT_KEYS`), then a package's (`packagedKeys`, which no package fills yet: where commands and
  keys a package brings will come in), then the person's own, kept with their account
  (`people::keymap`, `GET`/`PUT /api/keymap`, `keymap.kept`, and `mw keymap`). The person's keymap
  is a list of sections, each a `context` and its `bindings` of keys (`ctrl+shift+p`, `mod+b`,
  presses apart as `g g`) to a command, or to `null`, which unbinds what an earlier layer bound to
  those keys there. It is checked the same way in Rust and here, sentence for sentence
  (`keymapcases.json`). `mod` is Ctrl, or ⌘ on a Mac, and keys are compared as the keyboard sends
  them.
- **Who hears a key** (`keyed.ts`): of bindings of the same keys, the narrower context, then the later
  layer. Two listeners on the window. The first, in the capture phase, hears the person's and a
  package's keys before anything on the page (so they come before a box's own), sequences (the first
  press held until the next, or a second), and a box's own keys that were unbound or given to
  something else, which the box is then not told. The second, after the page, hears the client's own
  keys, as the frame heard its keys before there were commands, so that what answers a key nearer to
  where it was pressed (a dialog's Escape, a place's Alt and ←) still answers it first. Keys a box
  answers itself (Ctrl and B where something is written, a card's Enter) are bound `native`: listed
  and rebindable, and nothing is run for them; with `orRun`, a box that did not answer them has the
  command run on it (Ctrl and E makes code in a message, whose own key for it is Ctrl, Shift and C).
  A key whose first press writes is never heard while something is typed, unless it is bound in
  `editor` or `selection`. An element marked `data-takes-keys` (the button that waits for keys in
  Settings) takes every key whole.
- **What a box does with a command** is said by the box as it is made (`answering.ts`): the
  composer, a document's editor (`write/formatbar.ts`, whose bar's buttons run the same commands)
  and a box written as a document (`write/boxed.ts`). A command finds the box by walking up from the
  element that had the keyboard.
- **Workspaces by the keyboard** (card 783; the owner, 2026-12-02: "do we have a hotkey for switching workspaces?").
  `workspace.choose` (Choose a workspace, Alt, Shift and W) opens the menu of workspaces at the side panel's foot as pressing
  it does, the keyboard in it (`askSpace` in `views/chosen.tsx`): with the panel folded away it is brought back first, and
  with a panel that has no foot showing (the inbox, the search) the menu lies over the page. Each workspace is a command of
  its own, Switch to workspace <name> (`workspace.to-<id>`), made of the workspaces read (`spacecommands.ts`, `madeCommands`
  in `commandlist.ts`), listed in the palette and in System › Hotkeys where it can be given keys; it does what choosing in
  that menu does (`switchTo`, `hold`), and the one showing is not offered. `start.open` is Alt, Shift and H. Both keys
  are beside the client's other Alt and Shift keys, bound in no other context (a canvas's and the player's included), not
  heard by Vim mode (which passes Alt by), and taken by no browser or the desktop window. `spacekeys.mjs` checks it.
- **The palette** (`views/commands.tsx`): Ctrl, Shift and P, or F1. It lists the commands whose context
  applied where the keyboard was as it opened, found by name and id (`filtered`), those run from it
  lately first (kept in the browser), each with its keys; Enter gives the keyboard back to what had
  it (the words chosen still chosen) and runs the command there. It finds commands only; Search
  everything (Ctrl and K) finds things. Choose words for a check as the browser's selection with the
  editor focused, and wait for the bar over them: the editor knows of them then (`palette.mjs`).
- **System** (`views/settings.tsx`, card 984; Settings until card 1116) is laid out as Notion's: its sections listed
  down the left under small headings (Account, Workspace, Security, This machine, Version; a section only for who may
  use it), the chosen one alone on the right. The chosen section is the address (`/system/secrets`; `/settings/…`
  still opens it; `SETTINGS_SECTIONS` in `settingsparts.ts`, held
  to the list by a test), so a link, a reload and the palette's commands land on it (`showSettings` in
  `settingsshown.ts`). Up and Down move along the list and Enter shows; under 760 px the list is a menu at the top.
  Each section has its mark before its name (card 1108; the owner: "lets add icons for these"), one of the client's
  own drawings (`kindSign`, `views/signs.tsx`; `sign` of each `Section`; Code blocks, Experiments and Devices had none
  that fitted and have paths of their own), drawn as a line of the side panel draws its mark: 14 px wide, 7 px before
  the name and in `--faint`, the chosen one's in the words' ink, so every name begins at one line; the narrow menu has
  the chosen section's mark beside it.
- **System › Hotkeys** (`views/keys.tsx`) lists every command with its keys and the clashes
  (`clashes`: two commands on the same keys in one context, or keys there that begin longer ones).
  Change waits for keys and binds them in the context the command's keys are heard in (`bindIn`),
  unbinding what it had there; Reset takes the person's own lines for it away; Edit as JSON writes
  the person's keymap, checked before it is kept. The shortcuts (Ctrl, Shift and /) are drawn from
  the keymap, and the keys a box answers as it is typed in, which are no commands (`BOX_KEYS`).
- **Vim mode** (`vim.ts`, `vimtext.ts`, `vimkeys.ts`) is built in and off until the person turns it on (System ›
  Hotkeys, `mw keymap vim on`; kept beside their keymap, `PUT /api/keymap/vim`, said in `keymap.kept`). With it off
  nothing of it is heard or listed. The pure part has its cases in `vim.test.ts`: what keys come to (`parsed`:
  register, counts, operator, motion or text object, action), where motions go and what they cover on lines
  (`vimtext.ts`), and the machine of modes (`press`), which works on a `Buffer` and says whether it took a key. A
  box Vim works in says so as it is made (`vimBox`): a page's editor (`write/vimmed.ts`, each block a line, its
  registers holding the slice beside the text, each change a step of its own for undoing) and the composer
  (`views/vimarea.ts`, over `vimbuffer.ts`, Enter left to it to send). Vim's modes are contexts of the keymap
  (`vim_normal`, `vim_visual`, `vim_insert` in a box; `vim` outside one), heard in `keyed.ts`'s first listener
  before Vim itself, which is told the key next, and only then the client's own keys and the box's: so Escape that
  leaves Insert mode closes no drawer, while Escape in Normal mode with nothing waiting is left to `drawer.close`.
  While a command or a search is half typed none of Vim's contexts apply, so a binding never takes `dw` apart.
  Visual mode's choice is the editor's selection, so every command on words chosen acts on it, and may be bound in
  `vim_visual`. Outside a box j and k are `page.down` and `page.up`, `g g` and G `page.top` and `page.foot`, and
  `:` the palette. The status line (`views/vimline.tsx`) stands over a short box and at the window's foot beside a
  long one.

## Tables that become cards

- **A plain table of the client becomes cards where its own room is narrow** (card 942; the owner, 2026-12-04: "lets
  make it so tables are responsive and become cards when squished / mobile view"). It is drawn inside `Cardable`
  (`views/cardable.tsx`), whose box is a container (`cardable.css`), so the width asked is the table's own room and not
  the window's: a drawer beside the page turns it as a phone does. `at` says below which width (480, 640 or 820) it is
  cards, about what its columns need. As cards each row is a card: its first cell the title, each other cell a line
  said by its column's head (`data-label`, given each cell as the table is drawn and as its rows change: `cardable.ts`),
  a cell of actions alone (no head, only something to press) at the card's corner; nothing scrolls sideways and nothing
  is cut. Something new that draws a list as a `<table>` draws it inside `Cardable`.
- Not so: a table that says one thing's values a row each (a card's times, what an agent holds, a request's headers),
  one laid out as a matrix (a project's flags, Measurements), a change's lines (a diff) and a page's peek at a table,
  each read as it is at any width; and the told tables of the inbox, which become cards their own way
  (`reviewed.css`). The data tables with views (the grid, `views/table*.tsx`, `windowed.tsx`) keep their own phone
  layout: a row there is a row of cells under heads that stay and are scrolled across, since a grid is changed cell by
  cell and its columns are what a view is made of; `Cardable` is for lists that are only read and pressed.
- Two texts compared are drawn as a code review draws a change, wherever the client compares them (card 1281,
  `views/linediff.tsx`): a text of more than one line line by line (`LineDiff`; `byLines` says which), each
  line's numbers, − and + on red and green, the changed words marked inside a paired line, long runs of kept lines
  folded; a value of one line with its words marked inline (`Pieces`); the two whole a press away (`DiffViewPills`,
  `TextSides`), and a block of code in the language `diff` drawn as one (`CodeDiff`, in a page and in a form's box).
  The difference fills its pane and wraps inside its own box, never widening the page. Something new that shows an
  older text beside a newer draws it there, not as two raw texts.
- `tablecards.mjs` checks it.

## Keys everywhere

The client is used without a pointer (card 664). Every key below is a command of the registry, in the palette and in
System › Hotkeys, rebound there or by `mw keymap`. Where the keyboard goes is pure, with its cases
(`keymoves.ts`: a tree's lines, a table's cells, a board's cards, the frame's panes); what reads the page and moves the
keyboard is `treekeys.ts`, `gridkeys.ts`, `views/boardkeys.tsx` and `panekeys.ts`.

- **One ring.** What has the keyboard wears one ring, two pixels of a strong neutral (`--ring`: the theme's text at
  62%) a pixel out, wherever it is, and only where keys moved it (`:focus-visible`); never the accent, which is for what
  is chosen or pressed (`focus.test.ts`). A box written in keeps its own
  edge. A pane given the keyboard whole (the page, the drawer) wears the ring inside its edge (`keys.css`).
- **Panes** (`panekeys.ts`): F6 and Shift and F6 go round the rail, the side panel, each group's tabs and page, and the
  drawer; Ctrl and W then h, j, k or l to the pane that way, by where each stands (the window's alone: a browser keeps
  Ctrl and W); `drawer.focus` (Alt, Shift and D) and `pane.page` (Alt, Shift and P). A pane gone to gives the keyboard
  to where it was in it last, or to its own place. Escape that closes the drawer from inside it gives the keyboard back
  to the page. Ctrl and Page Down or Up turn the drawer's tabs while it has the keyboard (the `drawer` context).
- **Trees** of the side panel, and one drawn on a page as the panel draws its own (`.page-tree`: a project's
  Repo page) (`treekeys.ts`, the `tree` context): the WAI-ARIA tree's roving tabindex, `aria-level`
  and `aria-expanded`, said on the lines as they change (they stay buttons: everything finds them as buttons; a line
  with a toggle leaves `aria-expanded` to it, so it is read once). j, k and
  the arrows; l or Right unfolds, goes in, or opens a line nothing folds under; h or Left folds or goes up; Enter
  presses; `o` opens beside (a split in the window, a tab of the browser's own in one); Home, End, `g g`, G; Shift and
  F10 the line's menu. Letters no key of the tree is bound to begin a name and go to the line it begins; while one is
  typed every letter goes on with it as long as a name does (`treeTyped`, heard in `keyed.ts` before the keymap).
- **Messages** of a channel or a thread (`messagekeys.ts`, `message`): Tab comes to the newest; j, k and the arrows
  go between them, Home and End (`g g`, G) to either end; r replies in its thread, s saves it, p pins it for whoever
  manages the channel, each pressing the message's own action (`channels.md`, *A message's actions*).
  A line of the inbox, and one of Saved, has s too where the keyboard is on it (`inbox.save`, of `side`:
  `inboxLineSaved`), pressing its bookmark (card 992, `inbox.md`).
- **Boards** (`views/boardkeys.tsx`, `board`): the arrows and h, j, k, l card by card, past a column's last card read to
  its Show more, which pressed by keys leaves the keyboard on the first card it read; `m` then a column's letter or
  place (each column shows its letter meanwhile, `takeNextKey`); `a` gives through a menu of whom the card's drawer
  offers (`givable`); `x` chooses several for `m` and `a`, Escape none; `/` searches. A column says what it holds whole
  (`laneOn`), so a card not drawn yet is scrolled to and taken as it is drawn.
- **Tables** (`gridkeys.ts`, `table`): the WAI-ARIA grid; Tab stops once at the table's scroller, the arrows and h, j,
  k, l go cell by cell, Tab and Shift and Tab cell by cell round the rows, Enter (the cell's own) or F2 changes one,
  Escape or Enter leaves it with the keyboard back on it, Tab from one being changed keeps it and goes on, Ctrl and
  Enter opens the row. Home, End and the page keys stay the scroller's. Past the rows drawn, the next is scrolled in and
  gone to as it is drawn.
- **Menus, pickers and dialogs**: a dialog (`Modal`) takes the keyboard as it opens, keeps Tab inside it (`tabRound`,
  which the pickers over the page use too) and gives the keyboard back as it closes. The one menu (`rowmenu.tsx`)
  opened by keys takes the keyboard (at the line chosen, where one is: the workspace showing in the menu of workspaces);
  it and the menus drawn in place (`menukeys.ts`) go by the arrows and by a letter to a line it begins, and Escape gives
  the keyboard back to what opened it (or to what had it, where that cannot). In the one menu j and k go down and up,
  round again, as the arrows do (the owner, 2026-12-04), so they are no letters of a name there; a box being typed in
  keeps them. Vim mode's page keys (`vim`) are not heard in a menu (`contextsAt`): j and k there never move the page
  under it. The line the keys are on is marked by the menu itself (`data-current`, set as a line is given the
  keyboard by keys) and drawn as `:focus-visible` is, so one line is seen chosen whatever the engine makes of a
  `focus()` from a script (card 943: the owner saw it go in the desktop window, whose engine is WebKit's); while it is
  marked, the pointer's hover draws nothing beside it, and the pointer moved over the menu gives the hover back.
  `menukeys.mjs` checks it.
  Alt and F10 goes from a box written in to its tools (`format.tools`). What lies over the page answers its own keys:
  none of the page's contexts apply in it (`contextsAt`).
- **A long page's editor keeps the reader's place** (`ui/src/write/placed.ts`, with cases; card 758):
  given the keyboard by anything but a press inside it (Tab, F6 back to the page, `focus()`), the
  page does not move, and a caret out of sight that was not put anywhere meanwhile goes to the first
  block that begins in sight; below a topic's head, which is held over the page only once a document
  has the keyboard and says so as it is (`HELD_HEAD`). What gives an editor the keyboard and means it
  to be somewhere puts the caret there first and scrolls itself (`toSection`). Checked by
  `focusplace.mjs`.
- **Vim mode** keeps the same words: its `vim` context is the page's (j and k move it), and a tree, a board and a table,
  narrower, answer j, k, h, l, `g g` and G as theirs. With it off the letters are bound only where nothing is typed.
- **Visuals and simulations** (`simframes.ts`, `simcommands.ts`, the `visual` context): `] v` and `[ v` go between a
  page's visuals and the pages drawn among its words, and each is played by keys where it has the keyboard, through a
  `postMessage` protocol the page in the frame follows: [visuals.md](visuals.md).
- **Checks**: `keyspanes`, `keystree`, `keysboard`, `keysgrid` and `keysmenus` walk each place with a guard that fails
  on any press, movement or wheel of the pointer (`keysrig.mjs`).

## Time

- Every time the client draws goes through `ui/src/clock.ts` (`clock` and `when` of `util.ts`
  are it, in the setting the page wears, `worn`): in the reader's zone, on a 12- or 24-hour
  clock, with the zone's short name as `Intl` gives it that day.
- The setting is kept with the account (`people::clocked`, scopes `clock:read` and
  `clock:write`, event `clock.kept` to that account alone; client `ui/src/clockkept.ts`),
  checked case for case with the client against `ui/src/clockcases.json`. The client checks a
  zone against what its browser knows before it sends it.
- The daemon keeps a zone as text and writes no time in one. It knows a zone in one place only:
  the time of day a handler fires at (`at:`, `behaviour::at`, using `jiff`),
  which states its zone (`02:00 Europe/Zagreb`) and is refused without one. Nothing else may
  look a zone up, a person's included.
- Something new that draws a time calls `clock` or `when`, never `toLocaleTimeString`, the hours
  of a `Date`, or a zone written out. A test of a drawn time sets the zone first (`worn.value`).

## Writing quiets the frame, and the rail's key

- **Typing in a page fades the tabs and the rail away** (card 925; the owner, 2026-12-04, of Notion's: "if you
  focus and start typing, the top tab row disappears (fades away)"; `ui/src/quietwriting.ts` with its cases,
  `quietwriting.css`). Only what is typed in a long-form writer does it (`LONG_FORM`: the writer of a page or a
  document, and the code editor of a file opened as a page), and nothing while a dialog, a menu or a picker is open
  (`OVER`); reading and scrolling never do. The page's root is marked `data-quiet` and the rows of tabs (or, in a
  browser, the bar over what shows) and the desktop window's corner fade over 600 ms, and the rail with them only
  where the side panel is put away: beside an open side panel it stays, as the panel does (card 1115; the owner:
  "make sure the left rail displays as well as the left sidenav, but if the sidenav is collapsed then make the left
  rail disappear"; `.shell.side-closed > .rail` in `quietwriting.css`). The pointer moved
  four pixels or more from where it was (`STIRRED`), a press, Escape, or the keyboard leaving the writer brings them
  back at once (120 ms). Where the system asks for less motion nothing fades: they are hidden and shown.
- **They keep their room.** Had the page grown into it, its column would move and its lines wrap anew under the
  caret as they came and went, which reads as the page jumping; Notion keeps its bar's room too. Where the side
  panel is folded away, the frame's ground the rail leaves turns the page's, so no band of another grey stands at
  the left; beside an open side panel it is the panel's already.
- Nothing else goes: a dialog, a menu, the drawer and a toast are none of these. *While writing* in System ›
  Appearance (`writing`, above) keeps them.
- **The rail is hidden and shown by a key** (`rail.fold`, *Show or hide the rail*, Ctrl, Alt and `\`; the owner
  asked for one beside Ctrl and `\`, and Ctrl, Shift and `\` folds the Tools panel already). It is kept in this
  browser as the side panel's fold is (`railshown.ts`, `client.rail`). Hidden, the side panel or the page takes its
  room (`.shell.rail-hidden`), and its places are still reached by Alt and 1 to 6 and from the palette. Never on a
  phone, where the rail lies over the page with the side panel and goes with it. `quietwriting.mjs` checks all of it.

## Tabs: in a browser and in the desktop window

- **In a browser, the browser's tabs are the tabs** (`ui/src/inplace.ts`, with its cases): one
  thing shows at a time, in place. Only the desktop window keeps tabs of the client's own, split
  into groups, one set per workspace; there the row of tabs is also the window's title bar, with
  its buttons, and stays as it was. **In a browser nothing is drawn over the page** (card 1255; the
  owner, 2026-12-09: "remove that grey nav bar on web", as a web app such as Notion's has none):
  no row of tabs, no bar, no bell; the page's own head row is the top of the page. The program's
  mark is the rail's last item, under System's gear (card 1295), in the window too, and what the bell listed
  is lines of the inbox (card 1307; `inbox.md`). `webchrome.mjs` holds both ways, at 1280 and at a phone's
  width, the window's by telling a page it is the window as the window does. Which one the page is in is what the window says as it
  loads it (`window.desktop` with `window.ipc`, `desktop.ts`); `inPlace` is that and nothing
  else.
- **The seam is `openTab`** in the store. In the window it opens a tab; in a browser it shows
  the thing in place (`showInPlace`). What was left is kept by its key among the last
  `KEPT_BEHIND` shown (`parked`: what it read, its scroll, its drawer, through
  `Returned` and `drawerkept.ts`); older ones are let go as a closed tab is, except half-written
  text (`keepDraft`).
- A thing opened by somebody gets its own browser history entry (`placeKeeper.opening`, which
  `address.ts` answers with `pushState`, before the thing shows). What the browser came to by
  itself (Back, Forward, an address, a reload) is opened inside `arriving`, which adds no entry,
  and is shown as it was left.
- Every thing has an address: the factory's pages by word (`/system`, `/activity`,
  `/measurements`, `/trash`, `/secrets`, `/releases`, `/profile`), the Members page at its
  Agents tab by the Agents page's old word (`/agents`), at Bots as `/#/members/bots` and at People as `/#/members` (its
  Agent requests' old `/#/members/requests` opens Activity at them, card 1461; no
  project is refused that word: adding one to `kernel::paths::RESERVED` is a daemon change), a channel
  (`/channels/<id>`), a package's page (`/extensions/<name>`), and the start page `/`
  (`addressOf`, `tabAt`). Project things are covered in `client-panels.md`.
- A press in place that would leave unsaved changes asks first (`leaving`, drawn by `Leaving` in
  `workbench.tsx`: Stay, Discard them, Save and go), as closing a tab does. Back asks nothing;
  the page asks before unload (`beforeunload`).
- A side panel line that opens a thing says which (`data-names`, `names`). Ctrl or Cmd click, or
  a middle click (`opensApart`), opens it in a new browser tab at its address (`openApart`, in
  `address.ts`), as does "Open in a new tab" in a line's menu (`views/newtab.tsx`).
- In a browser there is no row of tabs and no split; `tabsof.ts` settles the workspace and keeps
  no set of tabs, but each workspace's last place (`placeskept.ts`, with its cases): choosing
  another workspace shows its last place, or its start where it has none or what it was is gone,
  and what showed is the last place of the one left, as the window shows each workspace's set and
  as Notion switches everything (card 1136; `workspaceswitch.mjs`). A place is of the workspace
  it was shown in, as a tab is of its set; it is shown as anything is opened, with an entry of the
  browser's history, and an address the page is read at still shows what it names. Where the panel is
  put on a workspace by what is being opened (the activity of a project, `narrowed.ts`: `hold` with
  `follows`), that shows, and no last place is shown before it. A bar over what shows (`PlaceBar`) is drawn only where
  nothing else brings the side panel back (`barShown`): on a phone, whose rail goes with the panel, and where the rail
  was hidden by its key (`rail.fold`) with the panel folded away. It holds what brings the panel back, with a dot while
  anything waits that the rail's dots would say (a channel, the inbox, a notification: `somethingWaits`), and no mark
  and no bell. It says what shows as its tab would, but for a project's board, table, library,
  mockups, repo and Git, whose page names them in its head: over those it says where they are, the
  project with its mark (`placeOf` in `ui/src/placesaid.ts`, card 1015), so that a library's name is
  not said twice.
- **What a table's lines open is shown in the table's place** (card 799, `ui/src/views/sametab.tsx`;
  the owner, 2026-12-02: "created on the same tab you're already on but show a breadcrumb ... just
  make it easy to go back to where you were"). Its blueprint and that blueprint's runs (How its rows
  get here, Its blueprint), its Analytics (a board's head button too), the Activity and
  Measurements of its project, and the page of the process that fills it from the table's line of it (card 904:
  on its runs), pressed in a table's, a library's or a
  board's page, are opened by `placeFrom`: shown in the same tab, under a path back (`Trail`,
  `Build-times › insights › Run`, `Build times › Pipelines › Run`, drawn by `workbench.tsx` over
  the view). What is pressed in one of them of the same kinds (a run of the blueprint, a process
  or a run in Activity, a round's Run › in a pipeline's Runs) goes on along the path: a press in a
  drawer, which is outside every page, says the page it was opened over (`placeFrom(tab, within)`,
  the `.view` the pipeline's drawer was opened over). Which pipeline the Pipelines page is at is its tab's `at`, no part of
  its key, said after the `#` of its address (`/shop/pipelines?from=/shop/build-times#Build%20times`)
  and of a tab opened apart, and set as it opens (`onOpened` in `pipelinesheld.ts`, `show` in
  `address.ts`, the tab's `at` where the window put the tab back); pressed anywhere else
  (the side panel, search, the palette, a page of its own) each opens as it always did, and so does
  anything else a table opens (another table, a card, a page, a channel). What an automation last
  acted on is a row of the same table, opened in the drawer over it, which leaves the table as it
  is. The thing says what it was shown in the place of (`from`, `ShownFrom` in `tab.ts`), which
  is part of its key (`instance:in_4 ‹ table:shop:build-times`), so that it is a tab apart from
  the same thing opened as itself and the table is kept by its own key as it was left (view,
  filter, search, page, scroll, the Tools panel and its part: `Returned`, `toolsKept`), and part of
  its address (`/instance/in_4?from=/shop/build-times`, each place in turn, `fromsOf` and `fromIn`):
  a reload, or a tab the window puts back, shows it under the same path. A part of the path, Alt
  and the left arrow (where the drawer is closed and the keyboard is in no panel with a way back of
  its own), or the palette's `tools.back` (`.sametab-back`) goes back. **In the window** the thing
  takes the table's tab (`openTab(tab, hint, instead)`, which keeps what `instead` kept); going back
  puts the table in its place again and lets go of what was between (`letGoOf`); closing the tab
  lets go of the whole path (`closeTab`). **In a browser** it is shown in place as anything is, with
  an entry of the history that says what showed before it (`{ came }`, `placeKeeper.opening`);
  going back to that is `history.back()`, so the browser's Back and the path agree, and to anything
  else is opening it in place. Ctrl, Cmd or the middle button opens the thing as itself in a tab
  of its own: the window's (`placeFrom`, and an `auxclick` on `[data-placed]`) or the browser's
  (`data-names`). Activity and Measurements opened so are of the table's project in a browser's tab
  too: the line says the project (`data-narrowed`) and the address carries it
  (`/measurements?project=shop`, *Activity, Measurements and Agents narrowed* in `client-panels.md`).
  The side panel keeps the table's line marked while anything shows in its place (`panelcurrent.ts`).
  Alt and the left arrow are heard from the moment the path is drawn (`useLayoutEffect` in
  `WithinKeys`): an effect after the paint missed keys pressed as the path came, which crowding
  `sametab.mjs` found in the window now and then. A table's Analytics has an address now: `/<project>/analytics/<table>`
  (`analytics` is one of the words under a project, so a table called so is `tables/analytics`).
  In a browser a page shown again is shown as it was left, drawer and all.
  `ui/scripts/sametab.mjs` checks both ways and a phone.
- **Split is a command, not a button** (card 706): `tab.split` (Alt, Shift and S, in the desktop
  window: `splitTab` in `commandlist.ts`) shows the tab of the group with the keyboard beside the
  others, as dragging a tab to a group's edge does. The end of the row of tabs at the top right holds the + alone, the
  window's buttons after it: the program's mark and the bell that stood there (cards 1020, 706) are the rail's mark
  and lines of the inbox (the inbox's Notifications from card 1255 to card 1307). The browser tab's title says what shows (`titleShowing`).
- **A tab's keys are the window's** (card 1255): `tab.next`, `tab.prev`, `tab.close` and `tab.split` are offered in
  the desktop window alone (`offered` in `commandlist.ts`); in a browser the keys go on to the browser, whose tabs are
  the tabs, and the palette does not list them. `tab.new` there opens the start page in a new tab of the browser's.
- **A new tab, as a browser's** (card 746, `ui/src/blanktab.ts`): the + right after the last tab of each row
  (`.tabs-new`) and the command `tab.new` (New tab; Ctrl or ⌘ and T, bound in the desktop window alone, a browser keeping
  those keys) open a tab at the end of that group's row at the start page, its search taking the keyboard (`searchAsked`,
  heard by `views/startsearch.tsx`, the box at the start page's top that searches as the dialog does). A new tab is a
  start page of its own, `{ kind: 'home', n }` known as `home:<n>` and called New tab, and not the one start page brought
  forward: that would take it out of the row or group it was in (a group of it alone going with it), which a browser's +
  never does. What is opened while a new tab shows in the group in use takes its place (`taking` in `panes.ts`, asked in
  `openTab`), as a browser's new tab page is navigated away from; one already open is shown where it is and the new tab
  goes, as "Switch to this tab" does; so a + and something opened leaves no start page behind. The start page there always
  was (`home`) opens things beside it, as before. Asked while a new tab shows in that group, it opens no other and gives
  that one's search the keyboard. In a browser there is no row and no +: the command opens the start page in a tab of the
  browser's own (`openApart`).
- **Start closes, and a window with no tab shows the start screen** (card 776; the owner, 2026-12-02: "we should be able
  to close this page, and then show something similar to vscode / make it customizable like neovim"). The start page
  (`home`) closes as any tab does: closing the last tab leaves the window with no tab (`closeTab`, a set of no tab kept so
  by `tabskept.ts` and read back so, `setOf`), not the start page again; a set whose tabs all went with what they were of is
  one too (`less`). A workspace with nothing kept still begins at the start page alone. Where no tab is open the one group
  there is shows the start screen (`views/startscreen.tsx`, drawn by `workbench.tsx` as a `.view-bare` in the group's box), as
  an editor's empty window does. What it holds is the factory's own: `start/screen.toml` of the application project, a part
  as the themes are (`shaped::started`), served by `GET /api/parts/start` and followed by `part.start` as it is saved
  (`startscreenkept.ts`): a header (the product's mark in grey, a title that is the product's name from `/api/meta` where the
  file says none, a line under it) and sections, each `buttons` (each runs a command by its id, `runCommand`, with the keys it
  is bound to, `keysOf`; one naming a command the client has not is drawn saying so), `recent` or `pinned` (what the side
  panel's lists hold, `lately.ts`) or `setup` (the Setup Guide, `views/setupguide.tsx`, drawn quietly: no accent). A file
  that cannot be read is shown as it ships, with a line saying why. The command `start.open` (Open the Start page, in the
  palette and on the screen as it ships) brings the start page back. In a browser something always shows (`/` is the start
  page), so there is no window of no tab there. `startscreen.mjs` checks it.
- The + is sticky at the row's end (`right: 0`), on the row's ground, so it is in sight however the row is
  scrolled; `.tabs-end` has no width of its own, so it does not move across as the row reaches its end, and the tab
  brought into sight is brought clear of it too. Quiet grey (`--faint`), never the accent; a finger wide under a finger.
- **The + sits snug beside the last tab, on the row's middle** (card 831; the owner, 2026-12-03: "move the + button to the
  left and up a bit"). Right against the last tab whether it is shown or not, so that choosing another tab lays out
  nothing anew; the tab shown is drawn over it (`z-index`), so its right foot is whole. 30 px wide by the look's height,
  standing over the whole row, the room over the tabs too (`--tabs-over`), so that its + is on the row's middle, a
  little above the tabs' names. `tabplus.mjs` checks it by boxes, plainly and with looks.
- **A tab is carried as a browser's is** (card 772, `ui/src/tabdrag.ts` with its cases, `ui/src/tabheld.ts`, `Held` and
  `Strip` in `workbench.tsx`). Pressed and moved past `SLACK`, the tab is held under the pointer where it was taken
  (`.tab-held`, drawn apart from its row, which would cut it off; the tab itself is left in its row, not drawn): along a
  row it stays in the row, anywhere else it hangs under the pointer. The other tabs slide aside (a `transform`, 150 ms)
  to open the place it would go, so the row shows the order it will have: in its own row they close the room it left and
  open the gap, over another group's row that row opens a gap while its own closes up behind it, and over a group's page
  its own row closes up and the shaded box (`.landing`) shows the half it would take, as before. Where it would go is
  worked out from where the held tab is among the row's places (`slotAt`: the nearest, a neighbour's once it is more
  than half over it), read from where the tabs are laid out (`offsetLeft`), which moving them does not change; never from
  what is under the pointer, which the tabs move away from. The order is changed only when it is let go (`placeTab`,
  `dockTab`), so no pane is drawn again while it is carried: the workbench reads only whether a tab is carried
  (`carried`), a row the place it would go (`target`), and the held tab the pointer. A row it is carried over and is not
  in is given room laid out as a tab is (`.tabs-gap`), so its tabs are as wide as they will be, and the held tab is as
  wide as they are. Let go, every tab is in its place at once, and takes a press there; only the one let go is drawn going to
  its place from where it was held (`settling`, `settle`: the held picture, over the row, taking no pointer), and a press
  where it is still drawn is a press on it (`pressedSettling`). Slid there themselves, the tabs took a press on one that
  was passing: straight after a quick drop it came down on a cross, and nothing was taken up. Escape puts it back, the order unchanged, and that
  press is heard by nothing else (no drawer goes). The tab left in its row is made clear and not hidden, which would
  take the keyboard from it. A row that scrolls is scrolled while the pointer is held near one of its ends (`rolled`, a frame at a
  time, only while it is). Where less motion is asked for the tabs are put where they go at once and nothing settles.
  Nothing says what a tab is while one is carried: tabs have no `title` then and the client's tips are hushed
  (`hushTips` in `tips.ts`), since in the desktop window a tab's name showed over the row it was carried along. Nothing
  of it is in the accent: greys, the shown tab's ground and the theme's shadow (the owner does not want orange in a
  drag). A phone has no drag: a finger moved along the row scrolls it. `tabheld.mjs` checks it by element boxes.
- What a control says of itself is its `title`, drawn by the client (`sayTitles` in `tips.ts`): under it and centred,
  moved in from an edge it would cross and above where there is no room below (`place`, with cases), always whole in the
  window, where the system's own tooltip was cut off at the desktop window's edge. The client takes the title (and puts
  it back as the pointer leaves) of whatever the pointer rests on: by its events, and also by asking the page what is
  under the pointer once a frame as it moves and after a press, so that a control the browser sends no events to (a
  disabled one, in the desktop window's engine) or one that comes under a pointer at rest is said by the client too,
  never by the system (card 1062). Something new writes `title` rather than drawing a tooltip of its own.
- Something new that opens a thing goes through `openTab`. A new kind of tab gets an address
  (`addressOf`, `tabAt`, a case each), a title (`tabTitle`), and is let go of in `letGoOf` for
  anything kept for it by its key.
- Pointed at, every tab says what it is called whole (`tabTip`): a tab is cut to its room, and a
  narrow one shows a few letters. A file's tab says its path, so two files of one name are told
  apart; an inbox line's, its first sentence (`newtab.mjs`).
- The checks run as the window unless they say otherwise (`ui/scripts/windowed.ts`, read through
  `where.ts`), since they press tabs; `inplace.mjs` checks the browser's way.

### Tab sets per workspace (desktop window)

- Which tabs are open, how they are split, which shows in each group, and which group was last
  used form one set per workspace, kept in the browser under the signed-in account by workspace
  id (`ui/src/tabsof.ts` reads and writes them; `ui/src/tabskept.ts` holds the plain functions
  with their cases). No route is told which tabs are open or which workspace is looked at.
- Whatever makes the side panel show another workspace, the set on the page is kept under the
  old workspace and the other's is shown (`switched`), or the start page alone. One effect over
  the panel's workspace does it (`held`), so new code that changes the workspace need do
  nothing.
- **A switch is not a close.** `closeTab` is not called, so nothing kept by a tab's key is let
  go, nobody is asked about unsaved changes, `onOpened` is not told, and recents do not change.
  The set goes on the page in one change (`showTabs`, through `arrange`). The drawer is put away
  and kept for its tab.
- A set belongs to the workspace it was opened in, not to what its tabs show: something of
  another workspace opened from a link, mention, search or address is a tab here and moves
  nothing.
- What a tab keeps is keyed by the tab's key, so a thing open in two sets shares it.
- **What forgets for a closed tab still forgets.** A kept set is shown as things stand
  (`standingSet`: tabs of a forgotten project or an unlisted channel are dropped with what was
  kept for them). Whoever removes a thing takes its tab out of every kept set at once
  (`forgetTab`: a removed channel through `onChannelRemoved`; a file deleted from its own page).
  A removed workspace's set is forgotten; a renamed one keeps it. Signing out forgets every set.
- **Order on load.** The workspace is settled first with no tab on the page (`beginAt` in
  `ui/src/chosen.ts`): the chosen one if it still exists, else the workspace of the tab that was
  showing in the single set kept by older clients (`client.tabs`), else the usual one. Only then
  are tabs put back (`first`); an old single set becomes that workspace's and is removed from
  where it was. The frame has not "entered" until the workspaces were read or failed
  (`spacesAsked` in `ui/src/spaces.ts`, waited for by `tabsKeeper.back`, which `enter` in the
  store waits for).
- **But the frame is drawn before it has entered.** Anything opened in that moment is opened
  among the tabs put back (`among` in `tabskept.ts`), never thrown away. Something new that sets
  the tabs while they may already have been touched passes what is there to `among`. A check
  makes this order with `beforeEntering` in `ui/scripts/entering.mjs`.
- Where the workspaces cannot be read, or nobody owns the factory yet, there is one set, which
  becomes the first workspace's later. A failed reading changes nothing.
- The store keeps no tabs itself; it says who does (`tabsKeeper`). Something new kept for a tab
  is keyed by the tab and let go in `closeTab` and in `lose` (`tabsof.ts`); something new that
  removes a thing and closes its tab calls `forgetTab`. `ui/scripts/tabbed.mjs` checks all of
  it.

## A tab shown again is as it was left

- A view is on the page only while its tab shows. Hidden views are not kept alive: the checks
  rely on only the showing view being there, and a hidden view would keep following events.
  Typed text that must outlive that is kept in the store (`keepDraft`).
- What a view showed is kept by the tab's key (`ui/src/returned.ts`; one scope per open tab, let
  go in `closeTab`, in `lose` of `tabsof.ts`, and on sign-out). The frame draws every view and
  the drawer's body inside `Returned` (`views/returned.tsx`).
- A view keeps what it read with `useKept` instead of `useState`: it is drawn at once from what
  it last had and **always read again behind**, since it heard nothing while away. Kept data is
  never taken for the current state. Values held only between drawings use `useKeptRef`. Which
  sub-view showed and what was unfolded are kept the same way.
- Scroll positions are kept by `Returned`, found again by what each part is and how many of its
  kind come before it, and put back once each part is long enough, held for a few frames while
  what is above it lays out. A part the view scrolled itself (a channel at its newest message)
  is left there; the reader scrolling or pressing ends the restore (`putBack`, with cases), as
  does a view that says `scrollsItself`. The code editor keeps its own (`data-scrolls-itself`,
  `scrolled`, `scrollTo`).
- **A tab comes back where it was scrolled from its first frame.** `Returned` puts scrolls back in
  its layout effect, which runs after its children's and before the page is painted, so what a view
  draws must be as tall on its first frame as when it was left: drawn from what it kept, never from
  a read or a fetch. The block editor is made in a layout effect once its code was fetched
  (`editorHere` in `write/writer.tsx`); a topic written in place draws the saved text in an editor
  not written in (`readOnly`, `.topic-doc-joining`) while it joins its room, not a read version of
  another height, and what is pressed or chosen in it is carried into the room's editor as it takes
  its place, with the keyboard (`chosenInPage`, `chooseAt`; `topicdoc.tsx`). A check that types in a
  topic's article waits for the room's editor, as a person's keys meanwhile go nowhere; a library
  document's properties are kept by the tab (`docprops.tsx`). `ui/scripts/tabscroll.mjs` fails on any
  frame of a topic, document, board or table drawn anywhere but where it was left.
- **An address pasted on a line of its own is offered four ways** (`write/pasteas.ts`, card 1217), as
  Notion has it: a menu at the caret headed Paste as, Mention, Bookmark, Embed and URL; the arrows and
  Enter or the pointer choose (done as the press ends, so its end never lands on what was put there),
  Escape or any other key leaves the URL. Each but the URL asks the factory for the page once
  (`askFor` in `bookmarkskept.ts`, `POST /api/bookmarks`), and what is drawn follows what it kept:
  a bookmark's card, a mention's chip (`views/mention.tsx`, the node `link_mention`, written
  `@[words](url)`), an embed's frame (`views/embedblock.tsx`, a block of code of the language `embed`)
  where the page lets itself be framed. A line that is only a link in any form offers the four under
  Turn link into in its block's menu, and `/bookmark` asks for an address. A plain card or chip says
  why where it is pointed at (`why` of `GET /api/bookmarks`). Offered only where the editor knows the
  page it writes (`linking.page`).
- **Where a press puts the cursor is where it stays** (`write/pressed.ts`): an editor given the
  keyboard puts back, 20 ms on, the selection it had where the browser's has not moved since, and its
  keys (Enter, Backspace) act on its own selection, which a busy page hears of late. So as the
  keyboard comes with a press, and as a press ends, the editor takes the browser's selection as its
  own at once (a block chosen whole, a picture or a drawing, excepted where the press is on it). `clicktype.mjs`, crowded, holds to it.
- Something new a view reads is kept with `useKept` under a name unique in the tab. Something
  that is for one thing (a run's steps, one workspace's figures) keeps which thing with it and
  is not shown for another.
- Something read in an effect that must be read as the view goes is read in a layout effect's
  cleanup; a plain effect's cleanup runs after the page is drawn without it.
- `ui/scripts/returned.mjs` checks each kind of tab, frame by frame on the way back.

## Reading once and following events

- What is read once and then followed by events can miss what was emitted between the daemon
  taking the reading and the reading arriving. Keep what arrives meanwhile (`Arriving` in
  `ui/src/arrived.ts`) and merge by id (`withArrived`). A count has no ids, so it is settled
  from the list it counts (`recount` in `ui/src/said.ts`, where channel messages are kept).
- What was read of something while it was still going is never kept as what it came to.
- Something done when the answer to an apply arrives checks what was done while it was on its
  way.
- Read first and assign afterwards: `{ ...signal.value, [key]: await … }` takes its copy before
  the wait.
- **What came back is read again, once.** Whatever reads something and follows it says how it
  reads it again (the last argument of `stream.on` and `useEvents`). The stream asks for that
  where the daemon says it may have missed something (`behind`), and as it comes back after it
  was lost (`Stream.heard`, card 1140): the daemon hands over what was kept since the stream's
  place, but a reading that failed while it could not be reached is in nothing it hands over (a
  channel opened then said it could not be read until somebody pressed Try again), nor what
  was shown of what it took out of the journal. Each is read once a return: what the daemon
  says first of what came before the stream came back (`behind` with `at_start`) is not read a
  second time. Channels read and their threads are read again by `readSaidAgain`
  (`ui/src/said.ts`); the inbox read again on every return as it did
  (`onStatus`). `streamback.mjs` holds it.
- **The first connection reads nothing again** (card 1320). A page starting asks `/api/meta` first,
  which says where the journals were as it answered (`at`) and the newest release, and `/api/me`
  beside it where this browser was signed in when it was last here (it keeps the page's key), not
  after it: the checks stand in for who is signed in by `/api/me`'s answer, so it stays apart. It
  follows the events from `at` (`stream.open(at)` in `enter`), so
  everything said after that is handed on, wherever its first reads came. So what reads again as
  the stream comes back reads again only on a return (`onStatus`'s `back`, where it came back
  after it was lost): the workspaces and what runs where were read twice on every reload. What is
  read once the stream is there, and again on each return, the reader's own settings
  (appearance, keys, arrangement, clock, themes, emoji, the factory's stylesheet and start screen,
  code, people), goes as one `GET /api/together` of its own kind (`gathered(path, OWN)`), apart
  from the reads of the projects, which would hold it. The releases' notes (48 kB) are read where
  they are shown, the Releases page and System › Version (`needReleases`); whether one is new is
  said from meta's `latest_release` until then. `reload.mjs` holds the requests of a reload.
- **The first script holds what draws the shell, and no view** (card 1321). Each kind of tab's view
  is a part fetched as a tab of it is drawn (`views/tabview.tsx`): those of the tabs that show
  before the page is first drawn, those of every other open tab and of what the rail opens right
  after (`viewsReady` in `main.tsx`), so that a tab pressed is drawn in that frame
  (`tabswitch.mjs`). A small name that something drawn first needs of a large module (an editor's
  list of tools, a view's way to open a thread) lives in a module of its own beside it, or the
  whole module comes into the first script with it; what parses a page's Markdown is the
  editor's and is fetched with it (`placedsoon.ts`). `build.mjs` writes a `modulepreload` for
  each part the first script imports.
- **A read made of every project goes with the rest** (card 1296). What the page reads of each
  project or workspace as it starts (its files, tables, outline, environments, a workspace's
  tree) is asked through `gathered` (`ui/src/gathered.ts`), not `call`: every read asked before
  the page next turns goes as one `GET /api/together`, answered by each route as it would be
  alone. A browser sends six requests at a time, and over a link between two machines each
  waits the link's time there and back: a hundred were seconds. A read that is slow to answer
  (a long list) is not gathered, since the rest would wait for it. What the page draws first
  waits for nothing it does not draw (`enter` in `ui/src/store.ts`), the agents among them (card
  1319: their reading was most of a reload); what says there are none, the Setup Guide's step and
  an empty list of agents, waits for `agentsRead`. `firstload.mjs` holds the
  requests, bytes and time before it is drawn to `[firstload]` of `build-budget.toml`, and
  `reload.mjs` a reload with everything cached, at the machine's speed and four times slower, to
  `[reload]` (card 1318).

## What an agent is doing, and who is typing

- Wherever an agent is said to be at work (its line among a channel's members in the Tools
  panel, its About there, its line in the pill's list) what it is doing is a bar
  (`views/planbar.tsx` over `ui/src/planbar.ts`), never the last line its program printed: a
  segment for each task of the turn's plan (`agent.planned`, kept as `plan` of the turn in
  `working`), done ones filled, the one being done lit and breathing, waiting ones an outline;
  where the program says of each only whether it is done, the first not done is the one lit.
  Pointed at, or reached by the keyboard where the bar stands by itself (`reach`; not inside a
  line that is pressed as a whole, a button), a segment shows its words and where it stands in a
  card over it. The bar is said as "2 of 4 done: <the task being done>". With no plan it is a
  thin line a shade moves along, said as what the agent last did, a tool in brackets as running
  it ("Running Bash"). Idle, no bar: the words idle or not running. Greys of the theme only. The
  card's Stages graph, which has no room for a bar, says the same in words (`doingSaid`).
- **Who is typing is the next line of what is said** (card 1176): under the last message of a channel's or a
  thread's list, scrolled with it and in sight while the list is at its end, its words where a message's begin
  (`Typing` with `log` in `views/typing.tsx`). Its room is there whether or not anybody is typing, so nothing moves.
- The line says which people are typing, never an agent: a page says its
  person is writing while there is something in the box and not sent, at most every three
  seconds (`POST /api/channels/{id}/typing`, `channel.typing`, kept nowhere), and every other
  page forgets them six seconds after they were last said to be, or when their message comes
  (`ui/src/peopletyping.ts`; the one timer there is that forgetting).
- At the end of the strip over the box, words that count the channel's agents at work (`views/agentspill.tsx`): those
  with a turn in hand and no others (card 770), and nothing at all while none is (card 876). With
  one or more they are words, not a pill (`1 agent at work`, `3 agents at work`), underlined as the
  app's links are, the app's own mark on their left in the faint grey, breathing (still where less
  movement is asked for); read out and pointed at the same. It follows `working`, which the
  events of turns beginning and ending keep, and asks nothing; a reading of the agents that a turn's
  event overtook is not drawn over it (`refreshAgents` reads again). Pressed, or Enter, it opens over the
  box a list of the agents doing something (at work first, then those with something waiting for
  them): its name and what it runs on, as the names offered after an `@` are said, how it stands
  (answering, or at work on a card, which is pressed to open it) with its bar, Ask (its name put in
  the box) and Details (it, read about in the Tools panel). With none at work the list says so, over
  any with something waiting, with the way to everybody in the channel. Opened by the keyboard or a
  press, the keyboard is at its first line as it is drawn (a layout effect: given a frame later, an
  Escape pressed at once went to what held the keyboard before, and the list stayed), the arrows go
  from line to line, Escape puts it away and gives the words the keyboard back. Checked by `planbar.mjs`, `carried.mjs`, `channel.mjs`, `tools.mjs`, `phone.mjs` and
  `external.mjs`.

## The composer's Send, and what waits to go

- **Send is the composer's primary** (card 896; the owner, 2026-12-04: "send button should be orange"): an arrow on
  the accent's ground, as a primary button is (`.composer-box .send`), fainter while there is nothing to send. It is
  one of the few places the accent is worn.
- **What waits to go is a small square each, in the strip just over the composer** (`Attaching` in `views/attaching.tsx`,
  in `.composer-strip` at the box's top, above its tools and what is written; card 1176). It takes room of its own, so
  it lies over nothing said (card 1128), and grows upwards. Under the channel the box stays put and the list, made
  shorter, keeps its newest message in sight; a thread shorter than its panel keeps its replies still. A picture
  a small one of itself, anything else a sheet's mark over its kind (`kindOf` in `filekind.ts`, with cases: what its
  name ends in, else its type), each called by its name and size where it is pointed at and to a screen reader, with
  × on its corner. Several wrap, and the row scrolls in itself past three lines. A long bar with the name in it read
  as something else. Under each is its name (card 932; the owner, 2026-12-04, of a CSV whose square said only CSV: "we
  still need a title"), on one line as wide as the item, cut short with its ending kept (`endKept` in `peeked.ts`:
  `quarter…2026.csv`) and whole where it is pointed at.
- **A file is looked at before it goes** (card 932; `views/peek.tsx`, `peeked.ts` with its cases): its square pressed,
  or Enter on it, opens it in a dialog that changes nothing (× stays its own button): a picture as itself, a CSV or TSV
  as a table (its header, the first 500 rows, scrolled both ways, and how many more there are), text, Markdown, JSON and
  code as their lines, numbered, a PDF in a frame where the browser shows one (the daemon serves an attachment
  `sandbox`ed, which a browser may refuse a PDF under; Save a copy opens it then), and anything else its name, kind and
  size and that it cannot be shown here. Its head has the name, kind and size, and Close (Esc). It is read from the
  daemon's copy (`api.attachmentUrl`) and only as far as is shown (`TABLE_ROWS`, `TEXT_MOST`): how many more rows is
  exact where the file was read to its end, and reckoned from its size where it was not. What is kept is cut at the
  most however the browser hands the file over (`Reading`, card 1249): on a busy machine it may hand a whole file in
  one piece, which was then drawn to its last line, past the most. A file posted that is no
  picture and no page (`attached.tsx`) opens the same, with Save a copy, on a press; pressed with Ctrl (or ⌘, Shift,
  Alt) it is saved at once, as a link is. It is put on the page's body, over the drawer and the panels.
- **On a phone the box has no edge or ground of its own**, as at a desk: it is part of the channel.
- **The bar is one line at any width** (card 1071; the owner, 2026-12-07, of #lifeos at a phone's width, where it was
  cut off: "make sure we make the composer bar responsive"). Attach, Bold, Link, Bulleted list and Send are always on
  it; the rest drop off as the room narrows (the block of code first, then code, quotation, numbered list, the kind of
  line, strikethrough, underline, moving the box into the panel, italic, and the emoji picker's button last: `COMPOSER_DROPS`
  in `toolsfold.ts`, with cases) into "…" (More tools), which offers them in the bar's own order, the kind of line as
  Text and each heading, Emoji opening the same picker beside "…" (card 1168 put its button on the bar where it could not
  fold, and with Ask them to discuss Send was past the composer's end at 390 wide), by the keys as by a press (`views/composerfold.tsx` over `views/foldrow.tsx`, as a page's tools are). It is
  measured by its parts' boxes (`spills`), not by how far it scrolls, which the tips drawn over its tools would count;
  folded anew as the box moves into the panel and back and as it is emptied. The formatting row never shrinks (it was a
  shrinking flex item, its tools drawn over "…"), and in a panel the box may be narrower than its tools
  (`.composer.wide { min-width: 0 }`), or the room would narrow as they dropped. On a phone the tools stand at the
  left, the rule, moving into the panel and Send at the right; nothing scrolls. The box where one writes is as wide as
  the composer. A menu put on the page's body (`Floating` in `offered.tsx`) is placed again as what it is beside
  scrolls but not as it scrolls itself, so a long "…" on a short phone scrolls.
- **A table in a message keeps its words whole** (card 1071; the owner: "better table handling"; a cell's words stood a
  letter a line at a phone's width, `.message .body`'s `word-break: break-word` reaching into the cells). Its cells
  say `word-break: normal` (`prosetables.css`), so a column is at least as wide as its longest word, and a table wider
  than the message scrolls across in its own box (`views/wider.tsx`) with its first column held (`position: sticky` on
  the message's ground, `--said-ground` in `style.css`) and the shade at that column's edge. On a phone the Chart
  button stands over the table's top right rather than beside it, leaving the table the message's width. A table of
  two columns stays a table: tried as a block of pairs per row at 320 wide, it lost its headings and changed shape
  with the width, while as a table its words already fit whole at 320.
- **Nor at a hyphen** (card 1175; the owner, of a page's table whose card ids stood `bigleagues-` on one line and `41` on
  the next while the prose columns had room). A hyphen, a dash and a slash are places a browser may break a line, and
  no CSS forbids it, so a table's cell holds each word with one in it, alone or as all a link says, in a
  `.prose-word` that does not wrap (`cellParts` in `prosedrawn.ts`, for the client and a published site alike): the
  column is as wide as its widest such word and the long columns wrap instead. Code in a cell already kept to a line.
- **Nor an address inside a word** (card 1194; the owner, of a project's Telemetry, whose addresses stood
  `.../v1/trace` over a lone `s`, their code set to break anywhere). An address and an exporter's lines are drawn in
  parts that break only between them (`breakParts` in `telemetry.ts`, `views/broken.tsx`): after a slash, an `=` or a
  `%20`, each part whole, one wider than its box scrolling within it. A key is no word: it alone may break anywhere,
  so that it is seen whole beside its Copy.
- `squeezed.mjs` checks the bar and the tables at 390 and 320 wide, and a desk's at 1280 and in a thread;
  `unbroken.mjs` a page's table of ids beside long sentences at 1280 and 390.
- `attaching.mjs` checks the first three, `peek.mjs` what waits named and looked at, `composerstrip.mjs` where what
  waits and who is typing stand.

## A key typed lays the page out once

- **A layout of the page is a whole channel's worth**, whatever changed: beside a long channel (two hundred messages
  read, some with reactions and files) one took 2.3 ms with the browser slowed six times, beside a short one a third
  of that, however few things changed (the trace says some thirteen), and agents' long messages make it more. So a key typed in the composer lays the
  page out once, as the browser does to put the letter in, and nothing the client does at the key asks for another
  (card 1277; the owner, 2026-12-10: "the typing experience seems oddly laggy on the composer for channels"). It used
  to ask for two more, and two or three more with names or emoji offered over the box: slowed six times, a key
  beside a long channel took 26 ms to be drawn on a quiet machine, and 46 to 77 with the machine busy.
- **What reads a box does it once a frame, never at a key.** The box is fitted to what is written in an animation
  frame, by reading first and writing its height only where the words took more (`fitted.ts`, with its cases);
  letting the height go and reading it again is only where words were taken out or put in over others. The bar
  (`useFolding` in `views/foldrow.tsx`) measures itself at once only where what folds it changed (one more dropped,
  its room, its `again`), and drawn again for anything else, in the next frame, when the page is laid out already.
  What floats over the box (`Floating` in `views/offered.tsx`) is written to and then read, once each: where its list
  was scrolled to is kept from what its own scrolling says, and the one marked brought into sight only where it is not
  the first of a list at its top.
- **Nor does it search the page.** What the keymap asks of where the keyboard is (`contextsAt` in `keyed.ts`) keeps
  the pane's boards and tables as the browser counts them, again only once the pane changed; whether a dialog or a
  menu is open is asked only where typing would quiet the frame (`quietwriting.ts`); what the reader sent is gone
  through only for Up and Down; the bar's formatting is drawn again only as what is off the bar changes.
- `composerkeys.mjs` holds it: sixty keys typed at a quick typist's pace into a short channel, a long one, a thread
  and the long one with names and with emoji offered, the browser slowed six times; each key's keydown to the frame
  after it painted, held where the machine was quiet, and the layouts of the page a key, held always.

## Changes made in turn

- A change to something the daemon keeps whole is computed from the thing as it is when the
  change is made, never as the page drew it, and changes to one thing are made one at a time
  (`InTurn` in `ui/src/inturn.ts`; for a table's views, `Change` and `changed` in
  `ui/src/table.ts`, used by the board's page and `useViews`).
- So a change is a function of the thing, run when the previous change has been answered, and
  handed what that answer returned.
- A reading asked before a change was answered and arriving after it shows the old state and is
  not kept (`InTurn::read`); it is read again.
- Something new that saves a whole from switches that each change a part of it does the same.
- A change drawn at once, before it is answered, stays drawn while it is on its way: whatever is
  said of the thing meanwhile is drawn with the changes not yet answered made over it (the side
  panel's arrangement: `drawnOver` in `ui/src/arranged.ts`).

## What is sent, on its way

- **Something sent is drawn where it lands at once, and never twice** (cards 1243 and 1247; the owner: an indicator "so
  people don't just think a false send was made"). A page's reply, a channel's message, a thread's, and what is said on a
  card, a row, a mockup, a design's pin or a few words of a document are each handed, as they are sent, to the one place
  that holds what is on its way (`OnWay` in `ui/src/onway.ts`: `repliesOnWay`, `messagesOnWay`, `commentsOnWay`), and
  drawn faint where they will land, saying *Sending…* where their time will be (over the end of the first line of a
  message that carries on from the last, which has no line of its own: `.sending-over`), until what is read there holds
  them. Which read thing is which one on its way is `ui/src/sending.ts`, with its cases: by the id the daemon answered
  with, or before that answer (the reading may come on the event first) by who said it, under what and in which words,
  kept after the last thing read there as it was sent; each thing read is taken for at most one, so the same words sent
  twice are two. What draws a place asks `still(place, read)` as it draws and tells `seen(place, read)` once it has read
  (`useJourney` does it for a record's history), and the one read back takes the place of the one on its way, in the same
  place, in the same drawing. How each kind is drawn is `messagesending.ts` and `commentsending.ts`.
- **A box that sends holds its button busy and takes refusals back** (`useSender` and `Refused` in
  `views/sendingbox.tsx`): Send, Post, Say, Reply, Answer and Comment say so (`aria-busy`, and their words where they
  have words) and send nothing more while it is on its way; the box is emptied at once; one the daemon refuses is taken
  back out, its words back in the box before anything written there since (`wordsBack`), with what the daemon said under
  it until the next is sent. A box gone meanwhile (another channel shown) keeps the words as what is being written there,
  and the sentence is told as any failure is. Who is here on a card counts whoever is saying something on it from the
  moment it is sent (`CardHere`), so that its line coming does not move what is under it.
- A check that sends something and then reads it waits for nothing to be on its way first (`.message.sending`,
  `.journey-spoken.sending, .comment.sending`, `.topic-reply.sending` detached): found by its words, the one on its way
  is taken, and goes as it is kept. `messagesending.mjs` and `replysending.mjs` hold the rest.

## Running things and step output

- The id of something running (`in_…`) is drawn by one component wherever the client writes one
  (`Running` and `WithRunning` in `ui/src/views/running.tsx`, over `ui/src/running.ts`): the id
  with its blueprint and key, both pressed to open it; inside something already pressable, plain
  words (`plain`). What an id refers to never changes, so it is read once and kept; one the
  daemon says is missing is shown as gone. A tab of something running is titled the same way
  (`tabTitle`).
- Something new that shows what a step gave, or names a process, passes the text to
  `WithRunning` or the id to `Running`, never writes the id itself. A word that only starts like
  an id (`in_place`) is not one (`parts`, with cases).
- A step's output is shown from what the daemon sent with the run (`Step.output`), as a line
  (`brief` in `ui/src/gave.ts`) and whole on a press. Nothing more is fetched to show it: output
  is stored with secrets already removed, and a second way of reading it would need the same
  care. The output column appears only where some step has output.
- A run the reader may not be told the trigger of arrives without step output and its logs are
  refused (`kept_from`); the page says so above the steps (`keptFrom` in `ui/src/gave.ts`) and
  offers no log.
- **A run's page shows its steps as a graph beside their list** (card 930; the owner, 2026-12-04, beside a GitHub
  Actions run; since card 975 the graph is a layout of the steps' table, its first view, as a board or a chart is a
  layout of a table's; `views/rungraph.tsx` over `rungraph.ts` with its cases): at the left the steps as a list, each its mark
  of how it stands, its name and how long it took, one that stands for many (`row-`) with each of them under it; the
  main room a canvas (SVG, nothing added) with each step a node (its mark, name, action and time) and an edge from each
  to what it needs, left to right in the order they can run. The nodes are its process's steps laid out (`boxesOf`),
  lit by the run. A behaviour decides one step at a time and says no needs, so where the graph of what it ran says none
  (`needs` edges), a step needs the column before it and the columns are the run's own: one that began before the
  column before it had ended ran beside it and is stacked in it. A step laid out that the run never came to is drawn
  faint and dashed, beside the step that ran in its place (`had`, where `std/fill`'s row was new, beside `row`), else
  after what it follows; a failed one in the colour of what is wrong. The canvas fits the graph as it opens and as steps
  are added, until somebody moves it (never below half its size: past that it is panned to); a drag or the wheel pans
  it, Ctrl or ⌘ and the wheel zoom about the pointer, and its corner has +, − and Fit. A node or its line pressed is
  chosen in both and opened in the drawer: how it stands, its action, how long it took, its desired state and whether
  it was reached (`StepAbout`), what it received and gave, its log, and a call's own run, linked to its page
  (`ChildSteps`). The list goes by the arrows and j and k, Enter opening a step. It is drawn again as the page reads the
  run again on `run.*` and `step.*`, and on no timer. The page has one row of views (card 975; the owner,
  2026-12-05: two rows of tabs on one page was one too many): the steps are one table with the row of boxes over it as
  the run's summary (its row held, unseen, while its steps laid out are read, so nothing under it moves as it comes), and its views begin Graph, laid out by the page's own graph (`own` of `Laid`), then All steps,
  laid out as a table. Others are made with + and laid out by the Layout menu like any table's; laid out as a graph, a
  view draws the steps it shows and no others (`shownBoxes`). Which view shows, and the views made, are kept in this
  browser as a list's are (`client.view.@.@steps`, `listviews.ts`); a call's own steps opened in its row are a table of
  their own (`@called-steps`) whichever view shows. `rungraph.mjs` checks it.
- **A run's page is a table of its steps, each saying what it made** (card 899; the owner, 2026-12-04: "we need
  to make it more clear whats going on here"; `views/pipelinerun.tsx` over `steprows.ts`, `made.ts` and `staged.ts`).
  Its head says how it went and names the rows it wrote, each opened over the page in the drawer (`openMade`; Ctrl or
  the middle button in its table's tab). Its steps are one table laid out by the one table view (`listTable`, views
  kept in this browser), a row each in the order its stages run, a task's steps set in under it, a stage not come to
  as a row that has not begun: Step (what it says it is for, its key beside it, `runsaid.ts`), Status, Action (what
  its blueprint decided it as, or its text says; a call with what it calls), Started, Took, and **Made**: why it
  failed, the row it wrote (`Added row shop-builds-4 ›`, a link, where its output is a row the daemon handed back:
  added where the row was made once the step began, changed where written then), what a call's blueprint answered,
  else what it gave in a line, each part by its name and nothing of what is empty (`madeOf`, with cases). A row
  opens in place (`within`, `opens` of the table) only where there is more to it than its line: what it gave whole,
  why it failed whole, what it wrote to its log where it wrote anything (`logged`, which a run read alone says of
  each step, so that no log is read to learn it; a step heard writing as it goes is opened then), and a call's own
  steps, a table of their own (none past `DEEPEST`). The step whose failure is the run's is marked, brought into view
  and open as the run is first read. Which rows are open is kept by the tab (`openedAs`). A run with no step says how
  it ended and what it answered (`noStepsSaid`). It is drawn again as `run.*` and `step.*` say something of it, and
  on no timer. Since card 930 it is the run page's Table, beside the graph. `pipelines.mjs`, `failedrun.mjs` and
  `returned.mjs` check it, each keeping Table as the run's view.
- **Over a run's steps, its process's steps laid out** (card 904): a row of boxes, each lit by how the run came to
  it (`laidout.ts`, from `GET /api/processes/{id}/steps`): as its blueprint lays them out (`steps` of its meta), else
  learned from its runs; one never decided hollow, one nothing lays out where it began. Nothing is drawn there until
  the layout is read. A step's row opens under three heads: Received (what it was handed, kept once it ended cut to
  what the factory keeps, and for the run's first step what set the run off: `received.ts`), Gave and Log.
- **Each step says what it is meant to reach, and where it stands** (card 904, M1): a run read alone hands each
  step's `track` (`runs::track`, worked out before what is kept from a reader is taken away), drawn as the steps'
  Desired (its blueprint's words, else the runner's own: ended, the called run ended, the process running, waiting;
  none to a reader the run is kept from) and Track (reached, not reached, on track, stuck, running, waiting, failed,
  skipped, cancelled) columns, each only where some step says it. A step said on track becomes stuck at its
  `stuck_at`, which no event says: the page draws itself again then (`nextStuck`), its one timer.
- **A process's page is its lead and tabs of tables** (`views/processpage.tsx`, card 904): Runs first, Steps,
  Triggers, Settings and Versions. The process of a pipeline that fills a table gathers that pipeline's rounds on its
  Runs, as its pipelines list them, since a pipeline's rounds are runs of more than one process until they are one's.
  A table's Automations name each process that feeds it, by its name and nothing else, opening its page, which the
  path over the table's place names by what the process does. Its Triggers say what it hears as its own settings fill
  what its blueprint writes for it (card 928; the owner: "should say the event it hears", not `${params.topic}`): the
  daemon fills each `on`, `at` and `where` of the meta it hands with a process (`GET /api/processes/{id}`) as the runner
  fills what a handler hears (`runs::holes::hears_filled`), and says in `unfilled` why one could not be; `saidOf` in
  `behaving.ts` says that plainly, and says a hole nothing filled (a blueprint's own page) in words, never as written.
  `behaving.mjs` and `fedby.mjs` check it.
- **A value read as JSON is shown Raw or as a tree, and copied in the form wanted** (`views/jsonview.tsx`, card 973;
  card 1084, the owner: "copy should also be available here as json or xml"): a step's Received and Gave, and any other
  value read as JSON. Copy gives its JSON with one press, whichever way it is shown; the small menu beside it offers
  Copy as JSON, YAML, TOML, XML and CSV, worked by the keys as the client's other small menus are (`menukeys.ts`). The
  forms are written by hand, with no library, in `copyas.ts` (cases in `copyas.test.ts`). A form that cannot say the
  value is offered disabled, with why under its name and as its tip, and copies nothing: TOML needs a table at the top
  and has no null, so a key that is null is left out and the menu says how many (an absent key is how TOML says
  nothing), but a null in a list disables it (leaving it out would move what comes after it); CSV needs a list of
  rows, objects whose values are no objects or lists, its header every key in the order first seen; XML's root is
  `value`, a key that is no XML name (or is `item`, which a list's items are) an `<item key="…">`. `copyas.mjs`
  checks it.
- **A part read as it is drawn holds its place** (card 912; the owner: "a loader for the automations being retrieved
  here because the block shifts around"): until its answer comes, it draws the words it is usually filled with,
  hidden, so that it is the size it will be, with a quiet bar over them that comes once reading has taken a moment
  (`.held-place`, `held.css`), and says it is busy (`aria-busy`). The Automations panel holds the line of what feeds
  the table and what is said of its automations so (`HeldLine` in `views/rowsource.tsx`, `views/automations.tsx`):
  nothing in it moves as they come, which `automations.mjs` checks by boxes with the reads held back.

## A file of this machine in a tab

- A file a table's cell names that is no project's opens in a tab of its own (`{ kind: 'machine',
  path }`, `views/machinefile.tsx`), titled by its file's name, with where it is whole under it.
  Its address is said as addresses were before they were paths (`/#/machine/<path>`), so that no
  word is kept from projects for it.
- Its last part is read first (`GET /api/machine/file`, 64 KB), in letters of one width; Read
  the … before reads 256 KB more before it. What the tab holds is put together by `held` in
  `ui/src/machinefile.ts` (with cases), at most four million letters, the far end let go of.
- It is followed while open: the browser follows `GET /api/machine/follow` by itself (an
  address made with `shown`), which says the file's size at once and as the system tells the
  daemon it changed, and the tab reads from where it had read to (`from`), one reading at a
  time; a size smaller than what it read means it was begun again, and its last part is read
  again. Nothing is looked at on a timer. The tab is kept at the end while it is read there, and
  stays where it was scrolled back to until **Jump to end**. Only a scroll up leaves the end: a box
  made shorter under its end (the drawer laid out again before the scroll that put it there is told)
  is followed back to it (a `ResizeObserver`, and `lastTop` in its scroll), which `buttons.mjs` held
  one run in ten to otherwise under a crowd.
- Finding is its own, not the code editor's: a box in its head (Ctrl+F in the tab), Enter and
  Shift+Enter or the arrows for the match after and before, round from one end to the other,
  how many and which is shown said beside it; matches are marked in greys of the theme, at most
  `MOST_MARKED` near the one shown.
- A path the daemon refuses shows the daemon's sentence (in no folder: where to add it); a file
  that is no text says so, and nothing of it is shown. A file gone from the disk is said plainly (`refusal`), and so is
  one taken away while it is read: its follow ends, and a reading of it is answered as not there.
- **Wrap** has long lines wrapped (`white-space: pre-wrap`), for every file opened after while the page is open;
  **Copy** copies what is read of it. The same view is drawn in the drawer by a button's press (`drawn`: the path in
  place of the title, which is the drawer's; *Buttons* in `client-tables.md`).
- Another word sought begins again from no match as it is typed (`seek`), never by an effect after the page is drawn:
  under load such an effect ran after an Enter pressed at once, and undid it.

## Pages, code blocks and path links

- A page shown whole (`WholePage` in `ui/src/views/file.tsx`) is in a frame that allows
  `allow-same-origin` and nothing else, so the client can measure it. It must never also allow
  scripts: the two together would make the document's content a script of the client's own.
- A block of code in somebody's words is drawn in one place (`CodeBlock` in
  `ui/src/views/codeblock.tsx`) with a Copy button at its top right. Where blocks are is one
  function of the text (`partsOf` in `ui/src/codeblocks.ts`, with cases): fenced, or indented
  four spaces or a tab after an empty line. Under a list item, code is four further in than the
  item's words; a line only as far in as those words continues the item, which `Prose` draws
  inside the item.
- `Prose` calls it for every message, thread, turn and note; anything that draws somebody's
  words another way passes them to `WithCode`. The block keeps a column at its right as wide as
  the button, so the button covers no text and nothing moves; the button's label is drawn from
  `data-word`, so copied or selected text does not include it. A document in its own frame has
  none.
- A project file named in somebody's words is a link that opens it as a tab (`pathPieces` and
  `asked` in `ui/src/pathlinked.ts`, with cases; drawn by `views/pathlink.tsx`), in code spans
  and code blocks too. It belongs to the project the words are of (`WordsOf`: a channel's; a
  record's by the project its id starts with, `OfRecord`), or to the one named before it with a
  colon (`shop:docs/x.md`).
- It is a link only where the page knows the file exists and the reader may read it: from the
  project trees the page has read, and otherwise by asking the daemon once per page (`GET
  /api/projects/{id}/file?path=…&head`, which returns the entry and nothing of its content,
  refused as reading would be: `ui/src/pathsknown.ts`), at most `MOST_ASKED` per piece of text.
  A path the page does not know stays plain text.
- A commit of the repository of the project the words are of, named by its id or its first seven
  letters or more (`Landed on release at 8f340d97`), is a link that opens it on the project's Git
  page (`commitPieces`, `commitsAsked` in `ui/src/commitlinked.ts`, with cases; `CommitLink` and
  `withCommits` in `views/pathlink.tsx`), wherever a path would be one: `withPaths` draws both, and
  `useAskedPaths` and `PathsIn` ask for both. A word is one only where the daemon said it is a
  commit there: every word of hex drawn in a moment is asked of it in one request for each
  project (`POST /api/projects/{id}/git/commits/known`, `ui/src/commitsknown.ts`), kept for the
  page's life. A word of hex that names nothing, names a branch or names something that is no
  commit stays words; so does one of no project's words. A commit the page already has from the
  daemon (where a branch named in a card's Details is, `cardtabs.tsx`) is drawn as `CommitLink`
  without asking. `ui/scripts/commitlinks.mjs` checks it, and `contested.mjs` the branch's.
- Something new that draws somebody's words says whose project they are of with `WordsOf`.
  `ui/scripts/pathlinks.mjs` checks it.
- A project's `.html` file pressed anywhere (the Repo tree and page, a path link, a link in a
  document, a topic or a message, a README's link) opens as the page run, the `page` tab
  (`asOpened` in `ui/src/tab.ts`), never as its text: its source is the `file` tab of the same
  path, reached from the page's bar. An address names what it says (`/<project>/repo/<path>` the
  file, `/<project>/run/<path>` the page). Something new that opens a project's file by a press
  goes through `asOpened`.
- A page run is in a frame with `sandbox="allow-scripts allow-forms allow-modals"` and never
  `allow-same-origin` (`LiveFrame` in `ui/src/views/livepage.tsx`), from a way in asked for as it is
  drawn (`api.pageWay`). Before it runs out (`renewIn` of what the daemon says is `left`) the frame
  asks for the one it holds to be kept on (`holds`, `Ways::kept_on`): the same way in, lasting
  longer, so the frame, keyed by it, goes on running as it was (under a new one each hour a
  simulation left running went back to its start: card 703). Whenever the daemon has started again
  (`system.started`, or the stream saying it may have missed something) the one it held is gone,
  and the page is drawn anew under a new one: a way in lasts an hour, the daemon keeps none across
  a start, and a page drawn again under one that was gone came without its scripts and styles
  (`useWayIn`, which a mockup's frame uses too). Among words (`PageAmong`) it is drawn for a line that is nothing but a link
  to a page (`linesOf` and `pageOfLink` in `ui/src/livepage.ts`, with cases): by `Prose` where it is
  handed `pages` (a topic's article), and in the block editor by a widget under the line
  (`ui/src/write/livened.ts`), never written into the text. How tall a reader made one is kept in
  `localStorage` by the page and where it is drawn.

## Kinds of block in somebody's words, and pictures

- What a text is drawn as is read in `ui/src/prose.ts`: a kind of block that is a line of its
  own is one function in `STANDING` there, and a mark inside a line one more alternative of
  `MARKS`. Each kind is drawn by its case in `blockDrawn` in `ui/src/prosedrawn.ts`, which the types hold to
  every kind of `Block` there is: a new kind (a footnote, an info box) is added in those two
  places, with cases in `prose.test.ts` or a test file of its own.
- **Colours.** Words may be written in a colour of the palette, or on one, the tag colours by name
  (`ui/src/inks.ts`: grey, amber, green, blue, red, purple, rose, olive). Markdown has none, so a
  colour is kept as the one piece of HTML read, written one way only: `<span
  data-color="blue">…</span>` and `<mark data-bg="amber">…</mark>`. HTML because any other Markdown
  reader passes over it, showing the words (a stripped renderer plain, a keeping one `mark` as a
  highlight) where a syntax of our own would show stray brackets; a data attribute because what is
  kept is a name, never CSS. `prose.ts` (an alternative of `MARKS`, `INKED`) and the block editor
  (`write/markdown.ts`: marks `color` and `bg`, an inline rule `inked`, colours written outermost)
  read only that form and only those names; anything else is the text it was. They are drawn by
  theme tokens (`inks.css`), so they read in both lights; copied and pasted in the editor they are
  kept (`parseDOM` takes only the palette). The daemon's search drops them (`kernel::inked`, case
  for case with `ui/src/inkcases.json`), as `plainOf` does. Struck through (`~~`) and underlined
  (`++`, the composer's form) are marks of the editor too.
- **To-do lists** (card 924; the owner, 2026-12-04, as Notion's to-do block): an item of a list may be a thing to do,
  `checked` on `list_item` (`null` for any other item; `write/markdown.ts`), kept as GitHub writes a task list (`- [ ]
  words`, `- [x] words`) and read so by a core rule of our own (`tasks`), so the file reads plainly elsewhere. In the
  block editor (`write/todo.ts`) the item is drawn with its box (a node view); a press on it, or Ctrl and Enter in the
  item, ticks it, as a change of the document like any other (saved, sent to the room), and a ticked item's own words
  are struck and faint. It is made by `[] ` or `[ ] ` at a line's start (so `- [ ] ` too), To-do list in the `/` menu,
  the tool of that name beside the two lists (pages only: a message could not be ticked) and Turn into; Enter makes
  the next one not done, Enter on an empty one ends the list, Tab nests, and Backspace at its start makes it a plain
  item. Read where it cannot be changed (the editor read-only, or `prose.ts`, `done` on an item) the boxes are drawn
  and cannot be ticked. `todo.mjs` checks it.
- **Empty lines between blocks** (card 927; the owner, 2026-12-04, as Notion keeps empty blocks): Markdown has no empty
  paragraph, and blank lines collapse, so each empty paragraph a writer leaves between a document's blocks is kept as a
  line holding only `&nbsp;` (`BLANK` in `write/markdown.ts`), which other readers show as an empty line, and read back
  as an empty paragraph (`blanks`), as many as there were; those at the very end are not kept (`untrailed`). In a list
  or a quote an empty paragraph is nothing, as before, and a box written as a document (`kept`) still drops them: only
  a document's text (`keptDoc`) keeps them, so a page with none is written byte for byte as before. `prose.ts` reads
  such a line as an empty line, and an article of words alone keeps its lines for a reader (`.topic-doc-read > span`).
  `blanklines.mjs` checks it.
- **The bar over words chosen** (`write/barbuilt.ts`, plain DOM): Bold, Italic, Underline,
  Strikethrough, Code, Link, Text colour and Background colour (Default and the palette), Turn into
  (text, three headings, lists, quote) and Comment where the page takes comments. In the block
  editor (`write/formatbar.ts`) it shows over a selection that holds words once the pointer lets go
  and the editor has the keyboard, follows it, shows what all of it is (Bold pressed where all is
  bold), and goes on Escape (its menu first; the press is the bar's), a press elsewhere, or nothing
  chosen. Words across any number of blocks have it (Comment only within one). A topic's page is
  written in place, so its bar is the editor's; whoever may only read has none. It is fixed to the window,
  over the words' first line, under their last where there is no room (the top of what scrolls and
  what is held there, `write/heldover.ts`), inside the window across, wrapping on a phone; a menu is drawn
  only while open. `selectbar.mjs` checks it.
- A table is the one kind that takes more than its line: `tableAt` (`ui/src/tables.ts`) reads it
  from its first line for both `prose.ts` and the block editor, so that what the page draws as a
  table the editor keeps as one. It is drawn by `views/prosetable.tsx`, ruled and in a box of its
  own that scrolls sideways (`useMoreShown`, `views/wider.tsx`, marks the edge that has more, as a
  diagram's box does). In the block editor it is a node of its own (`pipe_table` in
  `write/markdown.ts`), its text as written, edited as code is and written back unchanged; `[[`
  inside it puts a link in as text, as in a box. `cannotKeep` refuses only raw HTML.
- **Any table with numbers in it can be seen as a chart, by whoever reads it**, whoever wrote it
  (a person or an agent): pointing at it, or the keyboard in it, shows a Chart button at its top
  right (always shown where nothing points, a phone), and pressed the chart takes the table's
  place, with Table one press away (`WrittenTable` in `views/chartview.tsx`, round `ProseTable`).
  In the block editor a table is drawn as it is read, Chart and all, its text shown only when asked
  for: Edit as text on it, Enter with it chosen, or `block.text` (`write/drawn.ts`; a press only
  chooses it whole, and the arrows go over it). Nothing is written into the text,
  and nothing in the words agents are asked in tells them of it: how a table is drawn is the
  reader's, kept in their browser by its headings (`chartKey`, `client.chart.*`).
- What a chart is drawn from is plain functions with cases (`ui/src/charts.ts`): a cell is a
  number as people write one (`179,632`, `0.52%`, `958 ms`, `1,303 / s`, `$12.50`, `1.2k`; a
  date, a version or a range is not), a column is numbers where every cell that says something is
  one, in one unit or in units of one kind brought to the one most of its cells use (`ms` and
  `s`, `MB` and `GB`), its unit else from its heading (`(ms)`, `Dropped %`). The first guess
  (`guessed`) is bars along the first column of words with every column of numbers a series (lines
  where the x axis is numbers going up, points where not); the controls are the kind (bars,
  lines, scatter, stacked), the x axis, the series (at most `MOST_SERIES`, eight), counting the
  rows by a column of words, and a log scale. **Series in different units are panels side by
  side, one per unit, never one chart with two scales** (`plotted`).
- It is drawn as plain SVG (`views/charted.tsx`), no library: bars at most 24px wide, rounded at
  their value and square on the baseline, a 2px gap between the pieces of a stack, lines 2px,
  points ringed with the page's colour, rulings faint (`scaleOf` and `tickSaid`: round steps,
  zero taken in for bars, powers of ten on a log scale), the x axis's name under it and each
  panel headed by what it draws. A legend is there for two series or more. The colours are the
  eight of `CATEGORICAL` (`diagrams.ts`) as `--chart-1` to `--chart-8` in `charts.css`, one set for
  light and one for dark, in a fixed order: a series' colour is its column's place among the
  table's numbers, so leaving one out does not change the others', and no colour is used twice.
  Each series has a shape of point of its own too, so nothing is told by colour alone. Pointing
  over a panel reads off the nearest place, each series there as its cell said it. Full screen
  (`fullscreen.tsx`) holds the same controls, and its panels take the room. `charts.mjs` checks it.
- A block of code keeps what it is written in (`lang`, from `partsOf`). A renderer for a
  language is one entry in `RENDERERS` in `ui/src/views/codeblock.tsx`, chosen by `drawerOf`
  (only what was set up there: a block in `constructor` is its code), and handed the block as
  its code too, and the record the text is of (`Prose`'s `attached`). A language that is a
  diagram nothing draws says so under its code (`undrawnSaid`).
- An article's boxes are blocks of code in a language of their own (`infobox`, `series`,
  `note`), so that they are text that goes through the editor and every revision with nothing
  stored beside the post. `ui/src/boxes.ts` reads them (with cases): each read is a box or one
  line saying what is wrong. `views/boxes.tsx` draws them, and is their entry in `RENDERERS`:
  where they are written (a reply, a thread's post) a box is drawn in place, and one that cannot
  be read is its code with that line. On a topic's article, `boxedOf` says what is drawn apart:
  the first note over everything (`.topic-head-note`, in `Article`), the info boxes and series at
  the side (`sideBoxes`, handed by `TopicPage` as `Article`'s `boxes`), a series with `place:
  end` after the post; the post's `Prose` is told so by the `BoxesApart` context and leaves those
  blocks out (inside the `Headed` context too, so the headings it reads and their slugs are the
  article's own; a box's lines are drawn with no `Headed`, so nothing in a box is a heading of
  the article). They are drawn from what is saved, so whoever writes sees them beside the
  editor once Edit is pressed, which shows their code. Where the boxes and the Contents stand
  is decided by container queries on `.topic-article` (`boxes.css`, `contents.css`), not the
  window's width, since the side panel takes some of it: with both, the Contents are a column
  at the left only from 1100px (800px with no boxes), folded above from there down, and the
  boxes are at the right down to 700px and above the text (under the note, over the folded
  Contents) below it. The note is a row of the article's whole width, so nothing stands
  beside it. The daemon counts their links (`kernel::topics::BOXES`), case for case with
  `linkcases.json`. The `/` menu offers them where the editor links pages (`linking`), and `[[`
  inside one puts in the link as its text (`write/linked.ts`). `ui/scripts/boxes.mjs` checks it.
- A `mermaid` block is drawn by `views/diagram.tsx`. The library is a part of its own, imported
  with `import()` the first time a page draws a diagram (some 650 kB, and a chunk per kind of
  diagram), never at the start. It is set up before each diagram, one at a time, with
  `diagramSettings` (`ui/src/diagrams.ts`, with cases): `strict`, nothing drawn by itself, no
  bomb for an error, the page's letters, laid out by dagre (the library's own first choice is
  ELK), `default` or `dark` as `data-light` says, a gantt `GANTT_WIDTH` wide wherever it is drawn
  (the library would draw it as wide as the window), and `themeVariables` from the page's tokens
  as the browser computes them (`diagramColours`: boxes, lines and words the page's; a pie's
  slices and a mind map's branches the eight hues of `CATEGORICAL`, one set stepped for light and
  for dark, then the page's greys; words on them `ON_COLOUR`). It draws again on `themechange`.
  Its SVG goes in as the library hands it (cleaned by its DOMPurify); its `viewBox` is then
  fitted to what it draws (`trimmedBox`, measured once laid out, a gantt's today line left out)
  and its width decided by `diagramWidth` from that width, the column's and the middle size of
  its words (`typicalText`): made as small as the column where it is at most `MOST_FITTED` (1.6)
  times as wide and its words stay at `READABLE` (10px) or more, else drawn as large as it was,
  opened at its left edge and scrolled in its box, the shade only at the side with more; drawn
  again as the column changes width (a `ResizeObserver`, no timer). Drawn between the two, it was
  neither whole nor readable. The same in the editor's drawing (`write/drawn.ts`), which is this
  component; Full screen draws it as large as the screen holds it whole. The box is `role="img"`, named by `diagramName` (its `accTitle`,
  front-matter `title:` or a gantt's or pie's `title` line); pressed, or Open, shows a copy as
  large as it was drawn in a `Modal` on the page's body (the article is a container, which would
  hold anything fixed inside it); Code shows the `CodeBox`. One that fails is its code with
  `notDrawnSaid` under it. Every block drawn as something other than its text (a diagram, a table,
  a box), in the editor and on a page read, is held apart (`views/heldapart.tsx`, a Preact error
  boundary; in the editor also `drawnSafely` in `write/drawn.ts`): one that throws, as it is first
  drawn or after, is its text with that one line saying why, and nothing else is taken with it. A
  throw out of one drawing used to leave the editor drawing nothing of the page (`drawnwrite.mjs`). ELK (EPL/GPL, not accepted by `about.toml`) is replaced at build
  time by a module that says so (`withoutElk` in `ui/build.mjs`).
- A picture is `![caption](attachment:<id> "side")` (`ui/src/pictures.ts`, with cases): the id
  of an attachment of the record the text is of, which `Prose` is given as `attached` (a topic's
  post, summary, answer and replies). `views/pictured.tsx` draws it by what that record's
  attachments say it is (read once per record for the page, followed by `record.attached` and
  `record.detached`): a picture or an SVG as an `<img>`, a page as a `ViewFrame`, a video or a
  sound (the kinds `mediaKind` in `context.ts` plays in a channel: `played` in `pictures.ts`) as
  the browser's `<video>` or `<audio>` with `controls` and `preload="metadata"`, another file as
  a link to save. An address of anything else is a link and is never fetched; one that cannot be
  read is a line saying so. What failed is kept with what it was tried as (`tried`): an
  attachment is tried as a picture until the record's list is read, and a film is no picture,
  so a failure as one must not make the film missing once the list says what it is. In the
  editor a player's own events are its own (`stopEvent`), so Play and its bar work; it is
  chosen by its caption or the keyboard. The daemon hands an attachment over a part at a time
  where a `Range` is asked (`served::attachments::file_of`, reading a kept copy only as far as
  that part), which is what lets a player seek a long film: without it a browser's `seekable` is
  empty and setting `currentTime` goes back to the start. A page's Details list what is attached
  to it (`PageAttached` in `topicdrawer.tsx`, the card's `AttachedPanel`), each opened in the
  `Carousel`, which plays a film or a sound. `ui/scripts/pagevideo.mjs` checks it.
- The block editor draws a picture with the same component (`write/pictured.ts`, a node view of
  the Markdown image node), and offers Side, Across and the caption in a bar over a picture
  chosen; it takes pictures pasted, dropped or chosen from the `/` menu only where it is given
  `picturing` (`views/picturein.tsx`: the record they are attached to). A reply's box takes them
  the same way (`usePicturesIn`). `ui/scripts/pictures.mjs` checks it.
- A document of a library (any Markdown file opened as a document, and a library's document drawn
  as a page, whose editor asks `useFileOfPage` in `views/pagefile.tsx`) keeps what is pasted or dropped
  in it as files beside it, in a folder named as it is (`ui/src/brought.ts`, with cases: where
  they go, the address written, what is read back as which file). Its `picturing` is
  `besideDocument` (`views/bringing.tsx`), with `files` set, and `Pictured` draws a path in it as
  that project file (`drawnAs` gives `here`); the Source's editor takes the same through
  `taking` (`editor/codemirror.ts`). Files go one at a time through `bringFile` in `api.ts`
  (a `XMLHttpRequest`, for how much has been sent), each a line among the toasts while it goes
  (`Arriving`), and one past `most_file_bytes` of `/api/meta` is refused before it is sent. The
  daemon names it (`kernel::brought`). Something new that takes files dropped on it uses
  `useDropping`, which takes only a drag of files from outside the page.
- A file that is not text opens as itself (`views/shownfile.tsx`, by `shownOf`): a picture in a
  `Stage` (`views/gallery.tsx`: Fit, 100%, smaller and larger, Previous and Next through its
  folder; its keys are heard from a layout effect, so a key pressed as it shows is its own), a
  PDF in an `iframe` of the file, a video or sound in the browser's player, anything else by its
  name with Download. A gallery is the files themselves drawn small by the browser
  (`loading="lazy"`); a check that waits for one brings each into view first.
  `ui/scripts/brought.mjs` checks it.
- A 3D model (`.glb`, `.gltf`, `.obj`, `.stl`) opens in a `ModelStage` (`views/modelview.tsx`),
  in its own tab and over a gallery alike. What is known of a model without drawing it is
  `ui/src/model/known.ts` (with cases): its kind, the JSON of a glTF, the files a glTF reads
  beside it and which are refused, its size line. What draws is `ui/src/model/drawing.ts`:
  three.js (`OrbitControls`, `GLTFLoader` with Draco, meshopt and KTX2, `OBJLoader`,
  `STLLoader`), a part of its own imported with `import()` the first time a model is opened,
  never at the start (about 740 kB, 200 kB compressed). three ships no types: what is used of
  it is declared in `ui/src/three.d.ts`, and a part of it used anew is declared there first. It
  draws only when something changes (a turn, the room's size, `themechange`), never in a loop,
  and lets go of its WebGL context when the stage goes (a canvas is made anew for each model:
  a context let go is never had again on the same canvas). Its colours are the page's tokens
  as the browser computes them (`bg0`, `line-strong`, `faint`). A model in a gallery is a tile
  with `ModelMark`, never drawn. `ui/scripts/models.mjs` checks it, reading back what the canvas
  drew.

## Themes

- A theme somebody makes is eight colours; its full list of colours is derived from them
  (`listOf` in `ui/src/themes.ts`), and a test checks that list against `themes.css`. A new
  theme colour is added to both and to `people::themes::COLOURS`. A token derived and not chosen
  is added to both alone: `--unread`, the orange that was the dot on the inbox's place of the rail (and on
  Notifications at the inbox's head) while a notification waited unread (card 760, the owner's one
  exception to no orange accents; the bell's dot until card 1255 took the bell away; worn by nothing since
  card 1293, and card 1307 made notices lines of the inbox, whose dot is grey), set in each list that ships,
  light and dark, and in a made theme by the lightness of its ground. Nothing wears it now.
  `--warn`, the same way: an amber, apart from the words and from an error's red and never the
  accent's orange, for what something went on past (a run's warning in Activity, `activity.css`).
- A switch that is on (`.switch:checked` in `table.css`, a menu's `[aria-checked="true"] > .switch` in
  `grouped.css`) is the words' colour (`--text`) with the ground's knob, as a tick is: never the accent,
  which is the inbox's notification dot, the rail's mark and a chosen tab's line alone (the owner, 2026-12-03).
  `propsdetails.mjs` reads it by its computed colour.
- **A switch stands level with its name** (the owner, 2026-12-17). Its middle is on the middle of its name's
  capitals, in a list's row (a `dt` and the `dd` holding it), a form's flag and a switch's own words. The name's box
  is trimmed to its capitals (`text-box: trim-both cap alphabetic`, `table.css`), so this holds in any font.
- A switch is sized by `--tall` whole, its width and knob too, so its knob is in its track's middle at every
  density. A browser without `text-box` (Firefox) draws the switch about a pixel under the capitals, as before.
  `switchlevel.mjs` holds it by the boxes.
- Every link of the client is the words' colour with a quiet line under it (`--line-strong`), darker as it is
  pointed at, as Notion draws them: `a` in `links.css`, `button.link` in `style.css`, and each class of a link drawn otherwise
  (`.card-link`, `.path-link`, `.page-link`, `.page-card-open`, a document's `a` inside `#app .page`, a page's
  `topic:` links, a written box's links, `.where-go`, `.inbox-page-opens`, `.toast-undo`, the threads' More). Marks
  and pressed states that were drawn in the accent (Follow, Pin, a head's tool, a menu's tick, a chosen layout or
  icon, Vim's modes, a waiting count, a search's found words, a system's avatar) are the words' colour or a grey, a
  thing answered or done `--ok`, and a blueprint's or a route's words in their code `--info` (2026-12-03). Grounds,
  tints, edges and marks are grey or the words' colour too: a focused or dragged-over box's edge (`--dim`) and the
  lines a drop is shown by (`--text`); a chosen picture's, block's, swatch's, cover's, theme's, layout's, way's or
  side's outline and the line beside a chosen series page or clock zone (`--text`); the Contents' current line; the
  code editor's caret and Vim's cursor; what is chosen as words (`::selection`, the code editor's selection, a pressed
  format, a checked option: a grey of the text's colour or `--bg3`); a file's upload progress, a visual's scrub and the
  `.bar` meter; today's day of a calendar (a ring in the words' colour, not a filled circle); someone typing (`--dim`);
  a card's path (the step it is at on `--bg3`, drawn in the words' colour); a column's set dot and the keys that choose
  a column; what is asked or answered (`--line-strong` or `--dim` edges, an answered status `--ok`); the profile
  a page is in (`.where-band`, `.where-chip`: `--bg3`); and words said on (`.commented`, `.cm-commented`, the
  highlights elsewhere: a `--bg3` ground with a `--line-strong` line under them, darker while their card is open).
  Charts keep their series' colours (`--series`, and `--info` for a spark line) and none is the accent; the first
  tag's colour is `--faint` and `--info` in equal parts, where it was the accent. The product's own mark beside its
  name, where one signs in and on the About page (`.brand-mark`, `.about-mark`), is the name's colour (`--text`),
  white on dark (card 935), as the window's icon and the tab's are; the rail's foot draws it `--dim` and the start
  screen `--faint`. Kept in the accent: the primary button, a chosen tab's line (`.slide-mark`, a view's tab, the icon
  picker's shelves), a published page's own accent
  (`page.css`), a page's design library's own accent on its buttons (`layoutblocks.css`), a theme's sample of its
  own accent in the theme panel, and the accent handed to a page drawn in a frame (`viewcolours.ts`), which is that
  page's to use. The inbox's count, the rail's waiting dot, a phone's waiting dot on its side panel button and a
  tab's edited dot are other work's (2026-12-03).
- Whether a theme is readable is one rule in the daemon and the client (`unreadable`), checked
  sentence for sentence against `ui/src/themecases.json`, which also lists the shipped themes
  (`people::themes::SHIPPED`).
- A theme may have a light version (`light`, eight more colours), worn where the system asks for
  light. Each version must be readable on its own (`unreadableEither`,
  `people::themes::unreadable_with`). The page wears `wornOf(theme, prefersLight)`; `index.html`
  applies the light list before anything is drawn (`client.theme.light`, beside
  `client.theme.colours`). In the form the light colours start derived from the dark ones and
  follow them until one is changed (`lightFrom`, with cases). Something new drawn in a made
  theme's colours uses `wornOf`, never `colours` alone.
- Colours are chosen in the client's own picker, never the browser's (`views/colourpick.tsx`;
  logic in `ui/src/picking.ts`, with cases). It is opened from a swatch (a button exposing
  `data-colour`; checks use `colourOf` and `pickColour` in `ui/scripts/picked.mjs`), floats
  without moving anything, and scrolls inside itself with Done kept at its foot. It shows Was
  and Now side by side; an area and a hue slider by pointer and arrows (`stepped`, keeping the
  hue through grey: `hsvOf`); a typed `#rrggbb` (`typedColour`); the theme's other colours and
  the shipped ones (`picks`); and the readability sentence as the colour changes. Done or Enter
  keeps it; Escape or a press outside restores it. Escape is the picker's alone.
- Themes and the chosen theme are kept with the account (`people::themes`: tables `themes` and
  `themes_chosen`, the factory's own, kept in a copy, moved with no project). Every value is
  checked where written (`checked`: name non-empty, one line, at most 60 letters; colours as
  `#rrggbb`; readable text; each look setting one of its words; at most 40 themes per account).
- **Whose themes is never taken from a request**: they are the caller's (a key's are its
  maker's). Reading takes `themes:read`, changing `themes:write`; people hold both, agents and
  older keys do not. Somebody else's theme answers as missing, even to the factory's owner.
- Whoever may manage the factory (`admin` with `themes:write`) offers one of their own themes to
  everybody and withdraws offered ones. Each change is one write that emits `theme.*` (on
  `journal::HERE`) carrying the whole theme. Events about a personal theme take
  `member:own:<actor>` (`kernel::principal::own`).
- Client: `ui/src/themes.ts` (`heardTheme`, `takenUp`, `chosenOnce`, with cases);
  `ui/src/themed.ts` reads and follows. Themes an older client kept in the browser
  (`client.themes`) are uploaded once, the first time the account's themes are read, and then
  removed from the browser.
- System › Appearance's themes (`views/themes.tsx`) draws the shipped themes, offered ones with who
  offered them, and the reader's own, and only what the reader may do. Making one and reading
  one from a file are a line of their own (`.theme-actions`), never cards among the themes.
- Any theme can be saved as a file by the browser alone (`<name>.theme.json`: `version`, `name`,
  `colours`, and `light` and `look` where present; a `look` makes it version 2) and read back as
  the reader's own through the route that makes one (`ui/src/themefile.ts`, with cases). An
  unknown version is refused, saying which.
- Something new of a person's that should follow them to any browser is kept the same way, with
  what they hold checked and nothing taken from the request.

## Looks: letters, size, density, corners

- A theme may also set a look (`look`): `letters` (`serif`, `humanist`, `mono`), `size`
  (`smaller`, `larger`, `largest`), `density` (`compact`, `roomy`), `corners` (`square`,
  `round`), each optional, `usual` meaning nothing set. One list in both
  (`people::themes::LOOKS`, `LOOKS` in `ui/src/looks.ts`), one sentence for what is not a look
  (`unfit`).
- Each setting is one CSS measure (`lookOf`): letters are `--sans`, a stack of system fonts in
  `looks.ts` (`STACKS`); **nothing is fetched for them**. **Every font size in the style sheets
  is so many pixels times `--size`**, every corner so many times `--round`, row and control
  heights so many times `--tall` (`--size` and `--density` combined, in `themes.css`), and the
  spacing in most of a page goes by `--density`. `looks.test.ts` checks no font size or corner
  is written outside the look, except a graph's tiles.
- Write a new font size as `calc(<n>px * var(--size))`, a corner with `--round`, a row or
  control height with `--tall`.
- Under a finger and in the phone layout, nothing is shorter than usual whatever the look
  (`--tall` in `phone.css`). Something sized so its content fits on one line (the Tools panel's
  default width) grows with text size.
- A touch screen wider than a phone (a tablet, 761 px and up) keeps the desk's layout and is at
  least as roomy as Roomy (`--tall` at least 1.25), its rail's places 44 px. What a finger presses
  most on a page (its own tools, a drawer's ways on and back, a view's Filter, Sort and search, a
  token's value, the inspector's fields) is 44 px each way under `(pointer: coarse)`, in the
  component's own sheet, as a plain `44px`: a finger is as big whatever the look. Elsewhere the
  phone's floor holds: a button 34 px tall, a line of a menu or a list 40. On a phone no button
  column is held at a table's right edge: each scrolls with the rest at its full words, holding
  them being a desk's (`buttons.css`); a row's Open is an arrow alone, 44 px, at the end of its
  title, named "Open <title>"; and a cell's dropdown is as wide as the screen under its cell
  (`phone.css`). `phonedesign.mjs`, `phonepipes.mjs` and
  `phonetables.mjs` hold these by the boxes (`touched.mjs`).
- Every font stack ends with the systems' emoji fonts (`EMOJI` in `ui/src/looks.ts`, `--sans`
  and `--mono` in `themes.css`, checked by `looks.test.ts`); a stack an older client stored is
  worn with them (`withEmoji`, `wearLook`).
- The page wears a look as it wears a made theme's colours (`wear`, `wearLook` in
  `ui/src/wearing.ts`), applies it before drawing from what the browser kept
  (`client.theme.look`, read by `index.html`), and in the form wears each setting as it is
  chosen, going back however the form is left.
- A check is told a look by one variable (`LOOK="size=largest density=compact"`, see
  `client-checks.md`). Where a layout breaks at a look, fix the layout, not the look.
- **A select is a field** (card 854, `select` in `style.css`): the same box as the text field beside it (height,
  border, corners, background, padding, text size), its own small caret drawn by the page in the muted text's grey,
  the menu still the browser's. A field's text is its own size (13px times `--size`), never the smaller size of the
  label it sits in. A rule that gives a select another background says `background-color`, or the caret goes; one
  that gives it less padding at its end gives the caret room again (`design.css`, `designlibrary.css`). No select is
  given a height of its own beside fields of another. Checked by `ui/scripts/selectlook.mjs`.

## Appearance: what is read, and light or dark

- Beside a theme and its look, each person keeps how what they read looks (`people::appearance`,
  scopes `themes:read` and `themes:write`, event `appearance.kept` to them alone; client
  `ui/src/appearance.ts` with its cases, `appearancekept.ts`, `appearancecases.json` held by both):
  `text` (a look's sizes), `width` (`standard`, `wide`), `colour` (`automatic`, `light`, `dark`),
  `contents` (`shown`, `hidden`: a long topic's Contents beside it, or hidden until asked; a setting
  kept before it was a word reads as `shown`), `typeface` (`sans`, `serif`: the letters of an
  article and a library's document; a setting kept before it was a word reads as `sans`) and
  `folds` (`boxes`, `chevrons`: how every tree of the side panel shows what folds, *Tree folds*; a
  setting kept before it was a word reads as `boxes`) and `page` (`left`, `centred`, `full`: where the
  reading column stands in the room its page has; nothing until it is chosen, `UNCHOSEN` in the client
  and left out of what is kept, so that each page stands as it always did for whoever never chose) and
  `rows` (`25`, `50`, `75`, `100`, `off`: how many rows a page of a table shows where its view says
  nothing of it, *Rows per page*, in System alone; `client-tables.md`, *A view read a page at a time*;
  a setting kept before it was a word reads as `50`) and `properties` (`shown`, `hidden`: a document's
  properties in the panel at its page's right, shown or hidden by its toggle and `page.properties`, and in
  Settings; a setting kept before it was a word reads as `shown`; `client-tables.md`) and `writing`
  (`fades`, `stays`: whether the tabs and the rail fade away while somebody writes, *While writing*, in
  System alone; *Writing quiets the frame*, below; a setting kept before it was a word reads as `fades`)
  and `links` (`drawer`, `browser`: where a link to somewhere outside opens as it is pressed, *Links
  open in*, in System alone; Ctrl or Cmd with a press opens it the other way; `views/articledrawer.tsx`;
  a setting kept before it was a word reads as `drawer`) and `attaching` (`5`, `10`, `25`, `50`, `off`: how many
  files pasted, dropped or chosen at once are attached before the reader is asked first, *Ask before attaching*, in
  Settings alone; `views/attachmany.tsx`, card 1184; a setting kept before it was a word reads as `10`).
- A page that is read wraps its reading column in the class `reading-column` (`READING`) and offers
  Aa's six in its head, one line each: a topic page and a library's document as For you, the first group
  of its drawer's Details under the gear (card 1485, `ForYou` of `views/designpanel.tsx`; in the Design
  panel from card 1221 until then, whose button Design stands in Aa's place, Alt+Shift+B, the command
  `page.design`, `pagedesign.ts`), any other (the inbox's page, a file's) as `<Appearance />`
  (`views/appearance.tsx`), as does a page peeked at in the drawer, its Text alone. The panel is the
  page's drawer at the pane `design` (no tab of it, `topicdrawer.ts`); its This page is Details' Page
  rows (`PageRows`, `topicpagetab.tsx`), the Web page switch first, which puts `data-web` on the page
  (`designpanel.css`: the column as wide as `page_width` says, sections edge to edge, columns as
  cards); its Preview puts `data-preview` on it (the article 390 or 768 wide, a container, so the
  columns' container query lays them out as there); while it is open (`data-designing`) a press on a
  layout block chooses it by its id (`blockPressed`), a block with none given one by its editor
  (`askBlockNamed`, `write/blockmarked.ts`). Wide sets `--column` there to `--wide-column`; a text size sets `--size`
  (and `--tall`) there alone, from `--read-size` (`appearance.css`); Serif sets the letters of an
  article read (`.topic-page[data-shows="article"]`: its text, headings and title) and of a
  document's editor to `--read-face`, `STACKS.serif` (`readFace`, put on the page by `wear` and by
  `index.html` as the size is), what is pressed keeping the page's own. Standard, the usual size
  and Sans change nothing, so a page nobody touched reads as it did. Page, once chosen, puts
  `data-read-page` on the page (nothing chosen puts nothing, and the menus mark none of the three): Full width sets `--column` to `100vw`, so the
  column is the room less what stands beside it, and leaves a card's room at its right while the
  article has comments on its words (`.topic-article[data-margined]`); Centred gives what is under
  a topic's top row (its icon, title line, article, sections) `--inset`, worked out by the stylesheet
  from the page's width, the column, the Contents at its left and the boxes or a card's room at its
  right, so that the column's middle is the page's where there is room for those. A page stands at
  the left until Left, Centred or Full width is chosen, a library's document as any page since card 735
  (it stood in the middle of its own page before); a Markdown file of no library in the middle. The page beside an open drawer is the
  narrower by it, and the column is placed in what is left; at a phone's width the three read the same (`pagewidth.mjs`). System has the same six,
  and Tree folds, which is the whole side panel's and so is not offered from a reading page's head
  (`settingsOnly`): Chevrons put `data-folds="chevrons"` on the page (`wear`, and `index.html`
  before anything is drawn), which `Twist` and the Pages tree go by; Boxes put nothing.
- Light is one mark on the page, `data-light`, put there by `wearing.ts` from the system and the
  choice (`lightWorn`), and before anything is drawn by `index.html` from what the browser kept
  (`client.appearance`). `themes.css` and anything else with a light colour go by `:root[data-light]`,
  never by `prefers-color-scheme`; the one exception is `page.css`, which a published page uses with
  no client. A view in its box is told the same (`viewframe.tsx`).
- Less movement is one signal, `lessMotion` (`still()` to ask it) in `ui/src/reduced.ts` with its cases (card 1317):
  what moves from code (tabs settling, the mark of a row of tabs, a row scrolled smoothly, a card flown to its column,
  a pane or the loading screen fading, a strip of pictures scrolled) reads it, and it follows the system's setting as
  it is changed while the page is open. Nothing else in the client asks `prefers-reduced-motion` itself
  (`reduced.test.ts` reads the sources for it); the style sheets' `@media (prefers-reduced-motion: reduce)` rules
  ask it in their own words, as they always did.

## The factory's own stylesheet

- `styles/custom.css` of the application project (`shaped::styled`) is worn by every page, for
  everybody signed in who reads themes (`themes:read`): `ui/src/ownstylekept.ts` reads how it stands
  (`GET /api/parts/css`) once the stream is there, follows `part.style`, and puts the sheet's text
  (`GET /api/parts/style`, `204` for none or off) in a `<style id="own-style">` at the end of the
  body, after every style of the client's, including those an editor adds to the head later.
  Saved by anything (the client's editor, `mw file write`, an agent, another program), it is worn
  at once with no reload; the plain values are `ownstyle.ts`, with cases. A read of how it stands
  that a `part.style` overtook on its way is not drawn over what the event said (it is read again),
  and the sheet's text is read once more where the browser dropped it (`sentOnce`): either, under
  load, left the page wearing nothing until the next save.
- It is the factory's alone: nothing of it ships, so an upgrade never writes or merges it, and
  nothing refuses it. A sheet that breaks the client is left out of every page by `mw part css off`
  (or Off in System › Appearance, which says a custom stylesheet is in use, with its file and the
  switch: `views/ownstyle.tsx`), and out of one window by `?nocss` in its address.
  The factory's own loading screen (`start/booting.svg`, *Starting, and the daemon away*) goes with it.
- What it names beside it by a path from where it is (`url(hud.png)`, `url(../art/x.svg)`) is made
  an address of the daemon's as it is served (`shaped::sheet`): `GET /api/parts/style/file`, a
  picture or a font of the application project and nothing else, inert by itself, carrying the
  page's `by`. What it names elsewhere (an `@import`, a font, a picture, a cursor, a mask by an
  address) is refused by the page's policy (`served::client::CLIENT_POLICY`, unchanged): nothing
  leaves the machine. `ownstyle.mjs` checks all of it.
- What the client does that such a sheet meets: the side panel's list (`.nav`) scrolls
  (`overflow: auto`), so a 3D transform of a row is drawn flat in it whatever `perspective` the
  panel has; a sheet that bends rows gives each its own (`transform: perspective(420px) ...`).
  A line of the panel out of sight has `content-visibility: auto` while an edge is held
  (`folding.css`), which contains its paint but leaves its own transform and a scroll-driven
  animation on it alone. The desktop
  window's WebKit may not tie animations to scrolling (`animation-timeline`), so a sheet that does
  keeps that inside `@supports`.

## Tags

- A word drawn as a tag (an option of a choice, an item of a list such as a card's label) is one
  component, `Tag` in `ui/src/views/tag.tsx`, in the colour its field declares for an option that
  says one (`hues.ts`), else the one its name comes to (`colour` in `ui/src/pills.ts`): one of eight,
  the same everywhere, stored nowhere. The eight are theme
  colours and two mixed from them (`.tag-1` to `.tag-8` in `style.css`), so made themes have
  them.
- `pills.test.ts` checks every theme, dark and light, for readable words on each tint and eight
  distinguishable colours. Something new that draws such a word draws a `Tag`, never its own
  badge. Colours chosen per label of a list are not built; if built they belong in the field's
  declaration, not the browser.

## Elevated access

- What is held only for a few minutes after somebody confirms it's them
  (`docs/working/security.md`, *Elevated access*) is drawn in the page's
  neutral colours, never the accent or a warning colour: it is a state
  somebody is in, not an alarm (`ui/src/views/elevated.tsx`).
- A refusal of kind `elevate` is answered in `call` (`ui/src/api.ts`) and
  nowhere else: the page asks *Confirm it's you* (a password where the
  account has one, else a code for a terminal on this machine), then asks
  what was refused once more. Something new asks through `call` and gets
  this for nothing.
- While elevated, a line over the side panel's foot says how long is left
  (*Elevated · 8 min*), with End; how long is left is worked out on the
  page's clock (`ui/src/elevate.ts`), so it is drawn as over the moment it
  runs out, and the daemon's `identity.elevation.ended` reads `/api/me`
  again.
- What is offered is what `scopes` and `held_back` cover together
  (`heldOnce`): a dangerous action is offered to whoever could do it once
  elevated, never hidden for want of it.

## Starting, and the daemon away

- **A quiet screen while the client starts** (card 869, `ui/src/booting.ts`, `booting.css`): the
  mark in the faint grey on the theme's ground, in `index.html` before anything of the client
  has loaded. It comes only once loading has taken 400 ms, so a quick start shows nothing of it,
  and fades out once the first view is drawn whole (`booted` in `main.tsx`); where the client
  could not start it goes at once, so that what is said of it is seen. It goes at once as the view
  is drawn, its fade beginning with the first frame painted (card 1322: two frames were waited
  first), in as much of 300 ms as it had come (`goesIn`), and takes no press as it goes
  (`.booting-going`): a press made as it fades is the page's. The mark is still (card
  987). An animation of it is kept ready in `booting.css` and drawn only on a screen that says
  `data-animate`, which nothing sets today; `booting.ts` says how one goes in, and that it stops
  as the screen fades (`.booting-going`) and is never drawn where less movement is asked for.
- **A factory's own loading screen** (card 1205, `shaped::booted`; the owner: "if somebody wanted to hook in and
  create their own full screen loader would it be possible?"): `start/booting.svg` of the application project, and
  beside it, if there is one, `start/booting.css`. The daemon writes them into `index.html` as it serves it
  (`served::client::worn`, asked by `api`'s `client` route, the same for a program run from its checkout and an
  installed copy, which both serve the client's folder from disk): the picture in place of the mark in `#booting`,
  which then says `data-own` so that the mark's size and colour in `booting.css` are not worn by it (as it is, so the
  sheet reaches inside it and it may wear the theme's colours; but one that moves by its own animations, `<animate>`
  and the like, as an `<img>` of a `data:` address, since a browser begins those in a picture in the page only at the
  page's `load`, once the client's script is in, and in an image from its first frame: the sheet then places and
  sizes `#booting > img` and reaches nothing inside; `GET /api/parts/booting` says `drawn`), and the sheet as a
  `<style id="booting-own">` at the end of the head, after the client's own sheet. So it is there from the page's
  first frame, with no request of its own and before anything of the client has run; the theme's ground and scheme
  are still set before anything is drawn (card 1174), and the screen still comes after 400 ms unless its sheet says
  otherwise (`#booting { animation: none; opacity: 1 }`). It goes as the usual one does, and `booted` takes its sheet
  away with it, so the sheet is worn by nothing else. The page's policy names no `script-src`, so nothing that could
  run is let into the page: both are read and written again (`shaped::cleaned`) with only elements that draw, group,
  paint, filter or animate and their attributes, no `on...`, a link only to a place in the picture or, on an
  `<image>`, to a picture; a `<script>`, a `<foreignObject>`, an `<a>` and an animation of a link or a handler are
  left out with all they hold, each said in a sentence by `GET /api/parts/booting` (`mw part booting`); a file that is
  no SVG that can be read, or a sheet that escapes a letter outside a string (`\75 rl(` is a `url(`), is not used,
  with why. What either names by a path from where it is, a picture or a font of the application project, is put in
  the page as a `data:` address (a megabyte in all), since the page is served before anybody is known and a file of
  the daemon's would ask who reads it; any other `url()` is taken out (`none` in its place), and the policy
  (`CLIENT_POLICY`, unchanged) still refuses anything elsewhere a string names. Nothing of it ships, so an upgrade
  never writes or merges it; missing or unreadable, the usual mark; off with the factory's own stylesheet (`mw part
  css off`, System › Appearance), and out of one window by `?nocss`, which the daemon reads in the page's own
  address (`served::client::left_out`). The screen over an open page while the daemon is away
  (`views/restarting.tsx`) is the usual one. Whoever opens the page sees it, signed in or not.
  `ownbooting.mjs` holds it, the client's script held on its way.
- **What the loading screen says** (card 1310, `kernel::booting`; the owner, on the window onto WSL: "load screen
  hangs for a bit, can we include some sort of messaging like 'preparing the laser machine....'"): a line at a time
  under the mark, changing every 2.2 s, beginning at a line the daemon picks page by page. The lines are
  `start/booting.txt` of the application project, a line each (`#` lines are remarks, a blank one is passed over, one
  longer than 80 letters is left out and said by `mw part booting`, a hundred at most). Unlike the picture they
  ship: about two dozen goofy, friendly ones (`crates/kernel/src/booting.txt`), given to the workspace as a part of
  the start folder and carried across an upgrade by the three-way merge as `start/screen.toml` is (`Kind::Start`), so
  a factory changes them as it changes any part, and an upgrade's new lines reach a file nobody changed quietly. With
  no file (no application project, or the file taken away) the lines that ship are said; an empty file says none; a
  file a merge still marks says those that ship until it is put right. `served::client::worn` puts them at the end
  of `#booting` as `<p id="booting-lines" aria-hidden="true">`, a `<span style="--n:…">` of escaped text each, and
  the style that shows them in turn as `<style id="booting-lines-sheet">` before the factory's own sheet, which may
  place them elsewhere (`#booting-lines`). Each line fades in and out by an animation of its opacity delayed by its
  place, so they change with nothing of the client's run, from the first frame, and hold to the page's policy
  (`style-src 'unsafe-inline'`; no script). They sit under the mark out of the screen's flow, so the mark stays where
  it was; they stop changing as the screen fades (`.booting-going`), and `booted` takes their sheet away with the
  factory's own. They go with the stylesheet: `mw part css off` and `?nocss` say none. Anybody who opens the page
  reads them, signed in or not. The desktop window opens at once on a page of its own that wears the same mark and
  the lines that ship (`desktop::loading_page`; it cannot read a factory's file before it knows the factory), and
  asks for its link off its thread (`MW_WINDOW_TIMES=1` says how long each part took). `bootinglines.mjs` holds it.
- **Before the style sheet is in** (card 1174): a hard reload fetches it again, and until it comes
  the browser draws the page without it, filling the window by the colour scheme the page says.
  So `index.html` says the scheme chosen (its `color-scheme` meta, kept in step by `wearing.ts`)
  and puts the chosen theme's ground on the page from a list of each shipped theme's `--bg0`, dark
  and light (held to `themes.css` by `themes.test.ts`), and keeps the start's screen unseen until
  its look is there. `reloadflash.mjs` holds it.
- **The same over an open page while the daemon is away** (`views/restarting.tsx`): the events'
  stream lost (`standing`), after the same moment, saying "Waiting for the daemon", over the page
  and taking every press, until the events arrive again. A daemon that drained and stopped is not
  waited for: the page says so itself (`draining.tsx`). No spinner and no colour in either;
  where less movement is asked for they are there and gone without fading.

## The drawer

- The drawer is one element, drawn by the frame (`ui/src/app.tsx`), which also owns its width
  (`ui/src/drawer.ts`, `views/draweredge.tsx`): the width is a CSS property of the workbench,
  never wider than it. Whatever opens a drawer says what is in it and nothing about width.
- **It is attached** (the owner, 2026-12-03): flush with the window's right edge, from the
  workbench's top, under the row of tabs, to the foot, square, with no shadow and one rule at its
  left, **over the top row of the page beside it on its side, on a ground of its own** (card 1218;
  the owner, 2026-12-09: "I want the drawer to still pop out and cover that top line but make the
  page a different background colour (maybe a lighter grey from the main page's black)... just
  make it so the setting/formatting buttons apply to the drawer page"): `--beside`, a step lighter
  than the page's ground in every theme, dark and light (`themes.css`, `listOf` in `themes.ts`,
  its words' contrast held by `themes.test.ts`). Its head is its first row: the » and Open in new
  tab at its left, where what it holds is or its name after them, and at its right what it
  offers of what it shows (a link's Properties and Open in browser; a document peeked at, its own
  row, its Design a tool panel whose For you is the size of what is read in the drawer alone and
  whose This page is its own look for everyone: `drawerband.ts`, `views/peekdesign.tsx`,
  `drawerread.ts`, `appearance.css`). **The page beside it keeps its own row** (card 1241; the owner, 2026-12-09:
  "i think id like to see these right hand action buttons (Settings, pin, etc) just get resized
  with the page its on rather than duplicated onto the sideview like that"): whatever the drawer
  holds, its Details, Comments and History among it, the page's Source, Aa, Copy link, Pin and
  gear stay in the page's own top row, ending at its right edge as it narrows, and are never drawn
  in the drawer. Where the drawer lies over the page instead (a workbench narrower than 800 px, a
  split's narrow right group), that page's top row and head keep as much free at their right
  (`--drawer-over`, `data-over`, `overBy` in `drawerband.ts`, said by `cramped.ts`), so that the
  row ends where the drawer begins, a head's buttons wrapping onto a line under where they do not
  fit, as a page's top row's do: there the top row goes onto lines as on a phone, where the page is
  keeping a few words' room (`min(100%, 10em)`), since as a size container it was given none and its
  title lay under Source (card 1263); and a page's head has no padding of its own for the drawer, which
  on top of `--over` left its writing tools no room (card 1269). Card 1218 had carried a page's own row into its drawer's head,
  measured to hold the gear still (card 1166): the gear now moves with the page's edge, on its
  line. On a phone it has the screen and its head is as it was. This supersedes card 995 (the
  drawer begun under the page's action row, so that row stayed in sight: "make the drawer's top
  to be aligned below where the right hand action bars are located, then those actions are also
  in view") and card 1013 (that row carried over the drawer in a band of its own); the clash with
  the tabs that 995 answered is answered by the drawer's own head and ground. Card 971 had it from
  the window's top beside a row of tabs that ended at it, which the owner found did not feel right. The page beside it
  narrows and is never under it: the workbench takes `--drawer-room` off whatever group of tabs
  reaches its right edge (`besideDrawer` in `workbench.tsx`), at once as it opens, given back at
  once as it is put away while its still copy goes out over the room, as the Tools panel beside a
  channel does; only where the workbench is 800 px wide or more (a container query on `.main`),
  narrower than that it lies over the page as it did. Its width is as it was. Every drawer is this one element (a card's, a row's, a page's Details, an
  environment's, a log, a person), so all are attached alike. On a phone it still has the screen,
  over the page, which keeps its own width.
- **A page's own drawer says no name of its own** (the owner, 2026-12-03): beside the page that
  says it (a page's or document's Details, a file's, a live page's, the API's: whatever
  `openPageDrawer` opened), its head holds the close control alone, the page keeping its row (card 1241), and the name is the drawer's
  `aria-label`, which checks read. A page's Details have it as their first property, Title,
  changed in place as the breadcrumb renames it (`views/titleline.tsx`). Every other drawer (a
  card, a row, a person, a run) shows a thing the page behind it does not, and keeps its heading;
  so does a page's on a phone, where it lies over the whole page.
- **Its tabs give way softly** (card 871, `ui/src/panefade.ts`), and the Tools panels' too: a tab
  pressed (a click or a key), what it shows fades in while a still copy of what showed before
  (`still.ts`), fixed where it was seen, fades out over it, opacity alone, 140 ms. Nothing is laid
  out differently for it: the row of tabs and the content stand where they would at once. Only a
  press fades: a drawer opening, given back at rest, or handed other contents simply is there, and
  nothing fades where less movement is asked for. What a tab row shows is what follows it
  (`.view-tabs`, `.context-tabs`) in its parent; past 3,000 elements no copy is made and what came
  before goes at once.
- **A library's document is peeked at in the drawer** (card 872, `views/docpeek.tsx`), as
  Notion's side peek: its line or its Open pressed, the page itself in the drawer, written in place
  there (its title in its path, its properties over its text, `peekprops.tsx`, its text), with no
  drawer of its own: what that would show opens the page in a tab. The drawer's head says no name
  and offers Open in new tab; Ctrl or Cmd, or the middle button, on a line or its Open opens the tab
  at once. While it is open, another line pressed or the arrows up and down (where nothing written
  in has the keyboard; in a table, the keyboard's row) take it to that row. On a phone the page is
  opened, the drawer having the whole screen there. A row of any other table keeps its form, with its own page
  under it (card 1114, `views/rowpage.tsx`; client-tables.md, *A row's page*), and opens as a page of its own in a tab.
- **A channel's Tools panel folds away from its own row** (card 873, `views/context.tsx`): a »
  at the start of its row of tabs, the drawer's own in the same grey, its tip saying its keys as
  the keymap has them (`tools.fold`); on a phone, where the panel lies over the channel, the way
  back stands there instead.
- **It comes in lightly** (`ui/src/drawer.css`, card 874; the owner, 2026-12-03: "i just want the transition to feel
  light and flowery", after backtracking on the page following its edge): a short way from the right (`--peek-from`,
  40 px; the whole way on a phone, where it has the screen) and faded in, by `transform` and `opacity` alone, about a
  fifth of a second eased softly (`--peek`), going out a little quicker (`--peek-out`), by the style sheet's animation, no
  timer, not kept after it ends, not done where reduced motion is asked for. The page beside it is laid out once, at its
  new width, and never follows the drawer's edge; it settles as it is laid out, faded a little and back by its opacity
  alone (`settle`), over before the drawer is at rest, only where the drawer takes room beside it. The Tools panels come
  and go the same, the table's page and the channel's text settling beside them. `lightly.mjs` reads every frame. It
  stays the same element while open, so new contents do not slide in again: nothing may key it by its contents.
- **One thing at a time at the right** (card 881; the owner: "I'd prefer just one active at a time"): the drawer and a
  Tools panel beside a channel or a table are one place, the last opened the one there (`views/oneside.ts`,
  `useOneAtATime`): a panel coming puts away the drawer, and a drawer opened afresh beside the tab a panel is of
  (`drawerOpened` in `drawerkept.ts`, never one given back to its tab) puts the panel away, each going as it goes when
  somebody puts it away. `oneside.mjs` checks it.
- **Every one has one head** (`PanelHead` in `views/panelhead.tsx`, `.panel-top` in `drawer.css`, card 881): the drawer
  and a table's, a library's, a board's and the Pipelines page's Tools panel, as tall, the title in one size and weight
  on the line of the page's own title beside it, what it holds to press at its right and then the », as far in. Beside a
  page read in place, whose top row is a page's (`.page-top`: 8 px over its line of buttons, where a table's head is
  14 px over its title), the drawer's head stands on that row's line: its », its title, where a peeked page is and its
  buttons centred on the page's gear, the head as tall as before (card 1257; the owner: "the article title on the right
  with the collapse button should be up just a bit", the page's buttons left where they are). `headalign.mjs` holds it
  in a browser and in the window, at 1280 and 900, for a page's drawer at each of its tabs and a document peeked at. A
  channel's Tools panel has no title: its head is its row of tabs, the » first in it (card 873).
- Put away, it leaves the page at once. What slides out is a still copy
  (`ui/src/drawerleaves.ts`; `stillOf` and `goesOut` in `ui/src/still.ts`): same boxes and
  words, each field showing what it held (`holdsAsItStands`; never a password), inert, removed
  when the animation ends. It is not called `.drawer` (it is `.drawer-leaving`), and its content
  is in a closed shadow root, so no selector on the page finds anything inside it; only its box,
  with `data-of`. Something new that should be seen to go does the same: a still copy, never the
  live thing kept back.
- The workbench clips what is past its edge (`overflow: clip`) so nothing scrolls sideways while
  the drawer moves.
- Its body (`.drawer-body`) is a grid that scrolls, its rows auto, with room kept for its scroll
  bar whether it scrolls (`scrollbar-gutter: stable`), so that what it holds is as wide on a short
  tab as on a long one. Neither its scroll bar nor the page's beside it stands in the seam between
  them: at rest each is drawn in the ground it stands on, its thumb shown while the pointer is over
  what it scrolls (card 1215, `drawer.css`). An auto row may be squeezed to what its content may be made, which is what
  holds something that scrolls in a box of its own to the drawer's height (a file's log,
  `.machinefile-text`, which `buttons.mjs` holds to scrolling itself); so something that must keep
  its height says no `min-height: 0` (`.row-acts`, over a record's tabs: `inbox.md`). Rows made
  `max-content` (card 815, first) grew the drawer by the whole log instead.
- **Its head ends in an arrow to the right** that puts it away (Close, as Escape does), and,
  before it, the open-out mark (`signs.openOut`, the composer's widen button's), which opens what
  it holds in a tab of its own and puts the drawer away: a card on its board, a row in its form
  over its table, a table, something running on its page. A drawer is handed that page beside its
  title and body (`page` of `Drawer`, `ui/src/drawerpage.ts`); the button is drawn only where it
  has one and it is not the tab showing (`opensOut`: a card opened on its own board is not offered
  there again). Something new opened in the drawer that has a page of its own says it there; a
  person in the drawer has none yet. `reviewed.mjs` checks it.
- The drawer reports when it is at rest (`data-rest`, set by `drawn` in `drawer.ts`). **A check
  finds the drawer by that** (`drawerAtRest`, `DRAWER_AT_REST` in `ui/scripts/drawer.mjs`); a
  check that asserts no drawer looks for any `.drawer`; never a pause instead.
- **The drawer belongs to the tab it was opened beside** (`ui/src/drawerkept.ts`, through
  `drawerKeeper`). Showing another tab puts it away and keeps it; showing the tab again brings
  it back as it was (contents, its tab's drawer scope `drawerScope`, scroll), with no slide
  (`back`, `.drawer-back`). Put away because another tab is shown, it is simply gone with its tab:
  no copy of it glides out over the tab that comes (`shifting` in `drawerleaves.ts`). So switching
  tabs moves no drawer at all; one slides only as somebody opens or puts it away
  (`ui/scripts/drawertabs.mjs`, card 856). Pressing the showing tab again, putting it away
  directly, or Open as a tab, keeps nothing (`keepsDrawer`), and that one goes out as it came.
- **The drawer keeps the same short way back** (`views/drawerback.tsx`, on the trail of
  `toolsback.ts`), its line under the drawer's head. A place is what the drawer was handed, by
  itself. `drawerkept.ts` tells `drawerSteps` as the drawer comes to hold something else, before what
  its scope kept is let go of: where the last press was inside the drawer and nothing was pressed
  elsewhere since, what it held is a step, keeping what its scope held (the card's tab, what was
  typed) to be put back with it. A card gone to from a relation's menu (Go to card; a press in a
  menu opened from inside the drawer is one inside it, `pressedAt`) puts the drawer away and opens
  it again on its board, a moment after the press: the drawer put away by a press inside it is kept
  for that (`closed`). What the last step left, handed back by a way back of its own (a row's form
  opened from a card), is that step gone back on (`cameBack`). Anything else handed it, the drawer
  put away, or another tab shown, starts afresh. Alt+Left goes back in the drawer before the panel.
- A drawer of something that can be removed says how to check (`gone` of `Drawer`, `goneBy`);
  brought back, it is checked, and discarded if gone.
- The drawer's and the Tools panels' time and easing are style-sheet measures (`--peek`, `--peek-out`, `--peek-from` in
  `drawer.css`); the side panel and a card moving slide in `--slide`.
- Something that asks for many things beside a text is asked in the drawer (`Compare` in
  `ui/src/views/compared.tsx`, `Applying` in `ui/src/views/applying.tsx`). Each field is a
  label, a box, and its help, with an explicit width (`.comparing-field`; a `<select>` otherwise
  grows to its longest option); rules in `ui/src/comparing.css`; buttons at the foot
  (`.comparing-foot`). Typed values are kept outside the view (`ui/src/waysasked.ts`,
  `ui/src/applyasked.ts`).
- A dialog is never taller than the window; one with many fields scrolls, with its buttons kept
  at its foot (`.modal-foot`).

## The Tools panel and the side panel slide

- The Tools panel beside a channel comes and goes like the drawer (`ui/src/views/toolsslide.ts`,
  `drawer.css`), but takes room beside the channel. **The channel is laid out once on open and
  once on close, never while the panel moves**: opening takes the room at once and the panel
  slides in by `transform`; closing gives the room back at once and a still copy (`stillOf` with
  `whole`, `context-leaving`) slides out over it. While moving, the channel clips past its right
  edge (`overflow: clip` by `:has`).
- It slides in only when it comes to be beside a channel already on the page (`useSlid`); a
  channel drawn with its panel (tab shown again, reload) has it simply there. It reports rest
  with `data-rest`; a check that opens it, a thread, or a person there waits for `toolsAtRest` /
  `TOOLS_AT_REST` in `ui/scripts/drawer.mjs`. `toolsslid.mjs` (run by `tools.mjs`) checks it.
- Its tabs are its own, kept with the account, then the channel's pins and the reader's (*Tabs pinned
  to the Tools panel* in channels.md); the + at the end of its row is always there.
- The panel beside a table, a library or a board (`tabletools.tsx`, `TABLE_SLIDES`, *The Tools
  panel beside a table* in client-tables.md) comes and goes the same way, beside the whole page
  from the top of its area, its head narrowing beside it.
  A document has none: it is a page (card 735), its comments, details and history in its page's
  drawer (*A page's top row* in client-panels.md).
- **The panel keeps a short way back** (the trail is `ui/src/toolsback.ts`, with its cases, the
  same for the panel and the drawer; what they share on the page is `views/backline.tsx`; the
  panel's is kept by `views/toolsback.tsx`). Whatever opens something in it goes through
  `showMember` or `showCard` in the store, which tell `toolsKeeper` before and after. Pressed inside
  the panel (a name in a card's Comments or a thread, a card named in a thread, a relation's Go to
  card), what showed is left on the trail with its name, the tab inside it that showed (`data-tab`
  of the selected `role=tab`) and where its parts were scrolled (`scrollsIn`), but only where it was
  one thing (a card, somebody, a thread): a list has its own way back. The line under the panel's
  tabs (`.tools-back`, "← shop-1 · Comments", "Back to shop-1, Comments" to a screen reader) shows
  while the last step's place is what shows; it, or Alt+Left while the keyboard is in the panel or
  nowhere and nothing is being typed, puts the place back and holds its parts where they were
  scrolled while it is read again (`holdAt`, up to `HOLD` frames, ended by the reader). Opened from
  outside the panel (the channel, the inbox, an address, with no press at all) or another tab shown,
  the trail starts afresh; it is not kept over reading the page again. Which press is being answered
  is the one the window is dispatching (`eventPhase`), never a press that is over. `toolsback.mjs`
  checks it.
- The side panel slides the same way (`ui/src/views/sideslide.ts`), whatever folds or unfolds it
  (Ctrl+`\`, the head button and its stand-in, a rail place pressed again, a press beside it on
  a phone, a screen becoming narrow). All of those change `side`, and the frame calls
  `useSideSlid`, so new ways need do nothing. The workbench is laid out once each way: brought
  back, the panel slides in from behind the rail (`side-in`, `transform` plus `clip-path`);
  folded, a still copy (`side-leaving`, `stillOf` with `placed`) slides out.
- It slides only when it was folded and is brought back; choosing another rail place while it is
  out just swaps the panel. On a phone the rail and panel come in together (`side-in-phone`,
  `--side-span`; the copy is of both via `more` of `stillOf`) and the page beside them is dimmed
  (`scrim-in` on `.side-under`, `side-under-leaving`).
- It reports rest with `data-rest` on `.sidebar`; a check that folds or unfolds it waits for
  `sideSettled` / `sideAtRest` / `SIDE_AT_REST`. `sideslid.mjs` checks it.
- Nothing slides where reduced motion is asked for.

## The mark of a row of tabs slides

- The line under the tab chosen in a row of tabs, and the line beside the place pressed on the
  rail, is **one element per row that slides** to the tab chosen next (`<SlideMark />`,
  `ui/src/views/slidemark.tsx`, its plain parts with their cases in `ui/src/slidemark.ts`, drawn
  by `slidemark.css`). Every row of `.view-tab`s has one, last in its `role=tablist`: a record's
  and a card's drawer (`recordtabs.tsx`), a page's drawer (`DrawerTabs` in `pagetop.tsx`), the
  Tools panel (`context.tsx`), a table's views (`layouts.tsx`), About, Members, Activity,
  Analytics, the Git page, a told line's tabs; so have the icon and cover pickers' shelves. (The
  Design page's Canvas, Library and Site, and its inspector's Design and Prototype, are pills in a
  holder instead, the chosen one filled grey: *The library, and the page* in `design.md`.) The rail has one with `axis="y"` and the pressed
  place as what it follows. A new row of tabs puts `<SlideMark />` last in it, and the row is
  `position: relative` (`.view-tabs-list` and `.iconpick-shelves` are).
- It is placed by its `transform` alone (stretched from `BASE` to the tab's width), so moving it
  lays nothing out and draws nothing of the row again; it slides by a Web Animation of the
  transform (`SLIDE_MS`, `SLIDE_EASE`). It is told where to go, never looking: what is chosen
  changing (`aria-selected`, `aria-pressed`, by a MutationObserver of the row), tabs coming and
  going, and any tab or the row changing size (a ResizeObserver: a count that came, the window,
  the size of text). It slides only from one tab chosen to another; drawn first, coming from
  nothing chosen (the side panel put away), or following a tab that changed width or moved, it is
  put there at once, and where reduced motion is asked for it never slides. Whatever chose the
  tab (a press, the keys), it moves the same way. A row with the mark draws no line of the tab's
  own (`:has(> .slide-mark)`); a row without one keeps the tab's own line, unmoving.
- The line, the mark's and a tab's own, is the words' colour (`--text`), never the accent, and
  the tab chosen has nothing behind it: not the pointer's grey left on it once it is pressed (the
  owner, card 811: "there shouldn't be this background effect on selected tabs").
- `tabslide.mjs` checks it, frame by frame inside the page.
- **A page's own parts are super tabs** (card 1052, `supertabs.css`: Activity, Members, Analytics, About, Git, a
  process), a segmented control apart from a table's view tabs under them, **on a row of their own under the page's
  title, at its left, above what they show** (card 1101, the owner: "put the Views/Members/etc under the title / make
  the same way our other tabbed collections are setup"): `.view-head > .super-tabs` takes the head's whole width. What
  narrows the page (Activity's workspace and Running/All, Members' whose agents, Analytics' time range) stays on the
  title's line at its right, after a `grow`. `activitypage.mjs` checks Activity and Members.

## A workspace's graph

- The Graph tab (`{ kind: 'graph' }`, `/graph`, `views/graph.tsx`) draws the workspace the side panel is of: its
  wikis' pages, its projects' documents, cards and records, and what links them, read from
  `GET /api/workspaces/{id}/graph` (`topics::graph`, over `kernel::graph`), narrowed there by project and here by kind
  and title (`drawnOf` in `ui/src/graph.ts`, which counts links again among what is drawn). It is one of two routes that
  take a workspace (Activity's History is the other) (*Activity, Measurements and Agents narrowed* in `client-panels.md` says pages ask by projects):
  a wiki that is a workspace's own is no project's. It is opened by the command `graph.open` (the palette) and by
  the mark at the Pages panel's head (`views/graphbutton.tsx`, which runs the command by its id).
- **Its stage is every graph's** (`views/graphstage.tsx`, card 809): the worker's layout, the flat and 3D drawings,
  the names, the pointer and the keys are one component, handed what is drawn (`Drawn`) and what opening a thing
  does; the Graph tab gives it its kinds, filter and drawer, and a table's view laid out as a graph
  (`views/rowgraph.tsx`, *A view laid out as a graph* in client-tables.md) its rows and their relations. Each name
  not written for want of room is still said where its thing is seen (`data-cx`, `data-cy`, `hidden`).
- **Read once, followed, read again only where its shape changed.** It is read as it is shown and again, once for
  several things said together, where what is said changes its shape (`touched`, `FOLLOWED`, with cases): a thing
  or a link made or taken away of a table it drew, a field its links are read from changed, a table declared, a page
  placed, a document written, where a project is; and when the stream comes back; never on a timer. What it reads
  says, of each table it read, the field its things are called by and the fields its links are read from (`tables`,
  `topics::graph`), which is how the page tells a link changed from a new title. A new title (said in the event's
  `now`) names that thing anew where it is drawn: nothing is read, nothing is laid out again, and the canvas is drawn
  again. Anything else said of a thing (its column, who has it, a comment) is not heard. Of two readings on their way
  only the last asked is kept; one that comes back the same shape moves nothing. What was read, which thing is chosen,
  the filters and 2D or 3D are kept by the tab (`useKept`), and where each thing stood (`graph.was`), so a tab shown
  again is as it was left, still.
- **Where each thing stands** is `ui/src/graphlayout.ts`: a force simulation of our own (many bodies by a tree of
  boxes held in typed arrays, links as springs, a pull to the middle, cooling), seeded so that the same graph is laid
  out the same way, and handed where each stood when a graph read again is laid out, a new thing beside what it is
  linked to. It runs in a **worker** (`graphwork.ts`, started by `graphlaid.ts`), never on the page's thread: the
  page asks with the ids and the edges' ends and is handed where each stands as a `Float32Array`. A graph laid out for
  the first time is handed over once still, so it is first drawn settled, with `Laying out … things… n%` over the
  stage meanwhile (`data-laying`); one read again is handed over a slice (`SLICE` ms of steps) at a time as it moves,
  and stops once still. The build makes the worker a script of its own and hands it to the page as its text
  (`worker:` in `build.mjs`, made a worker from a blob), so nothing is fetched for it. `graphlayout.test.ts` holds it to
  the same positions for the same input and to linked things ending nearer than unlinked ones, `graphwork.test.ts` to
  what is handed over when; eight thousand things in 2D settle in about three seconds on the machine this was written on.
- **Drawing** is a `Surface` (`ui/src/graphdraw.ts`): flat on a canvas (`Flat`, dragged and zoomed about the pointer,
  pinched), or in 3D (`Deep`, `ui/src/graph3d.ts`, three.js loaded with `import()` the first time 3D is asked for, so
  no other page pays for it: instanced spheres, line segments, the orbit controls, far things fade into the ground).
  Each kind is drawn in a theme token (`KIND_INK`: `--info`, `--ok`, `--card`, `--agent`), read from the page
  (`lookNow`) with every shade a thing or a line is drawn in, once for each theme and again on `themechange`; never
  the accent. What is pointed at, or chosen, lights itself and what is beside it (`litOf`). Flat stamps each thing
  as a dot of its colour drawn once a theme (`dot`), a colour at a time (`kindsOf`), each edge by its ends looked up
  once (`Drawn.ends`), a thing under 1.6 px across as a square; and draws every line and thing once on a canvas of its
  own (`Layer`, in their colours, or quiet under what is lit) for as long as nothing moves, so that a frame where only
  what is pointed at or chosen changed stamps that canvas and draws the few things lit over it; 3D hands the graphics where things stand only when they moved and their colours
  only when what is lit changes. Where WebGL 2 is missing, or three throws, a sentence says so over the stage
  (`.graph-unable`), with Show it flat. The stage says what it holds and is drawn in (`data-nodes`, `data-edges`,
  `data-drawn`: `flat`, `deep`, `unable`, `none` until made; `data-settled`; `data-laying`; `data-chosen`), which
  checks wait for.
- **What the pointer is over** is found by a grid of the stage's cells (`ui/src/graphseen.ts`, `Spots`, with cases),
  made from where each thing was last seen, and is held in a ref, no state: the pointer moving draws the canvases again
  and the component not at all.
- **Names are written on a canvas** of their own over the drawing (`.graph-names`, `ui/src/graphnames.ts`), in the
  page's letters (`.graph-name`'s size) and colours: under its thing, else over it, to its right or its left, where
  it lies over no name written before it, else the same shorter (cut with an ellipsis); every name in a graph of up
  to `ALL_NAMED` things, one with no clear place at last written shortest under its thing (card 809: no thing
  unnamed); else the most linked and what is chosen or pointed at, one with no clear place left out. The whole name
  of what the pointer is over is the stage's `title`. The stage says where each was written by a hidden mark (`.graph-marks .graph-name`, `data-node`, `data-cx`,
  `data-cy`), which is how a check presses a thing.
- **The drawer**: a thing pressed, or Enter, opens the shared drawer (`views/graphinfo.tsx`): where it lives, its first
  lines (`summaryOf`, of the record read once by `GET /api/records/{id}`), when and by whom it was edited, Open
  (`pagedOf`, through `openedOut`), Links out and Links in, each going to its thing in the graph (the drawer follows)
  with a second button opening its page. The drawer reads the graph showing through `graphNow`; one the page opened
  follows the thing chosen as the keyboard moves (`ours`).
- **Keys** are the `graph` context's (`graphcommands.ts`, taken up whole in `commandspecs.ts`; heard where the
  keyboard is on `.graph-stage` and not in its box or on a button, `keyed.ts`): the arrows and h, j, k, l to the thing
  linked nearest that way (`toward`, with cases), Enter, `o`, Escape (the drawer, then the choice), `/`, `d`, `0`, `+`
  and `-`. `ui/scripts/graph.mjs` checks all of it; `ui/scripts/graphspeed.mjs` holds a graph of eight thousand
  things to its frames, idle, pointed at and while records change.

## Long lists and repeated messages

- **What is out of sight is not laid out while an edge is held** (`ui/src/inview.ts`): each
  message of a channel or thread except the newest fifty (`NEAR` in `views/channel.tsx`; the rest
  are `said-far`), each line of the Tools panel's card list and of the side panel's tree, uses
  `content-visibility: auto` then and only then (`folding.css`, `style.css`): left on as a list
  scrolled, what came into sight was drawn a frame after it got there, an empty patch, black in
  the desktop window's WebKit (`sidescroll.mjs`, `channelscroll.mjs`). A channel draws the newest
  two hundred it reads and what arrives after (`api.messages`), and is otherwise laid out whole.
  Each stands out of
  sight as tall as it was last laid out, kept by identity (`standsBy`, `useKeptSizes`), so a
  redrawn list has the same height and pixel positions.
- **A column of the board laid out in columns draws only the cards in its sight** and as much
  again above and below, at least 600 px (`views/boardcolumn.tsx`, `placed` in
  `ui/src/longcolumns.ts`), the rest stood by spacers as tall as each card was last drawn or a
  guess, so a column of eight hundred cards draws some thirty and a width change lays out those
  few. What is drawn follows the scroll a frame behind it, so the margin is what keeps every card
  in sight drawn while a column is scrolled quickly. No card is left for the browser to draw once
  in sight: with `content-visibility` on board cards, the desktop window's WebKit, drawn without
  a GPU, showed a card as an empty dark box for a moment as it scrolled in. A spacer has no
  ground of its own. Each card is drawn again only where
  what it shows changed (`BoardCard`, memoised by `same`): its row, its parts and parent, who
  has it and who said something on it, and what every card is drawn with, which the page keeps
  the same from one drawing to the next where it is (`steady`, `workedOut` in `board.tsx`). The
  card being carried is a signal the columns read and the page does not, so taking one up and
  letting it go draws the columns and not the page, and where it would go is each column's own.
  A carried card let go below every card drawn goes before the first not drawn (`data-next`).
  Before this every card of every column was drawn at each word of any card, and had
  `content-visibility` to leave out its layout; `boardspeed.mjs` holds it to a budget.
- **A board laid out in columns is read a column's window at a time** (`ui/src/longcolumns.ts`):
  each column's first fifty in the order it shows them, with every column's whole count, and a
  word that one card changed reads that card (`GET /api/board/items/{id}`) and puts it in place,
  counted where it went (`counting`, `read`; a word that it moved is still drawn as it comes,
  `cardsmoved.ts`, and a reading of one card asked before such a word does not undo it,
  `Moves.one`). The board is read whole again only where its shape changed (its columns, its
  table's views or fields), where the stream says it may have missed something, or where it is
  wanted another way: searched, held to some, gathered in bands, a column filtered, or laid out
  as anything but a board, all of which need every card and read them whole once. Until that
  reading comes, a table, a list, a gallery and a calendar draw what is in hand, and the order by
  what comes first, worked out of every card, says it is reading the board. See
  `board.md`, *A board read a column's window at a time*.
- A list kept at its foot (a channel, a thread) is put back there whenever anything in it lays out
  at another size or its own box does (`ui/src/atfoot.ts`, card 1273: a `ResizeObserver` on the
  list and on each of its children, the new ones added as a `MutationObserver` on its children says
  they came; no timer): reactions coming under a message, a picture loading, a message's late parts,
  what comes into sight at another height, the box under it growing. Before, only what came into
  sight while an edge was held was followed, and an agent's 👍 and ⏳ under what it was asked cut the
  newest message off at the list's foot. A reader scrolled up is not at the foot and is left where
  they are. A scroll the list made itself is never taken for the reader's (`putAt` in
  `views/channel.tsx`). The newest are always laid out because otherwise a burst of new messages
  drifts the list away from its foot. `atfoot.mjs` holds it.
- What lays out only in sight clips at its edges, so a message that is hovered, focused, or has
  something open over it is laid out normally (the rule in `style.css`). Something new drawn
  over a message from inside it is a case of that rule.
- Out-of-sight text is not rendered: a check reads an unscrolled message by `textContent`, never
  `innerText`.
- The Board tab of the Tools panel lists as many of a column's cards as fit and counts the rest
  (`firstOf` in `ui/src/context.ts`); "and N more" opens the board at that column.
- A table's rows are drawn a window at a time (`views/windowed.tsx`), the board's too: rows of a
  table are not boxes `content-visibility` can leave out. What a row is pointed at shows by
  `visibility`, never `display`, and no style rule says a bare element after another
  (`client-tables.md` says why; `boardrows.mjs` checks it).
- Messages are block elements spaced by margins (`.messages`), not flex boxes, for layout cost.
  `tools.mjs` drags the Tools edge over two thousand messages and three hundred cards and checks
  frame times; `TRACE=<file>` keeps the browser trace.
- **What a bot says again and again is folded** (`ui/src/folded.ts`, with cases): consecutive
  messages from the same step of the same running blueprint (`said_by`) are drawn as the latest
  with "N earlier updates" under it, kept unfolded by the tab (`channel.unfolded`). A message
  that was answered, or names somebody, is never folded away and ends the run; one a link asks
  for is never hidden. `updates.mjs` (run by `channel.mjs`) checks it.

## Cards that move

- **A card moving to another column slides there** (`ui/src/views/cardslide.ts`, over `moved` in
  `ui/src/slid.ts`), on the board and on any table laid out in columns (`ColumnsLayout`). What
  is drawn reduces to one word per arrangement (`arrangementOf`); boxes are noted before and
  read after, and each moved card slides by `transform` (`card-slid` in `drawer.css`). A card
  whose start is outside its column's clipped list flies as a still copy (`card-flying`) in a
  frame held to what is in sight of the board (`card-flight`: the board's columns within the
  window, left of a drawer lying over them), never over the page's head, the side panel or a
  drawer. Its ends are put by `flight` in `slid.ts` (card 1034): an end in a part of its column
  scrolled away is moved to that column's edge in sight, the copy faded there to as much of the
  card as is in sight (`card-fading`); with neither end in sight, or a column out of sight
  sideways, nothing flies.
- A card moved again while its copy is on its way lands first and is then flown on from there
  (`goesOn`), waiting on nothing but the copy's animation. The board draws each word that a card
  went to another column as it comes, at the foot of that column (`cardsmoved.ts`), before it
  reads itself again: a card put in Ready and taken to Doing by the fleet within the same moment
  was otherwise read once, in Doing, and never seen in Ready. A reading asked before such a word
  does not undo it.
- Nothing that only closes up or opens in its own column slides under the pointer; a card that
  went to another column slides wherever the pointer is (the pointer resting where a card was let
  go had the fleet's move of it, a moment later, drawn as a flash). Nothing slides during a
  carry, for the card let go by hand (`byHand`, the one drawing that puts it where it was let
  go), for one out of sight, or with reduced motion. A card opts in with `data-slides`; new code
  that draws cards in columns sets it and calls `useCardSlide`. `slid.mjs` and `flight.mjs` check it.

## The card form and record forms

- A card opens into one form wherever it is opened (`CardForm` in `ui/src/views/cardform.tsx`):
  the drawer beside its board (`openCard` in `views/board.tsx`) and the Board tab of the Tools
  panel, which reads what the form needs of the board itself (`useAbout`). What happens after
  save, delete or send back is the opener's (`onDone`).
- **Each part is drawn as far as the reader may see and change it**: changing a card takes
  `board:write`, and a field that requires more asks that too. A part they may not change is
  shown inside a disabled `fieldset` (`.card-fields`), and Save, Delete, Say and Send back are
  not offered. The assignee is shown with `assignedTo`, never an account id.
- What is typed in the panel's form is kept by the tab in its own part of the scope (`Part`,
  `forgetPart` in `views/returned.tsx`, `partScope`) and let go when the form is done or Back is
  pressed. Something new a card's form shows goes in `CardForm`, and so in both places; a new
  input of a card goes in `CardInputs` (`views/cardinputs.tsx`), which the form of a card being
  added draws too (`views/newcard.tsx`, see `board.md`).
  `toolscard.mjs` (run by `tools.mjs`) checks the panel's form against the drawer's.
- **A card's Details, and a row's long text field, are written in as a document is**
  (`WriteBox` in `views/writebox.tsx`, the editor in `write/boxed.ts`, fetched when first drawn):
  shown formatted as typed, with Write's Markdown shortcuts, the composer's `Formatting` over it
  (given `apply` and `offers`; underline and strikethrough are left out, having no Markdown the
  box keeps; `write/tooled.ts` is each tool as a command) and the composer's keys, and Source for
  the raw text. What is kept is Markdown: `write/kept.ts` cuts the text where its blocks begin and
  end and writes back every block nobody changed as the very text it was read from, so a body `mw`
  or an agent wrote opens and saves byte for byte, and an edit rewrites only the blocks it
  touched. A line ended inside a paragraph stays a line (as the textarea showed it), and Shift
  and Enter makes one. It is one input of the form: Tab moves on (lists nest with Ctrl and ] or
  [), the tools are reached with Alt and F10, and a `fieldset` closed round it makes it read
  only. The box hands back what it says a drawing or more late, so each value it said is held
  until the form hands it back, and only a value it never said is taken as written elsewhere.
  Pictures and files pasted or dropped are attached to the card (`attachingOf`), where there is
  one yet. `carddetails.mjs` checks it.
- A card's Members are in its Details, under its fields (the owner, card 993; a tab of their own
  after Comments until then): headed as a field is, with how many there are, everyone on the
  card with their face, marks and role here, Add member, and each one's settings for this card,
  each choice that leaves one unsaid saying what applies instead (`CardMembersField`,
  `ui/src/cardmembers.ts`, with cases). They stand in the card's form but outside its
  `fieldset`, since who may bring somebody onto a card is not who may change it, and Enter typed
  in them is kept from saving the card. They read `GET /api/board/items/{id}/members` once and
  again on the card's history, moves and turns, and show what a change answered at once. A
  name there, or in the "N members are here" list (`FacesMenu`'s `pick`), opens them with
  `readAbout`, so the back line returns to the card's Details, scrolled where it was with the
  Members in sight. `cardmembers.mjs` checks it.
- A card's tab is known by a key and called by a label, which is only words (`Tab` in
  `ui/src/cardtabs.ts`). The client's own tabs are keyed by their word (`@process`); a table's
  by the table and the one view its blueprint declared (`contests:A/B testing`), or the table
  alone. What a tab of what ships is called is the client's words, by key (`TAB_WORDS`:
  Stages for `@process`, Testing for the A/B tests), so calling one something else is one line
  here, with no blueprint's version and no upgrade: the view keeps its name, which is what
  everything else knows it by. A tab with no words there is called what its blueprint called
  its view, where that says more than the table's name, else by the table's name. The told line
  that points at the A/B tests' tab (`MARKED` in `deciding`) says the same word.
- A card's tabs say how many each holds after its name (`Comments (5)`, `History (23)`,
  `Members (3)`, as `Attachments (2)` always did), none where there are none: `counted` of
  `RecordTabs`, the count of what each tab shows (`ui/src/tabcounts.ts`: every comment and reply,
  the rest of the history) from the lines the form reads already, and Members from `GET
  /api/board/items/{id}/members?count=true`, read again as the card changes. The count is
  `aria-hidden` and no part of a tab's name, which stays what it is called (`data-name`, read by
  the back line). A row's form says none. A record's tabs sit close; where they still do not fit,
  the row scrolls sideways (the wheel turns it), faded where it is cut (`data-cut`, `cutOf` in
  `views/sideways.ts`), and the tab showing is kept whole in sight and clear of the fade as it is
  chosen and as the row or a tab changes width.
- A record form has no place for a field its table marks as kept for whatever looks after the
  record: one both `hidden` and `quiet` (`keptForItself` in `ui/src/table.ts`). It is told by
  what the table says, not by the field's name; the names listed there are for boards declared
  before tables could say so.

## Trying a route of the API

- The **API** page (`{ kind: 'api' }`, `/routes`, Factory in Resources; `views/apipage.tsx`) lists
  every route the daemon serves by area, as `GET /api/routes` answers them (`manual::routes`, read
  from `docs/api/routes.md` and the guide's worked examples when the program is built), narrowed by
  its box (`narrowed` in `ui/src/tryroute.ts`). Each row's Try is first in it, where the drawer it
  opens leaves it in sight.
- **Try** is the drawer (`views/tryroute.tsx`): the path's parts as fields, query parameters, a
  JSON body begun from the guide's example (its path fills the fields, `fromSent`) and checked as
  JSON before anything is sent, and who it is sent as. Everything that is a function of the route
  and what was typed is in `ui/src/tryroute.ts` with cases; the answer's body is drawn folded by
  `views/jsonfold.tsx` over `treeOf`.
- **It goes to the page's own origin only** (`ownPath` in `ui/src/trysent.ts`): there is no address
  field. As you, it carries what every request of the client carries; as a key, that key's token
  and no cookie (`credentials: 'omit'`), so the answer is the key's. A stream that stays open
  (`GET /api/events`) is read to its first frame and closed, and the answer says so.
- **A key's token is held in memory only** (`trysent.ts`): one made in System → Credentials this
  time the page was opened, or pasted into Try (asked of `GET /api/me` with that token alone, and
  held only where it is a key's). It is never drawn, written to storage or put in what is copied:
  curl is copied with `$TOKEN` and `$URL`. A key whose token the page does not hold is not offered.
  Signing out lets every token go, and what was sent.
- What was sent is kept on the page (`triedHere`), newest first, in Try and on the API page, each
  opened again into Try. Nothing of it is kept anywhere else.
- A page drawn from a document (`WholePage`, and `PagePreview` of a library's document) gives each
  table row whose first cell is `` `METHOD /path` `` of a route served a Try button
  (`views/tryrows.ts`). The frame runs nothing: the button is put there by the client, which hears
  its press as it hears a link's. `tryroute.mjs` checks all of it.

## Saved requests and collections

- A request tried is **saved** from Try in a project, a folder and with a title, and sent under one
  of the project's environments (`views/savedtry.tsx`, `SavedBox`): a row of the project's
  `requests` (`requests` crate, declared by `std/requests` as the first is saved). The API page's
  **Saved** section lists a project's by folder (`views/savedlist.tsx`, `byFolder` in
  `ui/src/saved.ts`), each opened into Try (`openSaved`, its route found by `routeOf`). A path's part
  keeps `{{name}}` as it is written (`filled` in `tryroute.ts`).
- **A saved request is sent by the daemon** (`POST /api/projects/{id}/requests/{request}/run`),
  after what is typed is kept: it fills `{{name}}` from the environment, a secret among them, and
  keeps the answer as a row of `responses`. The page is never handed a secret's value: the answer
  comes with each secret written as its name. One not yet saved is sent from the page as before,
  filled with the environment's variables (`fillShown`); one that names a secret is refused there
  with a sentence that says to save it.
- **Kept answers** (`KeptAnswers`) are read once and again on `request.answered` for that request,
  the newest first; one is shown again in the answer, and two chosen are drawn side by side with
  how the later differs from the earlier (`jsonDiff`, `compared`, with cases in `saved.test.ts`).
  `savedrequests.mjs` checks all of it.

## The program's About page

- The program's own page opens from its mark at the foot of the rail, its last item under System (card 1295), as a tab (`{ kind:
  'about', at? }`, `views/about.tsx` over `ui/src/about.ts`, with cases, and
  `ui/src/aboutshown.ts`). It has no keyboard shortcut. The mark is two filled strokes in the
  rail's colour (`signs.mark`); the program's name is what `/api/meta` says, never written in
  the client.
- It has tabs in its head, each known by the word after `#` (`/about#technical`,
  `/about#docs/<guide>`), the showing one kept by the tab: What is <name> (`docs/about.md`, a
  guide marked `<!-- public -->`, built in via `manual::guides::GUIDES`); Docs (the other public
  guides, read in place, links between guides followed); Technical (version, client build,
  system, data folder only to `admin`, installed packages and whether each is the shipped one to
  whoever reads agents, and the report text, via `reportText` / `copyWhatToSay` in `views/help.tsx`); the Technical part is also
  the head of System › Version (`views/versionpanel.tsx`, card 1116).
- All of it comes from the daemon as shipped (`paging::about`: `GET /api/about`, `GET
  /api/about/guides/<name>`), drawn by `WholePage` with nothing run and nothing fetched. New
  text for everybody goes in `docs/about.md` or a public guide; something technical is a line of
  `facts` with its case, shown only to whoever may read it. `ui/scripts/about.mjs` checks it.
- What it reads is as wide as the room (card 1297): each page is handed to `WholePage` through
  `roomy` (`ui/src/about.ts`), a style said after the page's own, so its prose stays at the reading
  width every page has (`--column`, `page.css`) at the room's left while its code and tables take
  the room beside it, scrolling in their own box only past the room's edge; the page as published
  is unchanged. Docs keeps its list of guides beside the guide only while the guide still has its
  reading width there (a container query on the page's body, `about.css`: 1002px, so at 1280 beside
  the side panel it does not); narrower, the list is a menu over the guide, as System's sections
  are. The guide read is the list's strongest mark, the pointer's a fainter one. Technical stays
  900px wide. `ui/scripts/aboutwide.mjs` checks it at 1920, 1280, 900 and 390.

## How checks of the client behave

- A check goes by what the page shows and nothing a busy machine does not keep. It waits for the
  thing it is about to read, not for its container. What it counts is counted so that a pause
  between two steps counts the same.
- Where what is checked is the order of two things, the check makes the order (for example
  `walkthrough.mjs` holds an apply's or a save's answer with `page.route` until the next thing
  is pressed). Never a longer wait. A check that fails now and then is run several at once, each
  with its own daemon, until it fails reliably.
- A check is of the client built from the files beside it, or it fails at once saying so: the
  build records what it was built from (`dist/built-from.json`), and `saysWhere` compares
  (`ui/scripts/built.ts`).
