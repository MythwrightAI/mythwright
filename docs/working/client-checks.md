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
| `projectremoved.mjs` | A project's page says who made it and through which door (card 1462); Remove… in its menu says what goes, takes all of it away, and the Trash gives it back with its fleet (card 1463). |
| `projectforgotten.mjs` | A project forgotten leaves the Pages panel, Resources and the Channels panel at once, and comes back as it is given back (card 1464). |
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
| `projectplaced.mjs` | A project drawn under another or in a group, wherever its folder is (card 1476). |
| `narrowed.mjs` | Activity, Measurements and Agents narrowed to the panel's workspace or one project. |
| `sysresources.mjs` | System resources under Measurements: followed, read-only, the factory's and a project's (card 852). |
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
| `seekclear.mjs` | A side panel's search clears from the end of its box (card 1458): its × read from a picture of the box. |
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
| `channelsideways.mjs` | A channel holding a table of files wider than it and a document attached by a long name, the Tools panel open. |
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
- `projectplaced.mjs` (card 1476): a project dragged onto another, put under one from a terminal and in
  a new group by Move to…, for a second reader too, its folder where it was; at the top again by
  `--top` and as the project above is forgotten; and the same in a workspace's own arrangement.
- `narrowed.mjs`: Activity, Measurements and Agents narrowed to the panel's workspace or one
  project (Processes' Project column by the projects' names).
- `sysresources.mjs` (card 852): System resources under the factory's Measurements, the machine and the
  daemon over a table of its parts, its views and no button that adds a row, followed by one stream and
  asked nothing more, a second sample's window said; a project's page its rows alone; a phone's width.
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
- `seekclear.mjs`: a side panel's search clears from the end of its box (card 1458): 5.1 typed in the Inbox, Pages,
  Resources and Channels boxes, the browser's own × is read from a picture of the box, as what is drawn in it. It
  stands in the box's last 28 px, its middle within a pixel of the box's, in dark and light, at three densities and
  with the panel 180, 252 and 420 wide.
- `groupcounts.mjs`: a folded branch's count in the Channels panel (card 1164): three projects' branches (long names
  and a short one), a group of one's own and a channel in no group, each with messages waiting; every count's right
  edge within 1 px of the channel's and in its colour, at 1280 with the panel dragged to 420 and at 390.
- `grouprow.mjs` (card 846): a channel group's name begins where the `#` of the channels in no group above it begins, and its fold box where theirs are, by the boxes of the text itself, at every size of text and density a look may say. Run it with `SCHEME=light` too (`grouprow-*.png`).
- `groupmenu.mjs`: the ⋯ at the right of each group's head in the Channels panel (card 1109): shown when the shop's head is pointed at, at its right; its menu what the project's own does with it (New channel…, Rename…, Change id… for whoever manages the factory, Move to…, Move to Trash…); New channel… makes the channel the shop's, asking no workspace; Rename… asks the project's name; Move to… offers Studio beside it; Move to Trash… asks first; by the keyboard the head and Tab reach the ⋯, shown, and Enter opens the menu with the keyboard in it; Work, a group of one's own, offers New channel…, Rename… and Remove group saying its channels stay; somebody who may make channels and change no project is offered New channel… alone, and somebody who may do neither has no ⋯ on the shop while Work keeps its; at 390 the ⋯ stands in the head's room and its menu is inside the screen (`groupmenu-*.png`).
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
  panel, with no For you in it, the gear going back to the drawer's tabs, Details with For you first, Aa's whole menu,
  the page's (its Text read larger, then usual; card 1485), and then putting the drawer away; at rest neither scroll bar drawing a thumb in the seam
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
- `channelsideways.mjs`: a channel holding a table of files wider than it and a document attached by
  a long name, the Tools panel open, at 1280: the side panel open, closed and opened again, and End
  and the right arrow pressed in the list. At each the list scrolls nowhere across, each message is
  inside it, the table scrolls in its own box, and nothing of the page is scrolled sideways; the same
  at a phone's 390.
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
| `kindboards.mjs` | A board's hierarchy of card types taken as offered and set in a type's form, and a board of one type from Add a view (card 1032). |

### Blueprints and runs

| Script | What it holds |
|---|---|
| `behaving.mjs` | A process of a behaviour, shown by what it says of itself and tabs of tables (card 904). |
| `blueprints.mjs` | A project's Blueprints page, opened from its line in the side panel. |
| `noted.mjs` | A process's Note column in Activity's Processes, its cell red for a failure and amber for a warning by the view's own colours. |
| `activitypage.mjs` | Activity's page as it is laid out, with sixty processes of Shop (card 1101). |
| `processes.mjs` | Activity's Processes as one table, its tabs Processes, Recent runs, Log, History and Agent requests (cards 858, 1461). |
| `conductor.mjs` | A conductor's page from the Bots tab's Conductors (the factory's before Shop's) and from its row in Processes (card 859). |
| `compared.mjs` | Comparing ways of starting something, begun from a terminal, the columns of measurements, ending a comparison, a gradual rollout's shares. |
| `find.mjs` | Ctrl+F in the code editor over a file read and one being changed. |
| `scrolled.mjs` | A long file scrolled fast is numbered and coloured on every frame. |
| `pipelines.mjs` | A run's own page as a pipeline run, its steps one table, one the journal does not take the ending of saying why; a project's Pipelines page with Run. |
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
| `bookmarkholders.mjs` | A daily note whose Articles are a tab of a tabs block, beside a column and a section holding bookmarks too. |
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
| `rowfields.mjs` | A product's Etsy listing opened in place with the keys, its own fields read there and changed in its details, at 1280 and 390 (card 1186). |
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
| `viewgroups.mjs` | Filters joined by and or by or in the client's filter builder: a view's filter group, New table from telemetry and a table's Telemetry, on a table of builds and Shop's telemetry (card 1227). |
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
| `switchlevel.mjs` | Each switch's middle on the middle of its name's capitals and its knob in its track's middle, at Compact, Balanced and Roomy: a row's properties in its drawer and its tab (and at 390), a document's Details (Public, Web page, Discussion), a new card's form. |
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
| `doclinks.mjs` | A page's `topic:` link to a library's document, its id escaped where it must be, opening the document as its file (card 1352). |
| `librarynote.mjs` | Dated notes of a library in folders inside folders, opened from the side panel, the week's note, an address of before, after a write and a restart (card 1383). |
| `projectdocs.mjs` | The projects' documents in the Pages panel (card 787, card 1167), read by two people. |
| `projectrename.mjs` | Rename… on a project's library in the Pages panel renames the project in the line, its id and folder kept (card 1475). |
| `libraryplaced.mjs` | A page's `library:shop` link drawn with its mark and opening the library; the library placed under a page by Move to… and the pointer, kept as the project is renamed and moved, and back at the foot (card 1474). |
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
| `designpanel.mjs` | A page's Design panel, at 1280 and 390 wide, Ada and Grace each in a window of her own; For you not in it but first in Details, Ada's alone (card 1485). |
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
| `channelmenu.mjs` | A channel's line in Resources, loose or linked under a project, has the Channels panel's menu (card 1477). |
| `archivedaway.mjs` | Archived channels and every conversation stay out of Resources, linked or not (cards 1456, 1482), still found by search, by subject, and by link. |
| `archivedhead.mjs` | An archived channel's and conversation's head: Archived and Unarchive on the title's line (card 1457). |
| `discussed.mjs` | A channel's agents talking things over in a thread (Discussions…). |
| `runsin.mjs` | What runs in a channel, its settings form and Stop…. |
| `renamed.mjs` | A channel renamed, seen on another page. |
| `details.mjs` | A channel's Details, Members and Settings, and its managers. |
| `reported.mjs` | Whoever says something in a channel is a member. |
| `botdone.mjs` | What the factory's bot did lately, and what it may ask. |
| `bots.mjs` | The Members page's Bots tab; the factory's bot first, renamed there. |
| `council.mjs` | A council added to a channel from Add or invite channel member, then a member of its own kind. |
| `councilseats.mjs` | A council's drawn seats in the add dialog, what lets each seat see past it on its card, and seat channels under it in the Channels panel with one line of the tree down to them (cards 1334, 1565). |
| `inbox.mjs` | The inbox place on the rail, under Channels, Pages and Resources, its grey dot while anything waits (no number, never the accent), never orange. |
| `bell.mjs` | The inbox as the one place anybody is told anything (card 1307). |
| `unreadsplit.mjs` | The inbox's line of another workspace: Switch to it, its unread split by people and tools, Mark tools' read, and Unread in channels there (card 1478). |
| `notices.mjs` | Notices are lines of the inbox (card 1307). |
| `synced.mjs` | A file kept in sync; Smart connect… with Keep in sync approved (card 821). |
| `retention.mjs` | A table kept to its last days, made through its Form, its round removing the old row to the Trash (card 887). |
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
| `msgdecide.mjs` | A question asked in a channel's message answered where it is said (card 1372). |
| `decidelong.mjs` | A question's long list of choices: groups as sections, a box to find one, the factory's most, and the conductor's note (cards 1479, 1480). |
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
- `channelmenu.mjs`: a channel's line in Resources has the menu its line in the Channels panel has (card 1477):
  the same lines in the same order by its ⋯, inside its line, and by a right press; a channel linked under a project
  offers its channel's lines then the link's own; Move to… a project from Resources makes it that project's, and
  Move to Trash… there takes it out of both panels at once.
- `archivedaway.mjs`: archived channels and every conversation stay out of the side panel (cards 1456, 1482): with
  eighty conversations and two channels (one linked into the tree) archived in an arranged workspace, and one
  conversation open, Resources with Projects unfolded draws none of them and does not scroll; the channels given back
  from a terminal come back and leave again archived again, with nothing read by hand; the search of everything finds
  an archived conversation with Archived beside it, named by its subject and with whom, never its id; its link opens
  it with Archived at its head, and Unarchive there gives it back while Resources still draws no conversation.
- `archivedhead.mjs`: an archived channel's and an archived conversation's head (card 1457): the title's words,
  the Archived mark and Unarchive on one centre line, by their boxes within half a pixel and by the letters drawn
  within one, in dark and light at Compact, Balanced and Roomy.
- `discussed.mjs`: a channel's agents talking things over in a thread (Discussions…); Ask them to discuss and Send
  inside the composer at 1280, 1000, 800 and 390 wide, Emoji under "…" where it is off the bar.
- `runsin.mjs`: what runs in a channel, its settings form and Stop….
- `renamed.mjs`: a channel renamed, seen on another page.
- `details.mjs`: a channel's Details, Members and Settings, and its managers.
- `invited.mjs`: a channel's invitations (card 278): Added straight away or Asked first chosen by its manager under
  Details, Invite in Add or invite channel member keeping an invitation listed with Remove, an invitation to register
  that asks whoever registers into the channel, and Accept on the inbox line's page bringing the invitee in.
- `uninvited.mjs`: what follows a channel's invitations (card 1349): Decline on the inbox line's page told to whoever
  invited, in a line headed Declined whose page says what came of it; Remove of an invitation; and invitations to register
  listed by email under Invited to register, inside the Tools panel at 1280, 1000 and 800 wide, Remove taking the channel
  from one that names another and withdrawing one that names it alone.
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
  agent's form in its place and comes back to the council's as it was, card 1076; how many must
  approve and how long each has to answer asked in words, each saying what is usual, a number past
  the seats said in the foot, card 1566), then a member of
  its own kind, under the channel in a Councils group; asked there, its opening line in the thread
  marked council and saying its room, then what they came to with each seat's answer folded until
  asked for, and nobody else saying anything in that thread; its Settings… under Running here ask each
  setting in words (How many must approve, How long each has to answer), none by its name and kind, at
  the desk and a phone's width (card 1572); its face
  pressed reads about it in the Tools panel with its settings in plain words, where its seats
  answer (`#shop-review-room`), and ann and bo, in `#shop` from before, each with Remove, which takes
  ann out; its room from the side panel holds a ballot for ann and one for bo; its Sessions there
  open the table of its sessions (card 780), the one asked a row about the branch, round 1, with
  what it came to and no new row offered, and its Ballots (`council-ballots`, kept to whoever holds
  `private:councils`, which the owner does; card 1076, P2) have ann and bo each naming that session;
  Council sessions among the project's tables in the side panel; at a desk and a phone.
- `inbox.mjs`: the inbox place on the rail, under Channels, Pages and Resources (the program's mark last on the rail), its grey dot
  while anything waits (no number, never the accent), never orange, one count (card 1307); its lines (conversations
  written to her, one raised in a thread), counts and reading; Mark all as read; then what names her in a channel a
  line of the box, counted and listed first, read with the rest.
- `bell.mjs`: the inbox as the one place anybody is told anything (card 1307): no bell, no Help and no Split anywhere;
  the inbox's place on the rail with no dot while nothing waits, then two mentions and a told line counted as one
  count with one grey dot, never orange; no Show notifications in the palette and nothing shown by Alt, Shift and N;
  Saved directly under the inbox's box, no Notifications line, and its gear opening System at What you are told; the
  mentions and the told line listed the latest first; a mention opening its channel and read; Mark all as read; what
  waits in another workspace said on the inbox's place and as a line at the box's head whose Switch to shows it; at a phone's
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
  said once), the page's lines (its Web page switch first, card 1221) and its file's, each label at one left and one size, every value at one point, Made and Path as far apart as other lines, every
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
- `decide.mjs`: a page's questions answered where they are written (card 1237): a page of two questions, each with a `decide` block under it, drawn as its choices (one segmented control), nothing chosen; Yes chosen and marked with who chose it, then changed to No, History saying two answers and the first; a comment said in the box Comment opens (which takes the keyboard) and listed under the choices; a choice made by the keyboard alone (focus and Space); every answer kept as left after the page is read again, the page's words untouched and the terminal's `page show` saying each answer; an agent from outside replying under the second question from its terminal with a comment and no choice (card 1290), the reply coming into the editor as it is said, marked an agent's, the answer unchanged and History saying it replied, and the same reply where the page is only read, at 1280 and at 390; nothing of a block over anything else at 1280 and at 390, where every choice is inside the screen and is what a finger on its middle meets (the editor's unseen Edit as text kept clear of the choices); a third question of twelve choices drawn as a grid of three columns in rows of three, the fifth keyed 5, 5 choosing it and keeping the keyboard, the arrows moving down and across, 0 choosing the tenth (card 1377).
- `msgdecide.mjs`: a question asked in a channel's message answered where it is said (card 1372): an agent from outside asks two questions in one message from its terminal, one of one choice and one with `many: yes`, drawn on the message as their choices, nothing chosen; A database pressed, marked with who chose it, changed to Files on disk and History saying two answers; Outline and Timeline pressed on, Outline taken off again, the last one left not taken off; words of her own said under the first; a question in the tab Vote of a tabs block in a second message pressed in its tab and kept; the agent told in its inbox, its `decide <message>` reading every answer and its own choice of a question for people refused; the message's words untouched; every answer as left after reading again; at 390 every choice inside the screen and reached by a finger, nothing of a block over anything else.
- `decidelong.mjs`: a question's long list of choices (cards 1479, 1480): an agent from outside asks which colour, forty choices in five groups, drawn as five sections under their headings in order, six of each eight shown and `2 more`, with a box to find one; `metal 5` typed leaves Metal 5 alone and Enter chooses it; the box emptied, 3 pressed among the choices chooses Warm 3 and Down moves a row of two columns to Warm 5; Cool opened whole, and Cool 8 chosen from the terminal by its group and words; fourteen choices under no heading answered by the conductor under the message (`1 reply`, `@scout` and `group:` in the thread from the terminal), the block answered as posted; a hundred and one choices not answered as written, naming `decide.most`, refused from the terminal too, and drawn and answered once `decide --set most=150` raised it; at 390 every choice inside the screen, and nothing of a block over anything else at either width.
- `tabsblock.mjs`: a page's tabs block (card 1275): a day's page whose tabs are Notes, News and Markets, written through `mw page make`, drawn in the owner's editor as a row of three tabs, Notes open and the others' words hidden; News pressed; by the keyboard alone the arrows moving without choosing, round from either end, Home and End, Space and Enter choosing, the tab chosen the one Tab reaches; the choice kept after the page is read again; Contents listing the tabs' headings among the page's (Thursday, Notes, Later, News, Markets, After) and an entry for a tab choosing it; print media with no row and every tab one after another under its heading; `/tabs` putting in a block of three that saves itself as plain text, the first block kept as written; for somebody who may only read, the same row, the first tab open, and the Contents entry of a heading inside a hidden tab opening it and bringing the heading into sight; in the owner's editor the Contents entry of `### Later` inside a hidden tab opening it and bringing it into sight at 1280 and at 390; read, the open tab's link mark beside the row, named for it and linking to its section, the link followed afresh opening that tab, at 1280 and at 390; a second page, Friday, at 1280 and at 390 in the editor: two blocks of the same tabs keeping the tab chosen in each apart, after reading again too, tabs inside a tab shown as their code with why and no row, and a question in a tab known by its id in the page (`ship-it-2`), answered there and kept by the daemon (`mw page show`); nothing over anything else or sideways at 1280 and at 390, the row inside the screen; the row never scrolling up and down, no scrollbar beside it, and the open tab's line on the rule under it (card 1484), on Thursday, and on Saturday, a page of twelve tabs read, which scrolls across on a phone, December reached by End and chosen by Enter. Written in place (card 1486): `/tabs` a row of Notes, News and Markets, the caret in Notes, `Bought milk.` typed and saved under `## Notes`; on Sunday (Notes, Articles, Tasks empty) words typed under Notes saved there, Articles written in and each tab keeping its own words as they are switched, undo taking back only what was typed in Articles, the empty Tasks a line to press and write in, Edit as text in the menu of the block's grip, and not at the row, showing the block whole, and two windows writing in Notes and Tasks at once both kept; `## Ideas` and Enter under Articles a tab of its own at once, chosen between Articles and Tasks, with what is typed next, and saved so. Its tabs changed where they stand (card 1529): Articles renamed by a double press and F2, its name written over its tab, Escape leaving it; Goals added by the + after the last tab, moved left by its menu and removed by it from the keyboard; Ideas, which holds words, asked of before it goes; Tasks dragged before Notes, a line showing where it lands; saved so; and the + there on a phone.
- `boxes.mjs`: an article's boxes: an info box with its picture, a series of three pages and a note at the top, read on a wide window (the boxes at the text's right by their boxes, the note over both in italics, the post drawing none of them again, the page it is on marked in the series) and on a phone (the note, then the boxes, above the text); an article with four headings, a note and boxes, by its boxes at 1440 (Contents left, text, boxes right, none over another), 1100 (Contents folded above, boxes beside the text), 900 and a phone's width (note, boxes, folded Contents, text), its Contents listing none of what a box says; a series' link followed to its page, which says it is linked from the first and has its series at its end; a broken info box as its code with its line; for whoever may write, after Edit, the boxes beside the editor and `/info` putting in a starter; nothing fetched elsewhere. Run it with `LOOK="size=largest density=compact"` and `SCHEME=light` too.
- `pagevideo.mjs` (card 1240): videos and sounds attached to a page played on it: a film recorded in the browser (a canvas as WebM) and a WAV attached from the terminal and named in the page's text, read by its writer (the editor) and by somebody who may only read, at 1280 and 390: each film a `<video>` of the attachment's own address with its controls, `preload="metadata"` and nothing playing by itself, no wider than the column, its caption under it, at the side beside the words on a wide window and across on a phone, its length read (readyState of 1 or more) and played muted, its time going on; a film in a table's cell at least 200px wide (or 60% of a phone's width), the table scrolling sideways where it must; the chime an `<audio>` of its address; one never there the line a missing picture is, once brought into view; in the page's Details the Attachments group listing them, nothing over anything, the film pressed opening over the page and playing there; last, a film pasted into the editor attached and played where it was put, captioned by its name; every ask the player made for the film answered with a part (206); nothing fetched elsewhere (`pagevideo-*.png`). `WIDTHS=390` draws the phone's first.
- `pictures.mjs`: pictures in a topic's post and replies (in the drawer's Comments, the topic being an article): pasted, captioned, Side by its box on a wide window and across on a phone, an SVG, a view, a `mermaid` block drawn as an SVG inside the column (drawn again in the other light, Code showing its source, a wide one scrolling sideways in its box at a phone's width) and a broken one as its code with the error line under it, nothing fetched elsewhere. Run it with `SCHEME=light` too.
- `reading.mjs`: a long article read as a paper, at 1440 and a phone's width: a table (headings, rules, right-aligned figures, a pipe and bold in cells, a footnote marker, its link to a page followed), five diagrams (a wide flowchart, a state diagram laid sideways, a gantt of eight weeks, a pie, a mind map of seven branches) each inside its column with its words at 10.5px or more, the gantt scrolling in its box with the edge that has more marked and opened whole by Open and by pressing it, the pie's slices told apart and from the page, the mind map's box fitted to it; Contents in view after 3000px, the section marked; Linked from with the three pages of a series gathered into one folded line that unfolds; Edit and Save after a letter typed and taken back keeping the post byte for byte, the table in the editor as its text; Aa's Typeface (For you, first in the drawer's Details, cards 1221, 1485) Serif on the article's words and headings, kept after a reload and on the phone, Sans again; nothing over anything else, nothing fetched elsewhere. Run it with `LOOK` and `SCHEME=light` too.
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

| Script | What it holds |
|---|---|
| `providers.mjs` | Choosing what an agent runs on, and its model. |
| `modes.mjs` | An agent's approval mode as its program's own, in the dialog that adds one (card 918). |
| `modelpick.mjs` | An agent's model from a stand-in's list whose usual one names a model. |
| `agentrequests.mjs` | Activity's Agent requests and an agent's Asked of it; a column head's tip over the head (cards 1245, 1461). |
| `agents.mjs` | The Members page's Agents tab; bands, permissions, history in the drawer, removal. |
| `teamrow.mjs` | A project's team (cards 1050, 1460): Team in the side panel; each agent naming its row; the counts in the Members drawer's Team, beside Add or invite. |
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
| `appearance.mjs` | Aa's six settings as For you, first in the drawer's Details under the gear at a topic's and a document's head, reached by keyboard too (cards 840, 1221, 1485). |
| `pagewidth.mjs` | Page in For you, first in the drawer's Details (Aa's, cards 1221, 1485). |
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
