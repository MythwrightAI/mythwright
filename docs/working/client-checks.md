# Checking the web client

This file says how the client in `ui/` is checked: the unit tests and build check, the
headless-browser walkthrough and the scripted checks in `ui/scripts/`, and what each check
script covers. Read it before changing anything a user sees, to know which checks to run. The
rules the checks lean on (waiting for the drawer, making an order rather than waiting longer)
are in `client.md`.

## The two kinds of check

- `cd ui && npm run check` runs the type check, the unit tests (`*.test.ts` beside the code,
  which hold the plain functions to their cases) and a build with `--held` (which fails where a
  bundled package is missing from `THIRD-PARTY-NOTICES.md`).
- There is no screen on the build machine, so the client is also driven in a headless browser
  and the pictures it saves are read. Each check script starts a fresh daemon of its own, drives
  one or more pages, takes pictures and stops the daemon however it ends.
- `cd ui && npm run walkthrough` runs the first-run story (`scripts/walkthrough.mjs`), about
  forty pictures in `target/shots`.
- Every other check is run the same way, from `ui/`, against the debug build:

  ```sh
  DAEMON=../target/debug/factory node scripts/<name>.mjs ../target/shots
  ```

- A check is of the client built from the files beside it: build the client (`cd ui && npm run
  build`) and the daemon first, or the check fails at once saying so (`ui/scripts/built.ts`).
- `cargo xtask walks` builds what they need and walks every check, in groups side by side and
  the resting-rate ones, `firstload` and `reload` alone after; `--changed-since REV` walks those changed since a commit
  (and those importing a changed helper) with the walkthrough, and `--only a,b` / `--except a,b`
  name them. What each printed is kept in `target/xtask/walks/<name>.out`; the last line names
  each that failed. `testing.md` (*The client's checks, walked*) says the rest.

## Environment

- `BROWSER`, `BROWSER_LIBS` and `BROWSER_FLAGS` are described at the top of
  `ui/scripts/walkthrough.mjs`: `BROWSER` is a Chromium binary (default: the newest headless
  shell Playwright downloaded); `BROWSER_LIBS` lists directories of shared libraries the browser
  needs where they are not installed system-wide; `BROWSER_FLAGS` adds browser flags such as
  `--disable-gpu`. `SCHEME=light` takes the walkthrough's pictures in the light theme.
- `LOOK="size=largest density=compact"` has a check wear a look (see "Looks" in `client.md`):
  its measures are put on every page the check's browser opens, as each document begins
  (`ui/scripts/looked.ts`, read through `where.ts`). Every check is run both plainly and with
  that look before a change that moves where things stand is called done.
- Checks run as the desktop window unless they say otherwise (`ui/scripts/windowed.ts`);
  `inplace.mjs` checks the plain browser, and `sametab.mjs` and `glyphless.mjs` are of it too.
- `TRACE=<file>` on `tools.mjs` keeps the browser's trace of the edge drag.
- `ROWS=<n>` on `bigtable.mjs` sets how many rows it makes (ten thousand by default).
- `CARDS=<n>`, `DONE=<n>` and `RATE=<n>` on `boardspeed.mjs` set how many cards, how many of
  them in Done and how many changes a second; `THROTTLE=1` has the browser go at its own pace,
  `MEASURE=1` only says what it measured, and `PROFILE=<file>` keeps a profile of the carry.
- `CARDS=<n>`, `RATE=<n>` and `HAPPEN=cards|messages|both` on `hovering.mjs` set how many cards,
  how many things happen a second and which; `THROTTLE=<n>` how many times slower the browser
  goes (four), `UI=<folder>` serves another build, `PROFILE=1` says where the script's time went, `STYLE=<css>` tries a rule on the page,
  `INVALIDATIONS=1` keeps what the browser said it worked out again and why,
  and `MEASURE=1` only says what it measured.
- `THROTTLE=<n>` and `MESSAGES=<n>` on `composerkeys.mjs` set how many times slower the browser goes (six) and how
  many messages the long channel has (300); `UI=<folder>`, `STYLE=<css>`, `TRACE=<folder>` and `MEASURE=1` as on
  `hovering.mjs`.
- `CARDS=<n>` on `boardrows.mjs` sets how many cards the board has (three thousand by default);
  `MEASURE=1` only says what the wheel and the pointer cost there and on the list and gallery,
  `UI=<folder>` serves another build of the client to measure against, and `TRACE=<file>` keeps
  the browser's trace.
- The desktop window itself cannot be photographed here. Its top bar is drawn by the client, so
  `window.mjs` shows it; whether the window moves and resizes when asked needs a person at a
  screen.

## Shared helpers (not checks)

- `where.ts` (`saysWhere`: reads the address the daemon prints), `started.ts` (each daemon gets
  settings of its own), `built.ts`, `windowed.ts`, `looked.ts`, `ends.mjs` (`endsWithThis`: the
  daemon is stopped however the check exits, and leftover processes fail it).
- `drawer.mjs` (`drawerAtRest`, `toolsAtRest`, `sideAtRest`, `watchLeaving`, `pageRowKept`: the page beside an open
  drawer keeping its own row, by element boxes, card 1241), `entering.mjs`
  (`beforeEntering`), `gear.mjs` (`gearLine`, which says what the page held and how long its thread was held where
  the menu was not put away in time, `tablesRead`; and for the Details of a table, a library or a board,
  `openDetails` (the panel at its list), `openPart` (a line of it that opens a part), `openLayout`, `openProperties`, `openGroup` and `openTypes` (those parts: such a page's head has no Layout button), `detailLine`, `detailGroups`, `detailLines`, `detailTables`, `closeTools` (from a part too)), `topicdrawer.mjs` (`openPane`,
  `inPane`, `paneTab`, `closePane`: a topic's drawer by its gear and its tabs, at rest),
  `folded.mjs` (`unfoldAll`, `unfoldChannels`, `unfold`), `adding.mjs` (`openAdding`), `lit.mjs`
  (`litAs`: the browser asked for dark or light, and the page followed before anything is read),
  `opening.mjs` (`whileChanging`: a wait for what a page slow to open shows, bounded by the page changing
  nothing for half a minute rather than by a time from the start),
  `networked.mjs` (`droppedByNetwork`, `pageErrors`, `sendsAgain`: a request the browser dropped as the system said the
  network changed is no fault of the page's: not counted among the console's errors, and what a check sends
  for itself sent once more),
  `drafted.mjs` (`draftDo`: Reset or Save for everyone of a view's draft, from its line, or from the menu of the … it is
  folded into where the row has no room, card 1113),
  `behaved.mjs` (`blueprint`, `loaded`: a check's own behaviour in JavaScript, its steps done in
  turn and its handlers, loaded with `mw blueprint load`, for what a check sets up),
  `machine.mjs` (`mark`, `between`, `renderers`: how busy the machine was over a stretch a check measured, from the
  system's own counts: its load against a quarter of its processors, how long some task waited for a processor, and how
  long the processes measured waited to run; a figure the machine moves, as time between frames or processor time a
  minute, is held only where the stretch was quiet and said otherwise with why, card 986. `QUIET=1` or `0` decides),
  `agentstandin.mjs` (the stand-in package `agents.mjs` runs), `formrig.mjs` (the factory the form checks share,
  card 926), `settingsat.mjs` (`settingsAt`: System at one of its sections) and `unpaged.mjs` (`unpaged`: Rows per page
  turned off, as a check of a table read a window at a time needs).
- Box-checking helpers: `crowded.mjs` (nothing on a page overlaps or leaves the window),
  `filled.mjs` (a page of tables fills its tab evenly), `apart.mjs` (the Members page's
  Agents tab and Settings by their boxes), `heads.mjs` (table heads keep their words whole), `joined.mjs` (each
  side panel is one tree), `offered.mjs` (what floats beside a composer), `fleettook.mjs`
  (waits for a fleet to take a table change), `touched.mjs` (what is pressed large enough for a finger,
  what floats over the page wholly on the screen).
- `publishing.ts`, `generations.ts`, `notices.ts`, `iconset.ts` and `topicscript.ts` are parts of the
  build, not checks.

## The checks

Each line: the script, then what it covers. "Runs X" means the script runs another script as
part of itself; that one is not run alone.

### First run, daemon and window

- `walkthrough.mjs`: the first-run story, about forty pictures: the conductor's greeting opened
  from the Setup Guide's first step, with its two offers; the agent added in `#general` from
  the template Helper, the dialog having begun on None (card 870); a project given its board by a
  press and set on its Blueprints page (the board's Settings…, its columns as tags), the
  assistant asked for the fleet (refused until it holds what a fleet takes, then set up as `fleet
  init` does), the fleet up in its channel and on the Blueprints page with its settings and runs,
  the research example loaded from the guide, and Measurements comparing two ways of a trial (a
  behaviour of the project's own calling each way labelled).
- `greeting.mjs`: a new factory's conductor greets it in its own channel (`#conductor`): the
  Setup Guide's first step opens it, the greeting is there once with its two offers, each says
  what it begins before it does and Cancel begins nothing; the tour, begun, says its first step
  under the greeting and checks it off as a line is said in a channel; the project, begun, is in
  the side panel, and pressed again is found begun.
- `shaped.mjs`: the factory's own workspace (`shaped`): a new factory's workspace named after the
  product offered at the side panel's foot beside the owner's, with its two projects; a prompt of
  the application project edited in its file's source and saved, and the daemon saying it is the
  factory's own; then an upgrade played on the same data (what the prompt shipped as made what an
  earlier program shipped), System saying the new version waits, its diff and the two put
  together opened under it, its card's drawer saying the same, and Take the merge writing both
  into the file. Every other check starts its daemon with `--workspace off`, but the walkthrough,
  which plays a first start as a person meets it, `ownstyle.mjs` and `partsoffered.mjs`.
- `partsoffered.mjs`: the workspace offered to a factory from before that has a project of the
  internal project's kind made by hand (started once with `--workspace off`, then again): System
  says which projects setting it up makes, that project chosen at first as the internal one; a new
  one chosen, it says it makes both, the second numbered; chosen back and set up, it is the internal
  project, in the workspace, and no second is made (card 633).
- `ownstyle.mjs`: the factory's own stylesheet (`styles/custom.css`, `ownstylekept.ts`), with a
  curved heads-up-display side panel a person made (`scripts/ownstyle-hud.css`) and thirty projects
  so the panel scrolls: written from the command line, worn by the page already open with no reload
  (the panel's `::after` frame and perspective are the sheet's, and it is the page's last sheet);
  System › Appearance says it is in use, with its file and the switch; written again changed,
  worn again; `?nocss` leaves it out of a window; `part css off` takes it off live, On in System
  puts it back; a sheet asking for a sheet, a font, a picture, a cursor and a mask elsewhere sends
  nothing off the machine (every request watched, and the page's policy seen refusing them) while a
  picture beside it is drawn. Shot dark and light; prints whether the browser ties animations to
  scrolling, a top row's transform against a middle one's, and what between the panel and a row
  draws flat (`.nav`, which scrolls), and shoots the same sheet with a perspective in each row's
  own transform.
- `firstrun.mjs`: a fresh daemon with no registration, `mw open` and its link, a password set on
  the Profile.
- `canary.mjs`: what is running during a rollout under Activity, and the measurements after.
- `devices.mjs`: two devices; a step the hub sent listed under Activity; the device in System.
- `drained.mjs`: a daemon asked to stop once work in hand is done, shown on desk and phone
  pages.
- `reconnected.mjs`: a run that ended while the page's event stream was cut, read again once the
  stream reports it fell behind.
- `update.mjs`: the client replaced under an open page across builds; a client that did not load
  whole retried.
- `window.mjs`: the top bar the client draws in the desktop app.
- `profiles.mjs`: which factory (profile) a page is in, in the tab title, sign-in, phone bar and
  System.
- `profilereset.mjs`: another profile on the device started over from System (card 634): Start
  over… on dev1 and not on prod, its name typed back and then yes, dev1's daemon stopped and its
  data folder put aside, dated, beside where it was; prod goes on.
- `across.mjs`: a factory started from a copy says so across the top of every page.
- `phone.mjs`: every screen by touch at 390 wide, the most used again at 412.
- `phonedesign.mjs` (card 823, `STANDIN`): the Design page by touch at 390 by 844 and 820 by 1180:
  the bar, its "…" menu, the layers' page picker, the Insert tiles, the inspector with the Border's
  sides and the independent corners, the designer's pill and its card in the drawer, the Library's
  tokens and a value's editor, the Site tab; by the boxes nothing over anything else or past the
  window, what floats over the page wholly on the screen, its tools 44 px each way (`touched.mjs`)
  (`phonedesign-<width>-<n>-<what>-<scheme>.png`).
- `phonepipes.mjs` (card 823, `STANDIN`): the Pipelines page by touch at the same two sizes: the
  table, no button held on a phone and Sync now whole once scrolled to, the title whole beside its
  Open arrow (44 px), smart connect's drawer (a file, the proposal, Approve and Decline), a
  file kept in sync synced from its row, the pipeline's drawer and a round's Diff, the guarded round
  and Take them away, the Diff with Restore, Pause, a Graph view; the drawer the screen on a phone,
  its head on it, its ways on and back 44 px (`phonepipes-*.png`).
- `phonetables.mjs` (card 823): the rest that came since the last phone pass, at the same two sizes:
  the rail's mark (on the screen, in the accent), Link a channel… and Link a page… and their picker,
  Show in a project…, Linked here; a table's Filter and Sort (44 px) and the Filter dialog; a choice's
  dropdown inside the screen with its swatches, an option's colours, the column's Options; a board by
  result; the button column reached by scrolling, whole, the title's Open a 44 px arrow on a phone, the
  log it opens; a row's
  drawer and its tabs, its properties' grips 34 px each way and each beside its own line, clear of its name
  (card 1223); Card times and Who did what; a council read about in the Tools panel, its
  Sessions and Seats (`phonetables-*.png`).
- `readme.mjs`: makes the README's pictures in `docs/readme/` from its examples.

### Tabs, panes and the side panel

- `panes.mjs`: tabs split into groups, resized, joined and remembered, a document saving itself
  throughout and closed with nothing asked; a crowded tab row scrolled sideways.
- `inplace.mjs`: the client in a plain browser: one thing in place, history entries,
  Back/Forward, new browser tabs; nothing over what shows (card 1255: no bar, no mark, no bell, the page at the top of
  its place) with the side panel there and folded away, a bar that brings the panel back where the rail is hidden by
  its key and at a phone's width, holding no mark and no bell.
- `headalign.mjs` (card 1257): the drawer's head on the line of the page's top row beside it, in a browser and in a page
  told it is the window, at 1280 and 900: a page's gear on the line it had with the drawer closed, within 0.5 px, and
  the drawer's », title, path and buttons centred on it within 1 px, at Details, Comments and History; and a library's
  document peeked at, its drawer's head on the library's title's line (`headalign-*.png`).
- `webchrome.mjs` (card 1255): in a browser at 1280 and at a phone's 390, no row of tabs, no bar over the page and no
  bell, the page's own head at the top of its place; the program's mark the rail's last place, under System, as wide
  as it and on its line, opening the About page with its name as its tip; the inbox's place counting a conversation
  and a message that names her as one count, its one dot grey over its own corner; no Notifications line at the
  inbox's head, the mention a line of the box, which opens its channel and is read; a board and then Activity opened from the side panel
  each in place of what showed, one view at its address; Ctrl-click opening a new browser page at the board's clean
  address, the first page unchanged; at 390 the side panel's button saying something waits and bringing the rail with
  the mark over Channels. Then a page told it is the desktop window as the window tells it: the row of tabs at the top
  with its + and no bell and no mark, the mark on the rail, and a board opened from the side panel adding a tab.
- `tabbed.mjs`: each workspace's own set of open tabs, switched, restored, and forgotten on
  sign-out; a text file's unsaved changes kept across them and asked about as its tab closes.
- `returned.mjs`: every kind of tab shown again exactly as left (scroll, drawer, unfolded
  parts, the view chosen); `TRIAL=1`, `ONLY=board`.
- `clicktype.mjs`: pressed at the end of a paragraph of a long article and Enter and words at once,
  as it opens, once its tab is shown again, and after a comment's card is put away with Escape: the
  words land where she pressed every time and words chosen before are not typed over. Run it crowded
  (`crowd-ui.sh … clicktype 2 8`): before `write/pressed.ts` it failed 16 of 16 so.
- `keptbytes.mjs`: a page open in the editor, nothing typed, changed from a terminal: the change comes in,
  no save is sent there or as the tab is left and shown again, and the daemon keeps exactly what was set;
  a word typed, and another in a line with `~`: only those change, nothing marked that was not.
- `toolsline.mjs`: the tools of what is written in a topic a row of their own under the top row (card 848),
  over the column alone and centred over its text where every tool fits (card 959: the row's middle within a pixel of
  the text's), by their boxes, at the left, centred, full width and with nothing chosen, its Contents shown and hidden,
  held at the top while she writes, with the drawer open; at 780 px in the largest text some under "…", the row filling
  from where the text begins; the line under it as wide as the tools each time; at a phone's width at the head's left
  as before.
- `pagecrumb.mjs`: a page's title the end of its path, always (card 848): on a page of a wiki, its path ending
  in its title, the page's one heading, none in its head; pressed, a field in the title's own box with all of it
  chosen, Escape leaving it, the keyboard taken from it by the editor keeping nothing (the field open with its
  words and the keyboard back), a press elsewhere keeping it, and Enter keeping it in the path, the tab and the daemon; scrolled, the title where it
  was and pressed renaming, the page not taken to its top; while she writes, the tools a row of their own under
  the top row beginning where the text begins, no title among them; a long title cut on one line, its whole name
  its tip; a library's document the same; renamed on a phone; for somebody who may only read, the title and
  nothing to press, no head (`pagecrumb-*-<scheme>.png`).
- `passagecomment.mjs`: three paragraphs and a list chosen: Comment on the bar and no Ask; the tutor
  named with @ and Tab in the passage's card, its answer under it; every block marked, the card beside
  the first line; a line written above moves the passage and its marks; a phone's width (`STANDIN`).
- `turnsunder.mjs`: stand-ins asked on words: one held by the check said answering with a turning mark
  and its time, in the margin and the drawer, gone once let go and answered; one that fails says why
  with Try again, which asks again; a stopped one said at once to answer nobody; a card's Comments; a
  phone's width (`STANDIN`).
- `turnstop.mjs` (card 715): Stop on an agent's turn in hand: on its line in a channel's list of agents at
  work, beside Ask, asked first in a dialog that says what it does ("Stop maker's turn?"), Cancel
  leaving the turn in hand; Stop turn calling it off, the channel saying "maker could not answer: Ada
  called it off", the agent kept and the turn that waited begun; at 390 the line's Stop big enough to
  touch and the dialog whole on the screen; Stop turn… in the agent's menu on the Agents page while it
  works, and not once it does not (`STANDIN`).
- `threadfold.mjs`: a thread of four folded in its margin card (its first, "1 more", the one naming
  her, its newest) and a long comment cut with Show more; unfolded and shown whole, the cards clear
  of each other and the second moved down; kept after a reload; folded again by the command from the
  palette and Show less by Enter; the drawer's Comments fold the same thread; a phone's width.
- `tabheld.mjs`: a tab carried as a browser's is (card 772): Pear pointed at until its tip shows, pressed and carried
  past Plum, held under the pointer by its box, Plum slid a tab's width into its room and Fig not
  moved, no `.tip-said` and no tab with a `title`, the order unchanged until let go and the new one after, Pear
  settled at Plum's place; a tab pressed straight after a drop, the page's animations all but stopped, taken where it
  is, and the one let go where it is still drawn; Kiwi at the row's start opening a gap there and Escape putting everything back, heard
  by nothing else and the keyboard still on it; with
  reduced motion the tabs where they go the frame after the move; a narrow row scrolled to its end with the pointer held
  there; onto the page's right, the row closed up and the shaded box in greys, two groups; over the second row a gap
  there and the first closed up, the held tab as wide as that row's, let go into it; a wide tab put at the very end of a
  narrow, scrolled row; nothing of the drag in the accent's colour.
- `tabscroll.mjs`: two topics, a document, a board and a table each scrolled to its foot and shown
  again, by a press on its tab and by Ctrl and Page Down or Up: every frame drawn from the one before
  the press has it where it was left, by its scroll and the words at its middle; `WIDTH=390 HEIGHT=844`
  a phone's.
- `tabslide.mjs`: the mark of a row of tabs slides (*The mark of a row of tabs slides* in
  `client.md`): in a card's drawer it is under Details from the first frame, without moving;
  History pressed, and Attachments by Ctrl and Page Down, its box read in the page at every frame
  is part of the way between, at rest its left and width the tab's within a pixel, with no tab
  moving as it goes; a count from the terminal widening Attachments, and one widening Comments
  before History, it follows; with reduced motion it is never between; the tab chosen draws no
  line of its own and the mark is the words' colour, never the accent (card 811); one mark to every row of tabs and to the
  rail; on the rail it slides from Channels to Extensions and rests beside it, goes with the panel
  and is beside Topics from its first frame after; the drawer and the rail again at a phone's width.
- `spaces.mjs`: workspaces in the side panel foot, moving projects and channels, renaming and
  removing, the page read again with its reading of the workspaces dropped once its stream is up
  (asked again by itself); runs `movedto.mjs`, `spacepart.mjs`.
- `foldered.mjs`: projects listed under the folders they were moved into on the disk (`project
  move`): a folder of them, folded, kept, found by the panel's box, a folder in it, one moved back
  out, at a phone's width.
- `narrowed.mjs`: Activity, Measurements and Agents narrowed to the panel's workspace or one
  project (Processes' Project column by the projects' names).
- `folding.mjs`: folds of the Resources and Channels panels, Collapse all and Expand all; uses
  `joined.mjs`.
- `glyphless.mjs` (cards 1014, 1015): every mark of a thing drawn, never by a letter a font may lack. A
  project with a board, a table with rows in an outline folder, a library with a folder, a channel and a page
  linked from its outline, a page whose icon names no drawing of the set, a project with the fleet, and a
  workspace's tree linking each kind; in a browser at 1280 and 390, Resources unfolded whole, Channels with
  who is in one, Pages, the tree, the bar over a library's page, and in the window with a tab of each kind:
  each element that is a thing's mark holds an svg or only ASCII (a channel's `#`), a page's own emoji let
  be, and nothing a style puts before or after anything there is a letter outside ASCII (a line's dot); the page whose icon is no drawing is drawn as a page; each link of the tree by its kind's drawing; the
  side panel's lines as tall as one with no mark (27px, 40 on a phone). A library's page with the side panel folded
  says its name once: the bar over it says its project, with the project's mark.
- `marked.mjs`: every line of a project's tree in Resources with a toggle and a mark in columns of
  their own, aligned by their boxes at every depth; empty lines unfolded saying Nothing inside; a
  table, Docs and Environments read as unfolded and their rows opened; Left and Right; folds kept;
  Collapse all and Expand all; a phone's width; Shop's tables read again after a reading failed once
  (`page.route`), and, failed every time, said under Shop and read at the next event or by Try again
  (card 689). Every page's reads of the API are recorded, and a failure names those of tables and those
  that failed or were never answered. `SHOTS=<dir>` puts the picture of the panel there too.
- `inside.mjs`: Environments, Pipelines, Blueprints and Git unfolded into a project's two
  environments, the pipeline its triggers name, its running blueprints and its two branches, each
  saying how it stands (a branch ahead of what it follows); an environment's state and the
  pipeline's last run changed from a terminal shown without reading the page again; each pressed
  opening its place (the Environments page, the Pipelines page with the pipeline's row marked, the
  blueprint's drawer, the Git page at the branch's commits, waited for as the list says it is of that branch, never
  as a commit both branches hold); Blueprints hidden by its menu, kept hidden after a reload and by Expand all,
  and shown again from the project's menu. A project made with no board and one pipeline that fills a table (card
  1190) has its Pipelines line and the table it fills and no Pipelines that fill line, its Pipelines line opening the
  Pipelines page that lists the pipeline; a project with a board and the same pipeline no such line
  either (`inside-5-pipelines-that-fill.png`). `SHOTS=<dir>` puts its pictures there too.
- `lately.mjs`: Pinned and Recents at the top of Resources, holding still under the pointer.
- `newestpin.mjs` (card 1017): a daily note's library (`examples/period-notes`) with its newest day pinned from its
  Details (Pin the newest): the line the newest day's title, a day with no date never it, pressed opening that day's
  note; a day added from a terminal the line at once, with one row read (`sort=day&down=1&limit=1`) and nothing kept
  again; the same after a reload, nothing asked while nothing changes; at 390 the line inside the screen; Unpin the
  newest; a library removed taking the line with it, the account's pin kept (`newestpin-*-1280.png`, `-390.png`).
- `sought.mjs`: the search box of each side panel, narrowing without asking the daemon, and
  opening search everywhere.
- `rowacts.mjs`: a side panel row's buttons by boxes, in Resources (a project's row and a line
  pinned from its menu), Channels and Topics: at rest the name's text reaching near the row's end,
  cut there, nothing taking room after it; pointed at, the buttons at the row's end, inside it and
  pressed where drawn, the fade between the name's start and the buttons, its colour the row's
  ground over the panel's, plain, pointed at and chosen, dark and light; the pinned line's ⋯ opening
  its menu and Unpin taking it away; the keyboard on a name showing its buttons and Tab going on to
  the ⋯, a name pressed by the pointer showing none once the pointer leaves; an inbox line's × unseen
  at rest, over the end of the first row only where pointed at, putting the line away; at a phone's
  width, touched, the buttons shown in the row's own room.
- `searched.mjs`: the search of everything, opened by Ctrl+Shift+F as by Ctrl+K, in the middle
  across; a topic (opening at what matched, in view far down it), a reply (opening its page with the drawer at Comments, the reply marked there), a row, a document (at its heading and the line that matched), a
  channel and a person each found and opened; arrows and Enter; narrowing by kind; phone width.
- `searchquick.mjs` (card 1301): the search of everything as it is typed, every request to `/api/search` held by the
  check: a project and its channel the page holds shown before any answer, and the first line in the same box once the
  daemon's answer comes with a message under it; a question made stale by the next key stopped by the page (its request
  failed), and its answer let go after the later one's never shown; how long after the last key and after a kind
  chosen the daemon is asked, printed and not held.
- `sidesearch.mjs`: the Search panel: Search on the rail under the inbox and over Extensions, its tip
  saying the dialog's keys; pressed, the panel with the caret in its box; hits listed by kind and
  place inside the panel, the kinds wrapping; Cards narrowing them; Enter and Down and Enter opening
  two in tabs while the list and the caret stay; the head's icon opening the dialog with the words
  and kind; Ctrl+K and Ctrl+Shift+F opening it empty; words, kind and hits kept when another panel
  was shown; 390 and 412 wide, touched, nothing over anything, a hit pressed putting the panel away.
  Pictures in dark and light (`sidesearch-*.png`).
- `filtered.mjs`: the search of everything held to filters typed among its words: each a chip
  under the box (its × takes it out of what was typed, the caret staying), and a word typed
  wrong found through the nearest with "Showing results for …" above what was found; phone width.
- `foot.mjs`: the side panel foot, and what Help at the top right offered, in System › Version since card 1116:
  the dot on the rail's gear while a release is new, the Setup Guide, what to say in a report copied, What's new and
  its notes, the way to support only where one is written; the workspace menu, System, Log out.
- `followed.mjs`: the side panel arrangement kept with the account, seen from another browser.
- `following.mjs`: following a wiki with its pages from its head (This page, This page and the pages under it), a page under it changed as one line of the follower's inbox, a board followed from its head, Settings → Following set to Daily and Unfollow, at a phone's width.
- `gearstill.mjs`: a page's gear and Design (in Aa's place since card 1221) keep their line and their place at the page's right edge as its Details drawer
  opens and closes (cards 1166, 1241): a short page and a long one whose scrollbar is drawn (the browser told not to
  hide it), opened by the gear: each as tall, as wide, on the same line and as far from the page's right edge within
  0.5 px, staying in the page as it narrows; closed again by the gear where it is then, each where it was. At 1280, and
  at 390 where the drawer lies over the page and they do not move at all.
- `panelkey.mjs`: Search this panel (card 1165): the Channels box says `Alt /`; Alt and / from a page's text, and from a
  board with the panel folded away, put the keyboard in the Channels box, showing the panel; with Pages shown, in its
  box; Ctrl K still opens the search of everything. At 1280, and at 390 where the panel starts put away.
- `groupcounts.mjs`: a folded branch's count in the Channels panel (card 1164): three projects' branches (long names
  and a short one), a group of one's own and a channel in no group, each with messages waiting; every count's right
  edge within 1 px of the channel's and in its colour, at 1280 with the panel dragged to 420 and at 390.
- `grouprow.mjs` (card 846): a channel group's name begins where the `#` of the channels in no group above it begins, and its fold box where theirs are, by the boxes of the text itself, at every size of text and density a look may say. Run it with `SCHEME=light` too (`grouprow-*.png`).
- `groupmenu.mjs`: the ⋯ at the right of each group's head in the Channels panel (card 1109): shown when the shop's head is pointed at, at its right; its menu what the project's own does with it (New channel…, Rename…, Move to…, Move to Trash…); New channel… makes the channel the shop's, asking no workspace; Rename… asks the project's name; Move to… offers Studio beside it; Move to Trash… asks first; by the keyboard the head and Tab reach the ⋯, shown, and Enter opens the menu with the keyboard in it; Work, a group of one's own, offers New channel…, Rename… and Remove group saying its channels stay; somebody who may make channels and change no project is offered New channel… alone, and somebody who may do neither has no ⋯ on the shop while Work keeps its; at 390 the ⋯ stands in the head's room and its menu is inside the screen (`groupmenu-*.png`).
- `groups.mjs`: channel groups: made, filled by menu and drag, pinned, folded, removed and
  restored; four changes asked with each save's answer held back, every one still drawn as the
  answers come in one at a time.
- `samename.mjs`: no two headings of the Channels panel the same: a group refused a project's name in
  its dialog, the sentence inside it; a project's next channel, made from the command line, in the
  group its others are in, on the page already open; taken out, under its project again; a project
  named as a group listed in it under one heading; and from both sides of a private channel, its
  name refused to who is in it, and for who is not the panel the same to the letter, its search
  finding nothing and the name free; let in, both headings, the private one locked; left, as before.
- `sideslid.mjs`: the side panel sliding away and back by every way of folding it, laid out once
  each way.
- `sideedge.mjs`: the side panel's edge beside a channel with a thousand things said: lit when
  pointed at and not while held; held where the panel ends, following the pointer within a pixel
  each frame in small moves, in many quick ones (never back, never past, the panel's own edge
  within 3 px of where the pointer was at every frame, the line at the panel's edge and the
  page beside against it, neither the page nor the channel laid out at another width) and in one
  big one, clamped, the pointer's shape kept, no `iframe` taking it, the shell keeping its width
  until let go, the channel not drawn again and each frame to a budget; kept after a reload,
  reset by pressing it twice, and moved by the keyboard. `MEASURE=1` says only what a quick drag
  cost; `THROTTLE=<n>` slows the browser n times.
- `corner.mjs`: the top right corner of the desktop window, framed as the window frames it where the client draws its
  buttons, as the side panel's edge is dragged slowly out and back, let go, dragged quickly, and as the window is made
  narrower and wider: at every frame the end of the first row of tabs (where the + stays; the mark and the bell stood
  there until card 1255) at or left of the room kept for the window's buttons (`.tabs-corner`) and never under them,
  that room and the buttons at the window's right, and the row's end not moved across by more than a pixel; at rest the
  page within the window. Beside Start, and beside a board of several columns in a window 1100 wide. `MEASURE=1` only
  says what it read, frame by frame.
- `sametab.mjs` (cards 799 and 805, a browser's check by `IN_PLACE` in `windowed.ts`, its window told so itself): in a browser and in the desktop window, a table of builds the insights example's Build times pipeline fills from a script (`--from gate.sh`), left searched, scrolled and with its Tools panel at Automations; its line of the process that fills it (card 904) showing that process's page in its place under `Shop › Build times › Build times` on its Runs (no tab more; one history entry more and the address `/instance/<id>?from=/shop/build-times`), a run from its Runs going on along the path (`… › Run`, `?from=…&from=/shop/pipelines`), and the path's first part bringing the table back exactly as left; Analytics from the list, back by Alt and the left arrow; Activity back by the path (its address `?from=` and `?project=shop`, narrowed to Shop), a process there (no conductor) opened by its row's Open going on along the path under its blueprint's name, Measurements by the keys; the side panel's line of the table marked as the line showing while each shows in its place and after going back; Ctrl and the middle button opening each as itself in a tab of its own (the window's, not marking the table's line; the browser's, at `/measurements?project=shop` and `/activity?project=shop`, narrowed to Shop with nothing the browser kept saying so, and again once read again); the process's line with Ctrl in the window and by the middle button in a browser opening its page as itself (`/instance/<id>`, no path); what an automation last acted on in the drawer over the same table, as left once closed; a round's run under its path read again, the same path, its middle part bringing back the process's page and its first the table; and on a phone the process's path fitting and going back to the table with its panel (`sametab-*.png`).
- `spacekeys.mjs` (card 783): Alt, Shift and W opening the menu of workspaces over the side panel's foot with the keyboard
  on the workspace showing, Down and Enter choosing Yard (the foot saying Yard, the panel listing Depot and not Shop); the
  palette offering Switch to workspace for Ada's and not for Yard, the one showing, Enter on it switching back; with the side
  panel folded away, Alt, Shift and W bringing it back with the menu; Alt, Shift and H opening Start once closed; System ›
  Keys listing both keys with no clash (`spacekeys-*.png`).
- `workspaceswitch.mjs` (card 1136), in a browser: general opened in Ada's workspace, the workspace switched to LifeOS showing LifeOS's start and not general, lifeos opened with its messages, switched back showing general with its messages and again lifeos, both after the page is read again; a channel whose reading is held saying it is being read, one refused saying so with Try again, which reads it; the activity of a project of Ada's workspace asked from its page while the panel is of LifeOS showing, Back going to that page and not to general (`workspaceswitch-*.png`, at 1280 and 390).
- `menukeys.mjs` (the owner, 2026-12-04): the menu of workspaces opened by its key with the keyboard on the workspace
  showing; Down, Up, k and j each moving the keyboard a line, read by the line that has it, and Up, Down, k and j going
  round at both ends; nothing under the menu scrolled; played by Alt, Shift and W, and again by a key of the person's own
  (Ctrl, Shift and W) with Vim mode on, over System › Hotkeys (`menukeys-*.png`). And (card 943) opened by the key, then
  Down three times, j and k: after each exactly one line drawn chosen, by computed outline or ground, the one with the
  keyboard; again with `:focus-visible` drawing nothing (the page's rules rewritten, the engine's ring put away), so
  only the menu's own mark shows it; and again with the pointer resting on another line (`menukeys-lit-*.png`).
- `blanklines.mjs` (card 927): three Enters at the end of a page's paragraph and a paragraph typed under them (and one
  more after it): two empty lines shown between, the page kept as `Plan.`, two lines of `&nbsp;` and `After.` (the last
  not kept), the two back once reloaded and taking room; a reader shown the empty lines and no `&nbsp;`
  (`blanklines-*.png`).
- `todo.mjs` (card 924): a to-do list in a page: made by `[] `, `- [ ] `, To-do list in the `/` menu and the tool
  beside the two lists (pressed again, the line is text again); Enter the next one not done, Tab nesting, Enter on an
  empty one out a step and then out of the list; ticked by a press on the box (its words struck, the caret kept) and by
  Ctrl and Enter; kept as a GitHub task list, byte for byte as expected, and ticked as left once reloaded; read by one
  who may not change the page, four boxes, two ticked, none to be ticked, a press changing nothing (`todo-*.png`).
- `drawerseam.mjs` (cards 1218, 1215, 1241): a library's document, long enough to scroll, in its own tab with its
  Details open at 1280: the drawer at the workbench's top, on a ground other than the page's, the » first in its head
  and nothing of the page's there; the page's Source, Design (Aa's place, card 1221), Copy link, Pin and gear in its own row at its right edge,
  clear of the drawer, each pressed where it is drawn; Source showing the page's Markdown and back, Design opening the
  panel whose For you is Aa's whole menu, the page's (its Text read larger, then usual), the gear going back to the
  drawer's tabs and then putting the drawer away; at rest neither scroll bar drawing a thumb in the seam
  and the page's showing as the pointer is over it. Another document peeked at beside the library: risen the same, the
  », Open in new tab and its path (its title whole), its own Source, Design (card 1218, Aa's place), Copy link, Pin and gear at the right, the
  library's row in the library, clear of the drawer; its Design's For you offering Text alone, which chosen larger reads larger in the drawer and not in the
  library, nothing put on the page's root; its gear opening it in a tab (`drawerseam-*.png`).
- `pagebuttons.mjs` (card 1241): a page's buttons stay on the page while a drawer is open beside it: a wiki page's
  Details, Comments and History, a document peeked at beside its library and a link opened beside a day's note, at
  1280, 900 and 390 across (no peek at 390, where its line opens the page), by element boxes: the page's own row in
  the page, inside its column, its last button at its right edge; at 1280 and 900 clear of the drawer and each pressed
  where it is drawn (at 900 the drawer lies over the page, and the row ends where it begins); nothing of the page's
  row in the drawer's head, which holds the », a peeked page's own row or a link's Open in browser; the page's gear
  drawn once at most and never in the drawer (`pagebuttons-<width>-<kind>.png`).
- `tabrow.mjs` (cards 1218, 1241, in place of cards 995 and 971): the desktop window where the client draws its own
  buttons, twelve pages as tabs and a page's drawer open, by element boxes in each density: the row of tabs at the
  right edge reaching the window's buttons over the drawer, New tab alone at its end (no mark, no bell: card 1255) and
  above it; the drawer from just under the
  row of tabs to the foot with a rule at its left, the page's top row in the page, ending at its right edge beside the
  drawer with nothing of it in the drawer's head, every button of it pressed where it is drawn; the chosen tab on its page's ground with nothing between; split in two at
  1400, where the right group would be left a strip, the drawer over the page under the row, a tab of the right row
  clear of New tab at its end (`cramped.ts`) and the right page's top row ending where the drawer begins, each button
  pressed where it is drawn (`--drawer-over`), and at 1960 the left row over its own column and the right page's top
  row at that page's right edge; put away, the row reaching the window's buttons (`tabrow-*.png`).
- `tabswitch.mjs` (card 961, decision 0007): the desktop window with thirty tabs, twenty-eight of them large pages: a tab of
  the last four shown drawn in the frame of its press with nothing reading or waiting in any frame, scrolled where it
  was left; one away keeping its old title while retitled and saying it is gone from its room; an older one drawn from
  what it kept in its first frame; every tab pressed in turn twice leaving no more elements than the first round, under
  `AWAKE_NODES` and what shows, the heap under 60 MB (`tabswitch-*.png`).
- `todobox.mjs` (card 958): each to-do's box on the middle of its first line, by element boxes (within a pixel): a short
  item, one that wraps and an empty one begun with Enter, the caret's line for that, at every size and density of
  `looks.ts`, in the writer and where the page is read by one who may not change it (`.prose-todo`) (`todobox-*.png`).
- `prreview.mjs` (cards 921, 1038): a card in review on a branch, its fleet of nobody, read as a pull request at the top
  of its Details: Waiting on you to review with `2 files, +4 −1 lines` and Approve beside Send back, above its worker's
  two hand-backs, each one line (the latest first, its words nowhere in Details), above its two files (each folded, one
  new), above its own fields; the latest hand-back opened from the keyboard over the window in its three parts, the arrow
  key stepping to the one before and Escape giving the keyboard back to its line; at 390 wide, in a page of its own, the
  same opened over the whole screen with its words within it; a file opened to its change, unified and side by side, the
  new file whole, the two commits and the branch; the hand-back said (not asked) in Comments; Approve moving it to done
  and merging its branch into the project's (`prreview-*-<scheme>.png`, SCHEME).
- `carddocument.mjs` (card 983): a card in review whose branch makes a long note and changes a README: the note opens Rendered, drawn as a page draws it (its tables as tables), with an outline of its headings that brings one into view; Changes shows its diff; the changed README is folded, opens at its Changes, and Rendered shows it as the branch has it (`carddocument-*-<scheme>.png`).
- `tablecards.mjs` (card 942): plain tables as cards where their own room is narrow (`views/cardable.tsx`): Shop's
  Environments page a table at 1280, cards beside the drawer at 1280 and at 760 and 390; its Blueprints page a table at
  1280 and 760 (its columns fit) and cards at 390; what was run on its page a table at 1280 and cards at 390; at every
  width nothing scrolled sideways, every cell inside its row and not cut, and a card's lines said by their columns'
  heads; dark and light (`tablecards-*.png`).
- `viewonce.mjs` (card 944): a board with more cards in its backlog than a column's first window, its Board shown and
  then its Table pressed: every frame for a second after, the table's first rows are one order only, the view's own
  (`Card 001 | Card 002 | Card 003`), never those of the columns' windows first (`viewonce-*.png`).
- `boardinsights.mjs` (card 946): a board's six cards counted in the Chart of its Tools panel, read as a table at first
  by status (backlog 4, 66.7%; done 2, 33.3%), by label with a card of three labels in each (`bug 3 50% | ui 2 33.3% |
  docs 2 33.3% | (none) 1 16.7%`, each bar as long as its share), by kind and by assignee by name; switched to a chart
  of bars 3 2 2 1 and back; ten days on, none added in the last 7 days and every one in the last 30 and 90; and on a
  view filtered to Ada's cards, only theirs (`boardinsights-*.png`).
- `startscreen.mjs` (card 776): Start closes as any tab does and stays closed; with no tab open the pane shows the start
  screen the factory's own `start/screen.toml` says (`views/startscreen.tsx`): the product's mark in grey and its name, buttons
  that run commands with their keys, Recent with Shop, the Setup Guide, nothing in the accent, dark and light; Open System run
  from it and closed again, Recent's Shop opened; the file saved on disk changing the open screen at once (a header of its own,
  a button of a command the client has not saying so, the Setup Guide gone); a file that cannot be read shown as it ships with
  a line saying why; read again, still no tab and the factory's own screen; the palette's Open the Start page bringing Start
  back, nothing of the Start page (its Setup Guide, what its search finds) in the accent, dark and light, and closed again staying closed over a reload; `mw part start` saying how it stands (`startscreen-*.png`).
- `centred.mjs` (card 828): Search everything, the palette, the keyboard shortcuts, New project and Add or invite channel
  member (at an agent) in windows 1280 by 860 and 1280 by 600, dark and light, each as far from the left as from the right,
  a short one's top at the least of 12% of the window and centred, one as tall as the window allows 24 px from its top and
  foot and scrolling inside with its foot in reach; at a phone's width (390 by 844) each in the middle as before
  (`centred-*.png`).
- `tabplus.mjs` (card 831): the row's + beside Start alone (shown), beside Shop's page (shown) and with Shop last and not
  shown: its pointed-at box no more than 4 px past the last tab, the tab shown drawn over it with its sign clear of that
  tab's right foot, and its + on the middle of the row and no lower than the tab's name, dark and light; run with `LOOK="size=largest
  density=compact"` and `LOOK="size=smaller density=roomy"` too (`tabplus-*.png`).
- `toolsruled.mjs` (card 837): the Tools panel beside a channel, at its Board, in each theme that ships, dark and light:
  nothing in its row of tabs draws a line across under it, and the chosen tab has its line (the sliding mark) under it,
  as wide as it, in the accent (`toolsruled-*.png`).
- `pickfill.mjs` (card 829): Add or invite channel member picked then filled: five lines in order in a dialog no wider
  than 430 px (an agent run here, one from outside, then under a rule a person, a bot, a council), each its mark, title,
  line under it and chevron, whole and inside the dialog, the keyboard on the first; 3 picking a person, the way back to
  the lines with the keyboard on it again, 1 picking an agent run here under its title in a wider dialog, its name first,
  Runs on and Model side by side and May do, unasked under Runs on (an agent program the page is told of beside the
  built-in one), its standing instructions and what it may do in the channel folded; a name typed kept over going back
  and picking another; nothing in the accent but a primary button at either step; the Agents tab's Add or invite an
  agent listing the two ways the same; dark and light (`pickfill-*.png`).
- `newtab.mjs`: a new tab (card 746), framed as `corner.mjs` frames the window: the + after the last tab quiet grey
  (not the accent), called New tab with Ctrl T, right against the last tab while the row has room, drawn under the tab shown so that its right foot is whole; pressed, a tab New tab at
  the end of the row showing the start page with its search taking the keyboard; what is found there and opened by Enter
  in the new tab's place, and one already open shown where it is with the new tab gone; from the start page there always
  was, opened beside it with it staying; the palette's New tab and Ctrl and T opening one, and opening no other while one
  shows; Alt and W closing the tab that shows; sixteen tabs, the row scrolled to its start, half way and its end, the + on top where it is, against the row's end
  (where the mark and the bell stood until card 1255), clear of the window's buttons and not moved across, and a new tab opened there in sight clear of it; the side
  panel's edge dragged out and back with the + still at every frame; at 390 by 844, touched, the row moved by a finger
  (touch events) and scrolled to each end with the + in sight, a finger wide, and a tap opening a new tab with its search
  taking the keyboard. `SCHEME=light` for its pictures in the light theme.
- `sideslow.mjs`: the side panel's edge with the browser slowed eight times
  (`Emulation.setCPUThrottlingRate`, `THROTTLE=<n>`) beside a board of three hundred cards in
  columns and beside a topic that is a list of six hundred, two hundred topics in the panel's
  tree: out, back and narrower than it was, the panel's edge within 3 px of the pointer at every
  frame, the line at the panel's edge, the page beside against it (the room it has not taken
  drawn as its ground) and never laid out at another width; let go, laid out once with nothing
  left moved; called off, as it was; the keyboard and pressing twice. Says what each drag cost,
  frame by frame with `FRAMES=1`; `MEASURE=1` only says (`UI=<folder>` for another build).
- `sidescroll.mjs`: the side panel's tree of two hundred and sixty topics scrolled quickly by the
  wheel and as the scrollbar is dragged, every frame drawn taken (`Page.startScreencast`) and read
  for a band of the list with no words taller than a line; moved a long way at once six times, the
  next frame read line by line, each line in sight with its words at its box; no line left out of
  being drawn while nothing is held. Dark and light; `TOPICS=<n>`.
- `channelscroll.mjs`: a channel of three hundred messages of one line and of several, the newest
  two hundred drawn, scrolled back quickly by the wheel and as the scrollbar is dragged, every
  frame read as `sidescroll.mjs` reads them; jumped back a long way six times, the next frame read
  message by message, each in sight with its words in its box; no message left out of being drawn
  while nothing is held, and the older ones laid out only in sight while an edge is held. Dark and
  light; `SAID=<n>`.
- `outlined.mjs`: a project's things in folders of its outline, as made from a terminal.
- `arranged-tree.mjs`: the outline arranged from side panel menus: folders, Move to…, rename, the
  board shown as Roadmap (panel, head, tab, kept, cleared),
  forget.
- `outlinedrag.mjs`: outline lines carried to another place by pointer and by Alt plus arrows.
- `outlinelinks.mjs`: a channel and a page linked under a project from its New… (the picker, by
  Enter and by pointer) and from a channel's and a page's own menu (Show in a project…), each drawn
  with its mark and a link mark inside its line and opening where it is; a private one never drawn
  nor named on a member's page who is not in it; moved into a folder, listed on the project's page,
  and removed with the channel where it was; the private one deleted for good drawn nowhere, listed
  on the project's page as A channel deleted for good, never by its name, and taken out of the outline
  by its Remove link; a wiki of three pages linked from a terminal with nothing placed, after the
  project's board with a + that unfolds it into its pages, each opening, its fold kept across a
  reading of the page, and a page with nothing under it last (card 1035), at 1280 and 390.
  `SCHEME=light` for the light pictures.
- `tablemade.mjs`: a table made from the side panel's New… menu, in a project or a folder; New… offering Page… first (card 1110); its dialog asks only the name (and an environment where the project has them), with no "Laid out as", and each table is made as a table (card 1087).
- `newpage.mjs` (card 1110): a folder's New… in a project's tree offering Page… first; its title asked with the caret in it, saying it is a document of the shop's Docs library shown in Plans; made, opened as its page with its writer and its title, and a line of Plans that opens it; in a project with no library and no wiki the sentence saying the page begins its wiki, the page made a line of its folder, and asked again saying it is a page of its wiki; at 390, by touch, the dialog inside the screen and the page made and opened (`newpage-*.png`).
- `types.mjs` (card 865, G4): Save as type… from a table's Details, its page opened at `/resource/type:<name>`; Table of a type… from another group's New…, saying what it comes to first; that table's Details saying "Of the type", opening it; behind a version saved from a terminal, Update beside its name showing what changes; no request for an instance of an owner that is a type (`types-*.png`).
- `tableremoved.mjs`: a table and a library removed into the Trash from the side panel, a table's settings and the Pages panel, behind a question; Undo, a refusal in the daemon's words, and nothing offered without `columns`.
- `study.mjs`: a table of cards made as a person makes one, studied in a Study view (its answer
  read under the Tools panel's Layout line) held to one page by its Filter's dropdown (Page is tests):
  the schedule applied from the view, each card shown (Space) and graded (keys), the count,
  nothing due with the next day, the days in the table's own view, and on a phone the view held to
  the other page by its chip's editor and a card graded by touch.
- `members.mjs`: the Members line under Factory: people and agents, each line's menu, direct
  messages, and the factory's bot last; the Members page its name opens, People, Agents and Bots tabs, the line still folding,
  `/agents` landing on Agents.
- `aboutwide.mjs` (card 1297): the About page's Docs at 1920, 1280, 900 and 390, by the boxes: the guide's column out to the window's edge, its prose at the reading width and its code and tables wider, the long `mw apply std/docs` line of A library whole at 1280 and above, nothing of a guide (the fleet's tables too) past its column or scrolling the page sideways; the list a menu over the guide where the guide beside it would be under its reading width (1280 and 900 beside the side panel, a phone), beside it again at 1280 with the side panel put away; one guide marked as read with the pointer over others, the pointer's mark fainter and not bold; What is and Technical at the same widths (`aboutwide-*.png`).
- `about.mjs`: the About page from the rail's mark, at the rail's top over Channels and as big as it (card 1255): its three tabs and what a member is shown.
- `about.mjs`: the About page from the rail's mark, the rail's last item under System and as big as it (card 1295): its three tabs and what a member is shown.

### Page heads

- `head.mjs`: the right of a page's head on every kind of page, the gear (a project's, by its boxes and
  the keyboard), no gear on a table, a library and a board, a table's Details group by group and what
  a line does, pin, address, CSV export/import from the Details; a document's top row and the copy,
  export, path and delete in its drawer's Details, and its Share, saving what was just written first;
  the head beside an open panel at each width; runs `boarddetails.mjs`, `headaddress.mjs`.
  `boarddetails.mjs` holds the board's Details: their groups in order, each line inside the panel and
  whole, a table opened in the drawer, the Layout line laying the board out, each tool doing what it
  says, at each width and on a phone; and a card being added: no `+` on any column, the board's Add
  card at the right of its views' row, the new card's form in the drawer from it and from the Details
  with the first column chosen and the title having the keyboard, and Escape and Cancel adding nothing.
- `trusted.mjs`: trusting a project made from an existing folder, from its page's gear.
- `trustmark.mjs`: the not-trusted mark in the side panel, a button that asks for whoever manages the factory and a plain mark saying who may for anybody else, and the project's menu there trusting it and taking that back.
- `detailswitch.mjs`: what a project is given from its board's Details (A/B testing, first there): the switch
  off, pressed, on, stopped and given again once however often pressed (closed, saying so, while it is being
  given), closed with why where the fleet is lacking, told to whoever may not apply; and no Features or Card
  times switch; by the boxes at 1500, 600 and 390 wide.
- `earlier.mjs`: a card's body changed twice, its title with the second: each line of its History that says the
  body changed has Earlier text, the title said from and to on its line; pressed, the body as it changed there,
  line by line as a code review draws a change (card 1281): its first line kept, its second taken out with − and put
  in with +, the words that changed marked inside them, counted in lines; Before and After whole (the first's After what the second
  found, the second's the body now, the title kept with it), and the way back to the card; `mw board history`
  numbers the line and `mw record earlier` says the same; nothing over anything
  else nor sideways at a phone's width and in the light theme (`earlier-*.png`).
- `cardtimes.mjs`: how long each card took with nothing turned on, on a board with no fleet: no Card times switch in
  the board's Details; a card moved to Doing, Review, back and to Done says under its path when it was added and done,
  how long in all, sent back once, worked by Ada and a line for each column it was in; one in Doing says how long so
  far with Doing marked as where it is; the board's Analytics has Card times as one table (card 774), a row a card
  with a column of lengths each column of the board but the last, sent back, rounds, who worked it and labels;
  filtered by In all as a length is written (none longer than `1d`, every card at most `2h 30m`, the chip saying it)
  and by Done not empty, the filter there after the page is read again; sorted by its column in the board's order
  both ways; a card's name opening it in the drawer; `mw board activity --times` says the same; nothing over
  anything else nor sideways at a phone's width, in the drawer and on Analytics, and in the light theme
  (`cardtimes-*.png`).
- `kinds.mjs`: a card given a kind in its form and drawn with it, opened while every reading of the
  kinds is held, so that its form offers them though the board had not read them when it was opened; a card two others are part of, saying
  "0 of 2 done" and then "1 of 2 done" as one is done, listing its parts in its form, each part saying
  what it is part of, a part's face naming it as a breadcrumb before its id that opens it; the board held to a kind (from its Filter) and gathered by what cards are part of (from its
  Settings); no line of the kinds' own in its Details, and in its Settings a card type taken away offered back and
  restored with the card of it.
- `cardreleases.mjs`: a board's releases: with none, no card's face says one, a card's form has no Release, the board
  laid out as a table has no Release column, and the board's Details list Releases with none yet; a release made from
  the terminal, the table has the column at once, a card's form offers it by name under
  Release and the saved card's face says 0.3.0, and one given it from the terminal says it without the board being read
  again; held to 0.3.0 from the Filter, its two cards alone; gathered by Release, a band for it and one for the rest;
  from a card's Release, Go to release opens its page: "1 of 2 done", its cards under backlog and done, Planned, and
  Mark released with a day and a git tag, which the terminal reads back and the page says (`cardreleases-*.png`).
- `queryline.mjs`: a line in the syntax of issue trackers' search typed in a board's search (card mythwright-36):
  `is:open label:ui` and Enter makes a Status chip and a Labels chip, leaves the search empty, shows the cart and the
  wheel alone and the draft's bar; `assignee:@me cart` holds it to the cart, keeping `cart` in the search; a column the
  board has not is said as not read; pictured typed, read and not read at 1280 and 390 wide (`queryline-*.png`).
- `cardclosed.mjs`: why a closed card was closed (card mythwright-36): two cards moved to Done from the terminal,
  pictured with the first one's form at 1280 and 390 wide; a done card's Closed as offers Completed, Not planned and
  Duplicate, Not planned saved is read back by the terminal and said on its face; another closed from the terminal as a
  duplicate of the bell says Duplicate of shop-3 without the board being read again; opened again from the terminal the
  first says nothing of it, and an open card's form has no Closed as (`cardclosed-*.png`).
- `cardtypes.mjs`: a board's card types under Card types, the first line of the Board settings of its Tools panel, as
  GitHub lists issue types: the four that ship in order, each with its mark in a colour of its own, its name and its
  description; New type's form (name with the keyboard, description, colour) makes Epic,
  the last row, kept with its description and colour; a row's ⋯ (inside the panel) has Edit and Delete: Edit in the
  row's place, saved; Bug deleted is in the Trash and offered back, its card no longer of it, and restored with it;
  no line for them or for Settings in the Details; on the screen at a phone's width with nothing sideways
  (`cardtypes-*.png`).
### Blueprints and runs

- `behaving.mjs`: a process of a behaviour, shown by what it says of itself and tabs of tables (card
  904): Runs first, Steps (counted over its runs), Triggers (what it is begun for), Settings and
  Versions, a run opened as its own page from its row; as a page (card 857): the lead saying what
  it is written in and its version, what it takes as a table (a name in code, a default as a value, Must
  be given), its actions as chips with their summaries as tips, and of a fleet's role the first few, More
  settings for the rest and a box finding one.
- `blueprints.mjs`: a project's Blueprints page, opened from its line in the side panel: a row a
  behaviour with its version, its settings as the project has them and its latest run (what it is
  written in is said in its details, not a column); one applied from a terminal listed as it begins, by what the page is told; one in
  the drawer with its settings, what it says of itself, its processes and its runs, a run opening
  its page; a process's Settings… changing what it is set to, which its row then says; Compare…
  beginning a comparison of it with another way, kept by the factory; a project that runs nothing
  saying so and what to do; by the boxes at 1280 and 390 (each row a card of its fields there).
  Run it with `LOOK` too.
- `noted.mjs`: a process's Note column in Activity's Processes (no column until a row says
  something), its cell red for a failure and amber for a warning by the view's own colours, and its
  Details… opening the drawer with the whole sentence; the warning is a process that keeps
  nothing, stopped by the daemon being started again.
- `activitypage.mjs` (cards 1101, 1102, 1104, 1103): Activity's page as it is laid out, with sixty processes of Shop: its tabs (Processes, Recent runs, Log, History) a row of their own under its title, at its left, above the Processes card, and the workspace, Running and All on the title's line at its right; Members' tabs under its title too; the Processes card's left and right edges its own ground from its tools to its foot, painted, with no line of the page's darker ground where its table begins (card 1102); in a window 1,100 tall the card reaching within 32 px of its foot, its count and page controls held in sight at its bottom with the table at its top (card 1104); a process's Open opening its page in the drawer (card 1103), Activity still the tab and no tab more, the drawer's head offering Open in new tab, Down and Up taking it to the row after and back, Open in new tab opening it in a tab with the drawer put away, Ctrl and Open and the middle button opening a tab at once, and a run of Recent runs pressed peeked at in the drawer too; at 390 by touch the tabs under the title and inside the screen, and a process's Open opening its page with no drawer (`activitypage-*.png`). Run it with `SCHEME=light` too.
- `processes.mjs` (cards 858, 859 C7, 901): Activity's Processes as one table, its tabs Processes,
  Recent runs, Log and History; its first view Processes, its columns beginning Name, Does and
  Blueprint, each row called for what it does (Shop's pipeline by its name, Build times, saying
  `build.ran → …` as its page says it; a watcher whose blueprint names nothing by its blueprint
  and key); the keeper of Shop's pipelines out of the way there, its pipeline under Shop's
  conductor, and in All processes called by its role with the pipeline under it; the tree rooted at the factory's conductor, held by element boxes
  (Shop's conductor and what is of no project one step in, Shop's watcher and pipeline under Shop's
  conductor, every row set in below a row one step out); the conductors labelled conductor, the
  Pipelines view holding the table to what is labelled pipeline; a label added in a process's
  details (its word made a label), shown in its row with no reload, said by `mw processes` and in
  the Log, and removed, leaving the Pipelines view; at a desk and a phone.
- `conductor.mjs` (card 859 C7): a conductor's page from the Bots tab's Conductors (the factory's
  before Shop's) and from its row in Processes: the channel it speaks in, its process, What it
  looks after, Undecided, What it did lately; a second process applied from a terminal and one
  that fails on its first run coming in with the page never read again, the failure with its `mw
  apply --process <id>`; Apply again; at a desk and a phone.
- `compared.mjs`: comparing ways of starting something, begun from a terminal, the columns of
  measurements, ending a comparison, a gradual rollout's shares (the drawer that begins one is
  `blueprints.mjs`'s).
- `find.mjs`: Ctrl+F in the code editor over a file read and one being changed: the bar, matches,
  keys, replacing, Escape order.
- `scrolled.mjs`: a long file scrolled fast is numbered and coloured on every frame.
- `pipelines.mjs`: a run's own page as a pipeline run, its steps one table (card 899: Step, Status,
  Action, Started, Took and Made, the failure let fail said so, a row with a log opened into it, a
  call opened into its child's steps, rows open as left when the tab is shown again), and a project's Pipelines page (its own
  behaviours that ran there and what its triggers name, rows of its table, each opened in the
  drawer; its All processes view with the board's process among the pipelines) with Run, asked of the triggers where they are kept, and a refusal of theirs said.
- `fillruns.mjs` (card 1099): a pipeline's Runs in its drawer one table of what each round wrote, the filled table's
  own columns first and then When, Wrote, Source and Actions; the latest round, which changed nothing, one quiet line;
  the build said again Changed, its Seconds saying what it was before to whoever points at it, and its source; six
  builds of one event a line with three under it and a line of three more, which opened shows all six; a round's Diff
  opening what it wrote; a build said while it is open coming in first; at 1280 and 390 wide nothing over anything
  else (`fillruns-*-<width>-<scheme>.png`).
- `measured.mjs` (cards 948, 949, 1100): neither a project's Pipelines page's head nor its Insights page's holds a switch; the Pipelines table's New offers Builds, tests and deploys, and chosen, the table lists Builds, Test runs and Deploys and New offers them no more; a build measured from a terminal (`measure client --project shop -- <program> version`) passes the program's output through as it was and is a row of Builds, client and passed; its views Time over days and Passed and failed each draw a mark, the second coloured by result; the gear of Builds' row opens its details (its settings and contract), whose Take them away… asks first saying their rows stay, and taken away the rows are Paused, the row of Builds stays and New offers them again; at 390 px New's line for them is inside the window (`measured-*.png`). Run it with `SCHEME=light` too.
- `pipelinetable.mjs` (card 809): the Pipelines page as one table and a view of it laid out as a
  graph: headed with the pipelines mark, as its side panel line is (not ▶); Build times, Merge
  trains and a pipeline of the project's own as rows, Name, Does and Blueprint first, each saying
  what it does (`build.ran → Build times`, `by hand → nightly`; card 901, no kind); a row's title opening it in
  the drawer; the view's search holding it to one row and back; its Pipelines view laid out as a
  graph (a view added would begin with no filter, and draw every process): eight things
  (three pipelines, three sources, two tables) and five links said by the stage, each thing said
  where it is seen inside the stage's box, none over another, most names written, the legend
  saying Pipelines 3, Sources 3, Tables 2; gathered by State, the legend On 2 first and a
  pipeline drawn in its state's colour (read off the canvas where it is seen); a pipeline pressed
  where it is drawn opening its drawer and chosen, a table pressed opening that table; searched,
  the graph holding what is found and what it names; at a phone's width (a phone of its own) the
  table and the graph with nothing scrolling sideways, the stage in the window and a pipeline
  tapped opening it; nothing thrown, the page never read again. `SCHEME=light` for the light
  (`pipelinetable-*.png`).
- `testruns.mjs`: a segment's command runs recorded into a table named by `record_to`.
- `logtab.mjs`: a table's column said to name a file from its menu; Open in a cell and in the row's
  form opens the file in a tab of its own once its folder is added in System: its last part,
  found in and stepped through, Jump to end, a line the check appends shown without a reload, a
  path in no folder refused with its sentence, and the tab at a phone's width.

### Tables, board and records

- `quickedits.mjs`: quick edits to one row of a table, each order made by holding the grid's readings
  of the rows it is told of (`page.route`): by the pointer, Note, Shelf and Note again, each cell
  showing what was written as soon as it is saved with every reading held; by the keys, F2, End and
  more words in Note, Shelf and Note again, the daemon holding both of Note's; a reading answered
  after the first save handed to the page after the other two were answered, the grid still showing
  the last; and the reading after the last save dropped on its way. The grid shows what the daemon
  holds each time, and after a reload; a row nobody edited as it was.
- `records.mjs`: a card naming a record of another table, picked in the picker and opened from
  its cell; one gone said so in the picker; in the card's form each named once, a sprint's name offering
  Go to sprint; a tick cell's width.
- `linkpick.mjs`: an order's Parts cell over three hundred parts (`ROWS=<n>`): what it names listed
  plainly, the five last edited offered before anything is typed, a search and a part's number finding
  one, added by the arrows and Enter, removed by Backspace and by ×, Escape keeping it; Go to part; the
  same at a phone's width by touch; the page never reading the parts whole, and only a few rows at a
  time or rows by id.
- `pagerelation.mjs`: a relation of pages (card 751), declared by a blueprint: a question's cell
  naming a page by its title with its icon, its words opening the page; one naming a page since taken
  away a hidden page in the faint tone, its title nowhere and no way to open it; another question's
  picker offering the pages last changed, finding one by part of its title, added by Enter as the
  terminal reads it; a column somebody added changed to name pages in its Change type, Pages offered
  first; somebody from whom a page is kept (the daemon made to list none of it) seeing it as a hidden
  page, its title nowhere on the table; at a phone's width the picker inside the window.
- `dependencies.mjs`: a board's dependencies (card 726): a card given what it waits on from its drawer, the
  other said to block it (Blocking in its drawer, and as the terminal reads it), the quiet `blocked` mark on the
  board naming it on hover and on the keyboard in a line under the marks that eases open over 180 ms (at once with
  less motion) and lets the card down without moving the mark, with no tooltip saying the names again, the drawer
  saying it is blocked; moved to Doing by keys under
  each of the board's Dependencies (allowed with a notice; Ask first, Cancel leaving it and Move it anyway
  moving it; refused by the daemon with its sentence and put back); a ring refused; at a phone's width the mark
  within its card and the part within the screen.
- `waitson.mjs`: a card's Waits on and Fixes, each with what it does said under it; a card
  added to Waits on from the cards offered and found by part of its title, kept, and said once in the
  form, by its title listed in the picker, which opens a menu of Go to card alone (by a press, Space or Enter; Escape puts it away), Enter on
  that opening the card with a way back, and the press doing the same; the empty review
  fields, in its Stages tab, saying what applies, the column's or by default.
- `hiddenacross.mjs`: a card waiting on a card of another board that whoever reads it may not read (card 1119), at 1280
  and 390 wide: Grace, given Shop alone, opens Shop's card waiting on Office's card and Shop's other; its Waits on lists
  Shop's by its title and the other as "A card you cannot read", with nothing to press or remove and nothing of it in
  the drawer, within the screen; she takes Shop's card out and saves, and Office's card is still waited on as the
  terminal reads it.
- `waitsacross.mjs`: a card waiting on a card of another project's board (card 1079), at 1280 and 390 wide: Shop's
  card's Waits on offers Office's card as part of its title is typed, with its project beside it; chosen and saved, the
  card waits on it as the terminal reads it, and opened again lists it by its title with its project beside it, within
  the screen; Office's card says it blocks a card of other boards, Shop's, by its title and project, within the screen;
  Office's card done by the terminal, Shop's, whose board moves a card freed to Ready, leaves Backlog on Shop's board as
  it is looked at (the fleet takes it on from Ready at once), its history saying the bot moved it to Ready, and its
  rules say so.
- `icons.mjs`: choosing a table column's icon, kept for everybody.
- `headed.mjs`: a column head's one button and menu: its Filter opening the view's Filter on a
  condition of the column, gather, figures, freeze, hide, move, sort (the reader's draft of the
  view, on each page they have open); runs `widths.mjs`.
- `widths.mjs`: dragging a column's width edge; saved once, per view, at the usual text size; the edge across the line
  between two heads, caught a few pixels either side of it.
- `widthslow.mjs` (cards 1314, 1315): a column's edge with the browser slowed eight times (`THROTTLE=<n>`), framed as the
  desktop window with its last tabs kept drawn: the frame it is taken hold in (few elements restyled, nothing laid
  out) and its first move's; a drag on a table of four hundred rows read a window at a time, the head under the
  pointer at every frame, no row or table drawn again, no tip and no `title` taken on the way, the elements restyled
  a frame held; a column the view says nothing of made narrower on the table scrolled to its end, its width and edge
  following at every frame and nothing moving once let go; frozen columns, the one after still against the one held,
  no row drawn again; a narrow table of five columns, the edge under the pointer out and back; the table with every
  cell's words wrapped, its title made narrower and back, held as the rest; and the
  grab again beside a board of three hundred cards, a topic of six hundred items and a channel of two hundred
  messages kept drawn while away, under a tenth of the page restyled. Counts held always, frame times where the machine was
  quiet (`machine.mjs`); `MEASURE=1` only says (`UI=<folder>` for another build).
- `columned.mjs`: columns added, renamed, retyped, copied and removed by people; choice options
  edited; the form a column is added by with the side panel's menus' edge and the client's field in it.
- `colformlook.mjs` (card 884): the Add column popover in today's look, made a Button, by computed styles against the
  client's own put beside it for the measure: the panel as the side panel's menus (ground, edge, corners, shadow) and its
  kinds as their lines (height, inset, the icons' grey); the column's name, the words on the button and both selects the
  client's one field (height, edge, ground, corners, size and weight of text), each 8 px in from the panel and one width;
  Opens and Does the client's segmented control, the pressed one and the other alike; every label and the foot one size
  in the faint grey; Add column the primary, as tall as the client's; nothing else in the accent. Pictures of it as Text,
  as a Button that opens and one that does; run it with `SCHEME=light` too (`colformlook-*.png`).
- `sittings.mjs` (card 853): a card's body saved four times by Ada, its title changed between the third and the
  fourth: its own History, Activity's History and the board's Analytics each draw the saves as one line where the
  newest stood (`Ada wrote in its body · 4 saves in under a minute`), the title's change and the making of the card
  lines of their own; Each save opens the four under it, the newest first, each with its time and words, and says Fold
  the saves; What it changed shows the body from before the first save to after the last, the title not among it; at a
  phone's width nothing over anything else nor sideways (`sittings-*.png`).
- `analysed.mjs`: a board's Analytics from Analytics beside Follow in its head, a tab of its own:
  who looked (people and an agent marked so, each with their views), today's views and viewers
  in the chart, who did what counted as one table (card 774), the factory's bot by its face, sorted
  by Commented from the view's Sort, everything that happened
  newest first, held to a person and to a kind and back, a move made from the terminal coming in
  at the top as it happens, a line opening its card in the drawer; nothing over anything else on a
  desk and at a phone's width; System's Views with one's own switch and the factory's.
- `everyhistory.mjs`: Activity's History, the tab after Log: of the workspace the side panel is
  of until the page's own choice says every workspace; each line's who, words, where (project,
  table, record, each a button) and when; the next window read as its foot comes into sight;
  held to a person, to settings and to words; a row opened from its line by the keyboard and a
  card by a press, each in the drawer; a move made from the terminal coming in at the top; at a
  phone's width nothing over anything else; History among the side panel's Activity parts.
- `stamps.mjs`: Created and Last edited: an existing view offered nothing of them, turned on under
  Columns shown as columns, read and not written; sorted by Last edited, held to edited by me and in
  the last day; the board offered nothing of them, Last edited turned on and off on its card's face;
  a card's form saying them under Details.
- `buttons.mjs`: Process logs made by hand on a wide table (`+`, Button, the file the Log column says, in the drawer),
  held at the right edge however the table is scrolled; a log in a folder not allowed refused in the daemon's sentence;
  the folder added; the log raw in the drawer, at its end, found in, wrapped, copied, followed as it is written; a gone
  log and one taken away while read said plainly; a button that sets State for a row; somebody who may not change the
  columns given nothing that changes them, and the button all the same; a phone, where no button is held and the one
  scrolled to is whole and opens the drawer (`buttons-*.png`).
- `byhand.mjs`: a table whose rows are not written by hand offers no editing (a choice's Options
  only, for its colours), its row's properties each read as words, nothing to press, and no Remove (card 1131); a
  table said so from
  its Details (Rows written by) is read-only at once and editable again when said back. Its rows are put in
  with `mw record add --override`, since the daemon refuses them to anybody but what keeps the table (card 785;
  so are `hued.mjs`', `tabsstay.mjs`', `toldtabs.mjs`' and `gitwork.mjs`').
- `credited.mjs` (card 824): a row of Build times a pipeline filled says Created by and Last edited by
  `conductor · Build times` in its cells and its drawer's foot, never who set the pipeline up; its
  drawer reads every field as words (a choice its chip, the log's address a link, the long command
  as wrapped text) with nothing to write in or press, no toolbar, Save or Remove; its history says
  `conductor (Build times)`, and something said on it is kept; a note of a table people write has values
  changed in place, Remove and no Save (card 1131); a phone (`credited-*.png`, `SCHEME` dark or light).
- `scrollbar.mjs` (card 977): a wide table of 400 runs drawn as it is scrolled, its scrollbars drawn (`--hide-scrollbars`
  left off): the head's measured height said to the track (`--grid-head`); beside the head nothing of the scrollbar and
  just under it the thumb, at its top; scrolled down the head staying and the thumb come down; scrolled sideways the
  head coming with the rows (`scrollbar-*.png`).
- `rowfound.mjs` (card 976): a table of 2,500 runs read a page at a time, opened at the address of the 2,000th: the row
  in sight under its head and marked within the first frames after the drawer shows; its mark a layer's `transform`
  in each cell, scaled from the row's left edge, 450 ms, coming across from the left at three moments
  (`rowfound-sweep-*.png`), then held over the frozen cells too with nothing moving; another row opened taking the
  mark; a search that leaves it out said at the top of its form, Show it clearing it and the box; with less motion,
  marked at once and no sweep.
- `rowschosen.mjs` (card 1091): a table of 450 notes, more than the window drawn. At 1280: a row's box shown where the
  row is pointed at and on no other; pressed, its row chosen and every box shown; Shift with a press on a box chooses the
  run, Ctrl with a press on a row's cell adds and takes a row, never opening the cell; Escape lets go. By the keys:
  Shift and Space, Shift and Down twice, Ctrl and A, Escape. The head's box chooses all 450; Copy puts a line of heads and
  450 lines on the clipboard; Export CSV writes 451 lines; Set… gives every row a column's value in one request to the
  daemon and none a row; two rows deleted in one request, into the Trash, both back by Undo; Open each opens the first
  chosen row's form with `1 of 2` and Next to the second. At 390 by touch: a finger resting on a row chooses it (held by
  the protocol's touches until the bar says so), a tap chooses another, the head's box all, × lets go, and the bar is
  inside the window (`rowschosen-*.png`).
- `rowshade.mjs` (card 1024): a table of five interests, in dark and light, at 1280 and at a phone's 390: a row opened
  from its own table, and one pressed where the table is unfolded in the side panel (wide, a second one pressed with
  the table showing), each marks that row alone: the mark drawn by each of its cells, never the row's own (a table's
  row holds nothing placed in it in WebKit, where the row's layer lay over the whole table), and by the picture's
  pixels the other rows and the room under them on the page's ground (`rowshade-*.png`).
- `bigtable.mjs`: a table of many rows read a window at a time, sorted, held to one thing of a
  column from its menu's Filter (a chip, whose × shows every row again), searched, gathered, and
  read again by itself a moment after rows change, the row at the top of the screen kept.
- `headstrip.mjs`: what is above a table's heads as its rows scroll under them, at each density and a
  zoom of 1 and 1.25, for a table of ten columns and one whose columns are in groups: by the boxes,
  the heads at the top of what scrolls and no room between the band of headings and the heads, no
  row at any point from the tools to the heads' foot, and by what is painted, every line of pixels
  there as it is with the rows hidden (in Chromium: what WebKitGTK paints is not held).
- `boardrows.mjs`: the board's table with three thousand cards, drawn a window at a time: the
  wheel down and up, jumps along the scrollbar and the pointer down a hundred rows, each frame to
  a budget, no frame with a band of the table bare, the table not drawn again and nothing laid out
  as the pointer moves, the row under it lit the next frame; at rest anywhere, at the end, after
  End and Home from a cell, sorted, in bands (folded and opened), a cell changed in place and a
  card opened by its row's Open; and the same cards as a list and as a gallery, to the same budget.
  Its frames, longest tasks and times laid out are held where the machine was quiet (`machine.mjs`) and on a busy
  machine said with why; bare bands, the table drawn again, layouts and the row lit the frame after are held always (card 986).
- `hovering.mjs`: the board's table of three hundred cards crossed by the pointer one row a frame,
  with the factory quiet and with ten things a second happening in it (cards moved, messages
  posted), the browser four times slower: every row lit at the frame after the pointer got there;
  the crossing drawing nothing of the table again (neither it nor a row: a hover is the browser's);
  the cards changed drawing again their own rows and those whose place they changed, never every
  row shown; a change of the row pointed at painting no more than 60% of the script the same thread
  ran at each move of the same crossing (each row a painting of its own, `table.css`: a quarter to a
  third measured, all of it with the page painted at each move), a measure a busy machine moves on
  both sides alike, and each thing that happened at most 60 ms of its script, both read as the
  browser's thread time (card 986). Where the crossing was quiet (`machine.mjs`), a change painting
  no more than 2.5 ms a time the browser is slowed, and with cards changing no frame of the crossing
  over 100 ms and at most ten over 50; on a busy machine those are said with why and not held; and the first row's Status opened over the rows under
  it; and the page at rest with the agents' mark on it drawing nothing once it has breathed (card
  955). It says, from the browser's trace, the frames, the longest tasks and the time spent
  working out styles, laying out, painting and running script, at rest and per change of the row
  pointed at.
- `firstload.mjs`: the client's first load over a remote link (card 1296): a factory of 25 projects
  across five workspaces, the client opened cold at `/about` and at `/` in a browser whose network
  is made a remote one (Chromium's emulation: `LATENCY=` 50 ms to each answer, `DOWN=` 5000 and
  `UP=` 1000 kbit/s), three times each: the requests made, the kB that came over the network for
  them as sent (gzipped where they were) and the ms until the client was drawn (its rail, the
  loading screen going), the middle of each held to `[firstload]` of `build-budget.toml`; the
  time only where the machine was quiet. `LIST=1` says each request before it was drawn with its
  bytes and encoding, `FRAMES=1` what the event stream said meanwhile, `SHOTS=1` keeps a picture of
  each address, `MEASURE=1` only says what it measured. Walked alone, as the resting-rate ones are.
- `reload.mjs`: the client reloaded with its files in the browser's cache (card 1318): the same
  factory as `firstload.mjs` with `AGENTS=` 20 idle agents more (70 with the fleets'), opened at
  `PATH_AT=` `/` once, then reloaded `TIMES=` 5 times at each speed of `RATES=` 1,4 (Chromium's
  slowing of the page's processor; 4x is near the desktop window's engine): the ms until the
  rail was drawn, until the loading screen was gone from the page, the requests that reached the
  daemon until then and until the network was quiet (those the browser's cache answered said
  apart, card 1321) and the ms until the API was first asked, the middle of each held to `[reload]` of
  `build-budget.toml`; the times only where the machine was quiet. `LIST=1` says each request
  before the screen was gone with how long it took, `MEASURE=1` only says what it measured. Its
  factory and its signed-in browser are `seeded.mjs`, which `firstload.mjs` shares. Walked alone.
- `restrate.mjs`: a factory at rest, four projects with their fleets and stand-in agents and
  nothing asked of it, read from `/proc` three minutes with no page open and three with a page
  on a board's table: the daemon's processor time and its threads woken a minute, the page's
  renderer's processor time, and the frames the page draws in ten seconds, each held to `[rest]`
  of `build-budget.toml` and said by thread, with the events said meanwhile (card 956). A wake is a
  thread giving up its processor and woken again; the times the machine took one off a processor are
  said apart. Wakes and frames are held always; processor time a minute only where its minutes were
  quiet (`machine.mjs`), and on a busy machine said with why (card 986). Then each
  other page a person leaves open, a minute each by its address (the start page, a channel, a board
  laid out as a board, a project's table, Activity, the agents): what its renderer spends and the
  frames it draws, the most of any held to `other_pages_ms`, `other_pages_frames` and `other_pages_wakes`, a field that
  opened with the keyboard let go of first and said (card 49). `PAGES=` and `PAGE_MINUTES=` choose.
  `HISTORY=1` adds its line to `docs/rest-history.csv`, `PERIOD=1` says when the daemon wakes a
  tenth of a second at a time, `MEASURE=1` only says what it measured. Linux only.
- `linkclicks.mjs`: a page's links as Notion has them (cards 963, 964, 966): an outside link with its
  site's icon just before it on its line, read from the factory, which fetched it once as the page
  was written, from a site on the loopback; a click on it offering both ways at the pointer and Open
  beside reading it in the drawer, and, the reader's
  setting the browser, opening it in a new tab; a click on the link the caret is in placing the caret
  and opening nothing; Ctrl with a click on a paragraph placing the caret there and choosing nothing
  whole; Ctrl with a click on the link opening it the other way; the site asked nothing as the page is
  viewed; and, turned off, a plain mark before the link.
- `articles.mjs` (card 966): a link read in the drawer: a click on a page's link, Open beside chosen, opening its article as
  the factory read it out of the page it fetched once, its site in the drawer's head and no line of it
  under the head (card 1214), its headline, its words, lists, quote and links made whole, nothing of
  the page's menus or footer; Open in browser in the drawer's head opening a tab; a page kept for subscribers and one drawn by its own scripts each saying so; set to
  the browser, a click opening a tab and Ctrl with a click the drawer, read again from what was kept
  (`articles-1-read.png`, `articles-2-kept.png`).
- `bookmarks.mjs` (card 967): a daily note as LifeOS writes one, each pick a paragraph that is only its link with the
  reader's line as its title: each drawn as a card of what its page said of itself, which the factory fetched once as
  the note was written from a site on the loopback (its headline, the reader's line over the page's own summary, the
  site's name and icon, the picture); a page that said nothing a plain card of the link's words; the run a feed, two to
  a line where the page is wide and one where it is narrow; the two of a line (a long headline beside a short one) as
  tall as each other, their footers on one line at their feet, the picture its own height (card 1213), at 1400 and
  1280, and on a phone at 390 one to a line with nothing made taller; a press offering both ways and Open beside reading the link
  in the drawer, and Ctrl with
  a press opening it in a new tab; from the keyboard
  the card chosen whole and Enter showing its line; the site asked nothing as the page is viewed; and, turned off,
  plain cards (`bookmarks-1-feed.png`, `bookmarks-3-off.png`, `bookmarks-4-even-1280.png`, `bookmarks-5-phone-390.png`).
- `framecaption.mjs` (card 1016): a daily note's line that is only a link to a project's page (`/lifeos/run/web/…?h=150`)
  drawn as the page in a frame with the link's words its caption over it, underlined where pointed at; pressed, the page
  run in a tab of its own (no outside link's menu); with Ctrl, in a tab of the browser's own; at 1280 and 390
  (`framecaption-*.png`).
- `linkbeside.mjs` (cards 1018, 1019): a daily note that is a library's document written by a blueprint through the
  runner's file action, nobody's edit: its bookmarks fetched once all the same, each card with its picture, its site's
  icon and the day the article was written at the right of the site's line (`5 Dec 2026`; none where its page says
  none); a press offering both ways at the pointer with their keys; Open beside showing, for a page that refuses
  frames, its article as the factory read it with its picture and Open in browser, and nothing said of the note it was
  opened from, and, for one that lets itself be framed, the page itself in the factory's sandboxed frame; Ctrl with a
  press, and Alt+Shift+Enter, opening a browser tab and Alt+Enter the drawer; the site asked nothing as the note is
  viewed; at 1280 and 390 across (`linkbeside-1-cards-*.png`, `linkbeside-2-menu-*.png`, `linkbeside-3-article-*.png`,
  `linkbeside-4-framed-*.png`).
- `pasteas.mjs` (card 1217): an address from a site on the loopback pasted on an empty line of a daily note (a library's
  document a person writes): a menu at the caret headed Paste as, Mention, Bookmark, Embed and URL in that order, the site
  asked nothing as it is shown; Escape leaving the address plain; Bookmark by the arrow and Enter fetching the page once
  and drawing its card with its headline and picture; Mention by the pointer a chip of the site's icon and the headline,
  writing going on after it; Embed the page itself in the factory's sandboxed frame where it lets itself be framed, and
  where it refuses the menu saying so with Bookmark offered instead; a page not there a plain card saying why where it is
  pointed at; a plain address line turned into a bookmark from its block's menu (Ctrl and /, Turn link into); `/bookmark`
  asking for an address; the file holding each in its Markdown, and viewing the note again asking the factory nothing,
  each page asked once; at 1280 and 390 across (`pasteas-1-offer-*.png` to `pasteas-7-asked-1280.png`).
- `linkpanel.mjs` (card 1137): a link opened beside its note, the row it is over it, scrolling as one: a row of Lifeos's
  Articles of a dozen properties, Open in browser at the drawer's head, the properties once Properties there is
  pressed (closed at first, cards 1212 and 1214) and then the framed page; the drawer taller than it shows; the frame
  as tall as the drawer shows, and scrolled to the end filling it to within a few pixels of its head and its foot;
  Properties pressed again closing them, the frame then up under the head at the same height, and still closed for
  the next link opened, until Properties opens them; the note keeping its own row beside the link at each picture
  (`pageRowKept`, card 1241); at 1280 and 390 across (`linkpanel-*-<width>-<scheme>.png`).
- `linkrow.mjs` (card 1048): the row a link is, at the top of the drawer it is read beside: a day's note bookmarking a
  row's address of a table of articles (a rating of 1 to 5 and why), a private table's row and a page that is no row's;
  opened beside, the drawer at the workbench's top on a ground of its own (card 1218), its head one line, the » and
  the site at its left and Properties · 2 and Open in browser at its right (on a phone the site, Properties, Open in
  browser and the », as before), nothing between it and the framed page (card 1214); the row's properties closed in a
  browser that has said nothing (card 1212), Properties naming the table in its tip; pressed, the row's table and name
  and its two fields over the framed page, each Empty, what the notes are for said where it is pointed at, and open
  again after a reload; a rating chosen and why written there, the row holding both and each change said once;
  Properties pressed again closing them; nothing over a page that is no row's and no Properties; the private row to the owner and nothing of it to a member who may not read its
  table; the private row opened again with its read dropped twice as the network changed, read again by the drawer and
  shown; each bookmark pressed once its box is still (a drawer put away widens the page and the feed is laid out in two
  columns a frame later: a box read in between pressed the next card, card 1248), the drawer framing the link pressed
  and its own link's row answered; a wait for the row that times out says what the drawer holds, what the page asked of
  the row and the tables and what each answered, and what the daemon answers now; the frame's foot within a few pixels of the drawer's once the drawer is scrolled to its end (card 1137), and
  nothing under the pointer that draws a label of its own once the drawer is open; the note keeping its own row beside
  the link at each picture (`pageRowKept`, card 1241); at 1280 and 390 across (`linkrow-*-<width>-<scheme>.png`). In the side view (cards 1210, 1211): each grip clear of its
  name and of the drawer's edge and beside its own line, at 1280 and 390; a press on Rating's grip moves and saves
  nothing; dragged below Notes it is put after it, saved once, each grip then beside its own line
  (`linkrow-1b-moved-1280-*.png`).
- `linkfit.mjs` (card 1187): a link's side view as wide as the drawer, its row's properties on lines of their own: a
  day's note bookmarking a news article that refuses frames, which is a row of a table of articles whose Subjects is a
  chip, whose Why is three lines of words and whose Picked on is a day; opened beside with the drawer 420, 700 and 940
  wide and on a phone 390 across, its properties opened by Properties in the drawer's head (cards 1212, 1214), every property's text inside its own row's box, no two rows' boxes overlapping, Why
  over several lines in a row as tall as it, the properties box, the headline and the picture as wide as the drawer
  less its padding, and no word of the row or the headline broken over lines (`linkfit-<width>-<scheme>.png`).
- `metered.mjs`: the client's frame meter (card 960): off, nothing of it on the page and no frame
  drawn at rest; turned on from the command palette, its readout in the bottom right corner, by its
  box, saying the gaps between frames while the pointer crossed the board's table and at rest; on,
  under 1% of the page's time at rest more than off, from the browser's own counts; kept so, a minute
  of it a row of the application project's Client frames with its engine and window; turned off
  from its readout, nothing running again.
- `restrate-tabs.mjs`: the factory at rest as `restrate.mjs` has it, with its page showing a topic's
  page in its live room and the last four tabs it showed kept drawn and hidden, as the desktop window
  keeps them (card 972): the daemon's wakes and processor time a minute, what the page asked of it
  by address, the renderer's processor time and wakes and the frames drawn at rest, held to `[rest]`
  as `restrate.mjs` holds them (processor time where its minutes were quiet).
  `AWAKE=0` keeps no tab drawn, to set against; `PERIOD_PAGE=1` says when the daemon wakes. Linux
  only.
- `boardspeed.mjs`: a board of a thousand cards, eight hundred in Done, with ten changes of its
  cards a second coming through the API, the browser four times slower: a press on a card to its
  drawer within 100 ms (the first, which reads the form's code, 200), no frame over 100 ms and at
  most two over 50 at rest and while a card is carried onto Done, and the board never read whole
  for a change of one card; then Done counting every card with its newest fifty shown and Show
  more at its foot, Show more reading the next fifty with only what is in sight drawn, a card
  moved into Done from a terminal drawn at its top, a card changed where it was not read left
  out, and the board's search finding a card of Done that was never read; Done, with some two
  hundred and fifty cards read, scrolled down and back up a third of its height a frame, at the
  machine's pace and eight times slower, with every card in sight drawn at every frame (its
  title laid out, no stretch of the list in sight without its card). What it keeps is bounded
  (frame times in a buffer that does not grow, at most twenty changes on their way, its process
  and the page's script under 2 GB), and it says the peak memory of each process under it.
  Its times (a press to the drawer, frames at rest, carried and let go) are held where the machine was quiet
  (`machine.mjs`) and on a busy machine said with why; the board not read whole and every card in sight drawn are held
  always (card 986).
- `beside.mjs`: tables that sit beside a board, opened from its Details, column marks and their
  menus; a stage's row changed in place from a column's menu (card 1131), an action's switches kept as they are
  turned and laid in the properties' value column, and the agents' row with a heading over each group of its
  properties and its Holds said the usual, open by area in the cell's panel; the agents' table's seven groups of
  columns (What they activate since card 1204) at a desk and on a phone.
- `arranged.mjs`: a fleet's agents and stages tables opened as tabs and edited; a row's Count changed in place in
  its drawer, nothing written while it is typed and the fleet following it once Enter keeps it (card 1131).
- `ordered.mjs`: a board's cards by what comes first, bands by feature and label, labels'
  colours, a label picked in a card's drawer from those already on the board's cards.
- `nested.mjs`: notes by period, each table naming the one above; private days. A shop's listings naming its products (card 1185): a product opened in its table, its Etsy listing opened in place with its fields in the order of the listings' first view, its long description folded with Show more, its title changed there and seen saved, in its drawer and its History; what is open kept after a reload; the view changed to leave out the tags, and the section set to another view from its menu; at a phone's width within the window; the same open in the product's drawer and on a page showing the products; a reader who may not change the listings reads them.
- `notestree.mjs`: the same notes as one Notes tree in the side panel, opened down to a day, its
  boxes; a week written under a month with its `+`; a day's properties opening its week and
  moving it to another; no days for a key kept from them.
- `slid.mjs`: a card moved from a terminal slides to its column; one a stand-in fleet takes on
  from Ready at once lands in Ready and then slides on to Doing, read frame by frame; when nothing slides.
- `flight.mjs`: on a board whose columns scroll, a card's flight read every frame stays within what is
  in sight of the board: from out of sight in Backlog it enters at Backlog's edge, to the foot of
  Doing out of sight it leaves at Doing's edge, and with neither end in sight nothing flies; at
  1280 and a phone's 390, each held half way for its picture (`flight-*.png`; card 1034).
- `addcard.mjs`: a board's Add card at the right of its views' row: on their line while they fit,
  with more views than fit the views under it on a line of their own, scrolling sideways by wheel
  and trackpad with Add a view in sight, Add card not moved a pixel; the view looked at kept in
  sight in that row as the board opens, as one is chosen and as one is added (gliding there, at
  once with less motion asked for, nothing but the row moving); the same on a phone's width
  with one view and with many; pictures of the head each way (`addcard-few.png`,
  `addcard-many.png`). The new card's form in the drawer in the first column, filled in and added
  to another column at its foot, drawn before the board is read again, then sliding when moved;
  added to Ready where a stand-in fleet takes it on at once, drawn in Ready and sliding on to
  Doing; the Details' line and Cancel; nobody without `board:write` offered it.
- `carddetails.mjs`: a card's Details written as a document is: twenty lines tall with the
  composer's tools along its top (no underline or strikethrough); Tab from the title into it and
  on to Labels, Alt and F10 to the tools, the arrows along them, Escape back; `# Goal` a heading as
  typed, a list from the toolbar, a word bolded with Ctrl and B, Source showing the Markdown and
  back; saved, `mw record show` holds that Markdown. A card `mw` wrote with headings, a starred
  list in a list, a fence, a link and a table opens formatted, is saved byte for byte unchanged,
  and with a word added and a link made with the tool only its last line is written again. A new
  card's form and a row's long field have the same box; on a phone's width the box and its tools
  are in the window; nobody without `board:write` can write in it (`carddetails-*.png`).
- `review.mjs`: a card sent back from review; who said each thing with their picture; the drawer
  edge; one sent back as often as its stage allows given one more round.
- `cardcost.mjs`: what a card cost by round, in its drawer's Stages tab, and an agent named on it answering there, counted apart from its rounds and in the whole.
- `cardpath.mjs`: a card's path at the top of its Stages tab, right after Details, on a board with a Staging column no rule moves cards out of: a card that went Backlog, Ready, Doing, Review, sent back, Doing and Review again, held there by its stand-in reviewer, is drawn with each stay solid (the review that sent it back marked so, with its reviewer; its worker on each stay it was worked), where it is now marked with its reviewer at work and its council of one said on that same node (no second node of Review), and dashed ahead Staging waiting for a person, Done, and back to Doing on fail from where it is, each branch's condition on its edge; Seats is there and not in Details; two seats typed in redraw the expected review as waiting for a person before anything is saved, the card unchanged, and emptied it is as before; the node of the review that sent it back opens what happened there, whose round 1 of what it cost opens marked and in view; nothing of the drawing over anything else or out of its width at two widths and a phone's, where its branches are under the node they leave; the light theme; let approve, it is in Staging waiting there for a person with only Done ahead, and `mw board path` says the same (`cardpath-*.png`).
- `stagedetail.mjs` (card 1294): what a stage of a card's path opens, in its Stages tab: a card worked from Backlog to Done by a stand-in worker that says what its turn took, said something on in Done and sent back to Backlog with a reason longer than a line, worked again and done; every node a tab of one list (vertical, one reached by Tab) with no tooltip of its own; Done pressed opens under the drawing when it came and left and how long, the whole reason it was sent back with round 1, what was said there, and its line marked in History; the first Doing who brought it there, its turn with its tokens and cost, what its turns came to, Round 1 of what it cost marked, and the turn's log; by the keyboard the arrows, Home and End moving without opening, Enter and Space opening, Escape closing with the keyboard left on the stage; what was said opened marked in Comments; Times drawn with a bar for each column, the longest the whole track; nothing of what a stage opens over the drawing, past the drawer or scrolled sideways at 1280 and 900 (under the drawing) and 390 (in place under the stage pressed, over the next), in the dark theme and the light; `mw board path` saying the whole reason and each stay's turns. `SHOTS=before ONLY_SHOTS=1` takes the pictures of the path at each width and theme and holds nothing, for the code before (`stagedetail-*.png`).
- `cardnow.mjs`: what is being done with a card now, on the stage it is in at the top of its Stages tab: a stand-in worker that says the step it is on and waits at a gate the check opens after each; Doing is one node saying the worker is working on it, for how long (going on by the page's own clock), its last step and a moving pulse, with no second node of Doing; the next step is on the node as it comes; pressed, it opens what is being done there, whose Its log opens the turn's log, every step so far and the next put under them as it comes, with the way back to the card; `mw board path` says who has it in hand and the last step, and `--log` prints the log; a card given to Ada says she holds it and the last thing she said on it, not live; at a phone's width and in the light theme nothing of the drawing over anything else; the gates opened, nothing is live where it is (`cardnow-*.png`).
- `ruled.mjs`: a board's rules and the one button at the head of every column: Ready's menu, opened before the rules are answered (held back until it is open), says its rule as they come in a sentence beside the bot's face and name, with Rules, Filter and Sort; Doing's says the bot brings cards there from Ready, with how many are at work and free, while Doing's head says nothing as nothing is at work or waiting; pausing the rule from the menu marks the button and leaves cards in Ready, whose head says they wait, and Doing's says "Paused"; filtering Ready by a label says "2 of 3" in its head, after a reload too, and the head shows them all again; sorting it newest first; resuming the rule has the bot take the first card, given to the worker, its History saying "conductor assigned it to shop-worker-1 · by the rule for Ready"; and `mw board rules` says the same sentence.
- `viewfilter.mjs`: a view's Filter and Sort as Notion has them, on a table of builds: Filter by Enter drops a dialog under itself, inside the window, the keyboard in its box; typing narrows the columns and Enter opens a new filter's editor; Escape gives the keyboard back to Filter. Builds only from today (a day is Today), then more than 3 points too ("and"), a chip pressed and changed to at most 2, words that contain "flaky" in any case and none, a choice any of passed, a tick checked, made today and not yesterday; each a chip of column, condition and value, taken away by its ×. Sort lists the columns, then a second sort moved first by the arrow on its handle and back by dragging it, the head of the column first sorted saying so, one chip for both; Save for everyone, and the same after a reload; a view saved with `only` shows what it showed, as a chip; the palette's Filter this view; a board filtered to a label and sorted, still in its columns; at 390 px the chips and the editor inside the screen (`viewfilter-*-dark.png`, `viewfilter-*-light.png`).
- `boardsearch.mjs`: a board's own search and its Filter and Sort for the whole view: Ctrl+F goes to the box behind the magnifier; "cart" narrows every column, each count saying "n of m" and the page head "2 of 6 cards", the word marked on the faces; words of a card's details and its labels find it; Escape clears it. Filter holds the whole view to the label ui, then the kind Bug, each a chip, with the bar saying only the reader sees it and Reset and Save for everyone; saved, as it was after a reload, and kept as the view's `only`; a chip's × taken away and saved; Ready's own filter (Bug) then holds it to "1 of 2" on top. Sort newest first is a chip, and Reset puts it back. Grouped by label with a band folded, a search finding a card in it unfolds it; laid out as a table, the search narrows its rows. The rail's Search says the keys of the dialog, and Ctrl+K opens it (`boardsearch-*.png`).
- `selectlook.mjs` (card 854): every select looks as the text field beside it: Activity's History, whose Who and What stand as tall as its search field, their tops and text level with it, at each size of text and density; and each select there, in an agent's setup and in the dialog that adds to a channel, against a field put beside it for the measure, the same height, border, corners, background, padding and size of text, with a small caret the page draws. Run it with `SCHEME=light` too (`selectlook-*.png`).
- `viewtools.mjs`: a view's search, Filter and Sort in a row of their own under its tabs, by element boxes: directly under the tabs and on the left, Add card still at the right of the row of tabs and Analytics and Follow above; a filter set on Board (label ui, a change kept as the reader's draft) and a search typed there ("cart") are not on Table, and Table's own filter (label ops) is not on Board, each as it was after switching views and after a reload; a project's table (`stages`) has the same row, its search there and Filter dropping its panel down under it; a column hidden from its head brings the view's draft note at the right end of that row, its words, Reset and Save on one line (card 1113), over none of the row's own, and the table's head row does not move by a pixel as it comes or goes; a filter added from the dropdown puts its chip under the row and leaves the note where it stood; with the Tools panel open it stays at the narrower row's end, whole where it has room and else folded into a …, and at 840 px wide with the panel open (no room) it is the … on the row's line, nothing wrapped; a list view of it searched in its own box narrows the list and not the table's view; Doing's head says nothing while nothing is at work or waiting, then "Paused" on a line of its own under the name, and "The worker is busy" once the bot gave the held stand-in worker a card; at 390 px the tabs, Add card, Search, Filter and Sort are apart and inside the screen, and Doing's sentence apart from its name and count (`viewtools-*-dark.png`, `viewtools-*-light.png`).
- `sortmenu.mjs` (card 1062): a view's Sort on the table of builds, at 1280 and 390 across with a mouse: with no sort, Sort opens `Sort by`, the columns, with no `Add a sort`; Seconds chosen, the sorts' panel under 340 px and as wide as what it holds, nothing of it cut; Add a sort's tip whole in the window; of two sorts the first taken away under a resting pointer, the remove that comes under it said in the client's tip, whole in the window, its title taken; the last taken away, `Sort by` again; Sort's tip at the window's left and the head's last button's at its right whole inside it (`sortmenu-*-<width>-<scheme>.png`).
- `tablequiet.mjs` (card 877): a table's search, Filter and Sort as a chart's: a table of builds with a view laid out as a table and one as a chart, the row of tools on both the magnifier, Filter and Sort in the muted grey, drawn alike button for button (colour, ground, edge, size), the table's search no field until its magnifier is pressed; the box it opens has the keyboard, no edge and no ground, the magnifier in the words' colour, and "cart" narrows the rows to the two the daemon found; Escape clears it and puts it away, every row back; Ctrl+F from the table opens it again; Filter pointed at is the words' colour, and with a filter set stays so, Sort still muted. Run it with `SCHEME=light` too (`tablequiet-*.png`).
- `tablenew.mjs` (card 885): a table's New on the row of its tools, as Notion's New: Builds, which people write, seen as a table, a chart, a calendar and a board, has New (saying New, called New build when read out or pointed at, card 1313) at the row's right end, on the line of Filter and Sort (their middles level) where the row has them (a chart's are on its own bar, card 1060), and at the same place in each, and the head has no other button for a new row; pressed on the table a row is written at its foot and Enter adds it, on the chart, the calendar and the board the name is asked at the top of what is laid out, with the keyboard, and Enter adds it, the head's count saying so each time; a filter set makes the view a draft whose note stands just before New build over none of the row's own, one quiet line (card 1113: the lock, its words, Reset and Save for everyone, level and unwrapped, New the row's one orange button), folded into a … just before New on the row's line at 1024 with the Tools panel open; Runs, which its blueprint keeps, has no New; at 390 px New build is inside the screen and apart from the row's tools, a draft there the … beside it whose menu says whose the changes are and offers Reset and Save for everyone, inside the screen. Run it with `SCHEME=light` too (`tablenew-*.png`).
- `tablekeeper.mjs` (card 1291): a table's head names, counts and keeps in plain words. Shop has a table a pipeline fills from `bug.found` (Bugs the nightly runs of the shop have found, thirty rows), a table its blueprint keeps and says what it is for (notes), a table people write (builds) and its board; at 1280, 900 and 390: the kept table's name one line, whole where there is room and cut with an ellipsis at 390, its whole name said where it is pointed at; its rows counted as `30 rows`, never `30 founds`; its head saying `Kept by the pipeline` and the pipeline's name, a link that opens it, and pointed at that nobody can add a row by hand; the notes saying what they are for and then `Kept by shop-tables`, counted as notes; the builds naming no keeper, counted as builds; the board's name one line (`tablekeeper-<table>-<width>.png`).
- `tablehead.mjs` (cards 1112, 1111, 1088, 1089): a table's page head. Nephilim has a table called nephilim, a table cast called Nephilim for people and a wide table of builds: each head says the table's name alone (Nephilim, Builds), never its project's before it, with the project as the path above it (Nephilim › Nephilim); a table named as its project, or called only what its project is called, counts and adds its rows as rows (`1 row`, `+ New row`), and its tab says the name once; Builds' name renamed in place in its head (card 1111): pressed, a field holding it chosen, as wide as what is written in it, Enter keeping it with the side panel and the tab following, Escape leaving it, reached by the keyboard and Enter, kept by leaving it, emptied called its name again, and nothing to press for whoever may not rename it; the + that adds a column in sight at the wide table's right edge with nothing over it, scrolled across to its start, middle and end, and pressed opening Add a column (card 1088); the view's name at the top of its Settings read as its name, with no edge nor ground of a field and in its weight, renamed in place there and its tab following (card 1089); at 390 px by touch the path and the head inside the screen, the name whole, the + in sight scrolled to the start and the end, and the view's name with no edge of a field (`tablehead-*.png`). Run it with `SCHEME=light` too.
- `tablequiet.mjs` (card 877): a table's search, Filter and Sort as a chart's: a table of builds with a view laid out as a table and one as a chart, the table's row of tools the magnifier, Filter and Sort in the muted grey, and the chart's row none of them, its Filter and magnifier on its own bar and no Sort (card 1060), the table's search no field until its magnifier is pressed; the box it opens has the keyboard, no edge and no ground, the magnifier in the words' colour, and "cart" narrows the rows to the two the daemon found; Escape clears it and puts it away, every row back; Ctrl+F from the table opens it again; Filter pointed at is the words' colour, and with a filter set stays so, Sort still muted. Run it with `SCHEME=light` too (`tablequiet-*.png`).
- `tabletools.mjs`: the Tools panel beside a table: opened from the head's Tools button it slides in and takes room, the table wholly beside it and nothing over it; it stands from the top of the page's area to its foot, the head level with it and ending before it, the row of tabs over both, on a table, a list, a board and a library; it is one list with no tabs, headed Settings as the gear's tip says and called so to whoever hears it (the panel Page settings, its list Settings, Details nowhere), the view's settings first (Layout, Property visibility, Filter, Sort, Group, Load limit, Conditional colour, Chart, Copy link to view), and no gear in the head; Aisle left out under Property visibility is gone from the table at once; the view's Filter dropdown holds it to those doing and its Sort orders them most points first (the column's head saying so) with the panel open; laid out as a list under Layout, the list is held and sorted the same, then a table again; read again, it is open on Chart at once with the rows as left; its close button gives the room back, the head has no Layout button, and opened again at its Layout line it has the ways to lay the view out; a table's Details in their groups (View settings, Table settings with Rename…, Save as type…, Edit properties, Automations and View archived rows, Data, Activity, Last edited; no Copy link but the view's), its Automations saying People write its rows and opening what declared it, and the palette's Settings of this page opening the panel there; a board sorted by Created, descending, from its Sort with the panel open (a chip under its views), and its Details hold its settings, data, tables and tools, Add a column asking about the columns; a library's has its layout, and Details with no CSV; at a phone's width it has the screen as the drawer does, its Details whole there, and its way back puts it away (`tabletools-*.png`).
- `toolslist.mjs`: the Tools panel's list walked by keys and by pointer: the palette's Settings of this page opens it with the keyboard on the view's name, the arrows going line by line and stopping at the ends, Home and End; Enter on Filter opens it in the list's place with the way back at its head, Add a filter, a column typed and a value made a condition that holds the table and is the chip under the view at once (one state) and a draft ("Only you see these changes"); Escape back a step at a time, the keyboard on the line it came from, which says what is so; Sort by keys and Backspace back; Group, Layout and Edit properties (a column called something else, one added) by the pointer; Reset taking the draft away and the lines saying None; everything inside the panel, in dark and light; and on a phone the panel over the page, a filter made by touch in a part, its ways back (`toolslist-*.png`).
- `paged.mjs`: a view read a page at a time (`paging.ts`, `views/pagedrows.tsx`, `views/pagesize.tsx`, `views/boardpages.tsx`): a table of six thousand runs whose view says nothing paged at 50 with no draft, every reading held inside the page; Off in the Tools panel kept as nought and read a window at a time as it is scrolled, never whole; Default there saying nothing again; the control beside the pager by the pointer (75) and the keys (100, the keyboard on it again), a number typed and Off; the reader's own setting (Rows per page) worn at once by a view that says nothing; no pager on a table of fewer rows than a page; a row added from page one of two brought into view on the second; a row opened by its address over the table, the table turned to its page and the row marked (card 976); 50 a page chosen, a draft; Next and Previous by their buttons and by Alt and Page Down or Page Up, each page from its top and read inside its ends; the page's number typed (card 878): a small field with no edge at rest, 37 and Enter going to page 37 from its top and read inside its ends, 500, 0, "ten" and 2.5 going nowhere, Escape letting a half typed number go, 120 the last with Next closed, 1 the first again (`paged-2-typed-*.png`, `SCHEME=light` too); saved for everyone and read again at page one; words searched for going back to page one; a board laid out as a table paged, and its columns not until the view says 25: the board read with each column's first 25, the long column's next pages read by the rank of their first card by the button and by the keys from a card; a card added while a column shows page 2 and ranked onto page 1 not shown there, and one placed among page 2's cards shown in its place, the column counting both; and on a phone the pager in the window, a page turned and a size chosen by touch (`paged-*.png`). `ROWS=<n>` and `CARDS=<n>` set how many. A check of a table drawn as it is scrolled turns pages off first for who looks (`scripts/unpaged.mjs`).
- `heldby.mjs`: who has a card while the fleet's stand-in agents work it: "Being worked by" on its face (after a reload too), in its form under Assigned to and from `mw board holding`, then "Its command is running" while a command of the review stage holds it, then "In review with", then neither once done; the worker named on it in its Comments, two faces on its face and "2 members are here", which opens to each marked as which; a face's foot (the assignee's line with their face first and whoever else is here after them, who has it, labels) each line 6px apart scaled by the density, at compact and roomy, and on a phone; a card given to the same worker and talked on by nobody has its face in the same place, which opens the worker and not the card.
- `chained.mjs`: a card waiting on people in turn, each told once by the fleet.
- `pressed.mjs`: a button a column offers on a card, holding it until pressed.
- `assigned.mjs`: whom a card is assigned to, said the same everywhere it is drawn.
- `attached.mjs`: files attached to a card or row, in their Attachments tab (each opened over the window), and the Trash.
- `carousel.mjs` (card 994): what is attached to a card looked at over the window: the Attachments tab a small likeness each with its name, how big, who and when, Save and Remove, no picture wider than a likeness and none taller than a line; a picture pressed opened as large as it fits with its name, "1 of 6" and Save of it by its name; stepped by Next and Previous, the arrow keys round from the first to the last and back, Home and End, the strip marking the one shown, the drawer hearing none of it; a trackpad scrolled down stepping nothing and sideways one on; a swipe on a phone one on or back and a finger moved down nothing; nothing fading in where less movement is asked for; a page's picture in a reply in its Comments opening among the page's two, Escape leaving the Comments open with the keyboard on the picture, and one in its editor opened by Open in the chosen picture's bar, the keyboard back in the editor with the picture still chosen; a log from the strip read in place and one longer than is read said to be shown in part; Escape closing it with the drawer open and the keyboard back on the likeness pressed, a press beside it with the keyboard on the name it was opened from; at a phone's width nothing of the list over anything, the viewer over the whole screen, a picture fitted and every button in it at least 40px tall (`carousel-*.png`).
- `mdview.mjs` (card 1207): a Markdown file attached to a card read formatted or as its source: notes.md opened from the Attachments tab shown Formatted at first, by the renderer pages use, its title a heading of the first level, its two sections of the second, its table a table (Item and Price, its cells), its list a list, its words made strong and its code as code, with no line of the source and no mark of Markdown; a picture beside it (another of the card's) drawn from what is attached, one not beside it said, one on the web a link; a link to a file not beside it said by its title, one on the web opened in a window of its own; Formatted and Source within the viewer's head; a link to a heading of it bringing that heading to the top of the text with the page's address unchanged, and one to steps.md showing it ("2 of 4"), formatted too; Source showing its text with its lines numbered and Save of notes.md; a log offering neither; Escape closing the viewer with the drawer still open though what had the keyboard went with the Markdown file; Source kept as the viewer is closed and opened again and as the page is loaded again, and Formatted kept once chosen again; a project's Markdown file opened from Files written in place, formatted (its title and its table), with Source at its top; at 390 by touch Formatted the first time, the table within the screen, the text not scrolled sideways as a whole and every button in the head at least 40px tall; nothing asked of anywhere but the factory (`mdview-*.png`).
- `hued.mjs`: the colour each option of a choice is drawn in: from the Result column's menu, Options first, each option's colour button, the ten colours in order, failed given Red and every failed chip in the table red (by computed style) and kept by the daemon; from a cell's dropdown, the colours of passed in the options' place, nothing over anything, Green chosen and the dropdown the options again, every passed chip green; a board by result headed by the options' chips (skipped, given none, in its own colour), a board by kind whose cards' result chips are coloured; the chart coloured by result, its legend and each series' points passed green, failed red, skipped the palette's; the same in the other scheme, each colour the other theme's own; back to as declared (card 818): Kind declaring check blue, check given Purple from a cell's dropdown and then As declared, offered first with the declared swatch only once another was chosen, drawn blue again with nothing kept as chosen; a table only its pipeline writes offering Options in Result's menu and nothing else that changes its columns, its failed declared pink, no As declared before it is given Red nor of passed, which declares none, and As declared from Options making it pink again (`hued-*.png`). Run it with `LOOK` and `SCHEME=light` too.
- `described.mjs`: what a column and each option of a choice say of themselves (card 999): a table of runs whose Lane (a, b, c, d) declares what it is for, what a, c and d mean and that c is Lane C; the Lane head's tooltip its description, a c chip's "Lane C: processors 16-23", an a chip's its meaning alone, b's none; the chart coloured by lane saying Lane C after c in its legend and its meaning hovered; the board's column and the grouped table's band of c saying the same (the band Lane C beside its word); the column's menu with its description under the name, changed there and kept by the daemon, the head saying the new one; from Options, b opened: Lane B and processors 8-15 said over its colours, kept by the daemon and said by every b chip; a cell's dropdown and the filter's list with Lane B and Lane C beside their words; at a phone's width the head and a chip the same; the shared form saying the description under Lane and what the c chosen means. Tooltips are pictured in a box the check draws from each element's `title` (`described-*.png`, the cell, head and legend at 1280 and 390).
- `tree.mjs` (card 865, G3): a workspace's tree in Resources' Projects: drawn as it always was before
  anything is arranged; New folder from Projects' heading making Making, Shop dragged onto it and drawn under its row and in
  from its left; a table's notes and days linked from a terminal, drawn by their own names and marks,
  the notes' link opening the table; Nell, who holds no `private:journal`, seeing the folder and the
  notes' link and not the days' (`tree-*-<scheme>.png`).
- `streamback.mjs` (card 1140): what was said while the event stream was away shows once it comes back, with no reload,
  through something in front of the daemon that refuses the stream, or everything, as a daemon away does. A channel
  opened while the page is cut off from the daemon says it could not be read; something is said there; back, it shows
  both with Try again never pressed. Then the stream cut with the daemon running on, and the daemon started again on the
  same data, something said in a channel that shows and one kept in a tab each time: both have it, the page never read
  whole again, and each channel read once as it was opened and once a return, never more (`streamback-*.png`, at
  1280 and 390).
- `ownbooting.mjs` (card 1205): a factory's own loading screen, with the client's own script held on its way for
  each look so that what is seen is what the page has before anything of the client has run: with none, the usual
  mark (`ownbooting-1-usual.png`); `start/booting.svg` and `start/booting.css` written from the command line, each
  with a `<script>`, an `onload`, an `onclick`, a `<foreignObject>` with an `onerror` and a picture and a cursor
  elsewhere, the page then shows the factory's own from its first frame (`ownbooting-2-own.png`): its picture in the
  screen sized and centred by its sheet, its ground and its glow (a picture beside it, a `data:` address) drawn, the
  ring turning by the sheet and the dots growing by the picture's own animations, nothing in it run and nothing asked
  of elsewhere; let go, the client starts and the screen goes with its sheet; `?nocss` and `part css off` show the
  usual mark (`ownbooting-3-nocss.png`); `part booting` says each thing left out.
- `bootinglines.mjs` (card 1310): what the loading screen says, with the client's own script held on its way for each
  look: under the mark, in the middle, one line at a time from those that ship, then another, by the page's own style
  with nothing of the client's run (`bootinglines-1280.png`, `bootinglines-390.png`); let go, the lines go with the
  screen and their sheet; the first line picked page by page; the factory's own `start/booting.txt` written from the
  command line said as text (a line written as HTML shown as written, a remark and a line too long left out, `part
  booting` saying so, `bootinglines-own.png`); none with an empty file, `?nocss` or `part css off`; nothing asked of
  elsewhere.
- `reloadflash.mjs` (card 1174): a page, a board and a channel hard-reloaded as Ctrl+Shift+R does (the cache
  bypassed), at 1280 and 390, dark and light as the system asks and each chosen against it, in the three themes that
  ship, with the style sheet held as a slow network holds it: the page as it stands then, drawn with no style sheet,
  fills the window with the theme's own ground and has nothing black over a light ground nor white over a dark one
  (`reloadflash-*-unstyled.png`); then every frame drawn until the view is shown has no such box either, and the check
  names the element of any it finds, from what the page noted at that frame.
- `booting.mjs` (card 869): the quiet screen as the client starts and while the daemon is started again under an open
  page, read frame by frame through something in front of the daemon that holds `/api/meta` and stands for a daemon
  away: a start as it comes, the screen seen (if at all) only after 400 ms and gone once the sign-in is drawn; a held
  start, the screen coming after 400 ms, fading in, over the whole window on the theme's ground with the mark in the
  faint grey, no words but the lines it says one at a time under the mark (`bootinglines.mjs`), nothing turning, never the accent, the mark still (card 987: nothing in the screen animated, its
  strokes where they were half a second of frames later); then the animation kept ready for it asked for as it would go
  in, the check setting `data-animate` on the screen since nothing does today: a calm wave through the mark's strokes
  (card 974: each a sine of 1.6 s by transform and opacity, a third of a turn apart, stopped as it fades and never drawn
  with less movement; three moments of it, `booting-wave-*.png`), then fading out as it is let go; signed in, the daemon
  stopped and started again on the same data, the screen over the page saying it waits for the daemon and fading out
  once the events arrive, the page signed in and answering a press; the start's screen going as a slight fade of about
  300 ms, easing out (its first half fainter than a straight line's), nothing under it animated meanwhile (card 938);
  with less movement asked for, a shorter fade of about 120 ms, never a cut (`booting-*-<scheme>.png`). Each fade is
  read by the screen's own animation, from the page's start on its timeline: its timing, when it began and ended, its
  opacity at each step of its time, and the screen taken away only once it ended; the frames drawn meanwhile are held
  never to go the wrong way but not counted on, since a busy machine may draw none of a 260 ms fade; the wave's three
  moments are taken with its strokes held at those times of its own timeline, not by the clock (card 986). And (card
  1322) the start's screen going takes no press: its fade held as it goes, a press on the password's field lands on
  the field and not the screen, and the field has the keyboard; and come part of the way (its coming held halfway), it
  goes in that part of 300 ms. A transition of a hundredth of a millisecond (how the page does without movement where
  less is asked for) is not counted as the page moving under it.
- `docpeek.mjs` (card 872): a library's document peeked at in the drawer: its line pressed, the page itself there,
  the library beside it and never under it, its line marked, the drawer's head with no name of its own, the » and Open
  in new tab first and its path after them (card 1218), no gear of the page's in the page, the library's head keeping
  its own buttons, clear of the drawer (`pageRowKept`, card 1241); Public switched on there kept, its title changed in its path the library's line's, words
  typed in its text kept in its file; the arrows from its line taking the drawer to the next document and back,
  another line pressed taking it there; Open in new tab opening the document's tab, the drawer put away; Ctrl and the
  middle button on a line opening the tab at once; laid out as a table, Open in the row's own words (not in capitals)
  opening the drawer, the row marked; a row of a table that is no page keeping its form
  (`docpeek-*-<scheme>.png`).
- `rowpage.mjs` (card 1114): a row's page: a row of a table people write opened from its Open in the drawer beside
  its table, its properties over its page and the table never under the drawer; words typed in its page saved as the
  row's `page` and kept in it; Open in new tab opening the row as a page of its own, more typed there and saved, its
  address `/shop/nephilim/<id>`; read again (a reload), the tab showing both; the row's address opened at 390 wide with
  the page within the screen, and once in the light (`rowpage-*-<width>-<scheme>.png`).
- `rowprops.mjs` (card 1131): a row's properties changed in place, with no Save: the line of a row whose page says
  something carrying the page's mark, and only it; the other row opened in the drawer, its properties over its page,
  its group's heading over its fields; a number, a choice, a list, a switch, a day, somebody, a row of another table and
  words over a line each changed in place and kept in the row as it is left (the words not before); Escape leaving a
  value as it was with the drawer open; its title emptied refused, said and put back; read again, each as it was left;
  a row of a table that asks somebody of every row made from `+ New` without Save, held in the drawer saying what it
  still has to say and made the moment somebody is chosen, the drawer then the row with its page; the row's tab at 390
  wide with every value within the screen, and once in the light (`rowprops-*-<width>-<scheme>.png`).
- `propsorder.mjs` (card 1138): a table's properties in an order people choose: a row of Shop's articles opened in its
  tab, title first and the rest by kind; Rating's grip shown as its line is pointed at, carried by it below Url and
  drawn last once let go; read again (a reload), still last; the table's grid (a view that says no order of its own)
  with Rating after Url too; `mw table column … --after` saying the order it then stands in; Url one line up from the
  keyboard (Alt and an arrow on its grip); at 390 wide the same order, a grip on each property but the title within
  the screen (`propsorder-*-<width>-<scheme>.png`). Each grip 4px or more clear of its name and within the panel,
  beside its own line before and after Rating moved, at 1280 and 390 (card 1210); a press on Rating's grip, and one
  that wanders a pixel or two, moves and saves nothing, Escape while it is carried puts it back unsaved, and the drop
  saves once (card 1211). Grips read by `grips.mjs`.
- `toolsaway.mjs` (card 873): the » at the start of a channel's Tools panel's row of tabs, by boxes: before the first
  tab on the tabs' line, inside the panel at its left, as big and as grey as the drawer's », never the accent, its tip
  `Close the tools panel (Ctrl Shift \)`; pressed, the panel folded away and the head's Tools button not pressed; the
  keys bringing it back with the » where it was; on a phone the way back at the row's start and no »
  (`toolsaway-1-row-<scheme>.png`).
- `lightly.mjs` (card 874): a row's drawer, a table's Tools panel and a channel's coming and going lightly, read off the
  animations asked for and every frame drawn: a short way (40 px at most) and faded, by transform and opacity alone, in
  about a fifth of a second coming and a little less going, clearer and nearer frame by frame, the page beside laid out
  once and not following the edge, settling by its opacity alone; nothing moving where less movement is asked for
  (`lightly-*-<scheme>.png`, each held a third of its way). Run it with `SCHEME=light` too.
- `oneside.mjs` (card 881): one thing at a time at the right: a table's Tools panel put away by a row opened, the drawer
  by the gear, by the boxes; the panel's head and the drawer's one head (the title in one size and weight, the » as big
  as tall; the panel's on the page title's line, the drawer's level with it over the page's top row and its » at its
  left, card 1218), the table's head keeping its buttons beside a row's drawer (`pageRowKept`, card 1241); a
  channel's gear (`oneside-*-<scheme>.png`).
- `contractform.mjs` (card 1292): New pipeline that fills a table made through its Form alone, at 1280 wide and at
  390: the Form chosen first; `sale.made`, said by a till's script, offered among the events heard lately with its count
  and chosen; the fields set in their table (two changed, one added, the till put first by its grip's up arrow, a
  choice given its options); saved with a topic that is no topic and a field that is no name, each refusal shown at its
  own part, nothing of the Form past the drawer's right; put right, the Text says the topic, the till first and its
  options as a list, a name changed there is the Form's once it is shown again by the left arrow, and saved, the next
  `sale.made` is a row of the new table. At 1280 the shipped Build times opened by its Edit in the same Form, its 4
  settings the Form does not show counted, a field's description set there, the Text keeping its comments and changes,
  and `mw pipeline show` saying it (`contractform-*.png`).
- `pipelinesettings.mjs` (card 883): the Pipelines page's head its link, pin and gear alone, New the table's beside its
  filter, sort and search (card 1100); the gear's panel View settings, Pipelines (New pipeline that fills a table, Smart
  connect…, and Builds, tests and deploys while it is off), Project settings (Telemetry, Off: card 1191), Pin and Activity; its Layout a graph and a table
  again; what it makes, and a row, opening in the drawer as the panel gives way (`pipelinesettings-*-<scheme>.png`).
- `buttoncols.mjs` (card 882): a button column of three (an icon, an icon and words, words) set in their cells in every
  row by the boxes (on the row's middle, one inset, one size), one pressed doing what it says; its menu's list of
  buttons added to, moved, removed and saved; its heading hidden and shown; one pressed from `mw record press`; the
  Pipelines page's Actions three icons (Sync now, Pause, the gear of its details, card 1100) under a whole heading,
  Pause pressed on a row showing Resume with a play icon
  there, and Pause again pressed; every icon alone quiet (card 1098: the theme's muted ink, no border and no ground at
  rest, a ground pointed at, the keyboard's ring reached by Tab) (`buttoncols-*-<scheme>.png`).
- `panefade.mjs` (card 871): a drawer's and a Tools panel's tabs giving way softly, read by every `animate` asked for,
  every still copy put on the page and every frame drawn: a page's drawer opening at rest with nothing fading; Comments
  pressed, and History by Enter, fading in by opacity alone over 120 to 160 ms while a fixed, unpressable copy of what
  showed fades out over it, frame by frame the one never fainter and the other never brighter, the row of tabs never
  moving, nothing left once it is over; the tab already chosen fading nothing; the drawer opened again at rest; the
  Tools panel's Board to Channel and a card's Details to Comments in it the same; nothing fading where less movement is
  asked for (`panefade-*-<scheme>.png`, the frames in `panefade-frames-<scheme>.json`).
- `drawertabs.mjs` (card 856): a tab's drawer there at once: the API page with Try in its drawer (which comes in as it is opened), the Members page with an agent's setup in its drawer, and Start with none, each shown by its tab in turn: in the first frame drawn after, the drawer of the tab shown is where it rests, given back, moved by nothing, and no copy of a drawer glides; the showing tab pressed again putting its drawer away as it came. Run it with `SCHEME=light` too (`drawertabs-*.png`).
- `tabsstay.mjs`: a row's drawer keeps its row of tabs where it is: a run of a table its pipeline keeps (`by_hand: false`) opened from the table and by pressing a point of its chart, and a note of a hand-kept table, each shown on Details, Comments, History, Attachments and Details again, the row of tabs, the copy-link mark and the drawer's content at the same top, left and width on every one; the copy-link mark at the right end of the row of tabs, on its line, with no row of its own over them, and a run's fields its labels in one column and its values beside them (card 880) (in a browser whose scroll bars take room, as a desktop's do: `--hide-scrollbars` left out) (`tabsstay-*.png`). Run it with `LOOK` and `SCHEME=light` too.
- `gitwork.mjs`: a package's table about cards shown in a card's Details.
- `contested.mjs`: a card's Testing tab (its A/B tests) in its drawer, after Details, Stages, Comments, History and Attachments, two roles, a judge, a reviewer.

### Documents, library and files

- `writing.mjs`: writing a document as blocks, saved by itself and on Ctrl and S, and seeing it as
  published and as its source; a table opened as blocks and kept as written, a document with raw
  HTML shown as its source.
- `docasked.mjs`: an agent named on a library's document opened as a page (card 1244): in its Comments an
  `@` offers an agent of no project said to answer when named and one of another project said not to be
  asked there, with why (`GET /api/pages/<id>/agents`); named, the second is said over the box not to be
  asked, and the first is not; nothing of the list or the drawer over anything else, at 1280 and 390.
- `articleasked.mjs` (card 1272): words of a link's article commented on in the drawer: a page linking to a stand-in
  site on the machine's loopback, its link opened beside it, words of the article chosen and Comment pressed on the
  bar over them, a comment naming a stand-in agent (`cat`) said in the card at the drawer's foot; the words marked,
  the thread listed under *Comments on this article*, and the agent's answer (the article's words it was handed) in
  the thread; nothing of the drawer over anything else, at 1280 and 390 (`articleasked-1-chosen-*.png`,
  `articleasked-2-answered-*.png`).
- `docpage.mjs`: a Markdown file of no library with a page's interface (`views/docpage.tsx`; a
  library's document is a page, `onepage.mjs`): its top row (where it is; the saved mark saying nothing and taking no
  room before anything is typed, while it saves and once saved, and a save refused saying Not saved in the row, in sight
  and in the colour of what is wrong, until the next goes through: card 844;
  words then icons, the gear last, nothing in the accent's colour, no Write, Page or Save), typing
  saved by itself a second after it stops and as the page is left for another, the gear's drawer
  at Details alone, put away and opened again, Source chosen, written in and saved, Preview as
  published from Details and left by Preview at the top row, and at a phone's width nothing past
  the screen's edge and the drawer the screen's width.
- `handled.mjs`: the handle beside a document block (a Markdown file of no library, whose heading is a block): `+`,
  grip, menu, carry, keyboard; a block's Comment on a page is `onepage.mjs`'s.
- `docprops.mjs`: a document's properties in its drawer's Details (card 840), the document keeping its own row beside
  it (`pageRowKept`, card 1241): Public and Tags each a row, Tags Empty and
  set by typing a new one, kept beside the file with the file unchanged; Public turned on and off
  putting the first line `<!-- public -->` on and taking it off and nothing else; a guide called
  by the heading after its mark; the library grouped by tags under its Tools panel's Group line (a
  document with two in both) and held to one by its Filter's dropdown. Each property's grip clear of its name and of
  the drawer's edge (card 1210, `docprops-0-grip.png`).
- `library.mjs`: a project's library, its layouts, and comments on a document, a page as every page is (card 735):
  opened by its mark on the library's line with its drawer on Comments and the box given the keyboard, said there and
  from a terminal, half written kept by the tab, the drawer widened by its edge, the screen on a phone; its Details a
  page's then its file's, its History its file's; a Markdown file of no library with Details alone; a new document's
  Comments taking nothing on it as a whole until its discussion is on; its pages opened at a bare address and sent on
  through the client with `by`, and somebody not signed in brought to sign-in and then to the page.
- `librarypages.mjs`: a project's library as pages (card 734): Shop's line beside the wiki of pages, after it,
  in the Pages panel (card 1167), said to be Shop Docs where it is pointed at, its folders and documents by name, a how-to holding the
  page in the folder called what it is, the library not carried; a document opened as its file, drawn as a page; a
  folder's New page asking the title first and making the file named by it there; a document
  renamed writing its heading and nothing else; the project's Docs line unfolding into the same
  pages; a document's Details saying its discussion is off and its Comments taking nothing on it as
  a whole until it is switched on there; and no file written but those asked for.
- `projectdocs.mjs`: the projects' documents in the Pages panel (card 787, card 1167), read by two people: the wiki,
  then beside it a line a project by name at the panel's top level, folded, no Project documents and nothing called
  Docs; one library's documents directly under its
  project and a line for each of several; what a line opens, and several's name only folding; the project said by a
  document's crumbs, a line and a tab pointed at and the pages offered for a link; Move to… of a wiki offering no
  library; a document carried under another by keys and back, unfolded as it was, its file as it was written though its tab
  left it before it was read; what was open open after a reload while the pages are being read and after a reading not
  answered, a page in Recents too; Collapse all and Expand all, the panel's box; a project renamed; nothing of a private library, or of a project with no other, to whoever may
  not read it; the same lines at 390.
- `onepage.mjs`: one page view for every page (card 735): a page of a wiki and a library's document
  each with the top row and its gear, the title written in place, the editor written in at once,
  the same Contents of their three sections and a comment on words chosen in a card in the margin
  at the text's right; the document with its Source, its library and folder over its title;
  written in, saving itself into its file with nothing else of it changed, its title written as
  its heading; its History its file's (not committed yet) and its Details its discussion and file;
  left before its file was read, nothing written to it.
- `selected.mjs`: comments on selected words of a library's document, a page (Comment on the bar over them), marks,
  the page's margin cards, its Source marking the same words and opening them in the drawer, words rewritten said no
  longer there, none drawn as published, the drawer in a narrow window (the page's title on a line of its own over its
  buttons, nothing over anything, card 1263) and on a phone.
- `site.mjs`: a library written out as pages and opened from the disk, with contents beside each
  page.
- `mockups.mjs`: a project's mockups gallery and what a mockup's script can reach; a mockup's
  address opened bare is sent through the client to a way in.
- `designlib.mjs`: a project's Design page (`docs/working/design.md`, card 811): the Design line only
  under the project with a library; the page's one bar, its switch in the bar's middle (by the boxes)
  and moved along by the arrows, and the canvas's box the page's; the Library's five components as small
  pictures, the button opened and drawn in every variant in light and in dark (which differ); no field
  among the tokens until one is opened, the accent said as its hex, a reference as its chip, a dark like
  light as a dash, a type style in its few words; the accent's editor changing the button's computed
  background in every variant drawn with it at once and nothing else, put back by Escape (the keyboard
  back on the value) and saved by Enter, in light and in dark; `nope` refused in its sentence in the
  editor, Save and Enter writing nothing; a colour made `color.danger`'s, a dark made as light, a type
  style's size made `font.size.lg`'s and a spacing typed as 20 and `rem`, each saved and said; a colour
  added, renamed, refused a rename a component would be left wrong by, removed and put back by Undo,
  and the accent's removal refused; an editor opened by the keys; the tokens written by another program
  followed; the daemon refusing a dimension that is not one; at a phone's width nothing crowded or past
  the window and an editor wholly in it (`designlib-*.png`).
- `designcanvas.mjs`: a project's design canvas (`docs/working/design.md`, *The canvas*), by the
  boxes: Ctrl and the wheel zoom about the point under the pointer, the middle button and Space
  with a drag pan by as much, the minimap's frame and seen rectangle stand as the board's do, a
  frame dragged moves by as much and is saved where left (and Shift with an arrow ten more), a
  node chosen in the layers is the one outlined in its frame, Alt+1 adds a phone screen and
  Shift+1 fits all in sight, twenty frames dragged and wheeled across keep to the screen's pace
  (the middle frame at most 25 ms, the slowest 150), and nothing crowded at
  390 wide; pictures in the scheme it runs in. The pages chosen at the top of the layers (card 811): the page shown marked in the list, another chosen and the keyboard back on the picker, a new page from the list's end, renamed in place (Escape keeping the name), removed and put back by Undo, each saved; by the keys, the arrows down the list and Enter choosing.
- `designedit.mjs`: the design canvas's visual editor (`docs/working/design.md`, *The visual
  editor*), by the boxes and by the screen's file: a press selects and a double press goes inside, a
  hover says the name, a node dragged among its flex siblings is put where it was dropped, undo and
  redo put back the file's text exactly, an arrow moves a node one place, a library component and a
  picture put in, a picture resized onto a sibling's edge with a guide (its frame times held as
  `designcanvas.mjs` holds them), a text written in place, a colour set from a token and a value that
  does not fit refused in its sentence with nothing written, another program's edit drawn with the
  selection kept, nothing crowded at 390 wide, and a frame taken away with its screen; pictures in the
  scheme it runs in. Each save is waited for by the daemon's word of the screen's file changing
  (`events --follow`), bounded by a minute with none, and says what the page has selected and where
  the keyboard is where none came.
- `designborder.mjs`: the inspector's border on one side (card 812, `docs/working/design.md`, *The
  visual editor*), by the boxes, the computed style and the screen's file: the Border part's marks
  All, Top, Right, Bottom and Left in one row on its title's line inside the inspector, nothing in it
  crowded; Bottom chosen by the arrows, its width, style and colour set (a dimension token refused as
  its colour in its sentence) and written as the bottom's own longhands alone; the node drawn on the
  canvas with a border at its bottom and none at its other sides, the bottom mark marked and the top's
  not; independent corners beside the Radius at the end of its row, pressed to the four corners two
  by two, each as tall as every field, nothing crowded, a corner set and the toggle pressed again
  taking every corner's own radius away in one edit, the top left set alone, written as its own
  longhand and drawn at that corner alone; a side another program says in CSS's shorthand shown in
  its fields; and the site published with the bottom's border and the top left corner in its page's
  style and drawn there. Pictures of the Border part in the scheme it runs in.
- `designcomponents.mjs`: components and their instances on the design canvas (`docs/working/design.md`,
  *Components and instances*), by the boxes and by the files: an instance of the library's card put
  in a screen, the text and colour of a node inside it overridden by going inside it and marked so;
  the main component changed by another program and the instance following with its overrides kept,
  one whose node was taken out marked unused; a variant picked; a child given to a panel going in its
  first slot and then the one picked; an instance detached and the detach undone exactly; a component
  made from a selection, an instance in its place and its frame on the canvas; the main component
  gone to (Alt+G) and changed there, its instance following; a component given an instance of itself
  refused in its sentence with nothing written; a canvas command run from the palette; the other
  scheme; nothing crowded at 390 wide.
- `designprototype.mjs`: a design as a prototype (`docs/working/design.md`, *Prototypes*), by the
  files and by the boxes: on the Prototype tab (Alt+P), a tap from the sign-in button to a second
  screen with a dissolve, a hover swapping the button to another variant, an overlay opened from a
  link and closed from a button in it, a flow named; a destination that is no screen refused in its
  sentence by the client and by the daemon, nothing written; the connection drawn, its end dragged
  onto another frame, with the canvas drawn again half way by an agent saving another screen, and the drop landing all
  the same (card 985), and that undone. Then the flow played at a phone's size: the button hovered
  (drawn as the other variant, and back as it is left) and tapped through to the second screen, back
  by Backspace, the overlay closed from inside it and from its backdrop; a node matched by its id
  tweened by smart animate, its box measured half way between where it was and where it goes; the
  tablet's size from the palette. The player in a tab of its own in the other scheme; nothing crowded
  at 390 wide, the phone drawn smaller to fit.
- `designagent.mjs`: the project's designer (`docs/working/design.md`, *Agents*), the stand-in
  (`cli-standin`) as the designer, each turn held until the check lets it go and answered with what
  the check last wrote: Ask the designer run from the palette, a frame of its own saying who is
  making it and where it stands while the turn is held; the card in review drawing the new screen,
  saying the canvas places it, and Accept putting it on the canvas. The sign-in heading selected,
  Alt+Shift+C changing it by request: the sign-in frame marked while it is made, the card drawing
  the screen before and after with the heading outlined and nothing else, Accept redrawing the
  frame with the heading still selected; Changes on the card draws the screen's file line by line, the
  heading's new words a line put in, inside its box, and Side by side the pictures again (card 1281), on a desk
  and on the phone. An answer naming a token there is not refused, the
  sentence on the canvas while the designer is asked again, and on the card once it has failed
  after three turns, nothing written. Dark at 1440 wide, then light at 390, nothing wider than the
  phone and nothing crowded. Needs `STANDIN` (`cargo test -p cli --no-run` builds it). The designer's cards are a pill in the canvas's bar (card 811): Designing while one is made, to review, Not made, its panel opening each card by Open card, a refusal it failed over alone in red, and the panel wholly in a phone.
- `designsite.mjs`: a website made of the screens (`docs/working/design.md`, *Websites*), by the
  files and by the boxes: the home screen framed at each breakpoint by Alt+B, the tablet frame 768
  wide; a padding set on the hero in the tablet frame written at `tablet` and drawn there (and on
  the phone frame, from the widest down) while the desktop frame keeps its own, the field marked.
  On the Site tab, a site made, pages added at their routes, a post page bound to the posts table
  by its slug; a route twice refused in its sentence. The live preview listing the real records
  and a post's page drawn from its record; the contact form refused in its sentences by the page's
  script, then sent and kept as a record of leads, seen in the client's table. The site's own
  address (`/sites/shop?from=mail`) opened signed out: signed in there, sent on to the site with
  its query (card 1288). Publish, then the
  published `index.html` opened from the folder: no script errors, headings in order, `lang` said,
  no script; the published contact page's form refusing in its sentence. The Site tab in the other
  scheme; nothing crowded at 390 wide.
- `designtopic.mjs`: a topic as a page of the site (`docs/working/design.md`, *A topic as a page of
  the site*), by the boxes and by the files: on the Site tab a page that draws a topic and one that
  draws a wiki added, each given `article-page`, and a template with no slot refused in its sentence;
  the topic's page opened by its Preview from the live site: the template's header with the site's
  name and navigation, the topic's heading, list, table, link to a page, picture and source as the
  client draws them, a simulation of the project's running in its sandboxed frame (its own script
  ran) and no script on the page; the wiki's page with its tree, the page shown marked. Published,
  the page opened from the folder: the same, the simulation running from beside it, no script
  errors, no wider than a phone. The Site tab in the other scheme, and nothing crowded at 390 wide.
- `pagelayout.mjs`: a topic's page settings and its layout blocks (`docs/working/design.md`, *A
  page's settings*, *Layout blocks*), by the boxes and by the files: on a page of a project with the
  library that ships, each block its `/` menu offers (two and three columns, a section, cards, a
  button, a gallery, a component, a form) put in by `/` and a word, drawn in the editor as the page
  reads it (the columns side by side, the component and the form in their frames) and kept as
  Markdown; the drawer's Page tab choosing `article-page`, the widest width the tokens offer, the
  title over the cover and the header's colour, each kept with the topic. The site that shows the
  page opened by the Design page's Preview, at a desktop's width and a phone's, and published and
  opened from its folder at both: drawn in the template the page chose, the cover across it with
  the title over it said once, every block drawn, the component by the site's renderer, the form a
  form, the gallery's picture written beside it; on a phone the columns one over another, nothing
  wider than the phone and nothing crowded. In the other scheme too.
- `designpanel.mjs`: a page's Design panel (card 1221, P1 and P3; `docs/pages.md`, *Design*), at 1280 and 390 wide,
  Ada and Grace each in a window of her own: Design where Aa stood in the page's top row (no Aa there); pressed, the
  panel in the drawer, its parts For you, This page, Blocks, The block chosen, Preview and Branches in that order, on
  the right of the page (across the whole phone's width at 390); pressed again (Alt, Shift and B on a phone, where it covers the
  button) it closes; the keys open and close it; the command palette offers *Design this page* and runs it. For you's
  Serif worn by the page and kept with Ada's account, as Aa kept it. This page's Web page switch, its first row, draws
  the page as a web page (its sections wider, edge to edge, nothing scrolling sideways), says "Saved, live for
  everyone", is kept with the page (its text unchanged) and draws Grace's window so with nothing pressed by her.
  Preview at Phone 390 draws the page 390 wide with its columns one over another, at Tablet 768 at most 768, and
  Desktop as it is. At 1280 a block pressed on the page is chosen by its id, outlined and named in the panel; columns
  saying no id are given one, written into their own text and saved. Details' Page group has the switch first, on,
  and switched off there the page is a plain document again for both (`designpanel-*.png`).
- `blockstyles.mjs`: a page's blocks styled by tokens from the Design panel (card 1221, P5; `docs/pages.md`, *Its
  style*): at 1280, a page drawn as a web page, its hero chosen, The block chosen sets spacing, align, text and scheme
  from the library's tokens (offered by name: Small, Body, Large, Display): drawn at once (64px above and below,
  centred, 24px words, a dark ground and light words), "Saved, live for everyone", and the keys written into the
  hero's own text. The columns' `background: color.nope` is shown in its sentence, and chosen anew it is drawn. Two to
  a row, the columns stand side by side at the Preview's Phone 390; At Phone 1, one over another there, and side by
  side again at a desktop's. Blocks puts the library's card after the columns. The Design page's Site, Preview the
  page: the hero drawn with the same keys (64px, centred, 24px, dark), the columns side by side at 1280 and one over
  another at 390. At 390 the panel is a sheet at the screen's foot, the hero above it pressed is chosen, and its align
  set there (`blockstyles-*.png`).
- `branches.mjs`: a page's branches from its Design panel (card 1221, P7; `docs/pages.md`, *Branches*), at 1280 and
  390 wide: Branches makes Calm, then Bold from Calm, kept as branches and in no list of pages, the page saying it has
  them; Calm Beside the page in the same view (side by side at 1280, one over the other at 390); a word typed into Calm
  saved to Calm alone, and at 1280 a block Blocks puts goes to the page alone (each editor hears the asks named by its
  own page's id). Choose… Calm with the others sent to the Trash: the page shows Calm's words, Bold is in the Trash,
  the page's last revision names Calm and its History says "chosen from the branch Calm" (`branches-*.png`).
- `typedinplace.mjs`: a section's and a column's words typed in place (card 1221, P2; `docs/pages.md`, *Laying a page
  out*), at 1280 and 390 wide: a page holding a section, columns (a button in one) and cards opens with their words as
  words of the editor, no key in sight and only the button drawn as a block; a word typed in the section and one in a
  column are saved, and `mw page show` reads the page's text with those two words alone changed (every fence, key and
  line between columns as written); opened again, the words are where they were typed. Edit as text shows the
  section's text, its keys first, as the page holds it, and Cancel changes nothing. At 1280 Ada and Grace type in one
  column at once, each in a window of her own: both pages show both words and the text holds both. It prints how long a
  page of 200 blocks, half of them layout blocks, takes to open in the editor (`typedinplace-*.png`).
- `designmake.mjs`: Make one where a project has no design library (card 1221, P6; `docs/pages.md`, *Design*): at
  1280 the Design panel's This page of a page of a bare project says so, offers Make one and no scheme; pressed, the
  library is made (its tokens a file of the project), the sentence goes and the library's schemes are offered at once;
  at 390 the same from the sheet for another project (`designmake-*.png`).
- `peekdesign.mjs`: the Design button of a page peeked at in the drawer (card 1218; `docs/pages.md`, *Design*): at
  1280 a library's document peeked at has Design in the drawer's head and no Aa; pressed, a tool panel inside the
  window: For you offering Text alone, Largest making the drawer's text larger and nothing the client's; This page's
  Scheme Dark drawing the peeked page dark at once, "Saved, live for everyone", still so peeked at again; Escape puts
  it away; Design it whole opens the document in a tab with its whole Design panel. At 390, where nothing is peeked
  at, the document opens whole and its Design is its own panel, a sheet, Scheme Dark drawing it dark
  (`peekdesign-*.png`).
- `pagelook.mjs`: a page's own scheme, typeface and text size (card 1221; `docs/pages.md`, *Design*): at 1280 the
  Design panel's This page sets Scheme Dark, Typeface Serif and Text Large, offered by their names from the library:
  the page drawn at once on the dark ground in serif letters at 20px, "Saved, live for everyone", kept as
  `page_scheme`, `page_typeface` and `page_text`, still so read again, Details' Page group saying the same; the site
  (Design page, Site, Preview the page) drawing the article so at 1280 and 390. At 390 the sheet's Scheme Dark draws
  the page dark and The site's as it was, the field said no more (`pagelook-*.png`).
- `laidmoved.mjs`: blocks moved into and out of sections and columns by their grip (card 1221; `docs/pages.md`,
  *Moved by its grip*): at 1280 a paragraph carried into a section, the section outlined and the line inside it while
  it is carried, kept in the text so; Ctrl and Z puts it back; a block of the section carried out to the page's foot;
  a column's block carried into the next column; by the keyboard, Ctrl and / then Move down takes a paragraph into the
  section and Move up out again. At 390 by touch, the grip beside the section's heading, its menu's Move up taking it
  out of the section and Move down back in. Each read back with `mw page show` (`laidmoved-*.png`).
- `blockids.mjs`: a layout block chosen by its id stays the block chosen (card 1221, `docs/pages.md`,
  *A block's id*): at 1280 and 390 wide, the section saying `id: hero` chosen by its id is outlined,
  and stays the one outlined (by its words, not its place) as a section is put in above it by `/`,
  as another block is opened as text and drawn again, and as it is opened as text itself (its text
  outlined then) and drawn again; a button inside columns, by its id, outlined drawn and, while the
  columns are shown as text, their text outlined. What is saved keeps each id once and names no
  block nobody named.
- `designtogether.mjs`: designing together (`docs/working/design.md`, *Designing together*), Ada
  in the dark and Nell in the light, each in a browser of their own: each sees the other's face at
  the canvas's head; Nell's pointer over her heading drawn over Ada's heading at Ada's zoom, and
  still after Ada zooms and pans; Nell's selection outlined on Ada's board in her colour, over Ada's
  heading. Ada writes the link's words, Nell the heading's while Ada has the link selected: both
  in the file, Ada's selection kept; Ada's undo takes back her words alone. C and a press pin a
  comment to the heading, kept by its node; Nell opens it and answers with @Ada chosen from those
  offered, the pin counting two on Ada's board; the heading moved after the lead by the arrow, the
  pin on it on both boards. The history naming both; a version named, the heading changed, the
  version opened read-only (nothing to add with), compared with now (both sides, the change
  outlined), Changes the screen's file line by line at 1280 and 390, inside its box and as wide as the compare
  (card 1281), Side by side the pictures again, restored, and the versions before and after the restore listed by `design versions`.
  Nell follows Ada by her face to Ada's zoom, and her own key stops it; the Comments panel lists the
  pin, Resolve hides it, Show resolved shows it again. At 390 wide in the dark and the light, the
  Comments panel open, nothing crowded.
- `files.mjs`: a project's Repo as a tree that unfolds in place (no `..`, the head's path the way
  up): folders unfolded and folded by their toggle, their name and the tree's keys, Down, Up and
  Enter opening a file in a tab, the unfolded folders kept by the tab; and making files and
  folders.
- `framethree.mjs`: a scene importing three and an addon runs through a way in, where it has no
  origin of its own, and in a site exported and served by a plain host with the header its notes ask
  for, from the three written beside it (card 910).
- `modelblock.mjs` (card 910, C8): a page's model blocks drawn in the factory by the model viewer,
  a Draco model saying under it that a site will not draw it; on the page's site, live and exported
  to a plain host, a binary glTF with its red picture inside drawn by the program's own viewer in a
  frame (the picture fetched as the `blob:` it made, by the colour on its canvas), and the Draco one's
  frame saying why it is not drawn (`modelblock-*.png`).
- `designauto.mjs` (card 910, C10): auto-layout first on the canvas, by element boxes and the
  screen's file: Hug at a narrower breakpoint writes `auto` there and the inspector reads it as Hug;
  a handle dragged onto the parent's inner edge is Fill; a node placed freely put back in flow at
  phone (`static`) and placed freely again; two texts wrapped in auto layout (Shift+A) and the frame
  taken away; a move among siblings in a narrower frame said to be at every width; a new image
  filling its parent and a width wider than phone noted; the sign-in screen that ships drawn with
  every box as it was (`designauto-*-<scheme>.png`).
- `waysrenewed.mjs`: a project's page in a tab and drawn in a topic, under a daemon told its ways
  in last ten seconds (`--way-lasts`): drawn whole (its script ran, its style sheet coloured its
  words, a press fetched its data) as it opens; with its way in kept on twice, past where it would
  have run out, still under the same way in (which still serves its files) and still the run it
  was, counting on; and after the daemon was stopped and started again at the same address, drawn
  whole again under a new way in (the ways in from before refused).
- `livepages.mjs`: a project's page (`web/index.html` importing `../sim/engine.js`) run from the
  Repo tree in a tab, drawing (read back), its top row (Reload, Source, Open in a browser tab, Copy
  link, Pin, the gear), at a phone's and a tablet's width chosen in its drawer's Settings (Shown
  at), Details saying where it is served, the width kept with the drawer put away, the top row
  whole at a phone's width and its drawer the screen there, Reload, drawn again
  when its engine changes on the disk, its Source, a browser tab of its own; a document's line that
  is its link drawn as the page in Write and an inline link opening the tab; drawn in a topic,
  its foot dragged and kept, on a phone the screen's width, opened in a tab from its bar, and drawn
  under its line as the topic is written; what its script reached each time (no cookie, no storage,
  `/api/me` refused, its own files read).
- `brought.mjs`: pictures pasted into a document (written in place and in its Source) kept beside
  it, drawn and saved by itself, in Preview as published too; two files dropped on a library's folder, a large one's progress and one too large
  refused before it is sent; a picture opened full size and stepped to the next; a folder's
  gallery and a picture opened over it; a document's Pictures; a PDF in the browser's viewer.
- `models.mjs`: 3D models made in the check (a binary glTF with its picture in it, an OBJ, an
  STL, dropped on a library's folder, and a glTF with its buffer and picture beside it and its
  indices in a `data:` address) each opened, drawn on its canvas (read back) and its size and
  triangles said; turned by a drag, zoomed, Reset view, Fit, the floor hidden, drawn again in
  the light; a glTF naming a file elsewhere, one naming a file not there and a file that is no
  model each saying why with Download; the folder's gallery with a tile for each model, one
  opened over the page and stepped to the next; no WebGL 2, a sentence and Download. Nothing
  fetched elsewhere and nothing refused by the page's policy. WebGL is drawn in software
  (SwiftShader, its flags given by the check); where even that is missing, it says so and holds
  the sentence instead. The models it makes are made in `modelsmade.mjs`, which `resaved.mjs`
  shares (not a check).
- `resaved.mjs`: files open in the client written over on the disk, as another program saves
  them: a binary glTF turned and zoomed, half of another written over it (the old one stays
  drawn, with why over it) and then the rest (the new one drawn seen from where the old one was,
  and Reset view seeing it as it was first seen); a glTF's picture beside it written over and
  drawn on it; the glTF removed (said in its place) and written back (drawn again); a picture
  zoomed and written over with one of another size (drawn at the zoom it had); its gallery tile
  drawn again; the picture removed while open (said in its tab) and back. Nothing fetched
  elsewhere, nothing thrown.
- `pathlinks.mjs`: a project's file named in somebody's words becoming a link.
- `copied.mjs`: code blocks in messages and their Copy button.

### Channels, inbox and topics

- `channel.mjs`: a channel with a person, agent and bot; who can be asked behind an @, nothing
  over the box counting agents while none is at work (card 876), everybody listed at the Tools
  panel's Channel; messages, threads, pastes; runs `sidefolds.mjs` (the side
  panel folded by its button and by Ctrl and backslash, and the keys listed),
  `attaching.mjs` (what waits to go a small square each, in the box under what is written and over nothing said,
  the list kept at its newest message (card 1128), a file by its kind and its name said
  where it is pointed at; Send on the accent's ground; no edge or ground to the box on a phone: card
  896), `participants.mjs`, `failedrun.mjs`, `updates.mjs`, `topic.mjs`.
- `attachmany.mjs` (card 1184): 23 small pictures (tall, wide and square) and two over the most pasted into #general's
  box with every send held: the two named in one toast with their sizes and never sent; "Attach 23 files?" asked
  first, Escape attaching and sending nothing; Enter showing 23 tiles at once, greyed with their progress, "Attaching 1
  of 23" and Send not to be pressed; a waiting one's x never sent, the one going taken out stopped and the next sent;
  "Attaching 4 of 21" as three are let through; every tile one size with its picture inside it; Remove all emptying
  the strip and stopping the send in flight; the channel left with one on its way stopping it, what arrived still in
  the draft and nothing more sent; twelve sent as two messages of ten and two; with *Ask before attaching* at Never,
  twelve attached with nothing asked; at 390 the question and the queue inside the window
  (`attachmany-{pasted,dialog,queue,removed}-{1280,390}.png`, `attachmany-arriving-1280.png`).
- `recalled.mjs`: Up in a channel's box brings back what the reader sent, like a terminal's
  history.
- `modelled.mjs`: which model wrote an agent's messages, by the provider's name for it.
- `carried.mjs`: who is writing (a second person, never an agent) and the words counting agents
  at work, nothing while none is, "1 agent at work" while a card is worked or an agent answers, its list then only the one at work, at the top
  of the box (over the box in a thread); runs `offered.mjs`, `threadstep.mjs`.
- `planbar.mjs`: what an agent at work is doing, as a bar, from a stand-in under a package of the
  check's own whose program says a plan of four tasks and advances it, held between: on its line
  among the channel's members four segments, lit, done and waiting as it goes, said as "1 of 4
  done: …", each pointed at showing its task, the same in its About reached segment by segment
  by the keyboard; idle, no bar; with no plan a thin bar said as running Bash; over the box
  nobody typing, nothing counting agents while none is at work (card 876), then "1 agent at work",
  underlined with nothing behind it and the app's mark breathing in grey on its left, its list
  taking planner's line, and as the turn ends letting it go and saying none is at work, the words
  opened by the keyboard with the bar on its line, Escape, Ask putting its name
  in the box, no @ among the tools; three at work, "3 agents at work", listed with no bot, the arrows
  between their lines; one stopped with something waiting listed under none being at work; the setting Ask
  it to list its steps before it starts, off, said, turned on and kept, and its next turn's
  program started as its package says; dark at 1440 and light at a phone's width.
- `tools.mjs`: the Tools panel beside a channel, its edge dragged fast, the frames it moves in held
  (the frame it is taken hold in, where the page puts itself in its held state, said and not held:
  it measures the machine's load), and dragged slowed eight times (`SLOWED=<n>`), the panel's edge
  at the pointer at every frame; runs `toolsslid.mjs`, `toolscard.mjs`.
  The drag's pace is held where the machine was quiet (`machine.mjs`) and on a busy machine said with why; the channel
  not drawn again and the panel following the edge are held always (card 986).
- `toolsback.mjs`: the back line of the Tools panel and of the drawer: a card's Comments scrolled,
  a name pressed there, back by the line and by Alt+Left to the same tab and scroll; the card it
  waits on gone to from its Waits on menu (Go to card) and back; in the panel two steps gone back one at a time (a thread,
  a card named in it, a name in its Comments); a press outside starts afresh.
- `docscode.mjs` (card 1066): a file of code read in the Docs tab of the Tools panel: a JavaScript file
  of 4,007 lines and a Rust file, each drawn by the file tab's editor, read only and with line numbers,
  its keywords, strings and comments each in the theme's colour for it (none the text's own), only a
  window of the long one drawn; a plain text with nothing coloured; the key that finds, pressed on the
  channel, opening no bar in the panel; at 1280 and 390 wide, in the dark and the light, the code
  inside the panel with nothing over it (`docscode-{js,rs}-{1280,390}-{dark,light}.png`).
- `docsed.mjs`: the documents a channel keeps to hand, in the Docs tab; added from the menu under Add a document,
  found by the search (a library document by its record, never again as its file), the second by the keys.
- `pinned.mjs`: tabs pinned to a channel's Tools panel: the + always there, reached by keys and
  narrowed by typing; Activity pinned by Ada for herself (drawn in the panel, kept with her account
  on a second page), the shop's board for everyone (marked as the channel's, who pinned it); Nell,
  in the light theme, has the channel's and not Ada's, no For everyone, hides it, brings it back
  from Hidden from you and hides it again; Ada unpins it for everybody; a phone's width.
- `pinpicker.mjs`: Pin to another channel's picker (card 1107): from a board's Settings › Pin it opens over the page with the keyboard in its box, each channel of the board's workspace once, by name, with For me and For everyone on its line and none of another workspace's; typed into it narrows, Right and Enter pin for everyone and say so, the keyboard back on the line that opened it; a choice pressed pins, Escape pins nothing; the Activity page's tab menu lists the side panel's workspace's channels first and Studio's after a rule, Other workspaces, each saying its workspace; at 390 across it is inside the screen, every line whole, and a choice tapped pins (`pinpicker-*.png`).
- `savedpinned.mjs`: a message saved and pinned (card 707): Nell saves one from its hover actions
  (the bookmark filled) and another by keys (Tab to the newest, k, s), finds both under Saved at
  the head of her inbox (no bell's Saved line since card 1255), opens one in its thread from there, and
  unsaves one; Ada, who manages the channel, pins one from its hover and one by p, sees Pinned at
  the channel's head (dropped down, Escape) and in the Tools panel's Pinned tab, and the mark over
  the message; Nell sees both there, has no Pin and no Unpin; Ada unpins one from the list; at a
  phone's width, the actions brought up by a touch. Crowded with `crowd-ui.sh`.
- `reactions.mjs`: emoji and reactions (card 1168): Nell's 👍 put on Ada's message from a terminal is counted
  under it and named where pointed at; Ada presses it to add hers (pressed, You and Nell), adds 🎉 from the
  message's Add reaction (the picker found by "party", wholly in the window) and hears Nell's 🚀 from a terminal
  with nothing read again; `mw reactions` lists the same; in the composer `:tad` offers 🎉 and Enter puts it in,
  `:thumbs_up:` closed with its colon is 👍 at once, the bar's picker offers the recent first, and what is sent
  reads as itself in `mw read`; a card's comment and a page's reply reacted to from their Add reaction, and a
  card's comment box takes `:rock`; at a phone's width a touch brings Add reaction up, its picker wholly in the
  screen, the reactions inside it and nothing scrolling sideways. The headless browser here has no colour emoji
  font: the pictures draw each emoji as a box.
- `ownemoji.mjs`: the factory's own emoji (card 1253): Ada at 1280 opens the composer's picker, finds Custom
  before Emoji with Add emoji, adds `:shipit:` from a chosen picture (its name made from the file's, changed by
  hand, how it will look shown before Add), finds it marked and Enter puts it in; the message sent draws it as its
  picture, loaded; she reacts with it found by "ship" (and "zzqx" finds nothing). Nell at a phone's width sees both
  with nothing read again, adds `:lgtm:` from Add reaction's picker (it and its form wholly in the screen) and
  reacts with it, which Ada hears. Ada removes `:shipit:` from the picker's foot: Moved to Trash, and the message
  and the reaction read `:shipit:` as text for both at once; Undo draws the picture again; `mw emoji list` lists
  both. The pictures are drawn by the check as PNGs, nothing fetched.
  screen, the reactions inside it and nothing scrolling sideways. In a channel of twelve agents the arrows go down
  through who can be named after @ to the last and back up to the first, and through the shortcodes offered for
  `:fa` (card 1278, `arrowsKeepInSight` in `offered.mjs`): after each key the one marked is wholly inside the list's
  room, and where it was in sight already the list has not scrolled (before, it was marked out of sight under the
  list's foot). The headless browser here has no colour emoji font: the pictures draw each emoji as a box.
- `atfoot.mjs`: a channel and a thread kept at their foot as what is in them grows (card 1273): at 1280 and at
  390, Ada sends from the channel's composer and Nell puts eight reactions on it one at a time from a terminal;
  after each, drawn and two frames on, the newest message's box ends within the list's room (before the fix it
  was cut off by the reactions' row, as an agent's 👍 and ⏳ had cut it). Scrolled up 360px, a reaction
  under a message below what is read moves neither the list's scroll nor a message in sight. The same in the
  thread in the Tools panel, replying from its box. Crowded with `crowd-ui.sh`.
- `agentreactions.mjs`: an agent's own reactions (card 1177): a stand-in held by the check, asked in a channel
  with it open, shows its ⏳ alone under the message, named as its, with no line saying it is on it and no 👍
  (card 1312); let go, its answer comes and the ⏳ goes, nothing left.
- `agentactivates.mjs`: which blueprints an agent's slot activates (card 1204): an agent added by hand's setup
  says, under What it activates, its box empty for the usual, what `usual` stands for with what each is for
  (`std/agent-reactions` and its sentence), `none`, and that it activates std/agent-reactions now; `none` saved,
  the daemon holds it and the setup says it activates nothing now; a fleet's agent's setup shows its row's
  `activates` with the same words over it; its details beside a channel say Activates nothing, read once the
  panel has stopped moving. Nothing of the drawer or the panel over anything else. No agent's program is started.
- `savedlines.mjs`: a line of the inbox saved (card 992): Ada saves a told line from the bookmark
  beside its Put away (filled, its tip, as large and on the same line as the ×) and a conversation's
  line by s (saved as its message, whose own bookmark is then filled); Saved counts two items; the
  told line put away stays on Saved, listed with who told it beside the message, opens its own page
  from there and is taken off there; at a phone's width the bookmark is a finger's size inside the
  screen and a touch takes the message off, which her other page follows.
- `posted.mjs`: a project file posted in a channel as that file, and a copy added to a project.
- `unattached.mjs` (card 1067): a project's file a message names moved to the Trash by `mw file remove`, which
  says first which message attaches it; the message's chip saying In the Trash, with Restore, and no link; the copy
  of another message taken off by Remove from this message in its More actions menu, the message then saying what was
  removed and by whom; the Tools panel's Files drawing the gone file as gone with Restore and no link, and Remove
  from this message on its line; at 1280 and 390 wide, nothing over anything else
  (`unattached-{gone,menu,message,panel,removed}-{1280,390}.png`).
- `kept.mjs`: a private channel: made, members added and leaving, made private and opened again.
- `archived.mjs`: an archived channel: listed apart, read-only, unarchived.
- `discussed.mjs`: a channel's agents talking things over in a thread (Discussions…); Ask them to discuss and Send
  inside the composer at 1280, 1000, 800 and 390 wide, Emoji under "…" where it is off the bar.
- `runsin.mjs`: what runs in a channel, its settings form and Stop….
- `renamed.mjs`: a channel renamed, seen on another page.
- `details.mjs`: a channel's Details, Members and Settings, and its managers.
- `reported.mjs`: whoever says something in a channel is a member; an agent outside is refused.
- `botdone.mjs`: what the factory's bot did lately, and what it may ask; in a project's channel
  it is "Shop conductor", marked a conductor, read about as the project's conductor.
- `bots.mjs`: the Members page's Bots tab: the factory's bot first (face, name, what it may ask,
  what it did), renamed there; a channel's `std/bot` with its channel, what it answers to,
  Running and its blueprint, pressed for its settings; the side panel's Members unfolded to the
  bots, the same press; the factory's bot on a card it moved, marked a bot with no Settings; the
  conductors in a panel of their own above the channels' bots, the factory's first, each saying
  how much it looks after, renamed with the bot; at a desk and a phone.
- `council.mjs`: a council added to a channel from Add or invite channel member (A council beside
  an agent, a person and a bot; a name, the project's agents as seats, how they answer and what it
  comes to; Add council unpressable with nobody seated; New agent from a template… shows a new
  agent's form in its place and comes back to the council's as it was, card 1076), then a member of
  its own kind, under the channel in a Councils group; asked there, its opening line in the thread
  marked council and saying its room, then what they came to with each seat's answer folded until
  asked for, and nobody else saying anything in that thread; its face
  pressed reads about it in the Tools panel with its settings in plain words, where its seats
  answer (`#shop-review-room`), and ann and bo, in `#shop` from before, each with Remove, which takes
  ann out; its room from the side panel holds a ballot for ann and one for bo; its Sessions there
  open the table of its sessions (card 780), the one asked a row about the branch, round 1, with
  what it came to and no new row offered, and its Ballots (`council-ballots`, kept to whoever holds
  `private:councils`, which the owner does; card 1076, P2) have ann and bo each naming that session;
  Council sessions among the project's tables in the side panel; at a desk and a phone.
- `councilseats.mjs`: a council's seats beyond the agents named (card 1334), on a factory with
  no walls: in the add dialog, ann and bo checked made one seat by One of those checked (neither
  checked any more) and Any reviewer added from the roles, how a drawn seat is chosen set, and the
  council applied with `among:ann bo`, `role:reviewer` and that pick; its card in the Tools panel
  saying per seat what lets each agent see past it (ann and bo read `#shop`; cy, the reviewer,
  holds `private:councils`; each has no wall); and two kept channels called as its seat channels
  drawn under it in `#shop`'s Councils, each by its agent with its lock, not among the project's
  channels, one opening when pressed, while a kept channel of another name stays among them; the
  dialog at a desk and a phone.
- `inbox.mjs`: the inbox place on the rail, under Channels, Pages and Resources (the program's mark last on the rail), its grey dot
  while anything waits (no number, never the accent), never orange, one count (card 1307); its lines (conversations
  written to her, one raised in a thread), counts and reading; Mark all as read; then what names her in a channel a
  line of the box, counted and listed first, read with the rest.
- `bell.mjs`: the inbox as the one place anybody is told anything (card 1307): no bell, no Help and no Split anywhere;
  the inbox's place on the rail with no dot while nothing waits, then two mentions and a told line counted as one
  count with one grey dot, never orange; no Show notifications in the palette and nothing shown by Alt, Shift and N;
  Saved directly under the inbox's box, no Notifications line, and its gear opening System at What you are told; the
  mentions and the told line listed the latest first; a mention opening its channel and read; Mark all as read; what
  waits in another workspace said on the inbox's place and as a line at the box's head that shows it; at a phone's
  width, the box inside the screen.
- `notices.mjs`: notices are lines of the inbox (card 1307): empty, the box saying news she chose waits there too;
  turned on from a terminal (`mw inbox on`), a card added from a terminal a notice in the inbox of whoever works in
  its project, counted on the rail, headed Notice and said of Shop, pressed opening the card on its board in its
  drawer; an approval in the same box and no notice; the inbox's gear opening System at What you are told, what is told
  as it ships listed apart from what else she may choose, a kind turned off there (said so in the terminal) telling
  nothing and another still told; the inbox with its notices and What you are told at a phone's width.
- `synced.mjs` (cards 821 and 822): a file kept in sync: Smart connect… with Keep in sync approved (its When it syncs offered, When I press Sync now unless another is chosen), saying the table is kept in sync and its Pipelines row saying `data/customers.csv → Clients`, On; the file changed and the row's Sync now pressed, the drawer's Writes coming to ~1 changed and Diff › showing Barbara added and Ada's age 36 → 40; the drawer saying plainly whose the rows are and what a change made there becomes; the drawer's Change… setting it to sync When the file changes, its row saying so and the file changed coming to a round by itself whose Runs line says As the file changed; changed again to every hour, the drawer saying Every hour and when next; half the table gone from the file and the drawer's Sync now pressed, A round waits for you opening the rows to take away, Take them away coming to −2 removed; Restore in that round's diff putting Grace back; Pause saying Paused in the drawer and the row, Sync now not to be pressed; the table's Automations naming the process that keeps it, Clients, and nothing else (card 904); the drawer's boxes at three widths; the page never read again (`synced-*.png`).
- `connect.mjs` (card 808): smart connect, a CSV from this computer made a table once from the contract the stand-in agent (`cli-standin`, `STANDIN`) proposes: the Pipelines page's Smart connect… opening the drawer, the file put in `imports/` and chosen; Connect followed to Waits for you to approve it, with the file in a line, its columns and kinds, who proposed it and what it changed of the guess, the contract as text; a change that does not check refused in its sentence; Approve coming to Made clients: 3 rows added, 2 values left out, each left out with its row and why; Open clients showing its rows; the table's Automations naming what made it, Clients, and nothing else (card 904), pressed to open its page on its Runs; the table's columns in the contract's order, its bold title column the file's first (Name, not Email); that page's boxes at three widths; on a phone, the inbox line opening what came of it, nothing crowded or sideways; the page never read again (`connect-*.png`).
- `fedby.mjs` (card 805): a project's pipelines that fill a table: the insights example's Build times and Merge trains set from a terminal and filled by a script (`--from gate.sh`); the Pipelines page listing both as rows of its table (what each does, `build.ran → Build times`, source with the event, the key, the script and the device, what it fills, On, today, the contract's version), a row opened in the drawer with its four steps (the event, the key, the script and the device; reads; the contract's version and fields; rows added and changed), no Sync now for an event; Merge trains' Diff › with each field's was and now, Runs listing both rounds and the first's diff; Pause (said in the drawer and the row; a build said meanwhile writes nothing) and Resume; Edit refused in a sentence, then saved as version 2, which the row says; the table's Automations naming the process that fills it, Build times, and nothing else nor of other tables (card 904), pressed to open that process's page on its Runs (in the table's place, `sametab.mjs` holds the path), its tab called Build times and nothing of its blueprint or key, its Steps tab saying each step laid out by what it does, its Triggers naming `build.ran` and no hole and its path `Shop › Build times › Build times` (card 928), a run of what it heard drawn with its steps as boxes as std/fill lays them out (one not run hollow) and its row step opened to what it Received; the page never read again; its boxes at three widths and a phone's (`fedby-*.png`).
- `trainsdated.mjs` (card 1093): the insights example's Merge trains filled by three trains said with their times as dates; the table opens newest first by Landed, as its contract's view says, each Landed a date with its time in the reader's zone (`Dec 7, 2026, 6:17 PM`) and each title when in words; sorted up from Landed's head, the oldest first, by when and not by the words; at 1280 and 390 wide, nothing scrolling sideways (`trainsdated-*.png`).
- `groupedtext.mjs` (card 1094, card 1195): the insights example's Build times filled by builds said with their branch and over a hundred with a run each; Group offering Branch and Run (text columns) and not Title; gathered by Branch, a band for each branch in order with its count and those of none last as `No Branch`; gathered by Run, the first band r-001 and the foot counting the bands not drawn, `and 5 more groups`; at 1280 and 390 wide, nothing scrolling sideways; Shop's telemetry on and spans of three traces sent a second apart, the trace whose id comes first the oldest, Spans' Traces (gathered by trace, sorted by Start newest first) listing them newest first at 1280 and 390 (card 1195) (`groupedtext-*.png`).
- `relationopen.mjs` (card 1096): the insights example's Merge trains filled by a train of one card and one of two; the Cards cell of one card has the arrow (`Go to Hang the sign`) where pointed at, that of two none; a card pressed in a cell opens on its board in the table's place (the window's tabs as many, Merge trains gone), its drawer at Details; Comments shown there, the arrow pressed opens its card at Details; the train opened, its Details say Cards as two links each with the arrow, one pressed opens its card at Details; at 1280 and 390 wide, nothing scrolling sideways (`relationopen-*.png`).
- `automations.mjs` (card 158): the Automations panel one list (card 970: the line of what fills the table and each automation alike, each opening its controls, then New automation, no headings and nothing said of none), holding its place as it is read (card 912: what feeds the table and its automations held back by the page's routes and released in turn, the list, the line of what feeds it and New automation where they stood at first draw, by their boxes); an automation made by hand from an empty Automations panel, as the owner's example: a table the insights example's Build times pipeline fills from a script's `build.ran` said with a key (its panel naming the process that fills it, Build times, and nothing else, card 904), New automation (When comes to match, an inbox message to me), a condition Seconds > 1200 by the filter's editor with the sentence and the words following it, nothing to set on a table a blueprint keeps, Try it on a row (the newest does not match, another chosen does, nobody told), saved and on; a build over it told once in the inbox, from the bot, opening the row; one under it none; a second one more; when it last acted opening that row; switched off none; Edit as made, Escape losing nothing, Duplicate, Delete; another made by keys alone; the page never read again; its boxes at three widths; the bot's page listing them and opening the table's panel; a member who may not change records reading them with no switch, Edit or New automation (`automations-*.png`).
- `told.mjs`: what a fleet tells whoever applied it, a told line's page, links in its words.
- `toldreport.mjs`: a card left blocked with an agent's report in Markdown, on its line's page: the box saying the words short with no marks, the page headed by the card's id and title with its state as a badge and its tab called by title and state, the bot telling what the agent said, the report's headings, bold, list, inline code and block of code drawn, what it needs in a box of its own with its heading, the card moved, given to nobody and back, answered on (a comment in its history and drawer) and opened from the page, the words a document's reading width and wider when read Wide, nothing over anything else at three widths and a phone's.
- `docadd.mjs`: Add a document as a menu (card 835): after a document of another workspace and eight of Shop opened,
  the last then removed, the menu whole in the window with the search box having the keyboard, nothing else opened,
  and the six opened last that are there and of the channel's workspace, the latest first; the search finding nothing
  of the other workspace, though the factory's search finds it; one line lit,
  the third by the keys and the fifth by the pointer, alone; one pressed kept and offered no more, the one before the
  six taking its place; Escape adding nothing, the keyboard back on the button; words naming no document offering New
  document, which makes it in the project's library, keeps it and opens it (`docadd-1-recent-<scheme>.png`).
- `docsgroups.mjs`: a channel's Docs tab in groups (card 850): no Media tab, Docs first; a message with a picture, a
  text file and a page bringing one to Media, Files and Artifacts, in that order after Documents, each head saying how
  many; Files folded and still folded after a reload; the page looked at in place and back to the groups; the picture
  opened over the page (`docsgroups-<scheme>.png`).
- `daypick.mjs`: the client's own date picker (card 849): a document's Day, in its drawer's Details, reading as its Note does (size, weight,
  colour) with a calendar's mark; pressed, the calendar whole in the window with six weeks of the month, the day
  chosen lit grey with the keyboard on it; arrows, Page Down, Home and End moving the keyboard a day, a week, a
  month and to the week's ends, Enter choosing and the daemon keeping it, the keyboard back on the day; Escape
  changing nothing; a day typed and Enter; Clear; a table's date cell opening the same calendar, a day pressed
  kept; a filter's exact date chosen from it, the rows held to that day; an automation's Set a property of a date
  chosen from it, its sentence saying the day and saved; on a phone the calendar whole on the screen and a day tapped kept (`daypick-*-<scheme>.png`).
- `docdetails.mjs`: a library document's drawer at Details as one list (card 842): its properties first (Public
  said once), the page's lines and its file's, each label at one left and one size, every value at one point, Made and Path as far apart as other lines, every
  label cut where long with its whole name its tip (a property's saying after it where it is kept), the page it is under and Its history in the text's colour,
  underlined, never the accent; what can be done with it under them (Preview as published … Delete this file…) each icon
  at the labels' left within a pixel and its words at one gap after it, the rule over them and Its history on that edge,
  at 1280 and 390 (card 1220; `docdetails-<scheme>.png`, `docdetails-doings-<width>-<scheme>.png`).
- `caretmenu.mjs` (card 1216): a menu opened at the caret never cut off by the window's foot: a long page scrolled to
  its foot, `/` on a line after the last opens its menu above the line, all of it within the window, the page not
  scrolled by it, the line Up chooses (the last) whole in it; `[[` there the same; at the page's top `/` opens it below
  the line; `@` in the page's Comments, and `@` and `:` in a channel's composer, each list within the window; at 1280
  and 390 (`caretmenu-*-<width>-<scheme>.png`).
- `slashmenu.mjs`: a page's `/` menu by its boxes (card 841): opened with its first line chosen and more lines than
  it shows; down to the last line and up again a press at a time, each chosen line whole in the menu and alone lit;
  End and Home to the last and the first, whole, the line still `/`; the pointer moved over a line choosing it, alone
  lit, the keys going on from it; no line wider than the menu; Enter turning the line into what is chosen
  (`slashmenu-*-<scheme>.png`).
- `tabpill.mjs` (card 868): a tab of the window's row not shown, pointed at, with no ground of its own and a pill
  inside it (its `::before`), inset from each edge and rounded at each corner, its words where they stood; the tab
  shown as it was, pointed at or not; a table's view tab not chosen, pointed at, the same, and the chosen one with
  nothing behind it; a page's drawer's tab pointed at with nothing behind it, no ground and no pill, its words only
  brightening (`tabpill-*-<scheme>.png`).
- `insights.mjs` (card 864): Shop made with Insights and Mill without; the New project dialog offering Insights, not
  on; nothing of it filled as Shop was made; one Insights line, Shop's, opening its guide on one screen at a desk's
  width (what an insight table is in plain words, the full guide a link away, four starting points); Build times used,
  its key made and shown once, the line to copy saying that key, `emit build.ran` and what a build says; that line run
  from the terminal bringing the first row in and the table opened with it; the key refused another topic; Mill's
  New… offering Insights, its line put and its guide opened, and offering it no more after; at a phone's width
  nothing over anything else nor sideways (`insights-*-<scheme>.png`).
- `spacedsettings.mjs` (card 1058): Shop in Ada's workspace and Mill in Nephilim's, a key for scripts made in each and
  one naming no project; System › Credentials of Ada's listing Shop's key and not Mill's, and the key of no project
  under a small Factory heading; of Nephilim, Mill's and not Shop's, and the Factory one; a key made from System in
  Nephilim listed there and not in Ada's; at 1280 and 390 wide, dark and light, nothing over anything else nor sideways
  (`spacedsettings-*-<width>-<scheme>.png`).
- `telemetrypanel.mjs` (card 951 O5, card 1100, card 1191, card 1194, card 1196): no Telemetry in Shop's Pipelines page's head, and the
  table's New never offering it (off, on, off again); its gear's Settings listing Telemetry, Off, under Project
  settings, which opens with its switch labelled Telemetry, off, and no Switch on nor Withdraw button, saying what
  switching on makes (the tables Spans, Metrics and Logs, each filled by a pipeline of its own, card 1206); the switch turned on showing the key once with Copy, the three addresses
  at the factory as the page reached it and the lines an exporter is given, while Spans, Metrics and Logs come as rows
  of the table beside; Done leaving only that a key is out; loaded again, no key in the page, the gear of Spans' row
  opening its details with its contract and Telemetry in Settings, which brings the panel at Telemetry as the drawer
  gives way; a span sent with the key to the address shown a row of Spans, which Telemetry's Spans opens; the gear of
  Shop's own page, Telemetry, opening the Pipelines page's Settings there; the switch turned off asking first, saying
  the key stops working at once, and staying on until answered (Cancel leaves it on); switched off, the next span
  refused, the rows Paused and the switch off; on, its key shown, asked and off again at 1280 and 390 wide, dark and light, nothing over anything else nor sideways; each address
  and the exporter's lines broken over lines only after a slash, an `=` or a `%20`, or inside the key, never inside a
  word, and none spilling out of its box (card 1194) (`telemetrypanel-*-<width>-<scheme>.png`). Card 1183: what the
  log level leaves out said off and on; the key kept in the environment `prod` with Keep it there (its secret
  `otel-exporter-headers` handed by its builder as `OTEL_EXPORTER_OTLP_HEADERS`, the address and protocol its
  variables, as `mw` lists them, the key nowhere in them); Spans called by its Name first, its Start a date.
- `servicekeys.mjs` (card 1121, O7): Shop's telemetry on; Telemetry in its Settings saying under Service keys that the
  project's key sends as any service, and listing none; New service key… refusing `unknown_service:java` as it is
  typed, then Make for checkout showing its key once with Copy and its exporter's lines with `OTEL_SERVICE_NAME`;
  Done leaving the key nowhere in the page and checkout listed, by Ada, never used; a span sent as checkout taken and
  the list then saying last used, one as payments refused; Withdraw asking first that the project's key goes on, then
  the row gone and the next span refused; shown and asked at 1280 and 390 wide, dark and light, nothing over anything
  else nor sideways (`servicekeys-*-<width>-<scheme>.png`).
- `redactionpanel.mjs` (card 1122, O8): Shop's telemetry on and its environment keeping a secret; a log sent with the
  secret and an email a row with both masked; Telemetry in its Settings saying Redaction with every pattern on, the
  project's own secrets always masked, and the last request of Logs masked 1 secret and 1 email, nothing of what in the
  page; Emails turned off, only `user.id` kept and hashed, saved and said so by the daemon; the next log keeping its
  email and masking the secret, Logs' line following as its row is laid; loaded again as saved; at 1280 wide light and
  390 dark, nothing over anything else nor sideways (`redactionpanel-*-<width>-<scheme>.png`).
- `tabletelemetry.mjs` (card 1206, T2, T3, T7): Shop's telemetry on and two spans sent, one a failed checkout; Spans'
  gear listing Telemetry, `Spans · all · 7 days`, whose part says it fills from Spans at `/api/otlp/shop`, every item,
  its columns name first, 7 days and 86,400 rounds a day at most; a filter added (status is error) and saved holding
  from the next batch (of two spans only the failed one a row) and the line then saying 1 filter; the part at 390 wide,
  dark; New table from telemetry, from New table in the side panel, making Checkout errors (storefront, route starts
  with /checkout, 30 days), opened at its gear's Telemetry, a second filter saved there, and of three spans only the
  failed checkout a row of it; the attribute keys of the next batch offered, customer.tier and customer.email added as
  columns, the email kept Hashed, and the next span's tier a column and its email a hash, no email anywhere in the rows;
  Slow batches made the same way with ms is at least 20 (card 1219: the filter offering is at least and is at most, a
  word for ms refused in a sentence with Create closed), of spans of 5, 19, 20 and 300 ms only the last two rows;
  the project's Telemetry at 390 wide listing each table that fills from it with what it keeps (`Checkout errors Spans ·
  3 filters · 30 days`), saying that what each table keeps is set in its gear, Tables a signal and that the least severe
  any logs table asks is what comes in; at the most tables a signal may have (2), New table from
  telemetry saying so with Create closed, and open again for Logs; each laid out with nothing over anything else nor
  sideways. With `BEFORE=1` it pictures Spans' gear alone, with no Telemetry in it
  (`tabletelemetry-<before|after>-*-<width>-<scheme>.png`).
- `capturedpanel.mjs` (card 1120, O6): Shop's telemetry on; a log sent before capture is on not kept, Telemetry in its
  Settings saying under Captured exports Nothing kept, capture off, and that what is kept carries what an application
  sent; switched on for 3 days and saved, said so by the daemon; the next log kept, the part saying how much and since
  when as its row is laid; Download Logs saving `shop-logs.jsonl`, one line, the request with its body; Read again
  saying it read 1 request as 1 event once the daemon says it is done; at 1280 wide light and 390 dark, nothing over
  anything else nor sideways (`capturedpanel-*-<width>-<scheme>.png`).
- `namedhere.mjs` (card 851): Show on Docs and Show on Months switched on from the Week and Month columns' menus of
  Days; a week's Details with Days after its properties and before Discussion, at the list's columns, a chip for each
  day naming it, a day moved to it from the terminal coming in, a chip opening its row; a month's form with Days;
  `/linked` in the week's text offering Linked entries: Days by Week, put in as a table of its days, a day added from
  the terminal coming in, Columns showing Mood, written into the block and kept in the file; at a phone's width nothing
  over anything else nor sideways (`namedhere-*-<scheme>.png`).
- `namedchart.mjs` (card 886): a linked series as a small chart in a row's drawer: Samples naming their Build, twelve of Build 1 taken five seconds apart; from the Build column's menu Show on Builds, then Shown as (List at first), A chart, first guessed as Lines along At up Cpu and Memory and kept on the column; Build 1's form with Samples drawn under its label the form's whole width, a panel for Cpu and one for Memory, a point for every sample, the leftmost Sample 1 at 0 said pointed at; a sample added from the terminal coming in as a point; a point pressed opening its sample; Points and Memory left out from the menu, one panel of points, kept; at 390 px the chart inside the drawer and nothing over anything or sideways; A list again putting the chips back and keeping nothing of the chart. Run it with `SCHEME=light` too (`namedchart-*-<scheme>.png`).
- `propsdetails.mjs`: a document's properties at the top of Details in its drawer (card 840), a group under a quiet
  Properties heading, then the Page group (what the Page tab held), then the rest, each after the first ruled off; the
  drawer attached, flush right from the page's top, over its top row on that side, to the foot with the row of tabs across the top over it (card 1218), square, no shadow, a rule at its left, the page beside it keeping its own row, clear of the drawer, and at a phone's width under it (`pageRowKept`, card 1241); at a desk's width
  nothing of them on the page and no toggle in its top row, the text right under the title's line; Alt, Shift and R
  (nothing typed) opening the drawer at Details with no heading of its own, Title, Public and Tags its first lines
  above Discussion, Public said once, Title changed there (Enter keeps, Escape does not) and the breadcrumb following,
  every label at one column and every value at another, alike, each tip its whole name first; a tag written there
  kept; the keys again closing it, the text where it was; opened at Comments by the gear, the keys bringing Details
  and then closing it; at a phone's width Details by the gear, the drawer's head naming it, Public switched on there kept, the switch in the
  text's colour and not the accent, nothing over anything else nor sideways (`propsdetails-*-<scheme>.png`).
- `typedalone.mjs`: a library's document typed in without pause for several save delays, a pause ending on a space,
  every save held on its way to the daemon and back (card 847): no chooser ever, one save on its way at a time,
  several sent, everything typed kept in the file; then two people typing at once at the end of the same line: both
  pages with the words of both, kept, and no chooser on either (`typedalone-*-<scheme>.png`). `CPU_SLOW=4`, eight at
  once on two processors, is how a loaded gate ran it: the page behind a save lost its words (card 1005).
- `composerkeys.mjs` (card 1277): what a key typed in a channel's composer costs. Sixty characters typed a key every
  110 ms, the browser slowed six times, into a short channel, a long one (300 messages said, some with reactions and
  files, six agents among its members), a thread of forty replies under one of them, and the long one with the names
  offered after `@` and the emoji after `:` open at nearly every key (what was offered still open at the last): each
  key's keydown to the frame after it painted, and from the browser's trace the layouts of the page a key, the time
  laying out and working out styles, and the tasks over 50 ms, with the load average. The layouts are held always: no
  more than 1.5 a key, 3.5 with something offered (3, 4.9 and 4.2 before; 1.05, 3.1 and 2.5 after). The middle key and
  the slowest twentieth are held to 25 and 50 ms where the machine was quiet (`machine.mjs`), and said otherwise with
  why. `PROFILE=1` says where the script went as the long channel was typed in, `WHY=1` what asked for each layout.
- `calendarday.mjs`: a calendar's day by the boxes (card 838): today's number in its circle, and on it and on a day of
  two rows the first entry 7 pixels under the number, the second 3 under the first, in Compact, Balanced and Roomy
  (`calendarday-<scheme>.png`).
- `viewmenu.mjs`: a view's tab's menu by the right button, Shift+F10 and a finger resting on it:
  Rename in the tab (the tab's box as it was before, the field inside it about its middle with no edge of its own, the
  row no taller, the row's line as wide as the tab at its foot, the tab growing with a longer name; Escape leaves it,
  Enter keeps it, kept after a reload; `viewmenu-renaming-<scheme>.png`), Duplicate (the copy the
  reader's own, its menu offering Share with everyone), Copy link, Settings (the Tools panel at
  Layout), Remove, and no Remove for a table's last view.
- `privateviews.mjs`: two people, Ada and Grace, each in a browser of their own at a shop's board:
  Grace holds it to the label ui, the bar saying only she sees it with Reset and Save for everyone, and
  Ada's board, read again, shows every card; Grace signed in again in another browser has her change;
  saved for everyone, Ada's board holds to ui. A view Grace adds has a lock in its tab and no tab for
  Ada; its menu says who sees it, and that whoever runs the machine can read it; Share with everyone
  takes the lock away and gives Ada the tab (`privateviews-*.png`).
- `reviewed.mjs`: a told line's parts: cards with Pass, Fail and Discuss; a card opened from the
  drawer's head in a tab of its own, on its board, and put away by the drawer's arrow; beside the
  drawer at 1600, 1520, 1480, 1440, 1360 and 1280 wide (card 991), the cards a table only where it has
  the room its cells ask for (a name in Assigned to whole, to a fraction of a pixel) and a card under
  its title elsewhere, nothing past the frame, the page meeting the drawer on its own ground with
  nothing of another between, and its scroll bar thin, its track the page's (`reviewed-1-drawer-at-*.png`);
  runs `toldtabs.mjs`.
- `toldtabs.mjs`: a told line's page in tabs: runs, rows, measurements.
- `asked.mjs`: a change an agent asks for and may not make, approved or declined.
- `textdiffs.mjs` (card 1281): a text of more than one line compared, wherever the client compares one, drawn as a code review draws a change (`views/linediff.tsx`), at 1280 pressed and at 390 tapped: a card's Earlier text draws its eight-line body line by line (a line taken out on red with −, the long one put in on green with +, the changed word marked inside its line, counted in lines) and its title, one line, with its words marked inline; a card whose body holds a block in the language `diff`, as a three-way merge's card writes one, draws it in its Details as a change, its two file heads and its piece's head above its lines, the changed word marked, its text Edit as text away and Done drawing it again; a page's History, two revisions compared, draws its thirty-line article line by line, kept lines folded, counted in lines, and Side by side the two revisions whole. Each difference as wide as its pane, every line inside its box, and nothing of the page or pane to scroll sideways (`textdiffs-*.png`).
- `askeddiff.mjs` (card 1281): an ask of a thirty-line note and a one-word title, on its line's page at 1280 and on a phone at 390: the title a value beside a value; the note drawn as a code review draws a change, two lines taken out on red with −, three put in on green with +, the changed word marked inside its line, the kept lines folded behind `n unchanged lines`, which opens; the part as wide as its page and the difference as wide as the part, every line inside its box and nothing to scroll sideways; Side by side the two texts whole, Changes the difference again (`askeddiff-*.png`).
- `goahead.mjs`: a run waiting for a person to let it go on, approved or declined.
- `takeasked.mjs`: an agent's take of what a person applied, told in their inbox: approved on its line's page, the instance taking the agent's version and still applied by the person; a later one declined with why on a phone, nothing moving and the agent shown why; the part's boxes at three widths and a phone's, the buttons a finger's size.
- `cardtalk.mjs`: the factory's assistant named on a card in its Comments, offered as answering when named; its typing line while it works, its answer as its comment, said to follow the card; answered without naming, it moves the card with the factory's command and says so, the card in doing and its History saying the assistant moved it; Stop says `@assistant stop` and nobody follows; replies: its answer under what asked it, Reply under a comment opens a box given the keyboard, a reply is drawn under its comment as replied, the assistant named in a reply answers in that thread, told to stop there, and five replies fold the earlier two behind `2 more replies`, which unfolds them oldest first.
- `cardmembers.mjs`: a card's Members in its Details, no tab of their own: under its fields and headed as they are, nobody on it, then an agent of the project added by part of its name and Enter, the card's form not saved by it; made a reviewer here and set to answer only when named, the card waiting in review for a person is reviewed at once with it seated, its line saying it has the card in its review; its name opens it in the drawer with the line back to the card's Details, which goes back with the Members in sight; it approves, the card is done and its History says who brought it on and set what; how many are on it in their head; the tabs' counts, each within its tab's box and Comments counted live; at the drawer's usual width and a phone's, every tab's name whole, in sight or reached by scrolling the row, the one showing whole in sight, the last too once chosen; on a phone the Members within the drawer.
- `tagged.mjs`: somebody named with @ on a card, a record or in a topic's reply, told in their inbox; a name drawn as a mention, with who it is on hover and focus; a page somebody follows, changed, as one line of their inbox; an agent from outside that follows nothing offered as `away` in each `@` list, and named in a channel, the bot saying once in the thread that it is away (card 1156).
- `conversed.mjs`: a conversation to people and agents, in the inbox, opened as a channel; an agent from outside that follows nothing said to be away at a conversation's head (card 1156).
- `topics.mjs`: the Pages panel on the rail, its list, search, folds, New discussion; a status chosen in the drawer's Details and taken away from the badge by the title; a thread, a summary added and emptied, Write an article making it an article, its reply in Comments, the drawer there again after a reload by `#comments`.
- `pageaddress.mjs`: a page's address (card 1236): opened by its title whole, the bar says its title's words and its number (`/page/card-1225-a-film-studio-package-spec-<n>`) with no step of history; the Copy link of its top row and `mw resource page:<id>` say the same; renamed in place the bar follows, and the link copied before still opens it, said as it is now; its number alone, its id and `/topic/<id>` open it; a page of a wiki by its wiki and title is said in the flat form, and a title that ends in digits opens by its title; the same at a phone's width. Pictures of what the bar says are drawn over the page (`pageaddress-*-bar-*.png`), a headless browser having no bar. `UI` serves another client build.
- `pagediscussion.mjs`: pages and a page's discussion (card 733): Pages on the rail and at the panel's head; the head's `+` offering New page and New discussion; New page made with its discussion off (Details' Discussion switch off, no Status or Followers, no Follow at its head, the terminal reading it off, its address `/page/<title's words>-<number>`), switched on and off again in Details; New discussion made on; a reply kept, and with it off the Comments saying so with no reply to the page as a whole and no box, the terminal refused with how to switch it on, and the reply back once it is on; the switch at a phone's width.
- `discussionswitch.mjs`: a page's discussion switched from its Comments (card 1242): with it off, Comments say so and hold the switch Details have, for whoever may change the page; reached by Tab and switched on by Space, the box to reply to the page there at once and the switch where it was; off again from Comments; on from a terminal while Comments are open, followed; Details agreeing, and switched off there, Comments saying so with the reply kept away; at a phone's width; somebody who may only read told it is off with no switch, at 1280 and 390.
- `replysending.mjs`: a page's reply on its way (card 1243): with the daemon's answer held by the check's interception, Post draws the reply at once where it lands, faint with Sending… in its time's place, the box emptied and Post saying Posting…; let go, the reply read back takes its place with never none nor two of it and its words where they were; under a reply the same, its box away while it is sent; refused, it is taken back out, its words back in the box and the daemon's sentence under it, and posted again it is kept; at 1280 and 390.
- `messagesending.mjs`: a channel's message, a thread's and what is said on a card on its way (card 1247): with the daemon's answer held by the check's interception, each is drawn at once where it lands, faint with Sending… (over the end of its first line where it carries on from the last message), the box emptied and Send, Say or Reply busy; let go, the one read back takes its place with never none nor two of it (counted at every change of what it is drawn in) and its words within 1 px of where they were; a message carrying on from the last, a reply in its thread, a comment on a card and a reply under it; a message, a thread's reply and a card's comment each refused with a 409, taken back out, its words back in the box and the daemon's sentence under it; nothing refused kept; at 1280 and 390.
- `wikis.mjs`: the Pages panel as a tree of wikis: pages made, renamed, moved, trashed; a status shown and cleared; a page made opening as its article, its reply counted in the drawer's Comments.
- `wikidrag.mjs`: a wiki's pages carried to another place in its tree.
- `pageblocks.mjs` (card 905): a page's sub-pages as blocks of its body, given by the keeper and drawn by their titles as they are now (renamed from a terminal, drawn so with nothing read again); a block chosen by pressing it and deleted, the bar saying the page is still a page, Put it back, deleted again and listed after the body with the note of who took it out, its × clearing it; a table block drawn as the table's rows, and a reader who may not read records told nothing of it (`pageblocks-*-<scheme>.png`).
- `pagetable.mjs` (card 1316): a table on a page looks like the table: a view of a table of tasks (Note left out, sorted by Day, Title and Day given widths, a past Day coloured red) on the table's own page and as a page's table block, at 1280 and 390, held to each other by their boxes and words: the same headings whole with their icons, the view's widths, heads and a row's cells as tall, their words as far in, on the same ground with the same edges and the same rule's colour, the same count in the table's words (`2 tasks`); the block titled by the table's title, which opens the table at the view, one frame at most round it, its Edit as text after its title and shown only as it is pointed at (always on a phone); Done ticked in the block kept as the row's with the page's text unchanged; nothing over anything (`pagetable-<width>-table|block-<scheme>.png`).
- `formmake.mjs` (card 926, F6): a view laid out as a form made from Add a view, asking what the table needs at first and keeping it asked; a question added, made required and put first, the form titled and limited, each saved as it is made; Share, then Who may send it (Members kept), Copy link and the plain words; a form that asks nothing refused in the daemon's sentence (`formmake-*-<scheme>.png`).
- `formsend.mjs` (card 926, F7): a member who may not read a private table opens its form's address (`/form/<project>/<table>/<id>`): refused under the question it is about, sent, the thanks and Send another, the table still kept from him; past the limit, its sentence over Send with when the next is taken in his own time (`formsend-*-<scheme>.png`).
- `formsent.mjs` (card 1028, F9): what you sent, under a form on its own tab: a member who may not read a private table sends its form twice and sees each send under it, newest first, each answer by its question, come in as it was said; another member who sent nothing sees none of them, and the owner, who reads every row, is answered none either (`formsent-*-<width>-<scheme>.png`, at 1280 and 390 wide).
- `formblock.mjs` (card 926, F8): a page holding a form by its id (`layout: form`, `form:`), of a private table that has no page row: drawn through the form and sent from the page by a member the form names, one row added; another member it does not name sees only "A form that is not yours to send", nothing of the table, and the door answers her 404; a key told the same; the `/` menu offering Form: <title> beside Site form (`formblock-*-<scheme>.png`).
- `pagemoved.mjs`: placing a page never changes whose it is (card 905): a page carried over another project's page lands nowhere and asks nothing; Move to… offers its own project's pages and the top, never another's, and the other owners apart, under Another project or workspace; given to a project behind the question that says it leaves the page it was under, the open page above it no longer lists it, a second page draws it as that project's wiki at the end with its page under it, and the daemon says so. A project's parts have rows of the pages' table (B3), and the panel draws none of them.
- `covers.mjs`: a page's cover: Add cover beside the icon shown only where the head is pointed at, nothing moving as it shows, opening the picker at Gallery with Upload and Library beside it; a gradient chosen drawn as wide as the page and 200–280px tall, the icon over its foot and the title under both, by the boxes, and the field holding it; a picture uploaded from a file attached to the page and drawn from its middle; Reposition dragged down showing more of the picture's top, Save position kept and drawn from there after a reload, Cancel leaving it; the library's picture alone offered as a tile, chosen and drawn from its middle; Remove bringing back Add cover; one given by `page cover` shown with nothing read again; Contents under the cover, and Edit holding the head in sight over it as the page scrolls; in the light a picture pasted on Upload; at a phone's width a lower cover, its buttons at its top out of the icon's way, nothing over anything, nothing sideways and the picker wholly in the window; nothing asked of anywhere else; pictures dark and light.
- `pagekeys.mjs`: Ctrl and Shift with J or K move the page in the pane with the keyboard down or up, wherever the keyboard is (a box being typed in too, which keeps what was typed); a letter by itself moves nothing, a modal editor's keys being a package's to add.
- `keyspanes.mjs`: the keyboard between the panes by keys alone, the pointer never used (any press, movement or wheel of it fails the step that needed it, `keysrig.mjs`): F6 round the rail, the side panel, the tabs and the page and Shift and F6 back, Ctrl and W then h, j, k and l to the pane that way; each pane wearing the ring; the board opened from the tree, a card from the board, the drawer gone to by Alt, Shift and D, its tabs turned by Ctrl and Page Down and Up, left by Ctrl and W then h, closed by Escape with the keyboard back on the page; dark and light, and F6 round the panes at 390 px.
- `keysboard.mjs`: a board by keys alone: j, k, h, l and the arrows card by card and column by column, each card wearing the ring; `m` showing every column's letter and moving a card by one or by a column's number with the keyboard going with it, Escape leaving it; `x` choosing two cards that `m` moves together; `a` giving a card to an agent from a menu by a letter and Enter; `/` searching and Escape clearing; Enter opening a card and Escape giving the keyboard back to it; in Done, of sixty cards read fifty at a time, G to the last read, j to Show more and Enter reading the rest with the keyboard on the first of them, the column drawing only its sight; with Vim on, j the board's; dark and light, and at 390 px.
- `keysgrid.mjs`: a table of three hundred rows by keys alone: Tab stopping once at it, the arrows and h, j, k and l cell by cell wearing the ring, Tab and Shift and Tab round the rows; Enter changing a cell and Escape leaving it as it was with the keyboard on it, F2 and Enter keeping what was written, Tab from a cell being changed keeping it and going on; Ctrl and Enter opening the row and Escape back on the cell; j past the rows drawn going on row by row as they are drawn, a window drawn; with Vim on, j and l the table's; dark and light, and at 390 px.
- `keysmenus.mjs`: every menu, picker and dialog found on the main pages (the start with Channels, Resources, a board, Pages with a page, System): each button that says it opens one (`aria-haspopup`) and those that open dialogs by name (New channel, New group, New project, a page's icon and cover), reached by Tab from its pane (a page's tools by Alt and F10 from its words), opened by Enter (a view's tab by Shift and F10), holding the keyboard under the arrows, a letter going to a line of a menu and Tab staying in a dialog, and Escape closing it with the keyboard given back; the palette, the search, the shortcuts, a line's menu, a block's (Ctrl and /) and a card's Give (`a`) by their keys; fails naming each that cannot; dark, light and at 390 px.
- `keystree.mjs`: the side panel's tree by keys alone: one line tabbed to, every line with its level and those that fold whether they are unfolded; j, k and the arrows line by line, Home, End, `g g` and G to the ends; letters typed going to the name they begin (`gar`, then `sh`), the tree's own letters going on with a name while one does; l unfolding and going in, h going up and folding; Enter opening a board and `o` another beside it in a split; Shift and F10 opening a line's menu with the keyboard in it, a letter going to its line, Escape giving the keyboard back; with Vim on, j, G and `g g` the tree's; dark and light, and at 390 px.
- `palette.mjs`: every action a command (`commands.ts`): Ctrl, Shift and P opens the palette of commands, apart from Search everything; "bold" finds Bold first with its keys, and Enter on words chosen in a page's text makes them bold; Bold first again as run lately; nothing found said; the keys the client had before still heard (Ctrl and K both ways, the shortcuts with Ctrl, Shift and /, listed from the keymap, Ctrl, Shift and J or K, Alt and 2, 5 and 1, Ctrl and \\ both ways, Ctrl and Page Down and Up, the slash to the composer and a slash typed there a slash); System › Hotkeys reached from the palette, Search everything given Ctrl, Alt and K by pressing them, heard at once and Ctrl and K no more, Italic given Ctrl and B said as a clash with both lines marked, the terminal's `keymap` reading what was kept, and after a reload and in another browser the keys the same; the keymap written as JSON refused in the daemon's sentence; at 390 px the palette and System › Hotkeys with nothing over anything else; pictures dark and light.
- `runcode.mjs`: running a page's blocks of code, off until turned on: off, a topic with blocks has no Run anywhere and the terminal's `code` says it is off; turned on in System › Code blocks (the runners listed, cuda said to have no compiler here); a python and a C block each run behind the wall with their output and how they ended under them; the python block changed says its run was of the text before, and Ctrl, Shift and Enter runs it again as it is now; a `while True` block stopped at its ten seconds with a sentence; cuda has no Run and says why when No Run is pressed; light, and at 390 px dark and light, each block's place inside the window; turned off from the terminal, the Runs go and the command is not offered. Skips, saying so, where the system holds no wall.
- `hiddentests.mjs`: a block's hidden tests (card 750): a challenge whose fence says `tests=rate`, running blocks on from the terminal; for whoever may change the page its tests folded under the block as Tests (hidden), none kept yet, written and saved there; Run saying one of three hidden tests passed with what the two that failed said and nothing of the tests' source under it; the block made right as it is written and run by Ctrl, Shift and Enter, all three; tests that print nothing of their own failed with the assertion's message, the traceback's line of them said as hidden; somebody who may only read shown no tests, their page never asking for them; light, and at 390 px dark and light, the block's tests and run inside the window. Skips, saying so, where the system holds no wall.
- `vim.mjs`: Vim mode, off until turned on: off, `j` in a topic's editor types a j and there is no status line; turned on in System › Hotkeys and said on by the terminal's `keymap vim`; in the editor `dw`, `3j`, `ciw` with a word typed, `u` and Ctrl and R, `/` to find, `v` and `l l` choosing three letters that Ctrl and B makes bold and nothing else, `yy p` with the cursor on the copy; Escape in Insert mode leaving the topic's drawer open and Escape in Normal mode closing it; outside the editor j and k moving the page, G and `g g` to its foot and top, Ctrl, Shift and J still moving it, `:` opening the commands; in the message box `b` and `dw`, and Enter in Normal mode sending; Visual Line in light; at 390 px the status line inside the window, dark and light; turned off from the terminal, `j` types a j again.
- `pageicons.mjs`: a page's own icon: the plain page's until one is chosen, in the colour of the text; a project's wiki saying no project in its line and saying it where pointed at; a page holding pages showing the box that folds it and its icon after it, pointed at or not, the box a plus folded and a minus unfolded, opening no picker; a page holding none showing no box, its icon under the other's in the next column, the tree one tree; the icon pressed in the tree opening its picker under it, a star chosen there drawn in the tree, the tab and the open page's head; Add icon above the title shown only where the head is pointed at, opening the picker at Emoji; an icon of the set found on Icons and chosen in the theme's blue, then an emoji from the large icon, each in the tree, the tab and the head by the boxes; Remove bringing back the plain page's; one given by `page icon` shown with nothing read again, in the colour of the text; Chevrons chosen in Settings: a page holding pages showing its icon, the chevron while its line is pointed at, the chevron unfolding and folding it turned down while unfolded, still chevrons after a reload, and Boxes chosen again bringing the boxes back, after a reload too; at a phone's width the box and the icon, nothing over anything and the picker wholly in the window; pictures dark and light.
- `topicpage.mjs`: a topic as a page: a tracked question as a thread (its post over its replies, written in place, no tabs; its status by its title opening Details, a thread's drawer Details and History alone; Add post; answered, closed, a reply's address in view with no drawer) and an untracked topic as an article (no tab row; the gear opening the drawer at Details, a status set there shown as a badge by the title and pressed opening Details; summary, post; replies two deep in Comments, counted; the gear and the drawer's tabs by keyboard, the tab last open kept; History counted, two revisions compared; sub-pages; a reply's address, `#comments/r-<n>` and `#talk/r-<n>`, opening Comments at it marked and in view, the topic alone with no drawer; Comments on a phone).
- `wikipage.mjs`: a wiki page and the addresses that open it; an inbox line opening the drawer at Comments at a reply.
- `graph.mjs`: a workspace's graph (`views/graph.tsx`): three pages (one linking to another, a document linking to it too), a document linking to another of its library, a card part of another and one that fixes it, two records of tables made by a blueprint of the check's own, one naming the other; the graph opened from the palette, every thing drawn and named (counted from `data-nodes` on `.graph-stage`, still once `data-settled`), dots read back from its canvas; a dot pressed by where its name says it is (`data-cx`, `data-cy`) opening the drawer with its first lines, when and by whom it was edited, Open, Links out and Links in; a link there going to its thing in the graph and its drawer, the mark beside one opening its page; back from the Pages panel's head as it was left; by keys alone Escape, an arrow from a page going to the page it links to, `j` as Down, Enter opening the drawer with the keyboard still on the graph, Escape closing it, `/` to the filter and Enter back at the thing found; a page linked from a terminal drawn without the graph asked for again more than its events ask; 3D drawn (WebGL in software, read back) and a sphere pressed, or the sentence where it cannot be; the sentence with WebGL 2 taken away and Show it flat; the light, and a phone's width (dark and light) with a dot tapped.
- `graphspeed.mjs`: a workspace's graph of eight thousand notes (`THINGS`), three in eight naming one of six hundred, made through the records route: opened flat, drawn once still and never moving (`data-laying` until then; the frames drawn moving as the stage counts them, `graph moving` in `drawn.ts`), its frames held (the middle within 20 ms, nine in ten within 34 ms, none over 120 ms) with nothing touched, with the pointer going over it a move a frame, and while ten records a second are given new titles, the graph read whole no time for them; the most linked note given a new title named so with nothing read; a note made drawn with one reading. In 3D (WebGL in software) its frames are said, not held. `MEASURE=1` with `DAEMON=` and `UI=` measures a build from before a change.
- `cited.mjs`: links between pages and sources: `[[` in the post's editor and a reply's box (in the drawer's Comments, the topic being an article), the link followed, Linked from on the page linked to, a link kept through a rename and a move, footnotes as raised numbers with their source on hover and focus, References at the article's end, a link to a page that is not there drawn without its words; a link's card on hover and from the keyboard (title, wiki, summary or article read once, Escape), a reply link's card, none for a page one cannot open, the card on a phone's width and a tap that opens with no card. Run it with `SCHEME=light` too.
- `decide.mjs`: a page's questions answered where they are written (card 1237): a page of two questions, each with a `decide` block under it, drawn as its choices (one segmented control), nothing chosen; Yes chosen and marked with who chose it, then changed to No, History saying two answers and the first; a comment said in the box Comment opens (which takes the keyboard) and listed under the choices; a choice made by the keyboard alone (focus and Space); every answer kept as left after the page is read again, the page's words untouched and the terminal's `page show` saying each answer; an agent from outside replying under the second question from its terminal with a comment and no choice (card 1290), the reply coming into the editor as it is said, marked an agent's, the answer unchanged and History saying it replied, and the same reply where the page is only read, at 1280 and at 390; nothing of a block over anything else at 1280 and at 390, where every choice is inside the screen and is what a finger on its middle meets (the editor's unseen Edit as text kept clear of the choices).
- `tabsblock.mjs`: a page's tabs block (card 1275): a day's page whose tabs are Notes, News and Markets, written through `mw page make`, drawn in the owner's editor as a row of three tabs, Notes open and the others' words hidden; News pressed; by the keyboard alone the arrows moving without choosing, round from either end, Home and End, Space and Enter choosing, the tab chosen the one Tab reaches; the choice kept after the page is read again; Contents listing the tabs' headings among the page's (Thursday, Notes, Later, News, Markets, After) and an entry for a tab choosing it; print media with no row and every tab one after another under its heading; `/tabs` putting in a block of three that saves itself as plain text, the first block kept as written; for somebody who may only read, the same row, the first tab open, and the Contents entry of a heading inside a hidden tab opening it and bringing the heading into sight; in the owner's editor the Contents entry of `### Later` inside a hidden tab opening it and bringing it into sight at 1280 and at 390; read, the open tab's link mark beside the row, named for it and linking to its section, the link followed afresh opening that tab, at 1280 and at 390; a second page, Friday, at 1280 and at 390 in the editor: two blocks of the same tabs keeping the tab chosen in each apart, after reading again too, tabs inside a tab shown as their code with why and no row, and a question in a tab known by its id in the page (`ship-it-2`), answered there and kept by the daemon (`mw page show`); nothing over anything else or sideways at 1280 and at 390, the row inside the screen.
- `boxes.mjs`: an article's boxes: an info box with its picture, a series of three pages and a note at the top, read on a wide window (the boxes at the text's right by their boxes, the note over both in italics, the post drawing none of them again, the page it is on marked in the series) and on a phone (the note, then the boxes, above the text); an article with four headings, a note and boxes, by its boxes at 1440 (Contents left, text, boxes right, none over another), 1100 (Contents folded above, boxes beside the text), 900 and a phone's width (note, boxes, folded Contents, text), its Contents listing none of what a box says; a series' link followed to its page, which says it is linked from the first and has its series at its end; a broken info box as its code with its line; for whoever may write, after Edit, the boxes beside the editor and `/info` putting in a starter; nothing fetched elsewhere. Run it with `LOOK="size=largest density=compact"` and `SCHEME=light` too.
- `pagevideo.mjs` (card 1240): videos and sounds attached to a page played on it: a film recorded in the browser (a canvas as WebM) and a WAV attached from the terminal and named in the page's text, read by its writer (the editor) and by somebody who may only read, at 1280 and 390: each film a `<video>` of the attachment's own address with its controls, `preload="metadata"` and nothing playing by itself, no wider than the column, its caption under it, at the side beside the words on a wide window and across on a phone, its length read (readyState of 1 or more) and played muted, its time going on; a film in a table's cell at least 200px wide (or 60% of a phone's width), the table scrolling sideways where it must; the chime an `<audio>` of its address; one never there the line a missing picture is, once brought into view; in the page's Details the Attachments group listing them, nothing over anything, the film pressed opening over the page and playing there; last, a film pasted into the editor attached and played where it was put, captioned by its name; every ask the player made for the film answered with a part (206); nothing fetched elsewhere (`pagevideo-*.png`). `WIDTHS=390` draws the phone's first.
- `pictures.mjs`: pictures in a topic's post and replies (in the drawer's Comments, the topic being an article): pasted, captioned, Side by its box on a wide window and across on a phone, an SVG, a view, a `mermaid` block drawn as an SVG inside the column (drawn again in the other light, Code showing its source, a wide one scrolling sideways in its box at a phone's width) and a broken one as its code with the error line under it, nothing fetched elsewhere. Run it with `SCHEME=light` too.
- `reading.mjs`: a long article read as a paper, at 1440 and a phone's width: a table (headings, rules, right-aligned figures, a pipe and bold in cells, a footnote marker, its link to a page followed), five diagrams (a wide flowchart, a state diagram laid sideways, a gantt of eight weeks, a pie, a mind map of seven branches) each inside its column with its words at 10.5px or more, the gantt scrolling in its box with the edge that has more marked and opened whole by Open and by pressing it, the pie's slices told apart and from the page, the mind map's box fitted to it; Contents in view after 3000px, the section marked; Linked from with the three pages of a series gathered into one folded line that unfolds; Edit and Save after a letter typed and taken back keeping the post byte for byte, the table in the editor as its text; Aa's Typeface (For you in the Design panel, card 1221) Serif on the article's words and headings, kept after a reload and on the phone, Sans again; nothing over anything else, nothing fetched elsewhere. Run it with `LOOK` and `SCHEME=light` too.
- `charts.mjs`: a table seen as a chart by whoever reads it: a topic's table of four ways to share load (Throughput, p99 and Dropped % in three units) shows its Chart button only on pointing at it; pressed, the chart takes the table's place, a panel per unit and a legend of three, the bars of Dropped % as tall as 0.52, 0.65, 0.08 and 0.08 are to each other on one baseline (by their boxes), and pointing at one says `0.52` as written; as lines a line in each panel; on a log scale the points as far apart as their logarithms, ruled at powers of ten; in full screen the same controls change it to bars there, taller, the box the window's height; Table puts the table back and the choice holds over Chart again and a reload, nothing written into the topic; at a phone's width the chart inside the screen; a document being written has the button under its table and draws a bar per aisle there, its file unchanged; and the stock table's Tools panel has a Chart line with a bar per choice in its declared order, as tall as how many rows chose it, which changes as a row is changed beside it (`charts-*.png`).
- `chartview.mjs`: a view laid out as a chart (Notion's chart view): a table of builds (a day, the time it began written beside it as `6:00:00 PM CET`, seconds, kind and result) whose second view is laid out as a Chart from Details under Layout, the reader's draft, first guessed as points of Seconds over the dates; Time of day chosen as Began, coloured by Result; the x axis ruled in times a person reads (an hour, a day), a point for every build, the leftmost the earliest (Nov 22 at 9 AM); a legend headed Result with passed and failed in two colours, neither the accent; pointing at the slowest point says its title, when it began, its seconds and its result, inside the window, and pressing it opens the row; Save for everyone keeps the view as a chart with what it draws, as it is after the page is read again, the other view still a table; a table of more rows than a page reads whole (`ROWS`, 5,100) with a chart view its blueprint declares read a window at a time and never whole, 2,000 points, the latest rightmost, and the chart saying it was drawn from the most recent 2,000; at 390px the chart inside the screen and nothing over anything (`chartview-*.png`).
- `chartlines.mjs` (card 1097): a table filled by a pipeline whose contract says its views, the rest rates of four trains said as `rest.measured` with a key that may say only that (the daemon alone, with a page open, and two pages each): it opens at By train, the contract's first view, a band for each train holding its four figures, the newest first as its sort by date says (`t133 4` … `t130 4`, card 1195); Over time, laid out as a chart by the contract, a line for each thing measured (`daemon`, `daemon-with-a-page`, `page`), each line's path joining every point of its own (4, 4 and 8 points, 3, 3 and 7 joins) over the others' rows between them, the legend naming each; at 1280 and at 390 px the page inside the screen and nothing of the chart over anything (`chartlines-<width>-*.png`).
- `chartlines.mjs` (card 1097): a table filled by a pipeline whose contract says its views, the rest rates of four trains said as `rest.measured` with a key that may say only that (the daemon alone, with a page open, and two pages each): it opens at By train, the contract's first view, a band for each train holding its four figures (`t130 4` … `t133 4`); Over time, laid out as a chart by the contract, a line for each thing measured (`daemon`, `daemon-with-a-page`, `page`), each line's path joining every point of its own (4, 4 and 8 points, 3, 3 and 7 joins) over the others' rows between them, the legend naming each; at 1280 and at 390 px the page inside the screen and nothing of the chart over anything (`chartlines-<width>-*.png`).
- `chartcolours.mjs` (card 1198): a chart coloured by a column of words keeps each value's colour however its rows arrive: two tables filled by pipelines whose contracts lay them out as a chart of rows a second over time, a line per service, holding the same rows of `api` and `web` at the same four moments, one written api first at each moment and the other web first; opened one after the other, each service's line drawn in the same colour in both (by its computed stroke), the two services apart, the legend naming them in the same order in both, each key the colour of its line (before, the newest row's service took the first colour, so the two swapped) (`chartcolours-1-rows-one-way.png`, `chartcolours-2-rows-other-way.png`). Run it with `SCHEME=light` too.
- `chartbar.mjs` (card 990): a chart's bar on the table of builds `chartzoom.mjs` draws: shown with the pointer over the chart and not away, at its top centre (within 2 px) over no point nor the plot, reached by Shift+Tab from the plot (shown then too), Zoom in's tooltip `Zoom in (+)` and the log scale's `(Shift+L)`; Zoom in zooms both axes (fewer points), Zoom out puts both back, the x axis alone and Zoom in zooms Date alone, Reset puts it back; on the plot `y` then `=` zooms Y alone, `0` ends it, `b` both; `p` makes a drag pan, the point under the pointer following it 100 px (within 3), no box drawn; Copy gives the heads `Name,Date,Seconds (passed),Seconds (failed)` and a line a point in range; `s` makes a box choose points, the head saying `N chosen`, the rest under half opacity, nothing zoomed, Copy giving those alone, Escape letting them go and Copy then giving all 24; the log scale drawn and in the view's draft (`log: true`), and back; `failed` hidden by its legend button (only the passed points drawn), unchecked in the bar's Series menu, shown again from it; a PNG and an SVG saved, named `Seconds.png`/`.svg`, the SVG with no classes and the theme's colours written on it; `f` puts it in full screen, taller, Escape out; no fading where less motion is asked for; at 390 px the bar folded to Zoom in, Zoom out, Reset and More, then the view's Filter and Search (card 1060), shown with nothing hovering, it and its menu inside the screen, nothing over anything (`chartbar-*-<scheme>.png`). Run it with `SCHEME=light` too.
- `chartlevel.mjs` (card 1060): a chart's zoom said and set, on the table of builds `chartbar.mjs` draws: beside Zoom out a box saying `100%`, named `Zoom, 100 percent`; it follows Zoom in (`150%`), the zoom-in key (`225%`), a box drawn and the y axis alone, and Reset brings it back to `100%`; typed `300` and Enter zooms (`300%`), `999%` and Escape puts back `300%`, a word is said wrong, `100%` and Enter is no zoom; the wheel over it a notch up `150%`, two `225%`, one down `150%`, the page not scrolled; the line that says what it is zoomed to, pressed, offers Date from and to as dates and times and Y from and to as numbers: `500` to `100` said in a sentence and nothing zoomed, Y `75` to `150` with the dates emptied zooming Y there and the x axis to all of it (`100%`), dates typed zooming Date there, Escape leaving it as it was; in full screen the bar's middle within 2 px of Exit full screen's and clear of it, at 1280 and 390; at 390 the box and the ranges inside the screen; on a chart view of builds counted by kind, no row of filter, sort and search and no Sort anywhere, Filter and Search on the chart's bar, a filter of `install` from there a chip under the bar and over the chart and the installs' bar alone, `install` searched the same, Escape all three again; *Bars in order* Value, high to low drawing `install,build,check` and Axis `build,check,install`; and a chart view saved with a sort keeping it (`chartlevel-*-<width>-<scheme>.png`).
- `chartzoom.mjs` (card 879): a chart's tip only near a mark, and zooming into a range: a table of builds seen as points of Seconds over the days, as counted bars and as a line; over empty plot nothing is said, a point says its row eight pixels from its middle and nothing twenty away; the keyboard on the plot goes from the earliest build to the last (End) and Enter opens its row; a box dragged over the plot zooms it, the head saying Zoomed, the y axis ruled anew, fewer points on the plot and the marks settling in by their opacity (not where less motion is asked for); a double-click and Reset zoom each put it back; Ctrl and the wheel zooms the x axis round the pointer (the head Zoomed along Date alone, the y axis as it was, the point under the pointer within 2 px of where it was, the page not moved, no settling), out a notch the same, Shift and the wheel pans it (the point going left), a plain wheel let go to the page and changing nothing, Reset putting the x axis back and Shift and the wheel then let go too (card 989); Keep range keeps it with the view's draft (`y_from`, `y_to`, `x_from`, `x_to`), said Held, as it is after the page is read again; the chart's Range under Layout showing those ends (the x axis's as times), Auto letting them go, and Y from 75 to 150 ruling the axis from 75 to 150, only the builds between on the plot; a bar says its count pointed at and nothing between two or above; Ctrl and the wheel over the kinds zooms to the two nearest the pointer (`check`, `install`), never fewer, and out again to all three; along a line the crosshair anywhere over the plot and nothing over the y axis's words; at 390 px the held head inside the screen and nothing over anything (`chartzoom-*-<scheme>.png`). Run it with `SCHEME=light` too.
- `condcolour.mjs`: a view's conditional colour (Notion's): a table of builds (seconds, result, host) with a table, a list and a board by result; from Details, Conditional colour says None and opens a part saying nothing is coloured; Add a rule, Result typed and chosen, failed ticked and Red chosen colours each failed build's row red at once, the reader's draft; a second rule, Seconds > 300 typed, colouring the Seconds cell amber, colours each slow build's cell and no other; a red row says `Row coloured red: Result is failed` and an amber cell `Seconds coloured amber: Seconds > 300` in their accessible descriptions, a plain row nothing; the part lists the two in order; a third rule (Seconds > 100, blue) colours only the rows the first left, moved up to the first by its arrow colours the failed slow builds blue, and taken away leaves them red; in dark and in light the red, amber and plain grounds three, none the accent, each scheme's own, the words reading on them at 4.5 to 1 or more; a rule's line opened by Enter and left by Escape, the keyboard back on it; Save for everyone keeps the two rules with the view in order, and read again the page colours the same with no draft; the list's lines and the board's cards (a slow failed card saying both rules, its Seconds amber) coloured by their views' rules, and a card of the project's board by its view's; at 390px the rows coloured and the part opened by touch inside the screen with nothing over anything (`condcolour-*.png`).
- `fullscreen.mjs`: a view (a page that counts) as a figure in a topic's article, Open larger and Full screen under it beside its caption; opened larger in a dialog, whose Full screen Escape leaves with the dialog staying; Full screen from the article, left by Exit full screen and by Escape: the client's box in full screen (`document.fullscreenElement`), its frame and the page inside the viewport's size, the page's background behind it, Exit full screen small in the corner and given the keyboard, none shown from the moment full screen is left, the frame's sandbox `allow-scripts` and no `allow`, and the page the same one throughout (a number it drew once is unchanged, its count went on), back as tall as it was; a diagram's Full screen filling the screen, pressing it opening nothing, and back at its size; a channel's view and the tools panel's the same. Run it with `LOOK` and `SCHEME=light` too.
- `history.mjs`: a topic written in place, its typing kept with the drawer opened and put away, saving itself; History's revisions in the drawer (reached by the keyboard from the gear, counted), two compared with the words added marked inline (its article one line: never drawn line by line), one restored, `#history` and `#history/<n>`; a question's thread with its post read and Edit at its head, its summary by its small Edit and its history in its drawer (no Comments there), calling its post Post; a reader with no Edit or Restore. Run it with `SCHEME=light` and a `LOOK` too.
- `chosentogether.mjs`: a page written with others where both changed one line (card 1063): Ada types in two paragraphs with her saves held, an agent's whole text changes one of them, she chooses Theirs there and keeps her own words in the other; Nell then opens the page and it shows what Ada's shows word for word, nothing twice, and the daemon keeps that; a summary removed on Ada's page goes from both and from the daemon, the article as it was. `SAVES_SAID=1` prints what Ada's page sends (`chosentogether-*-<scheme>.png`).
- `togetherlines.mjs` (card 1209): a page written in two windows of one person at once, typed in at the edges of its blocks: an empty to-do item made by Enter and words typed at the start of the item after it; at the start and the end of to-do items, items of bulleted and numbered lists, a heading and paragraphs; in an empty item and on the empty line between two paragraphs; after empty lines made one after another; `[] ` typed on the line Enter twice left in the middle of a to-do list (three lists one after another, which the text saved reads as one); the second window typing too; then the second window opened again from what was saved. After each, both editors hold the same document, shape and words (read from each editor's own document), the words in the block they were typed in, and the other's caret drawn in that block (`togetherlines-*.png`).
- `together.mjs`: a topic's page written by two people at once (Ada and Nell, each in a browser of their own): each head with the other's face in a colour of its own, saying who; Nell's caret in Ada's article flagged with her name, at the end of the line she put it on, and her chosen words marked; what Nell types arriving in Ada's article, Ada's the same element; both typing at once at the same place coming to the same text on both pages with both their words; an agent's whole text from a terminal put together with both, and kept; the daemon stopped and started again in the middle, Ada's typing after arriving in Nell's page and kept. Run it with `SCHEME=light` too.
- `diagramfit.mjs`: a topic's article with a diagram 1.36 times as wide as the reading column and
  one 4.4 times, read (the page told its reader may not write) and written in place, at 1440 and
  390 px, by element boxes: the first made as small as the column at 1440, every node inside it,
  its words 10 px or more, nothing to scroll; the second as large as it was drawn, opened at its
  left edge with its first node whole and the shade only at its right, and at its end only at
  its left; at 390 both opened at their left edges, the page not scrolling sideways. `FITS` and
  `WIDE` set how many nodes each has; `SCHEME`, `LOOK`.
- `drawnwrite.mjs`: a page made from a terminal with a `mermaid` sequence diagram (participants with aliases, `->>` and `-->>`, words with question marks, commas and dots), a `### Records` heading, a pipe table whose cells hold code with spaces and dots, a second table and footnotes: with the caret in the article (the head's tools shown) the diagram drawn as an SVG and both tables as tables, their text out of sight, and read by somebody who may only read the same, nothing said in the console; a diagram that cannot be read put before them its text with one quiet line under it (`Not drawn: …`) while the good diagram and the tables are drawn, written and read; the browser made to refuse watching one table's size as it is drawn (a throw in the middle of drawing one block, `views/heldapart.tsx`) that table its text and its line while both diagrams and the other table are drawn, written and read.
- `tablenotes.mjs`: a page with footnotes before a table, inside it (one used twice, one used before it too) and after it: read, the markers numbered in the page's order and the table's pressed going to its source in the References; with the caret in the article (`write/drawn.ts`) the table's markers the same numbers, its source on pointing at one the page's, pressed going to the References, the marker after the table numbered as read, no list of sources and no "No source is written for it yet." in the editor; a marker typed earlier in the page renumbers the table's and the one after it, and taken away numbers them back.
- `tablesdrawn.mjs`: a topic's article written in place drawing what the page read draws: a table of numbers drawn as a table (a link and bold words in its cells, as wide as the text, no lines between columns) with its text out of sight, Chart and Table; a press on a cell leaving it drawn and chosen whole, a letter typed then dropped; Edit as text at its top right showing its text with the caret where the cell pressed is written, and Done drawing it again; Enter with it chosen and Escape; a press elsewhere drawing it again; arrowing down choosing the table, then the diagram, and on past them with nothing opened, and back up; Ctrl, Shift and E and the palette's command showing the text of the table beside the caret and drawing it again; the diagram's Edit as text with its drawing under its text, and Done; words dragged over in a cell having Comment over them with the table still drawn; a diagram drawn with its text out of sight; an info box a line saying it is drawn beside the page; a word typed elsewhere saved with the table's text kept byte for byte; at 390px the table in its own box and nothing to scroll sideways. Run it with `SCHEME=light` too.
- `pagewords.mjs`: words anywhere on a topic's page taking comments: words of its References with the bar over them offering Comment alone, the comment marked by the browser's highlights and its card beside them in the margin; a table cell's words by Ctrl, Alt and M; an info box row's by Comment, its card clear of the box; three cards in the margin; each marked after a reload and after a line is put in above by another door; at 390px the card in the drawer's Comments. Run it with `SCHEME=light` too.
- `commenttool.mjs`: Comment at the end of the tools line under a topic's title: with words chosen in the article, a card for them begun (as `comment.add`); with nothing chosen, the drawer open at Comments with its box given the keyboard; the same at 390px, the card in the drawer. Run it with `SCHEME=light` too.
- `quietwriting.mjs`: writing quiets the frame (`quietwriting.ts`, card 925): read and scrolled, the tabs and the rail
  whole; typed in a page with the side panel open, the tabs faded by their computed opacity and the rail and the side
  panel whole (card 1115), and with the side panel put away the rail faded with the tabs, the root marked `data-quiet`,
  nothing under them moved by its box, at 1280 and at 390 (where the rail goes with the side panel); back as the pointer moves, as Escape is pressed and as the drawer's button is pressed; with the drawer open
  the frame fading and never the drawer; typing in the palette fading nothing; with less motion, gone in the next frame
  and back at once; with *While writing* kept as Keep them, nothing faded; Ctrl, Alt and `\` hiding the rail, its room
  taken, kept across a reload, Alt and 2 still showing Pages, and the palette's *Show or hide the rail* bringing it back,
  kept across a reload (`quietwriting-*-<scheme>.png`). Run it with `SCHEME=light` too.
- `peek.mjs`: a file waiting to go named and looked at before it goes (`views/peek.tsx`, card 932): a CSV of 620 rows
  with a long name and a text file attached in #general's composer, each named under its square on one line inside the
  strip, the long name cut with its ending kept, nothing over the composer moved; the CSV's square pressed opening a
  table of its header and first 500 rows (the first and the 500th read) with "And 120 more rows." and nothing in it to
  type in, Escape closing it with the keyboard back on the square; Enter on the text file's square opening its lines,
  Close closing it; sent, the text file's line in the message opening the same with Save a copy; nothing fetched but
  from the daemon (`peek-*-<scheme>.png`). Run it with `SCHEME=light` too.
- `viewtree.mjs`: a table in the side panel unfolding into its views and a view into its rows (card 929): a table of
  80 builds with three views (All, Failed held to the failed, Slowest by seconds the most first), unfolded, its three
  views each with its layout's mark and no row; Slowest unfolded, its rows in its order, a window of 25 with More…,
  which reads the next 25 in order; Failed the failed alone; a table with one view its row straight under it; a view
  pressed opening the table on it; what was unfolded unfolded again after a reload (`viewtree-*-<scheme>.png`). Run it
  with `SCHEME=light` too.
- `rungraph.mjs`: a run's steps as a graph beside their list (`views/rungraph.tsx`, card 930): a run of four steps one
  after another four nodes left to right in order with three edges, every node inside the canvas as it opens, the four
  listed with how long each took; the second node pressed chosen in both and opened in the drawer (Status Ended, Action
  shell, Took, what it gave); j choosing the next line and Enter opening it; Zoom in growing the nodes and Fit fitting
  them again; the path of boxes over the views in Graph, in All steps and in Graph after a reload, and Steps where it was first drawn once the path has come (its row held while it is read, card 912); one tablist on the
  page, its views Graph and All steps (card 975), the row's line under the view chosen by element boxes once it has
  slid there (each picture taken then); All steps showing the steps' table, kept across a reload, and Graph again
  drawing the same four nodes and edges, its Layout offering the ways to lay it out and no Group by; a view
  of their own filtered to the middle two steps and laid out as a graph drawing those two and the edge between them; a
  run whose fourth step failed
  showing that node failed and the three before it ended; a run waiting on an event its wait running, and once the
  event is said from a terminal the wait and the last step ended with no reload (`rungraph-*-<scheme>.png`). Run it with
  `SCHEME=light` too.
- `jsonview.mjs`: what a step gave shown Raw or as a tree (`views/jsonview.tsx`, `jsontree.ts`, card 973): a run whose
  wait heard a word with a contract in it, its step opened from the graph showing what it gave Raw with Raw | Tree on
  the head's line; Tree drawing the side panel's lines and boxes with the top's entries and theirs unfolded and the
  third level folded, each object with its count, each line across at its row's middle and each line down under the box
  that unfolded it, by element boxes; a fold hiding its branch and the tree shorter; a list in the contract folded and a
  long string cut on its line, whole on hover; Down, Right and Left moving, unfolding and folding as the side panel's;
  Copy giving the JSON; Tree kept across a reload, and Raw showing the text as before (`jsonview-*-<scheme>.png`). Run
  it with `SCHEME=light` too.
- `copyas.mjs`: Copy as JSON, YAML, TOML, XML or CSV beside a value shown Raw or as a tree (`views/jsonview.tsx`,
  `copyas.ts`, card 1084): a run whose one step said an event for each of a list of rows, its step opened from the
  graph, at 1280 and 390 wide; Copy alone still giving the JSON; the menu beside it opened by the keys (Tab to it,
  Enter, Down, a letter, End, Escape back to what opened it, the drawer left open) and by the pointer; each form copied
  and read off the clipboard and well formed (the JSON parsing to the value, YAML and TOML as `copyas.ts` writes them,
  TOML saying it leaves out the key that is null, the XML with one root, `value`, by the browser's own parser); CSV
  offered disabled for an object with why under its name and as its tip, and pressed copying nothing; for what the
  step gave, a list of rows, CSV copying them under the expected header and TOML disabled with why; the menu inside
  the window under what opened it (`copyas-*-<width>-<scheme>.png`).
- `secretsplace.mjs`: secrets found where they are wanted (card 939): an agent's line in the Agents list saying Needs a
  key with Set for a secret nobody set, set there and gone, its value never on the page; a project's menu line Secrets
  with no environment saying it keeps secrets per environment and making `dev` in one step, opening it in the drawer
  with its Secrets wholly in view, a secret set there listed by name alone; the Environments page saying what of the
  project needs a key and what names it; the palette's Open secrets opening the factory's Secrets and Add a secret
  asking for one at `/system/secrets`; System's list of its sections at the left whose Secrets shows that section
  alone (card 984) (`secretsplace-*-<scheme>.png`). Run it with `SCHEME=light` too.
- `settingsnav.mjs` (card 984): System (Settings until card 1116) as Notion's Settings are: its sections listed down
  the left under Account, Workspace, Security, This machine and Version, the first shown alone at the right of the list
  by their boxes, and no row of links across the top; Secrets pressed shown alone and marked, the address
  `/system/secrets`; the pointer over another section, the chosen one still marked the strongest (`--bg3` and bold, the
  one pointed at `--bg2`); `/settings/devices` opening there;
  Up and Down moving along the list and Enter showing; the Workspace section ending with Remove this workspace, which
  the list does not name; at 600 px the list put away for a menu over the section, choosing Hotkeys showing it, nothing
  scrolling sideways; each section's mark (card 1108) the one of its kind, in the side panel's muted ink but the
  chosen one's, 14 px wide and 7 px from its name and level with it, every name and every mark at one line; and at
  390 the menu with the chosen section's mark before it, changing with it, inside the screen
  (`settingsnav-*-<scheme>.png`). Run it with `SCHEME=light` too.
- `hotkeys.mjs` (card 1118): System's Keys is called Hotkeys: the list names Hotkeys and no Keys, its head Hotkeys
  with its line, at `/system/hotkeys`; `/settings/keys` and `/system/keys` from before opening it, the bar then saying
  `/system/hotkeys`; the palette's Open System at Hotkeys opening it; at 390 the menu saying Hotkeys, inside the
  screen, nothing over anything (`hotkeys-*.png`).
- `system.mjs` (card 1116): the page the rail's gear opens is System: the gear's tip, its title and its tab say so,
  at `/system`; its groups Account, Workspace, Security, This machine and Version; Version shows the version, where it
  runs, its data folder, the extensions installed, What's new with View all releases, the guides (one pressed opening
  the page about the program at it) and what to say in a report; no ? at the top right; the palette's Open System at
  Version opening it; `/settings` and `/settings/devices` from before opening System, the bar then saying
  `/system/devices`; at 390 Version inside the screen, nothing over anything, nothing sideways (`system-*.png`).
- `zonelist.mjs` (card 1117): System › Time's list of zones: the zone chosen marked by its ground alone, no border or
  rule down its left; Tab from the box puts the keyboard on the first zone, its mark square and inside its line and the
  list; at 1280 and 390 (`zonelist-*.png`).
- `triggersform.mjs` (card 1092): a pipeline's triggers read plainly: Shop's row Nightly release (every hour) opened in
  the drawer heads its properties Name, Pipeline, Runs, Every, Handed to it, with no Branch, Column or At and no On or
  With; Runs says Every… and, pressed in place, offers By hand, As a branch moves, As a card comes to a column, Every…,
  At a time of day, its tip what sets the pipeline off; changed in place to At a time of day (card 1131), At shown with
  its tip saying the project's zone; at
  390 the same inside the screen, nothing over anything (`triggersform-*.png`).
- `chatabout.mjs` (card 1105): Chat about this… in a table's Tools panel: a group Chat just after Pin with its one line;
  pressed, a part headed Chat listing the channels Ada may write in, the table's project's first, found by what is
  typed; #aisles pressed opens it in the panel under the path Settings › Chat › #aisles with its messages and a box;
  what is sent names the table as context (a link to it at its view, `table:shop/stock`); Add to this channel's Docs
  keeps the table there and is offered no more; the path's Chat and Settings go back; at 390 inside the screen,
  nothing over anything (`chatabout-*.png`).
- `unbroken.mjs` (cards 1175 and 1181): no word broken inside a narrow column or a chip. A page whose table has a
  narrow first column of card ids, a link and code, each with a hyphen, beside two columns of long sentences: at 1280
  and 390 no word of a cell broken over lines, every link's and code's text on one line, and the page never scrolling
  across. A row of Shop's products with fifteen tags of several words and one longer than any column: in its tab at
  1280 and 390, in the drawer over its table and on the table's line, every chip's words on one line inside its box,
  the long one cut with an ellipsis and whole in its title, a whole one with no title (card 1199), the chips wrapping as wholes, none past its column and none
  over another (`unbroken-1-table-*.png`, `unbroken-2-tags-*.png`).
- `squeezed.mjs` (card 1071): a channel squeezed to a phone's width. A table of four columns of sentences and long
  words and one of two, said from a terminal; at 1280 nothing of the composer's bar under "…" and no word of a table
  broken, and a thread's bar on one line inside its panel; at 390 and 320 by touch no word of either table broken over
  lines, the wide one scrolling across in its own box (the page not) with its first column where it was scrolled to its
  end; nothing of the bar past the window, Attach, Bold, Link, Bulleted list, Send and More tools on its one line, the box
  as wide as the composer; More tools opening a menu wholly on the screen, every line reachable in it, of what is off
  the bar in its order, each tool pressed there doing to chosen words what `format.ts` says, Emoji there opening its picker on
  the screen and the emoji chosen put in after the word; moving the box into the panel and back; Tab from the box reaching More tools, Enter opening it at its first line, Escape giving the keyboard
  back, the arrow and Enter using the second (`squeezed-*.png`).
- `toolsfolded.mjs`: a page's editing tools on one row whatever its width (`views/toolsfolded.tsx`, `toolsfold.ts`):
  every tool on the row at 1680; at 1280 with the drawer open (the page about 585px) and at 390px one row by the
  buttons' boxes, inside the head, nothing over anything else nor sideways, the row's first tools in order with Comment
  at its end, every other tool in the "…" menu so each is reached; the menu taken by the keys as the side panel's are
  (Enter, End, Escape back to "…", Enter on Block of code making the paragraph one); at each width the line under the
  tools theirs alone, by boxes: 4 to 10px past the first and last tool showing (Comment or "…"), at the head's foot, the
  head drawing none of its own, hidden till writing starts with the head as tall and where it was
  (`toolsfolded-*-<scheme>.png`, the head alone in `toolsfolded-line-*-<scheme>.png`).
- `commentnames.mjs`: who can be named offered as `@` is typed in every box a comment is written in: a new comment on an article's words (scout, an external agent joined from a terminal, marked first and chosen by Tab, written in as a name), the card's box for an answer, the drawer's Comments, a card's comments on the board, and a new comment's box in the drawer at 390px; the comment said with a link to another page drawn as a link and the name as a mention; its card, once its words are marked, still the box it was written in with the keyboard (drawn anew as they were marked, an answer begun in it lost both, and Escape then put the card away); scout told in its inbox, read through the API as it; the card beside a short article not cut off at its foot. Run it with `SCHEME=light` too.
- `visualise.mjs`: Simulate on the bar over words of an article (its tip saying it costs one agent turn), the stand-in tutor (`cli-standin`) answering with a small fixed motion graphic: the drawer open at Visual, the visual made and drawn in a frame of its own, Play moving the scrub bar as it says where it is, Pause; the strip saying what it is of and who made it; the same words again opening it and asking nothing more; Put in page saving the line under its passage; Ask for changes making it again with what was asked; a heading's menu asking for a simulation of its section, then See it in action opening it; Remove taking it away. Needs `STANDIN` (`cargo test -p cli --no-run` builds it). Run it with `SCHEME=light` too.
- `visualunder.mjs`: Simulate on a page of a project with the environments dev and prod (card 1162): the drawer opens at Visual asking which environment it is made under, nothing asked of the daemon yet and Create closed until one is chosen; prod chosen, the visual made and playing, its blueprint run under prod, and Made under saying prod. `WIDTH=390` plays it at a phone's width; `BEFORE=1` only pictures what a program from before showed. Needs `STANDIN`.
- `factoryvisual.mjs` (card 870, A2): a visual of a page of no project, made by a tutor of no project from the template Visual maker, beside one of a page of Learn made by Learn's tutor, the stand-in answering both with the same page following the protocol (`simpage.mjs`): Simulate on each opening the drawer at Visual and playing it at once; Pause and the scrub bar moved half way said back the same by both frames (`ViewFrame` from the page's attachment, `LiveFrame` from the project's file), each the same box; the factory's made by the factory's tutor and kept as an attachment; Made again by offering the factory's agents and none of Learn's; no Put in page; its attachment taken away by hand (`record detach`) said in the drawer, with Make again, and Remove taking it away. At 1280 and 390 wide. Needs `STANDIN`.
- `visualkeys.mjs`: a page's visuals and simulations by keys alone, the pointer never used (`keysrig.mjs`), with Vim on: two visuals the stand-in tutor made (a page following the protocol, `simpage.mjs`), each put in the page (and so each with a play mark beside its words), and a sandbox of the project's that follows it too; `] v` to the first passage's mark, Enter opening its visual in the drawer and Escape back to the mark; `] v` to the first put in the page, Space playing it and `.` stepping it, said in its bar; `] v` by the second mark to the second, Enter opening it in the drawer with the keyboard on its stage, Space, 2, l and h, n and r there, f full screen and back, Escape back to where it came from; `] v` to the sandbox, played by Space, n, p, 3, 1 and r without its frame having the keyboard; `] v` past the last staying, `[ v` back; Enter giving the sandbox's frame the keyboard, which answers Space itself; the palette's command for the one before; each stop wearing the ring; dark, light and 390 px. Needs `STANDIN`.
- `visualmaking.mjs`: a visual watched as it is made, the tutor a stand-in that answers in steps through a package of the check's own (its plan, the page begun, the whole answer with its cost), held between each by the check: the drawer's Visual at planning with the plan (no `Plan:`) and a skeleton of it, how long it has taken and the cost to come; at drawing with planning done and a sketch of the page as far as it is written; made, playing at once with its cost in the strip; asked again for other words and stopped while it plans, the stand-in let go of as its turn ends and the page saying Stopped by Ada; dark, light and 390 px. Needs `STANDIN`.
- `visualpicks.mjs`: a page's writer naming the passages a moving picture would help most as it writes: two projects, Learn (its pages given visuals as they are written, as a project's are unless it says not) and Quiet (`mw page visuals quiet off`), each with a writer that is a stand-in script writing the page it is asked to in a channel with the factory's command as itself and, asked to name passages, naming two; Learn's tutor the stand-in page. Quiet's page written first, then Learn's: both of Learn's passages made visuals (each of its words, its heading and what it shows), none of Quiet's; a play mark beside each passage in its paragraph; the second pressed, the drawer at its visual saying what it shows; the drawer's Visual setting how many at most and turning it off and on as `mw page visuals` reads it, named Visuals picked as a page is written with the line that asking at will is never limited; dark, light and 390 px. Then the project setting (card 688): found by the palette on Learn's page and set to one, as `mw page visuals`, `mw settings show learn pages` and the exported TOML say; its table opened from it; found by Search everything; the writer's next page given one visual of the two it names; turned off, the page after given none, and Simulate on the bar over its words still making one. Needs `STANDIN`.
- `changedcomment.mjs`: a comment changed where it is drawn (card 795): a page's comment naming the tutor, the stand-in's answer and one of Nell's, a member; in the margin Ada edits her own by its menu and the keyboard (Escape leaves the card), marked edited with when as its tip, the tutor asked nothing more; she redacts the tutor's answer with why, what may still show it said, confirming it's her, then deletes it, its place saying who and why and the words nowhere; Nell in the drawer's Comments reads the same, not counted, offered Edit on her own alone, which Ada's page shows; a card's Comments the same; a phone's width.
- `wordcomments.mjs`: comments on chosen words of a topic's article, as Google Docs has them: Comment on the bar over words chosen opening a card for them in the page's right margin, held by its box to standing beside its words, clear of the article's info box and inside the window at 1440px, what is said there marking the words; Ctrl, Alt and M doing the same on other words, each card beside its own; two on one line the later under the earlier; the cards following their words as the page scrolls and as lines are put in above; with the drawer open, a card in the drawer's Comments instead, and at 390px too; each in the drawer's Comments quoting its words, which pressed bring the page to them, chosen; a mark pressed opening its card, an answer there drawn under it in Comments; Resolve putting the card away and the mark with it, the comment staying in Comments said to be resolved, Reopen marking the words again; words taken out by another door leaving their comment saying they are no longer there; nothing of any of it in the article's text. Run it with `SCHEME=light` too.
- `selectbar.mjs`: the bar over words chosen in a topic's article written in place: above the words and over none of them, inside the window; every tool on it, Comment among them (an article takes comments on its words); Bold pressed and then shown pressed, Blue and Amber from the palette (Default first) drawn by colours of their own, copied and pasted keeping the colour, Turn into Heading 2; Escape putting the bar away with the cursor still in the article; saved by itself as `**`, `<span data-color>`, `<mark data-bg>` and `##`, drawn in the editor after a reload and read so by somebody who may only read, who has no bar; at 390px the bar and its colours inside the window. Run it with `SCHEME=light` too.
- `liveedit.mjs`: a topic's page written in place: the editor as it is opened, no Edit, Done, Cancel, Editing or outline; the head sticky with the tools while the article has the keyboard; typed, the head says Saving… then Saved and the daemon keeps it with nothing pressed; one revision for a sitting and another after the page is left (hidden); Ctrl+S saving at once, the browser's save kept from happening; a change from a terminal while nothing is typed coming into the editor, the editor the same element; one made while a save was held put together with it; both changing the same line writing nothing of either till she chooses Yours or Theirs, and saving what she chose; Bold from the bar changing only those words, the article the same element after and once saved; words chosen across two paragraphs having the bar, Italic leaning both; nothing over anything at 390px. Run it with `SCHEME=light` too.
- `focusplace.mjs`: a page of sixty paragraphs written in place, the reader far down it, its editor
  given the keyboard by Tab from the title, by F6 round the panes and back, and by `focus()` called
  on it: each time the page does not move, the caret is at the start of a paragraph in sight, and
  what is typed is written there with the page still where it was; a press still puts the caret
  where it is pressed.
- `contents.mjs`: a long topic's Contents beside the article (nested, numbered, sticky, the section read marked) and as a folded box on a phone; an entry by click and keyboard, `#s/<slug>` opened and reloaded, a heading's link mark copying its address; an entry taking the article written to its heading, typed there and saved by itself; Hide by keyboard kept after a reload; fewer than three headings as before; a reader with no Edit. Run it with `SCHEME=light` and a `LOOK` too.

### Agents, people and settings

- `providers.mjs`: choosing what an agent runs on, and its model.
- `modes.mjs` (card 918): an agent's approval mode as its program's own, in the dialog that adds one: two stand-in
  packages with modes of their own; on Loom, "Approval mode, set by Loom" with a ? whose words say Loom enforces it, not
  the factory, apart from what it holds (the daemon) and its wall (the system), inside the dialog, and Loom's three modes
  offered with its default chosen; changing the program offers the other's modes and keeps the nearest that does no more
  (`look` to `peek` and back, `tidy` to `peek`) (`modes-*.png`).
- `modelpick.mjs`: an agent's model from a stand-in's list whose usual one names a model: the dialog's first line, as it opened, saved as that model's id; its setup showing it chosen again, and again after being put on another program and back, with nothing to save; one given no model showing Default; a list of nine showing five, See more and Another model, See more showing the rest in place with the line chosen staying chosen, and one chosen further down kept in sight beside the five.
- `agentrequests.mjs`: the Members page's Agent requests (card 1245): its tabs People, Agents, Agent requests and
  Bots, the tab at `/#/members/requests`, an agent named in a channel a row answered and a stopped one a row not asked
  with why, no New, how long they are kept changed in place, nothing over anything else at 1280 and 390.
- `agents.mjs`: the Members page's Agents tab: bands, permissions, history in the drawer, removal; runs
  `agentmenu.mjs`.
- `teamrow.mjs`: a project's team (card 1050): listed as Team in the side panel and opened as a table; its rows at the
  head of the project's band on the Members page's Agents tab, a count changed in place (and a second worker comes up)
  and a row opened to its form; removing an agent a row keeps up says the daemon's sentence as it was with Open the
  worker row beside it, which opens that row's form; `mw agent remove` names the row's address; at 1280 and 390.
- `submenuway.mjs` (card 1085): a menu's submenu stays while the pointer goes to it slowly, and goes when the pointer
  stops elsewhere.
- `stopqueue.mjs`: Stop on an agent's line asks what becomes of what waits for it (fail, keep, hand on), its slot's way first; one nothing waits for stops at once; kept, it is taken when the agent is back; its setup's two settings, What waits for it (card 721). Uses `agentmenu.mjs`.
- `agentedit.mjs`: an agent's whole setup from Edit… in the drawer; uses `agentmenu.mjs`.
- `agentcommands.mjs`: the commands an agent may run unasked on edit in its setup (card 483): held, saved and filled in again on a program its package holds to a list, said to have no effect off edit, and refused on one that cannot be held; uses `agentmenu.mjs`.
- `agentfacts.mjs`: an agent's details in the Tools panel beside a channel changed where they are shown (card 833): to the owner Runs on, May do, Sees, Works on and The web each pressed to change it; its model put back as it was when its program is changed and changed back; its model changed in place, asked once with what it does (from its next turn, its conversations carried over, a card's own model kept), held by the daemon, said by its name, and its next turn run on it; full leave asked and not answered changing nothing; the web and another project, each asked with what it does; to somebody who may not change agents, the same lines as words only; Made from naming the template the agent was made from (card 870). Run it with `SCHEME=light` too (`agentfacts-*.png`).
- `worksin.mjs`: where an agent of no project works, in its facts in the Tools panel beside a channel (card 870, A3): its Works on line saying no project and that it works where it is asked; pressed, Works in offered beside the project, and changed to its own folder asked once with what that does and nothing of a move, held by the daemon with nothing else of it changed, and said on its line; the line and the question at 390 wide with nothing over anything. Run it with `SCHEME=light` too (`worksin-*.png`).
- `external.mjs`: an agent the factory does not start: invited, joined, given cards; said
  `joined · connected` while `inbox --follow` runs as it and `away, last connected …` (its card saying
  what that means) once that program is killed, with the page not read again (card 1153); runs
  `addmember.mjs`, whose agent made beside a channel begins on Start from None, holding nothing,
  is filled by Project worker and emptied by None again (card 870).
- `given.mjs`: a person given a scope beyond their role, from System.
- `elevated.mjs`: elevated access (card 700): Confirm it's you asked by something held only while
  elevated, a wrong password said, the right one done; the quiet line over the side panel's foot in
  neutral colours with End; the code a terminal answers; the Audit log a plain table; the line gone as
  the page's clock runs out. Checks that do a dangerous act answer the dialog by `confirming.mjs`.
- `granted.mjs`: System's Grants (decision 0029): none said; a grant given from the panel to an agent of a channel, addressed to another member, listed with when it ends; one asked to end at a field its card has not got refused in the daemon's sentence, and one that ends once the card is done, with three uses, said so on its page; one with no end said so; a message the agent posts under it drawn as Ada's, through the agent, apart from its own, and counted on the grant's line; the grant's page listing that use and opening its message; one withdrawn said so with no Withdraw left; nothing crowded, at 1280 and 390 (`granted-*.png`).
- `peoplegroups.mjs`: System's Groups: made, members, scopes, renamed, removed.
- `groupsdoor.mjs` (card 1065): a group chosen in the Agents tab's Add agent dialog (confirming it's you) and in Members' People invite; the agent's line, its Permissions panel and its details, and the invited person's line and details, saying their groups and which group gives each scope, with what leaving takes; at 1280 and 390 (`groupsdoor-*.png`).
- `membersaccess.mjs`: who opens what (decision 0012) on the Members page's People tab: an invitation let in to one workspace and one project, said before it is made, and the person it lets in opening that project alone; each line's count of what they open, an admin's saying they open everything; Access naming her on a second project, making her a member of a workspace and a project closed to it with its Everyone in the workspace, each followed by what she opens; the admins' note in the ordinary colour in the dark and the light; nothing of it to the person let in; nothing crowded or sideways, at a desk's width and a phone's.
- `keyrevoked.mjs`: keys revoked and rolled from System, and what they applied.
- `secrets.mjs`: the factory's secrets page: set, named, replaced, removed.
- `logs.mjs`: how long step detail is kept and where it is written, in System.
- `clocked.mjs`: a person's time zone and 12/24-hour clock, kept with the account.
- `appearance.mjs`: Aa's six as For you in the Design panel at a topic's and a document's head (card 1221), the
  button by the keyboard, Alt, Shift and B putting it away: Wide widens the
  column by its box (a document's to the whole room, nothing of its properties beside it, card 840), Larger and Dark applied at once and kept with the account and in another
  browser; untouched, the topic is drawn pixel for pixel as without the reading column; Settings;
  no overlap or sideways scroll at three widths and a phone's.
- `pagewidth.mjs`: Page in the Design panel's For you (Aa's, card 1221): Left as it was; Centred puts the column's middle at the page's with
  the Contents at its left and the top row the page's width, every frame while the drawer opens and is
  put away with the column where it was, a comment's card given its room; Full width across the page;
  kept with the account; a library's document left, centred and full; a phone's width the same in all three.
- `themed.mjs`: themes kept with the account, light versions, looks, files; runs `picked.mjs`.
- `trashed.mjs`: the Trash: things deleted, restored and deleted for good.
- `tryroute.mjs`: the API page under Factory, every route by area, narrowed by its box; Try in the
  drawer sends `GET /api/meta` (200 OK, its time and size, the body folded), the event stream ended at its first frame, a key's token pasted
  and never shown, a board write as a key holding only `board:read` refused by scope, copied as
  curl with `$TOKEN` and as `mw api`, what was sent kept newest first and opened again; Try at the
  end of each route's row of the guide read as a page in a library; nothing asked of another origin.
- `savedrequests.mjs`: Try on `GET /api/records/{id}` with `{{card}}` refused under no
  environment, saved in a project into the folder Cards under `dev` and listed in the API page's
  Saved section, sent by the daemon with `{{card}}` filled from `dev` and its answer kept, sent
  again after the card moved, the two kept answers compared: what changed in the body line by line as a
  code review draws a change (the status line taken out, the body not also beside it, card 1281), then
  Side by side each with its body (the status among what differs), opened again from Saved as it was saved; `mw api answers` lists both.
- `checkedrequests.mjs`: Try on `GET /api/meta` with three checks written in its Checks box, saved in
  Shop's folder Smoke; sent, its kept line says 3 of 3 checks passed and each is listed as passed;
  changed to ask for a 404 and sent again, the newest says 1 of 2 and the failed one what was found
  (it was 200), every line inside the drawer; the older answer opened shows its own; opened again from
  Saved, the Checks box as saved.
- `updated.mjs`: an installed package that differs from the shipped one, and Update.
- `extensionsline.mjs`: the side panel's Factory › Extensions (card 1080): the extensions the workspace uses, each
  opening its page, and how many more are installed; Extensions drawn as a plug there and on the rail, each extension
  under it as a package (card 1311); a board's Pipelines opened in its place under a path back to it (card 1081).
- `extensionmade.mjs`: Create extension (card 1123), from the menu of Factory › Extensions and from the Extensions panel's +: a dialog of two ways, From a file and With an agent; With an agent, a name and a running agent (on the built-in assistant) open a channel named `extension-<name>`, where the conductor says how an extension is made with a link to the guide, and then tells the agent what the channel is for; the link pressed reads the guide in place on the About page, at its *Making one, step by step*. At 1280 and 390.
- `modelshead.mjs`: an extension's Models head (card 1160), with a package of the check's own whose program is there
  and whose models are written in it: the title and its smaller muted note on one baseline (each first line's within
  2 px; at 390 the note wraps beside it), Ask again's middle within 1 px of the head's. Pictures at 1280 and 390.
- `settingup.mjs`: the add-project dialog as a table of what it starts with, and saved setups;
  a project whose fleet reports in a workspace's channel, made with none of its own, its
  fleet's line there saying its project.

### Environments and git

- `projectenvs.mjs`: a project's environments page and drawer, variables, secrets (a name typed as a program reads it, `HOOK`, offered as `Use hook` with where its variable is chosen said under it, and a secret's line saying the agent whose own row hands it as another variable, card 941), rules; a member added by nobody may run one under its rules, with no Add an environment, and reads the standard rights in the page's settings.
- `flags.mjs`: a project's feature flags per environment, including one waiting for approval.
- `deployed.mjs`: an environment run from a branch in its drawer (its builder chosen in the picker, Run said in words), and its runs; each step's result (what it gave, why it failed) read whole on its card, wrapping, with its heads in one column, by the boxes at 1280 and 390 (card 1228). `BEFORE=1` only pictures what a program from before showed.
- `envbuilder.mjs`: an environment's Source and builder: a builder that is not there said missing with New offered, New's shapes moved through by the keyboard, a command made with the stand-in and run from a branch, a static site made and served by `site serve`, at three widths. Takes `STANDIN`.
- `envmembers.mjs`: two people at once: no Members button, the page's settings from its head's gear (Details: who may do what, and the page's Members) and an environment's Members in its drawer's Details, the lock, an environment gone from the other's page, and the page refused to her with its line gone from her side panel.
- `gitpage.mjs`: a project's Git page and its tabs, including a package's parts.
- `privatenote.mjs`: a private note on a member (card 1279): Ada, at 1280 and at 390, presses Nell's
  picture beside what Nell said and Nell's details have Private note with "Only you see this." under
  it; what she writes is saved as she types ("Saved.") and is there after the page is read again (at
  390, what she wrote at 1280 first). Nell, on her own page, has the field empty on her own details and
  on Ada's, and nothing Ada wrote anywhere on her page. Cleared, it stays cleared. Nothing of it leaves
  the Tools panel or scrolls sideways.
- `commitlinks.mjs`: a commit named by its first letters in a card's comment becoming a link (a
  word of hex that is no commit staying words, both asked in one request), pressed opening the
  Git page at the commit's tab and address: its message as Markdown, author, branches, Open on
  the host, Copy id, the file it added with its line; its parent pressed opening the parent's;
  opened by its address on a phone. Nothing scrolls sideways.
