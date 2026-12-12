# Checking the web client

This file says how the client in `ui/` is checked, and lists every check script in
`ui/scripts/` in one line. Read it before changing anything a user sees, to know which checks
to run. Each script's own header says the rest: what it does step by step, what it reads from
the environment and what it guards against.

The rules the checks lean on, such as waiting for the drawer or making an order rather than
waiting longer, are in `client.md`.

## The two kinds of check

- `cd ui && npm run check` runs the type check, the unit tests and a build with `--held`. The
  unit tests are `*.test.ts` beside the code, holding plain functions to their cases.
- `--held` fails the build where a bundled package is missing from `THIRD-PARTY-NOTICES.md`.
- The build machine has no screen, so the client is also driven in a headless browser and the
  pictures it saves are read.
- Each check script starts a fresh daemon of its own, drives one or more pages, takes pictures
  and stops the daemon however it ends.
- `cd ui && npm run walkthrough` runs the first-run story (`scripts/walkthrough.mjs`), about
  forty pictures in `target/shots`.
- Every other check is run the same way, from `ui/`, against the debug build:

  ```sh
  DAEMON=../target/debug/factory node scripts/<name>.mjs ../target/shots
  ```

- A check is of the client built from the files beside it. Build the client (`cd ui && npm run
  build`) and the daemon first, or the check fails at once saying so (`ui/scripts/built.ts`).
- `cargo xtask walks` builds what the checks need and walks every one, in groups side by side.
  The resting-rate ones, `firstload` and `reload`, walk alone after.
- `--changed-since REV` walks the checks changed since a commit, those importing a changed
  helper, and the walkthrough. `--only a,b` and `--except a,b` name them.
- What each check printed is kept in `target/xtask/walks/<name>.out`, and the last line names
  each that failed. `testing.md` (*The client's checks, walked*) says the rest.

## Environment

- `BROWSER`, `BROWSER_LIBS`, `BROWSER_FLAGS`, `SCHEME` and `LOOK` are described at the top of
  `ui/scripts/walkthrough.mjs`, and every check reads them the same way.
- `BROWSER` is a Chromium binary; by default the newest headless shell Playwright downloaded.
- `BROWSER_LIBS` lists folders of shared libraries the browser needs where they are not
  installed system-wide. `BROWSER_FLAGS` adds browser flags such as `--disable-gpu`.
- `SCHEME=light` takes the pictures in the light theme.
- `LOOK="size=largest density=compact"` has a check wear a look (see "Looks" in `client.md`).
  Its measures are put on every page the check's browser opens (`ui/scripts/looked.ts`).
- Every check is run both plainly and with that look before a change that moves where things
  stand is called done.
- Checks run as the desktop window unless they say otherwise (`ui/scripts/windowed.ts`).
  `inplace.mjs`, `sametab.mjs` and `glyphless.mjs` check the plain browser.
- Some checks read variables of their own, each said in its header:

| Script | Variables |
|---|---|
| `tools.mjs` | `TRACE=<file>` keeps the browser's trace of the edge drag. |
| `bigtable.mjs` | `ROWS=<n>`: how many rows it makes (ten thousand). |
| `boardspeed.mjs` | `CARDS`, `DONE`, `RATE`; `THROTTLE=1`, `MEASURE=1`, `PROFILE=<file>`. |
| `hovering.mjs` | `CARDS`, `RATE`, `HAPPEN`, `THROTTLE`; `UI`, `PROFILE`, `STYLE`, `INVALIDATIONS`, `MEASURE`. |
| `composerkeys.mjs` | `THROTTLE` (six), `MESSAGES` (300); `UI`, `STYLE`, `TRACE` and `MEASURE` as on `hovering.mjs`. |
| `boardrows.mjs` | `CARDS` (three thousand); `MEASURE=1`, `UI=<folder>`, `TRACE=<file>`. |
| `machine.mjs` | `QUIET=1` or `0` decides whether the machine counts as quiet. |

- The desktop window itself cannot be photographed here. Its top bar is drawn by the client, so
  `window.mjs` shows it.
- Whether the window moves and resizes when asked needs a person at a screen.

## Shared helpers (not checks)

A script another script imports is no check of its own: `cargo xtask walks` walks only those
nothing imports. Each helper says what it offers at its top.

| Helper | What it offers |
|---|---|
| `where.ts` | `saysWhere`: reads the address the daemon prints. |
| `started.ts`, `built.ts` | Each daemon gets settings of its own; a check fails at once where the client or daemon is not built. |
| `windowed.ts`, `looked.ts` | The page as the desktop window; a look worn by every page. |
| `ends.mjs` | `endsWithThis`: the daemon is stopped however the check exits; leftover processes fail it. |
| `drawer.mjs` | `drawerAtRest`, `toolsAtRest`, `sideAtRest`, `watchLeaving`, `pageRowKept` (card 1241). |
| `entering.mjs` | `beforeEntering`. |
| `gear.mjs` | `gearLine`, `tablesRead`, and the Details of a table, library or board: `openDetails`, `openPart` and the rest. |
| `topicdrawer.mjs` | `openPane`, `inPane`, `paneTab`, `closePane`: a topic's drawer by its gear and its tabs. |
| `folded.mjs`, `adding.mjs` | `unfoldAll`, `unfoldChannels`, `unfold`; `openAdding`. |
| `lit.mjs` | `litAs`: the browser asked for dark or light, and the page followed. |
| `opening.mjs` | `whileChanging`: a wait bounded by the page changing nothing for half a minute. |
| `networked.mjs` | `droppedByNetwork`, `pageErrors`, `sendsAgain`: a request dropped by a network change is no fault. |
| `drafted.mjs` | `draftDo`: Reset or Save for everyone of a view's draft (card 1113). |
| `behaved.mjs` | `blueprint`, `loaded`: a check's own blueprint, loaded with `mw blueprint load`. |
| `machine.mjs` | `mark`, `between`, `renderers`: how busy the machine was over a stretch (card 986). |
| `agentstandin.mjs`, `formrig.mjs` | The stand-in package `agents.mjs` runs; the factory the form checks share (card 926). |
| `settingsat.mjs`, `unpaged.mjs` | `settingsAt`: System at one section; `unpaged`: Rows per page turned off. |
| `notified.mjs` | `inboxOf` and the rest: the inbox as a check reaches it (card 1307). |
| `keysrig.mjs`, `seeded.mjs` | Keys pressed with each step held; the factory and browser `firstload.mjs` and `reload.mjs` share. |
| `confirming.mjs`, `grips.mjs` | A dangerous act's dialog answered; a row's grips read. |
| `modelsmade.mjs`, `simpage.mjs` | The models `models.mjs` and `resaved.mjs` make; a page following the visuals protocol. |
| `crowded.mjs` | Nothing on a page overlaps or leaves the window. |
| `filled.mjs`, `apart.mjs` | A page of tables fills its tab evenly; the Members page's Agents tab and Settings apart. |
| `heads.mjs`, `joined.mjs` | Table heads keep their words whole; each side panel is one tree. |
| `offered.mjs`, `fleettook.mjs` | What floats beside a composer; a wait for a fleet to take a table change. |
| `touched.mjs` | What is pressed is large enough for a finger, and what floats lies wholly on the screen. |

- Some checks run others inside themselves, each named in its runner's header:
  `addmember.mjs` (by `external.mjs`), `agentmenu.mjs` (by `agents.mjs` and ten more) and
  `picked.mjs` (by `themed.mjs` and the walkthrough).
- `participants.mjs`, `failedrun.mjs`, `updates.mjs` and `topic.mjs` are run by `channel.mjs`;
  `attaching.mjs` and `sidefolds.mjs` by it and a few others.
- `boarddetails.mjs` and `headaddress.mjs` are run by `head.mjs`, `movedto.mjs` and
  `spacepart.mjs` by `spaces.mjs`, and `threadstep.mjs` by `carried.mjs`.
- `toolsslid.mjs` and `toolscard.mjs` are run by `tools.mjs`.
- `publishing.ts`, `generations.ts`, `notices.ts`, `iconset.ts` and `topicscript.ts` are parts of
  the build, not checks.

## The checks

Each row is a script and what it holds. Its header says how, and which scripts it runs inside
itself.

### First run, daemon and window

| Script | What it holds |
|---|---|
| `walkthrough.mjs` | The first-run story, about forty pictures; the conductor's greeting opened from the Setup Guide's first step, with its two offers. |
| `greeting.mjs` | A new factory's conductor greets it in its own channel (`#conductor`). |
| `shaped.mjs` | The factory's own workspace (`shaped`); a new factory's workspace named after the product offered at the side panel's foot beside the owner's. |
| `partsoffered.mjs` | The workspace offered to a factory from before that has a project of the internal project's kind made by hand. |
| `ownstyle.mjs` | The factory's own stylesheet (`styles/custom.css`, `ownstylekept.ts`), with a curved heads-up-display side panel a person made (`scripts/ownstyle-hud.css`) and thirty projects so the panel scrolls. |
| `firstrun.mjs` | A fresh daemon with no registration, `mw open` and its link, a password set on the Profile. |
| `canary.mjs` | What is running during a rollout under Activity, and the measurements after. |
| `devices.mjs` | Two devices: a step the hub sent listed under Activity, and the device in System. |
| `drained.mjs` | A daemon asked to stop once work in hand is done, shown on desk and phone pages. |
| `reconnected.mjs` | A run that ended while the page's event stream was cut, read again once the stream reports it fell behind. |
| `update.mjs` | The client replaced under an open page across builds. |
| `window.mjs` | The top bar the client draws in the desktop app. |
| `profiles.mjs` | Which factory (profile) a page is in, in the tab title, sign-in, phone bar and System. |
| `profilereset.mjs` | Another profile on the device started over from System (card 634). |
| `across.mjs` | A factory started from a copy says so across the top of every page. |
| `phone.mjs` | Every screen by touch at 390 wide, the most used again at 412. |
| `phonedesign.mjs` | The Design page by touch at 390 by 844 and 820 by 1180 (card 823). |
| `phonepipes.mjs` | The Pipelines page by touch at the same two sizes (card 823). |
| `phonetables.mjs` | The rest that came since the last phone pass, at the same two sizes (card 823). |
| `readme.mjs` | Makes the README's pictures in `docs/readme/` from its examples. |

### Tabs, panes and the side panel

| Script | What it holds |
|---|---|
| `panes.mjs` | Tabs split into groups, resized, joined and remembered, a document saving itself throughout and closed with nothing asked. |
| `inplace.mjs` | The client in a plain browser; one thing in place, history entries, Back/Forward, new browser tabs. |
| `headalign.mjs` | The drawer's head on the line of the page's top row beside it (card 1257). |
| `webchrome.mjs` | In a browser at 1280 and at a phone's 390, no row of tabs, no bar over the page and no bell (card 1255). |
| `tabbed.mjs` | Each workspace's own set of open tabs, switched, restored, and forgotten on sign-out. |
| `returned.mjs` | Every kind of tab shown again exactly as left. |
| `clicktype.mjs` | Pressed at the end of a paragraph of a long article and Enter and words at once, as it opens. |
| `keptbytes.mjs` | A page open in the editor, nothing typed, changed from a terminal. |
| `toolsline.mjs` | The tools of what is written in a topic a row of their own under the top row (card 848). |
| `pagecrumb.mjs` | A page's title the end of its path, always (card 848). |
| `passagecomment.mjs` | Three paragraphs and a list chosen; Comment on the bar and no Ask. |
| `turnsunder.mjs` | Stand-ins asked on words; one held by the check said answering with a turning mark and its time, in the margin and the drawer. |
| `turnstop.mjs` | Stop on an agent's turn in hand (card 715). |
| `threadfold.mjs` | A thread of four folded in its margin card and a long comment cut with Show more. |
| `tabheld.mjs` | A tab carried as a browser's is (card 772). |
| `tabscroll.mjs` | Two topics, a document, a board and a table each scrolled to its foot and shown again. |
| `tabslide.mjs` | The mark of a row of tabs slides. |
| `spaces.mjs` | Workspaces in the side panel foot, moving projects and channels, renaming and removing. |
| `foldered.mjs` | Projects listed under the folders they were moved into on the disk (`project move`). |
| `narrowed.mjs` | Activity, Measurements and Agents narrowed to the panel's workspace or one project. |
| `folding.mjs` | Folds of the Resources and Channels panels, Collapse all and Expand all. |
| `glyphless.mjs` | Every mark of a thing drawn, never by a letter a font may lack (card 1014). |
| `marked.mjs` | Every line of a project's tree in Resources with a toggle and a mark in columns of their own. |
| `inside.mjs` | Environments, Pipelines, Blueprints and Git unfolded into a project's two environments, the pipeline its triggers name, its running blueprints and its two branches. |
| `lately.mjs` | Pinned and Recents at the top of Resources, holding still under the pointer. |
| `newestpin.mjs` | A daily note's library (`examples/period-notes`) with its newest day pinned from its Details (Pin the newest) (card 1017). |
| `sought.mjs` | The search box of each side panel, narrowing without asking the daemon, and opening search everywhere. |
| `rowacts.mjs` | A side panel row's buttons by boxes, in Resources, Channels and Topics. |
| `searched.mjs` | The search of everything, opened by Ctrl+Shift+F as by Ctrl+K, in the middle across. |
| `searchquick.mjs` | The search of everything as it is typed, every request to `/api/search` held by the check (card 1301). |
| `sidesearch.mjs` | The Search panel; Search on the rail under the inbox and over Extensions, its tip saying the dialog's keys. |
| `filtered.mjs` | The search of everything held to filters typed among its words. |
| `foot.mjs` | The side panel foot, and what Help at the top right offered, in System › Version since card 1116. |
| `followed.mjs` | The side panel arrangement kept with the account, seen from another browser. |
| `following.mjs` | Following a wiki with its pages from its head, a page under it changed as one line of the follower's inbox. |
| `gearstill.mjs` | A page's gear and Design keep their line at the page's right edge as its Details drawer opens and closes (cards 1166, 1241). |
| `panelkey.mjs` | Search this panel (card 1165); the Channels box says `Alt /`. |
| `groupcounts.mjs` | A folded branch's count in the Channels panel (card 1164). |
| `grouprow.mjs` | A channel group's name begins where the `#` of the channels in no group above it begins, and its fold box where theirs are (card 846). |
| `groupmenu.mjs` | The ⋯ at the right of each group's head in the Channels panel (card 1109). |
| `groups.mjs` | Channel groups; made, filled by menu and drag, pinned, folded, removed and restored. |
| `samename.mjs` | No two headings of the Channels panel the same. |
| `sideslid.mjs` | The side panel sliding away and back by every way of folding it, laid out once each way. |
| `sideedge.mjs` | The side panel's edge beside a channel with a thousand things said. |
| `corner.mjs` | The top right corner of the desktop window, framed as the window frames it where the client draws its buttons. |
| `sametab.mjs` | In a browser and in the desktop window, a table of builds the insights example's Build times pipeline fills from a script (`--from gate.sh`) (card 799). |
| `spacekeys.mjs` | Alt, Shift and W opening the menu of workspaces over the side panel's foot with the keyboard on the workspace showing (card 783). |
| `workspaceswitch.mjs` | Switching workspaces in a browser: each shows its own start and channels, and a held or refused read says so (card 1136). |
| `menukeys.mjs` | The menu of workspaces opened by its key with the keyboard on the workspace showing. |
| `blanklines.mjs` | Three Enters at the end of a page's paragraph and a paragraph typed under them (and one more after it) (card 927). |
| `todo.mjs` | A to-do list in a page; made by `[] `, `- [ ] ` (card 924). |
| `drawerseam.mjs` | A library's document, long enough to scroll, in its own tab with its Details open at 1280 (card 1218). |
| `pagebuttons.mjs` | A page's buttons stay on the page while a drawer is open beside it (card 1241). |
| `tabrow.mjs` | The desktop window where the client draws its own buttons, twelve pages as tabs and a page's drawer open (card 1218). |
| `tabswitch.mjs` | The desktop window with thirty tabs, twenty-eight of them large pages (card 961). |
| `todobox.mjs` | Each to-do's box on the middle of its first line, by element boxes (within a pixel) (card 958). |
| `prreview.mjs` | A card in review on a branch, its fleet of nobody, read as a pull request at the top of its Details (card 921). |
| `carddocument.mjs` | A card in review whose branch makes a long note and changes a README (card 983). |
| `tablecards.mjs` | Plain tables as cards where their own room is narrow (`views/cardable.tsx`) (card 942). |
| `viewonce.mjs` | A board with more cards in its backlog than a column's first window, its Board shown and then its Table pressed (card 944). |
| `boardinsights.mjs` | A board's six cards counted in the Chart of its Tools panel (card 946). |
| `startscreen.mjs` | Start closes as any tab does and stays closed (card 776). |
| `centred.mjs` | Search everything, the palette, the keyboard shortcuts (card 828). |
| `tabplus.mjs` | The row's + beside Start alone (shown), beside Shop's page (shown) and with Shop last and not shown (card 831). |
| `toolsruled.mjs` | The Tools panel beside a channel, at its Board, in each theme that ships, dark and light (card 837). |
| `pickfill.mjs` | Add or invite channel member picked then filled (card 829). |
| `newtab.mjs` | A new tab (card 746), framed as `corner.mjs` frames the window. |
| `sideslow.mjs` | The side panel's edge with the browser slowed eight times (`THROTTLE=<n>`), beside a board of three hundred cards and a long list. |
| `sidescroll.mjs` | The side panel's tree of two hundred and sixty topics scrolled quickly by the wheel and as the scrollbar is dragged. |
| `channelscroll.mjs` | A channel of three hundred messages of one line and of several, the newest two hundred drawn. |
| `outlined.mjs` | A project's things in folders of its outline, as made from a terminal. |
| `arranged-tree.mjs` | The outline arranged from side panel menus. |
| `outlinedrag.mjs` | Outline lines carried to another place by pointer and by Alt plus arrows. |
| `outlinelinks.mjs` | A channel and a page linked under a project from its New… and from a channel's and a page's own menu (Show in a project…). |
| `tablemade.mjs` | A table made from the side panel's New… menu, in a project or a folder. |
| `newpage.mjs` | A folder's New… in a project's tree offering Page… first (card 1110). |
| `types.mjs` | Save as type… from a table's Details, its page opened at `/resource/type:<name>` (card 865). |
| `tableremoved.mjs` | A table and a library removed into the Trash from the side panel, a table's settings and the Pages panel, behind a question. |
| `study.mjs` | A table of cards made as a person makes one. |
| `members.mjs` | The Members line under Factory; people and agents, each line's menu, direct messages, and the factory's bot last. |
| `aboutwide.mjs` | The About page's Docs at 1920, 1280, 900 and 390, by the boxes (card 1297). |
| `about.mjs` | The About page from the rail's mark, at the rail's top over Channels and as big as it (card 1255). |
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
  channel and a person each found and opened; arrows and Enter; narrowing by kind; a channel drawn anew under the open
  search leaving the keyboard in its box; phone width.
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

| Script | What it holds |
|---|---|
| `head.mjs` | The right of a page's head on every kind of page, the gear, no gear on a table, a library and a board. |
| `trusted.mjs` | Trusting a project made from an existing folder, from its page's gear. |
| `trustmark.mjs` | The not-trusted mark in the side panel, a button that asks for whoever manages the factory and a plain mark saying who may for anybody else. |
| `detailswitch.mjs` | What a project is given from its board's Details (A/B testing, first there). |
| `earlier.mjs` | A card's body changed twice, its title with the second. |
| `cardtimes.mjs` | How long each card took with nothing turned on, on a board with no fleet. |
| `kinds.mjs` | A card given a kind in its form and drawn with it, opened while every reading of the kinds is held. |
| `cardreleases.mjs` | A board's releases; with none, no card's face says one, a card's form has no Release. |
| `queryline.mjs` | A line in the syntax of issue trackers' search typed in a board's search (card mythwright-36). |
| `cardclosed.mjs` | Why a closed card was closed (card mythwright-36). |
| `cardtypes.mjs` | A board's card types under Card types, the first line of the Board settings of its Tools panel, as GitHub lists issue types. |

### Blueprints and runs

| Script | What it holds |
|---|---|
| `behaving.mjs` | A process of a behaviour, shown by what it says of itself and tabs of tables (card 904). |
| `blueprints.mjs` | A project's Blueprints page, opened from its line in the side panel. |
| `noted.mjs` | A process's Note column in Activity's Processes, its cell red for a failure and amber for a warning by the view's own colours. |
| `activitypage.mjs` | Activity's page as it is laid out, with sixty processes of Shop (card 1101). |
| `processes.mjs` | Activity's Processes as one table, its tabs Processes, Recent runs, Log and History (card 858). |
| `conductor.mjs` | A conductor's page from the Bots tab's Conductors (the factory's before Shop's) and from its row in Processes (card 859). |
| `compared.mjs` | Comparing ways of starting something, begun from a terminal, the columns of measurements, ending a comparison, a gradual rollout's shares. |
| `find.mjs` | Ctrl+F in the code editor over a file read and one being changed. |
| `scrolled.mjs` | A long file scrolled fast is numbered and coloured on every frame. |
| `pipelines.mjs` | A run's own page as a pipeline run, its steps one table, and a project's Pipelines page with Run. |
| `fillruns.mjs` | A pipeline's Runs in its drawer one table of what each round wrote, the filled table's own columns first and then When, Wrote (card 1099). |
| `measured.mjs` | Neither a project's Pipelines page's head nor its Insights page's holds a switch (card 948). |
| `pipelinetable.mjs` | The Pipelines page as one table and a view of it laid out as a graph (card 809). |
| `testruns.mjs` | A segment's command runs recorded into a table named by `record_to`. |
| `logtab.mjs` | A table's column said to name a file from its menu. |

### Tables, board and records

| Script | What it holds |
|---|---|
| `quickedits.mjs` | Quick edits to one row of a table, each order made by holding the grid's readings of the rows it is told of (`page.route`). |
| `records.mjs` | A card naming a record of another table, picked in the picker and opened from its cell. |
| `linkpick.mjs` | An order's Parts cell over three hundred parts (`ROWS=<n>`). |
| `pagerelation.mjs` | A relation of pages (card 751), declared by a blueprint. |
| `dependencies.mjs` | A board's dependencies (card 726); a card given what it waits on from its drawer, the other said to block it. |
| `waitson.mjs` | A card's Waits on and Fixes, each with what it does said under it. |
| `hiddenacross.mjs` | A card waiting on a card of another board that whoever reads it may not read (card 1119), at 1280 and 390 wide. |
| `waitsacross.mjs` | A card waiting on a card of another project's board (card 1079), at 1280 and 390 wide. |
| `icons.mjs` | Choosing a table column's icon, kept for everybody. |
| `headed.mjs` | A column head's one button and menu. |
| `widths.mjs` | Dragging a column's width edge; saved once, per view, at the usual text size. |
| `widthslow.mjs` | A column's edge with the browser slowed eight times (`THROTTLE=<n>`), framed as the desktop window with its last tabs kept drawn (card 1314). |
| `columned.mjs` | Columns added, renamed, retyped, copied and removed by people. |
| `colformlook.mjs` | The Add column popover in today's look, made a Button, by computed styles against the client's own put beside it for the measure (card 884). |
| `sittings.mjs` | A card's body saved four times by Ada, its title changed between the third and the fourth (card 853). |
| `analysed.mjs` | A board's Analytics from Analytics beside Follow in its head, a tab of its own. |
| `everyhistory.mjs` | Activity's History, the tab after Log; of the workspace the side panel is of until the page's own choice says every workspace. |
| `stamps.mjs` | Created and Last edited; an existing view offered nothing of them, turned on under Columns shown as columns, read and not written. |
| `buttons.mjs` | Process logs made by hand on a wide table, held at the right edge however the table is scrolled. |
| `byhand.mjs` | A table whose rows are not written by hand offers no editing, its row's properties each read as words, nothing to press. |
| `credited.mjs` | A row a pipeline filled says Created by and Last edited by its pipeline, never who set the pipeline up (card 824). |
| `scrollbar.mjs` | A wide table of 400 runs drawn as it is scrolled, its scrollbars drawn (`--hide-scrollbars` left off) (card 977). |
| `rowfound.mjs` | A table of 2,500 runs read a page at a time, opened at the address of the 2,000th (card 976). |
| `rowschosen.mjs` | A table of 450 notes, more than the window drawn (card 1091). |
| `rowshade.mjs` | A table of five interests, in dark and light, at 1280 and at a phone's 390 (card 1024). |
| `bigtable.mjs` | A table of many rows read a window at a time, sorted, held to one thing of a column from its menu's Filter, searched. |
| `headstrip.mjs` | What is above a table's heads as its rows scroll under them, at each density and a zoom of 1 and 1.25. |
| `boardrows.mjs` | The board's table with three thousand cards, drawn a window at a time. |
| `hovering.mjs` | The board's table of three hundred cards crossed by the pointer one row a frame. |
| `firstload.mjs` | The client's first load over a remote link (card 1296). |
| `reload.mjs` | The client reloaded with its files in the browser's cache (card 1318). |
| `restrate.mjs` | A factory at rest, four projects with their fleets and stand-in agents and nothing asked of it. |
| `linkclicks.mjs` | A page's links as Notion has them (cards 963, 964, 966). |
| `articles.mjs` | A link read in the drawer; a click on a page's link, Open beside chosen (card 966). |
| `bookmarks.mjs` | A daily note as LifeOS writes one, each pick a paragraph that is only its link with the reader's line as its title (card 967). |
| `framecaption.mjs` | A daily note's line that only links a project's page, drawn as the page in a frame with the link's words as caption (card 1016). |
| `linkbeside.mjs` | A daily note that is a library's document written by a blueprint through the runner's file action, nobody's edit (card 1018). |
| `pasteas.mjs` | An address from a site on the loopback pasted on an empty line of a daily note (a library's document a person writes) (card 1217). |
| `linkpanel.mjs` | A link opened beside its note, the row it is over it, scrolling as one (card 1137). |
| `linkrow.mjs` | The row a link is, at the top of the drawer it is read beside (card 1048). |
| `linkfit.mjs` | A link's side view as wide as the drawer, its row's properties on lines of their own (card 1187). |
| `metered.mjs` | The client's frame meter (card 960); off, nothing of it on the page and no frame drawn at rest. |
| `restrate-tabs.mjs` | The factory at rest as `restrate.mjs` has it. |
| `boardspeed.mjs` | A board of a thousand cards, eight hundred in Done, with ten changes of its cards a second coming through the API. |
| `beside.mjs` | Tables that sit beside a board, opened from its Details, column marks and their menus. |
| `arranged.mjs` | A fleet's agents and stages tables opened as tabs and edited. |
| `ordered.mjs` | A board's cards by what comes first, bands by feature and label, labels' colours. |
| `nested.mjs` | Notes by period, each table naming the one above. |
| `notestree.mjs` | The same notes as one Notes tree in the side panel, opened down to a day, its boxes. |
| `slid.mjs` | A card moved from a terminal slides to its column. |
| `flight.mjs` | On a board whose columns scroll, a card's flight read every frame stays within what is in sight of the board. |
| `addcard.mjs` | A board's Add card at the right of its views' row. |
| `carddetails.mjs` | A card's Details written as a document is. |
| `review.mjs` | A card sent back from review; who said each thing with their picture. |
| `cardcost.mjs` | What a card cost by round, in its drawer's Stages tab, and an agent named on it answering there. |
| `cardpath.mjs` | A card's path at the top of its Stages tab, right after Details. |
| `stagedetail.mjs` | What a stage of a card's path opens, in its Stages tab (card 1294). |
| `cardnow.mjs` | What is being done with a card now, on the stage it is in at the top of its Stages tab. |
| `ruled.mjs` | A board's rules and the one button at the head of every column. |
| `viewfilter.mjs` | A view's Filter and Sort as Notion has them, on a table of builds. |
| `boardsearch.mjs` | A board's own search and its Filter and Sort for the whole view. |
| `selectlook.mjs` | Every select looks as the text field beside it (card 854). |
| `viewtools.mjs` | A view's search, Filter and Sort in a row of their own under its tabs, by element boxes. |
| `sortmenu.mjs` | A view's Sort on the table of builds, at 1280 and 390 across with a mouse (card 1062). |
| `tablequiet.mjs` | A table's search, Filter and Sort as a chart's (card 877). |
| `tablenew.mjs` | A table's New on the row of its tools, as Notion's New (card 885). |
| `tablekeeper.mjs` | A table's head names, counts and keeps in plain words (card 1291). |
| `tablehead.mjs` | A table's page head, with tables and casts named alike and a wide table of builds (card 1112). |
| `tabletools.mjs` | The Tools panel beside a table; opened from the head's Tools button it slides in and takes room. |
| `toolslist.mjs` | The Tools panel's list walked by keys and by pointer. |
| `paged.mjs` | A view read a page at a time (`paging.ts`, `views/pagedrows.tsx`, `views/pagesize.tsx`, `views/boardpages.tsx`). |
| `heldby.mjs` | Who has a card while the fleet's stand-in agents work it. |
| `chained.mjs` | A card waiting on people in turn, each told once by the fleet. |
| `pressed.mjs` | A button a column offers on a card, holding it until pressed. |
| `assigned.mjs` | Whom a card is assigned to, said the same everywhere it is drawn. |
| `attached.mjs` | Files attached to a card or row, in their Attachments tab (each opened over the window), and the Trash. |
| `carousel.mjs` | What is attached to a card looked at over the window (card 994). |
| `mdview.mjs` | A Markdown file attached to a card read formatted or as its source (card 1207). |
| `hued.mjs` | The colour each option of a choice is drawn in. |
| `described.mjs` | What a column and each option of a choice say of themselves (card 999). |
| `tree.mjs` | A workspace's tree in Resources' Projects; drawn as it always was before anything is arranged (card 865). |
| `streamback.mjs` | What was said while the event stream was away shows once it comes back, with no reload (card 1140). |
| `ownbooting.mjs` | A factory's own loading screen, the client's script held back so what shows is what the page has before it runs (card 1205). |
| `bootinglines.mjs` | What the loading screen says, with the client's own script held on its way for each look (card 1310). |
| `reloadflash.mjs` | A page, a board and a channel hard-reloaded as Ctrl+Shift+R does (the cache bypassed), at 1280 and 390 (card 1174). |
| `booting.mjs` | The quiet screen as the client starts and while the daemon is started again under an open page (card 869). |
| `docpeek.mjs` | A library's document peeked at in the drawer (card 872). |
| `rowpage.mjs` | A row's page; a row of a table people write opened from its Open in the drawer beside its table (card 1114). |
| `rowprops.mjs` | A row's properties changed in place, with no Save (card 1131). |
| `propsorder.mjs` | A table's properties in an order people choose (card 1138). |
| `toolsaway.mjs` | The » at the start of a channel's Tools panel's row of tabs, by boxes (card 873). |
| `lightly.mjs` | A row's drawer, a table's Tools panel and a channel's coming and going lightly, read off the animations asked for and every frame drawn (card 874). |
| `oneside.mjs` | One thing at a time at the right (card 881). |
| `contractform.mjs` | New pipeline that fills a table made through its Form alone, at 1280 wide and at 390 (card 1292). |
| `pipelinesettings.mjs` | The Pipelines page's head holds its link, pin and gear alone, and New sits by the table's filter, sort and search (cards 883, 1100). |
| `buttoncols.mjs` | A button column of three set in their cells in every row by the boxes, one pressed doing what it says (card 882). |
| `panefade.mjs` | A drawer's and a Tools panel's tabs giving way softly, read by every `animate` asked for (card 871). |
| `drawertabs.mjs` | A tab's drawer there at once; the API page with Try in its drawer, the Members page with an agent's setup in its drawer (card 856). |
| `tabsstay.mjs` | A row's drawer keeps its row of tabs where it is. |
| `gitwork.mjs` | A package's table about cards shown in a card's Details. |
| `contested.mjs` | A card's Testing tab (its A/B tests) in its drawer, after Details, Stages, Comments, History and Attachments, two roles, a judge, a reviewer. |

### Documents, library and files

| Script | What it holds |
|---|---|
| `writing.mjs` | Writing a document as blocks, saved by itself and on Ctrl and S, and seeing it as published and as its source. |
| `docasked.mjs` | An agent named on a library's document opened as a page (card 1244). |
| `articleasked.mjs` | Words of a link's article commented on in the drawer (card 1272). |
| `docpage.mjs` | A Markdown file of no library with a page's interface. |
| `handled.mjs` | The handle beside a document block; `+`, grip, menu, carry, keyboard. |
| `docprops.mjs` | A document's properties in its drawer's Details (card 840), the document keeping its own row beside it (`pageRowKept`, card 1241). |
| `library.mjs` | A project's library, its layouts, and comments on a document, a page as every page is (card 735). |
| `librarypages.mjs` | A project's library as pages (card 734). |
| `projectdocs.mjs` | The projects' documents in the Pages panel (card 787, card 1167), read by two people. |
| `onepage.mjs` | One page view for every page (card 735). |
| `selected.mjs` | Comments on selected words of a library's document, a page (Comment on the bar over them), marks, the page's margin cards. |
| `site.mjs` | A library written out as pages and opened from the disk, with contents beside each page. |
| `mockups.mjs` | A project's mockups gallery and what a mockup's script can reach. |
| `designlib.mjs` | A project's Design page (`docs/working/design.md`, card 811). |
| `designcanvas.mjs` | A project's design canvas (`docs/working/design.md`, *The canvas*), by the boxes. |
| `designedit.mjs` | The design canvas's visual editor (`docs/working/design.md`, *The visual editor*), by the boxes and by the screen's file. |
| `designborder.mjs` | The inspector's border on one side (card 812, `docs/working/design.md`, *The visual editor*), by the boxes, the computed style and the screen's file. |
| `designcomponents.mjs` | Components and their instances on the design canvas (`docs/working/design.md`, *Components and instances*), by the boxes and by the files. |
| `designprototype.mjs` | A design as a prototype (`docs/working/design.md`, *Prototypes*), by the files and by the boxes. |
| `designagent.mjs` | The project's designer (`docs/working/design.md`, *Agents*), the stand-in (`cli-standin`) as the designer. |
| `designsite.mjs` | A website made of the screens (`docs/working/design.md`, *Websites*), by the files and by the boxes. |
| `designtopic.mjs` | A topic as a page of the site, by the boxes and by the files. |
| `pagelayout.mjs` | A topic's page settings and its layout blocks (`docs/working/design.md`, *A page's settings*, *Layout blocks*), by the boxes and by the files. |
| `designpanel.mjs` | A page's Design panel, at 1280 and 390 wide, Ada and Grace each in a window of her own. |
| `blockstyles.mjs` | A page's blocks styled by tokens from the Design panel (card 1221, P5; `docs/pages.md`, *Its style*). |
| `branches.mjs` | A page's branches from its Design panel (card 1221, P7; `docs/pages.md`, *Branches*), at 1280 and 390 wide. |
| `typedinplace.mjs` | A section's and a column's words typed in place, at 1280 and 390 wide. |
| `designmake.mjs` | Make one where a project has no design library (card 1221, P6; `docs/pages.md`, *Design*). |
| `peekdesign.mjs` | The Design button of a page peeked at in the drawer (card 1218; `docs/pages.md`, *Design*). |
| `pagelook.mjs` | A page's own scheme, typeface and text size (card 1221; `docs/pages.md`, *Design*). |
| `laidmoved.mjs` | Blocks moved into and out of sections and columns by their grip. |
| `blockids.mjs` | A layout block chosen by its id stays the block chosen (card 1221, `docs/pages.md`, *A block's id*). |
| `designtogether.mjs` | Designing together (`docs/working/design.md`, *Designing together*), Ada in the dark and Nell in the light, each in a browser of their own. |
| `files.mjs` | A project's Repo as a tree that unfolds in place. |
| `framethree.mjs` | A scene importing three and an addon runs through a way in, where it has no origin of its own. |
| `modelblock.mjs` | A page's model blocks drawn in the factory by the model viewer (card 910). |
| `designauto.mjs` | Auto-layout first on the canvas, by element boxes and the screen's file (card 910). |
| `waysrenewed.mjs` | A project's page in a tab and drawn in a topic, under a daemon told its ways in last ten seconds (`--way-lasts`). |
| `livepages.mjs` | A project's page (`web/index.html` importing `../sim/engine.js`) run from the Repo tree in a tab, drawing (read back), its top row. |
| `brought.mjs` | Pictures pasted into a document kept beside it, drawn and saved by itself, in Preview as published too. |
| `models.mjs` | 3D models made in the check each opened, drawn on its canvas (read back) and its size and triangles said. |
| `resaved.mjs` | Files open in the client written over on the disk, as another program saves them. |
| `pathlinks.mjs` | A project's file named in somebody's words becoming a link. |
| `copied.mjs` | Code blocks in messages and their Copy button. |

### Channels, inbox and topics

| Script | What it holds |
|---|---|
| `channel.mjs` | A channel with a person, agent and bot. |
| `attachmany.mjs` | 23 small pictures (tall, wide and square) and two over the most pasted into #general's box with every send held (card 1184). |
| `recalled.mjs` | Up in a channel's box brings back what the reader sent, like a terminal's history. |
| `modelled.mjs` | Which model wrote an agent's messages, by the provider's name for it. |
| `carried.mjs` | Who is writing (a second person, never an agent) and the words counting agents at work, nothing while none is. |
| `composerstrip.mjs` | What waits to go just over the box and who is typing under the last message, at 1280, 390 and in a thread (card 1176). |
| `planbar.mjs` | What an agent at work is doing, as a bar, from a stand-in whose program says a plan of four tasks and advances it. |
| `tools.mjs` | The Tools panel beside a channel, its edge dragged fast, the frames it moves in held, and dragged slowed eight times (`SLOWED=<n>`). |
| `toolsback.mjs` | The back line of the Tools panel and of the drawer. |
| `docscode.mjs` | A file of code read in the Docs tab of the Tools panel (card 1066). |
| `docsed.mjs` | The documents a channel keeps to hand, in the Docs tab. |
| `pinned.mjs` | Tabs pinned to a channel's Tools panel. |
| `toolstabs.mjs` | The tabs a channel comes with have no ×; an added one does; the factory's `channels/tools.toml` taken up at once (card 1178). |
| `pinpicker.mjs` | Pin to another channel's picker (card 1107). |
| `savedpinned.mjs` | A message saved and pinned (card 707). |
| `reactions.mjs` | Emoji and reactions (card 1168); Nell's 👍 put on Ada's message from a terminal is counted under it and named where pointed at. |
| `ownemoji.mjs` | The factory's own emoji (card 1253); Ada at 1280 opens the composer's picker, finds Custom before Emoji with Add emoji. |
| `atfoot.mjs` | A channel and a thread kept at their foot as what is in them grows (card 1273). |
| `agentreactions.mjs` | An agent's own reactions (card 1177); a stand-in held by the check, asked in a channel with it open. |
| `agentactivates.mjs` | Which blueprints an agent's slot activates (card 1204). |
| `savedlines.mjs` | A line of the inbox saved (card 992). |
| `posted.mjs` | A project file posted in a channel as that file, and a copy added to a project. |
| `unattached.mjs` | A project's file a message names moved to the Trash by `mw file remove`, which says first which message attaches it (card 1067). |
| `kept.mjs` | A private channel; made, members added and leaving, made private and opened again. |
| `archived.mjs` | An archived channel; listed apart, read-only, unarchived. |
| `discussed.mjs` | A channel's agents talking things over in a thread (Discussions…). |
| `runsin.mjs` | What runs in a channel, its settings form and Stop…. |
| `renamed.mjs` | A channel renamed, seen on another page. |
| `details.mjs` | A channel's Details, Members and Settings, and its managers. |
| `reported.mjs` | Whoever says something in a channel is a member. |
| `botdone.mjs` | What the factory's bot did lately, and what it may ask. |
| `bots.mjs` | The Members page's Bots tab; the factory's bot first, renamed there. |
| `council.mjs` | A council added to a channel from Add or invite channel member, then a member of its own kind. |
| `councilseats.mjs` | A council's drawn seats in the add dialog, what lets each seat see past it on its card, and seat channels under it in the Channels panel (card 1334). |
| `inbox.mjs` | The inbox place on the rail, under Channels, Pages and Resources, its grey dot while anything waits (no number, never the accent), never orange. |
| `bell.mjs` | The inbox as the one place anybody is told anything (card 1307). |
| `notices.mjs` | Notices are lines of the inbox (card 1307). |
| `synced.mjs` | A file kept in sync; Smart connect… with Keep in sync approved (card 821). |
| `connect.mjs` | Smart connect, a CSV from this computer made a table once from the contract the stand-in agent (`cli-standin`, `STANDIN`) proposes (card 808). |
| `fedby.mjs` | A project's pipelines that fill a table (card 805). |
| `trainsdated.mjs` | The insights example's Merge trains filled by three trains said with their times as dates (card 1093). |
| `groupedtext.mjs` | The insights example's Build times filled by builds said with their branch and over a hundred with a run each (card 1094). |
| `relationopen.mjs` | The insights example's Merge trains filled by a train of one card and one of two (card 1096). |
| `automations.mjs` | The Automations panel one list, holding its place as it is read (card 158). |
| `told.mjs` | What a fleet tells whoever applied it, a told line's page, links in its words. |
| `toldreport.mjs` | A card left blocked with an agent's report in Markdown, on its line's page. |
| `docadd.mjs` | Add a document as a menu (card 835). |
| `docsgroups.mjs` | A channel's Docs tab in groups (card 850). |
| `daypick.mjs` | The client's own date picker (card 849). |
| `docdetails.mjs` | A library document's drawer at Details as one list (card 842). |
| `caretmenu.mjs` | A menu opened at the caret never cut off by the window's foot (card 1216). |
| `slashmenu.mjs` | A page's `/` menu by its boxes (card 841). |
| `tabpill.mjs` | A tab of the window's row not shown, pointed at, with no ground of its own and a pill inside it (its `::before`) (card 868). |
| `insights.mjs` | Shop made with Insights and Mill without (card 864). |
| `spacedsettings.mjs` | Shop in Ada's workspace and Mill in Nephilim's, a key for scripts made in each and one naming no project (card 1058). |
| `telemetrypanel.mjs` | No Telemetry in Shop's Pipelines page's head, and the table's New never offering it (off, on, off again) (card 951). |
| `servicekeys.mjs` | Shop's telemetry on; Telemetry in its Settings saying under Service keys that the project's key sends as any service, and listing none (card 1121). |
| `redactionpanel.mjs` | Shop's telemetry on and its environment keeping a secret (card 1122). |
| `tabletelemetry.mjs` | Shop's telemetry on and two spans sent, one a failed checkout (card 1206). |
| `capturedpanel.mjs` | Shop's telemetry on; a log sent before capture is on not kept, Telemetry in its Settings saying under Captured exports Nothing kept, capture off (card 1120). |
| `namedhere.mjs` | Show on Docs and Show on Months switched on from the Week and Month columns' menus of Days (card 851). |
| `namedchart.mjs` | A linked series as a small chart in a row's drawer (card 886). |
| `propsdetails.mjs` | A document's properties at the top of Details in its drawer (card 840), a group under a quiet Properties heading. |
| `typedalone.mjs` | A library's document typed in without pause for several save delays, a pause ending on a space. |
| `composerkeys.mjs` | What a key typed in a channel's composer costs (card 1277). |
| `calendarday.mjs` | A calendar's day by the boxes (card 838). |
| `viewmenu.mjs` | A view's tab's menu by the right button, Shift+F10 and a finger resting on it. |
| `privateviews.mjs` | Two people, Ada and Grace, each in a browser of their own at a shop's board. |
| `reviewed.mjs` | A told line's parts; cards with Pass, Fail and Discuss. |
| `toldtabs.mjs` | A told line's page in tabs; runs, rows, measurements. |
| `asked.mjs` | A change an agent asks for and may not make, approved or declined. |
| `textdiffs.mjs` | A text of more than one line compared, wherever the client compares one, drawn as a code review draws a change (`views/linediff.tsx`) (card 1281). |
| `askeddiff.mjs` | An ask of a thirty-line note and a one-word title, on its line's page at 1280 and on a phone at 390 (card 1281). |
| `goahead.mjs` | A run waiting for a person to let it go on, approved or declined. |
| `takeasked.mjs` | An agent's take of what a person applied, told in their inbox. |
| `cardtalk.mjs` | The factory's assistant named on a card in its Comments, offered as answering when named. |
| `cardmembers.mjs` | A card's Members in its Details, no tab of their own. |
| `tagged.mjs` | Somebody named with @ on a card, a record or in a topic's reply, told in their inbox. |
| `conversed.mjs` | A conversation to people and agents, in the inbox, opened as a channel. |
| `topics.mjs` | The Pages panel on the rail, its list, search, folds, New discussion. |
| `pageaddress.mjs` | A page's address (card 1236); opened by its title whole. |
| `pagediscussion.mjs` | Pages and a page's discussion (card 733). |
| `discussionswitch.mjs` | A page's discussion switched from its Comments (card 1242). |
| `replysending.mjs` | A page's reply on its way (card 1243). |
| `messagesending.mjs` | A channel's message, a thread's and what is said on a card on its way (card 1247). |
| `wikis.mjs` | The Pages panel as a tree of wikis. |
| `wikidrag.mjs` | A wiki's pages carried to another place in its tree. |
| `pageblocks.mjs` | A page's sub-pages as blocks of its body, given by the keeper and drawn by their titles as they are now (card 905). |
| `pagetable.mjs` | A table on a page looks like the table (card 1316). |
| `formmake.mjs` | A view laid out as a form made from Add a view, asking what the table needs at first and keeping it asked (card 926). |
| `formsend.mjs` | A member who may not read a private table opens its form's address (`/form/<project>/<table>/<id>`) (card 926). |
| `formsent.mjs` | What you sent, under a form on its own tab (card 1028). |
| `formblock.mjs` | A page holding a form by its id (`layout: form`, `form:`), of a private table that has no page row (card 926). |
| `pagemoved.mjs` | Placing a page never changes whose it is (card 905). |
| `covers.mjs` | A page's cover; Add cover beside the icon shown only where the head is pointed at, nothing moving as it shows. |
| `pagekeys.mjs` | Ctrl and Shift with J or K move the page in the pane with the keyboard down or up, wherever the keyboard is. |
| `keyspanes.mjs` | The keyboard between the panes by keys alone, the pointer never used. |
| `keysboard.mjs` | A board by keys alone; j, k, h, l and the arrows card by card and column by column, each card wearing the ring. |
| `keysgrid.mjs` | A table of three hundred rows by keys alone. |
| `keysmenus.mjs` | Every menu, picker and dialog found on the main pages. |
| `keystree.mjs` | The side panel's tree by keys alone. |
| `palette.mjs` | Every action a command (`commands.ts`); Ctrl, Shift and P opens the palette of commands, apart from Search everything. |
| `runcode.mjs` | Running a page's blocks of code, off until turned on. |
| `hiddentests.mjs` | A block's hidden tests (card 750); a challenge whose fence says `tests=rate`, running blocks on from the terminal. |
| `vim.mjs` | Vim mode, off until turned on; off, `j` in a topic's editor types a j and there is no status line. |
| `pageicons.mjs` | A page's own icon; the plain page's until one is chosen, in the colour of the text. |
| `topicpage.mjs` | A topic as a page; a tracked question as a thread and an untracked topic as an article. |
| `wikipage.mjs` | A wiki page and the addresses that open it. |
| `graph.mjs` | A workspace's graph (`views/graph.tsx`); three pages, a document linking to another of its library, a card part of another and one that fixes it. |
| `graphspeed.mjs` | A workspace's graph of eight thousand notes (`THINGS`), three in eight naming one of six hundred, made through the records route. |
| `cited.mjs` | Links between pages and sources; `[[` in the post's editor and a reply's box, the link followed, Linked from on the page linked to. |
| `decide.mjs` | A page's questions answered where they are written (card 1237). |
| `tabsblock.mjs` | A page's tabs block (card 1275); a day's page whose tabs are Notes, News and Markets, written through `mw page make`. |
| `boxes.mjs` | An article's boxes; an info box with its picture, a series of three pages and a note at the top. |
| `pagevideo.mjs` | Videos and sounds attached to a page played on it (card 1240). |
| `pictures.mjs` | Pictures in a topic's post and replies. |
| `reading.mjs` | A long article read as a paper, at 1440 and a phone's width. |
| `charts.mjs` | A table seen as a chart by whoever reads it. |
| `chartview.mjs` | A view laid out as a chart (Notion's chart view). |
| `chartlines.mjs` | A table filled by a pipeline whose contract says its views (card 1097). |
| `chartcolours.mjs` | A chart coloured by a column of words keeps each value's colour however its rows arrive (card 1198). |
| `chartbar.mjs` | A chart's bar on the table of builds `chartzoom.mjs` draws (card 990). |
| `chartlevel.mjs` | A chart's zoom said and set, on the table of builds `chartbar.mjs` draws (card 1060). |
| `chartzoom.mjs` | A chart's tip only near a mark, and zooming into a range (card 879). |
| `condcolour.mjs` | A view's conditional colour (Notion's); a table of builds (seconds, result, host) with a table, a list and a board by result. |
| `fullscreen.mjs` | A view (a page that counts) as a figure in a topic's article, Open larger and Full screen under it beside its caption. |
| `history.mjs` | A topic written in place, its typing kept with the drawer opened and put away, saving itself. |
| `chosentogether.mjs` | A page written with others where both changed one line (card 1063). |
| `togetherlines.mjs` | A page written in two windows of one person at once, typed in at the edges of its blocks (card 1209). |
| `together.mjs` | A topic's page written by two people at once. |
| `diagramfit.mjs` | A topic's article with a diagram 1.36 times as wide as the reading column and one 4.4 times, read and written in place. |
| `drawnwrite.mjs` | A page made from a terminal with a `mermaid` sequence diagram, a `### Records` heading. |
| `tablenotes.mjs` | A page with footnotes before a table, inside it and after it. |
| `tablesdrawn.mjs` | A topic's article written in place drawing what the page read draws. |
| `pagewords.mjs` | Words anywhere on a topic's page taking comments. |
| `commenttool.mjs` | Comment at the end of the tools line under a topic's title. |
| `quietwriting.mjs` | Writing quiets the frame (`quietwriting.ts`, card 925). |
| `peek.mjs` | A file waiting to go named and looked at before it goes (`views/peek.tsx`, card 932). |
| `viewtree.mjs` | A table in the side panel unfolding into its views and a view into its rows (card 929). |
| `rungraph.mjs` | A run's steps as a graph beside their list (`views/rungraph.tsx`, card 930). |
| `jsonview.mjs` | What a step gave shown Raw or as a tree (`views/jsonview.tsx`, `jsontree.ts`, card 973). |
| `copyas.mjs` | Copy as JSON, YAML, TOML, XML or CSV beside a value shown Raw or as a tree (`views/jsonview.tsx`, `copyas.ts`, card 1084). |
| `secretsplace.mjs` | Secrets found where they are wanted (card 939). |
| `settingsnav.mjs` | System (Settings until card 1116) as Notion's Settings are (card 984). |
| `hotkeys.mjs` | System's Keys is called Hotkeys; the list names Hotkeys and no Keys, its head Hotkeys with its line, at `/system/hotkeys` (card 1118). |
| `system.mjs` | The page the rail's gear opens is System (card 1116). |
| `zonelist.mjs` | System › Time's list of zones; the zone chosen marked by its ground alone, no border or rule down its left (card 1117). |
| `triggersform.mjs` | A pipeline's triggers read plainly; Shop's row Nightly release (every hour) opened in the drawer heads its properties Name, Pipeline, Runs, Every (card 1092). |
| `chatabout.mjs` | Chat about this… in a table's Tools panel (card 1105). |
| `unbroken.mjs` | No word broken inside a narrow column or a chip (card 1175). |
| `squeezed.mjs` | A channel squeezed to a phone's width (card 1071). |
| `toolsfolded.mjs` | A page's editing tools on one row whatever its width (`views/toolsfolded.tsx`, `toolsfold.ts`). |
| `commentnames.mjs` | Who can be named offered as `@` is typed in every box a comment is written in. |
| `visualise.mjs` | Simulate on the bar over words of an article, the stand-in tutor (`cli-standin`) answering with a small fixed motion graphic. |
| `visualunder.mjs` | Simulate on a page of a project with the environments dev and prod (card 1162). |
| `factoryvisual.mjs` | A visual of a page of no project, made by a tutor of no project from the template Visual maker (card 870). |
| `visualkeys.mjs` | A page's visuals and simulations by keys alone, the pointer never used (`keysrig.mjs`), with Vim on. |
| `visualmaking.mjs` | A visual watched as it is made, the tutor a stand-in that answers in steps through a package of the check's own. |
| `visualpicks.mjs` | A page's writer naming the passages a moving picture would help most as it writes. |
| `changedcomment.mjs` | A comment changed where it is drawn (card 795). |
| `wordcomments.mjs` | Comments on chosen words of a topic's article, as Google Docs has them. |
| `selectbar.mjs` | The bar over words chosen in a topic's article written in place. |
| `liveedit.mjs` | A topic's page written in place; the editor as it is opened, no Edit, Done, Cancel, Editing or outline. |
| `focusplace.mjs` | A page of sixty paragraphs written in place, the reader far down it, its editor given the keyboard by Tab from the title. |
| `contents.mjs` | A long topic's Contents beside the article and as a folded box on a phone. |

### Agents, people and settings

| Script | What it holds |
|---|---|
| `providers.mjs` | Choosing what an agent runs on, and its model. |
| `modes.mjs` | An agent's approval mode as its program's own, in the dialog that adds one (card 918). |
| `modelpick.mjs` | An agent's model from a stand-in's list whose usual one names a model. |
| `agentrequests.mjs` | The Members page's Agent requests (card 1245). |
| `agents.mjs` | The Members page's Agents tab; bands, permissions, history in the drawer, removal. |
| `teamrow.mjs` | A project's team (card 1050); listed as Team in the side panel and opened as a table. |
| `submenuway.mjs` | A menu's submenu stays while the pointer goes to it slowly, and goes when the pointer stops elsewhere (card 1085). |
| `stopqueue.mjs` | Stop on an agent's line asks what becomes of what waits for it (fail, keep, hand on), its slot's way first. |
| `agentedit.mjs` | An agent's whole setup from Edit… in the drawer. |
| `agentcommands.mjs` | The commands an agent may run unasked on edit in its setup (card 483). |
| `agentfacts.mjs` | An agent's details in the Tools panel beside a channel changed where they are shown (card 833). |
| `worksin.mjs` | Where an agent of no project works, in its facts in the Tools panel beside a channel (card 870, A3). |
| `external.mjs` | An agent the factory does not start. |
| `given.mjs` | A person given a scope beyond their role, from System. |
| `elevated.mjs` | Elevated access (card 700); Confirm it's you asked by something held only while elevated, a wrong password said, the right one done. |
| `granted.mjs` | System's Grants (decision 0029); none said; a grant given from the panel to an agent of a channel, addressed to another member. |
| `peoplegroups.mjs` | System's Groups; made, members, scopes, renamed, removed. |
| `groupsdoor.mjs` | A group chosen in the Agents tab's Add agent dialog (confirming it's you) and in Members' People invite (card 1065). |
| `membersaccess.mjs` | Who opens what (decision 0012) on the Members page's People tab. |
| `keyrevoked.mjs` | Keys revoked and rolled from System, and what they applied. |
| `secrets.mjs` | The factory's secrets page; set, named, replaced, removed. |
| `logs.mjs` | How long step detail is kept and where it is written, in System. |
| `clocked.mjs` | A person's time zone and 12/24-hour clock, kept with the account. |
| `appearance.mjs` | Aa's six settings as For you in the Design panel at a topic's and a document's head, reached by keyboard too (cards 840, 1221). |
| `pagewidth.mjs` | Page in the Design panel's For you (Aa's, card 1221). |
| `themed.mjs` | Themes kept with the account, light versions, looks, files. |
| `trashed.mjs` | The Trash; things deleted, restored and deleted for good. |
| `tryroute.mjs` | The API page under Factory, every route by area, narrowed by its box. |
| `savedrequests.mjs` | Try on `GET /api/records/{id}` with `{{card}}` refused under no environment. |
| `checkedrequests.mjs` | Try on `GET /api/meta` with three checks written in its Checks box, saved in Shop's folder Smoke. |
| `updated.mjs` | An installed package that differs from the shipped one, and Update. |
| `extensionsline.mjs` | The side panel's Factory › Extensions (card 1080). |
| `extensionmade.mjs` | Create extension (card 1123), from the menu of Factory › Extensions and from the Extensions panel's +. |
| `modelshead.mjs` | An extension's Models head (card 1160), with a package of the check's own whose program is there and whose models are written in it. |
| `settingup.mjs` | The add-project dialog as a table of what it starts with, and saved setups. |

### Environments and git

| Script | What it holds |
|---|---|
| `projectenvs.mjs` | A project's environments page and drawer, variables, secrets, rules. |
| `flags.mjs` | A project's feature flags per environment, including one waiting for approval. |
| `deployed.mjs` | An environment run from a branch in its drawer, and its runs. |
| `envbuilder.mjs` | An environment's Source and builder; a builder that is not there said missing with New offered, New's shapes moved through by the keyboard. |
| `envmembers.mjs` | Two people at once; no Members button, the page's settings from its head's gear and an environment's Members in its drawer's Details, the lock. |
| `gitpage.mjs` | A project's Git page and its tabs, including a package's parts. |
| `privatenote.mjs` | A private note on a member (card 1279). |
| `commitlinks.mjs` | A commit named by its first letters in a card's comment becoming a link. |
