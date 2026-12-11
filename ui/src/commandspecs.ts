// The client's commands as they are listed, and the keys the client binds
// to them: the first layer of the keymap (`commands.ts`). What each does is
// `commandlist.ts`, by the same id. A package's commands and keys will be a
// layer of their own between these and the person's (`keymapkept.ts`, `packagedKeys`).
//
// Keys the client answered before there were commands are each here, bound
// as they were heard: Ctrl and K anywhere, the slash for the composer, Alt and
// a figure for the side panel's views. Those a box answers itself (Ctrl and B
// where something is written) are bound `native`: listed, rebindable, and
// left to the box, which is told nothing new. Vim mode's keys in a box are
// Vim's own (`vim.ts`), heard after anything bound in its contexts.

import { CANVAS_COMMANDS, PLAYER_COMMANDS } from './canvascommands.ts';
import type { Binding, CommandSpec, Context } from './commands.ts';
import { SIM_COMMANDS } from './simcommands.ts';
import { CHART_COMMANDS } from './chartcommands.ts';
import { GRAPH_COMMANDS } from './graphcommands.ts';
import { CHANNELS_CALLED } from './sidepanel.ts';

export const COMMANDS: CommandSpec[] = [
  { id: 'palette.show', name: 'Show all commands', context: 'anywhere' },
  { id: 'search.everything', name: 'Search everything', context: 'anywhere' },
  { id: 'search.open', name: 'Search everything, as an editor searches its files', context: 'anywhere' },
  { id: 'search.side', name: 'Search in the side panel', context: 'anywhere' },
  // The box of the side panel shown, the panel shown first where it is folded (card 1165): `views/panelseek.tsx`.
  { id: 'side.seek', name: 'Search this panel', context: 'anywhere' },
  { id: 'side.fold', name: 'Collapse or expand the side panel', context: 'anywhere' },
  // The factory's secrets for whoever manages them, or the environment's in view (card 939, `projectsecrets.tsx`).
  { id: 'secrets.open', name: 'Open secrets', context: 'anywhere' },
  { id: 'secrets.add', name: 'Add a secret', context: 'anywhere' },
  // The rail at the frame's left, its places still reached by their keys and from here (`railshown.ts`).
  { id: 'rail.fold', name: 'Show or hide the rail', context: 'anywhere' },
  // How far apart this page's frames come, shown in a corner and kept a minute at a time (`meter.ts`, card 960).
  { id: 'meter.toggle', name: "Measure this page's frames", context: 'anywhere' },
  { id: 'side.channels', name: `Show ${CHANNELS_CALLED} in the side panel`, context: 'anywhere' },
  { id: 'side.resources', name: 'Show Resources in the side panel', context: 'anywhere' },
  { id: 'side.inbox', name: 'Show the inbox in the side panel', context: 'anywhere' },
  // The notifications, a part of the inbox's panel (`views/noticesside.tsx`; the bell's log before card 1255).
  { id: 'notifications.show', name: 'Show notifications', context: 'anywhere' },
  { id: 'side.packages', name: 'Show Extensions in the side panel', context: 'anywhere' },
  { id: 'side.topics', name: 'Show Pages in the side panel', context: 'anywhere' },
  // The workspace's things and what links them, as a graph (`views/graph.tsx`), also opened from the Pages panel's head.
  { id: 'graph.open', name: 'Open the graph of the workspace', context: 'anywhere' },
  // A project's Blueprints page, which has no line of the side panel (the owner, 2026-12-01): from any page of the project.
  { id: 'blueprints.open', name: 'Open the blueprints of this project', context: 'anywhere' },
  // A tab at the end of the row at the start page, its search taking the keyboard, as the + after the last tab opens (`blanktab.ts`).
  { id: 'tab.new', name: 'New tab', context: 'anywhere' },
  // The start page, which closes as any tab does (a window with none open shows the start screen, `views/startscreen.tsx`).
  { id: 'start.open', name: 'Open the Start page', context: 'anywhere' },
  // The menu of workspaces at the side panel's foot (`views/chosen.tsx`); each workspace's own command is made of the
  // workspaces there are (`spacecommands.ts`, Switch to workspace <name>).
  { id: 'workspace.choose', name: 'Choose a workspace', context: 'anywhere' },
  { id: 'tab.next', name: 'Next tab', context: 'anywhere' },
  { id: 'tab.prev', name: 'Tab before', context: 'anywhere' },
  { id: 'tab.close', name: 'Close tab', context: 'anywhere' },
  // What the row of tabs' Split button did, which is no button now: the mark and the bell stand at the row's end.
  { id: 'tab.split', name: 'Split: show this tab beside the others', context: 'anywhere' },
  { id: 'page.down', name: 'Down the page', context: 'anywhere' },
  { id: 'page.up', name: 'Up the page', context: 'anywhere' },
  { id: 'page.top', name: 'Top of the page', context: 'anywhere' },
  { id: 'page.foot', name: 'Foot of the page', context: 'anywhere' },
  { id: 'shortcuts.show', name: 'Keyboard shortcuts', context: 'anywhere' },
  { id: 'drawer.close', name: 'Close what is open over the page', context: 'anywhere' },
  { id: 'tools.fold', name: 'Collapse or expand the Tools panel', context: 'anywhere' },
  { id: 'tools.back', name: 'Back to what the Tools panel showed before', context: 'anywhere' },
  // A table's, a library's or a board's Settings, the list its head's gear opens beside it (`views/tabledetails.tsx`).
  { id: 'tools.settings', name: 'Settings of this page', context: 'anywhere' },
  // A document's properties, at the top of Details in its tool window (`propsasked.ts`): opened there, or closed.
  { id: 'page.properties', name: 'Properties of this document, in its Details', context: 'anywhere' },
  // The page in front's Design panel, in its drawer, opened or closed (card 1221, `pagedesign.ts`).
  { id: 'page.design', name: 'Design this page: open or close its Design panel', context: 'anywhere' },
  // The Filter and Sort under a table's, a library's or a board's views (`views/viewtune.tsx`), dropped down by the keys.
  { id: 'view.filter', name: 'Filter this view', context: 'anywhere' },
  { id: 'view.sort', name: 'Sort this view', context: 'anywhere' },
  // A view read a page at a time (`views/pagedrows.tsx`): its table's, its band's or its board column's next page.
  { id: 'view.page-next', name: 'Next page of this view', context: 'anywhere' },
  { id: 'view.page-prev', name: 'Page before of this view', context: 'anywhere' },
  // System, the factory's own settings (card 1116; ids kept from when it was called Settings, which keymaps name).
  { id: 'settings.open', name: 'Open System', context: 'anywhere' },
  { id: 'settings.keys', name: 'Open System at Hotkeys', context: 'anywhere' },
  // What the ? at the top right said of the install, which is System › Version now (card 1116).
  { id: 'system.version', name: 'Open System at Version', context: 'anywhere' },
  { id: 'elevation.end', name: 'End elevated access', context: 'anywhere' },
  // A project's setting, for the project of the page in front (`views/visualsetting.tsx`).
  { id: 'visuals.picked', name: 'Visuals picked as a page is written', context: 'anywhere' },
  { id: 'colour.light', name: 'Colour: light', context: 'anywhere' },
  { id: 'colour.dark', name: 'Colour: dark', context: 'anywhere' },
  { id: 'colour.automatic', name: 'Colour: as the system asks', context: 'anywhere' },
  { id: 'composer.focus', name: 'Write a message', context: 'anywhere' },
  { id: 'vim.toggle', name: 'Vim mode: turn on or off', context: 'anywhere' },
  { id: 'vim.normal', name: 'Vim: back to Normal mode', context: 'editor', bindIn: 'vim_insert' },
  // Between the panes of the frame (`panekeys.ts`): the rail, the side panel, the tabs, the page and the drawer.
  { id: 'pane.left', name: 'Go to the pane on the left', context: 'anywhere' },
  { id: 'pane.down', name: 'Go to the pane below', context: 'anywhere' },
  { id: 'pane.up', name: 'Go to the pane above', context: 'anywhere' },
  { id: 'pane.right', name: 'Go to the pane on the right', context: 'anywhere' },
  { id: 'pane.next', name: 'Go to the next pane', context: 'anywhere' },
  { id: 'pane.prev', name: 'Go to the pane before', context: 'anywhere' },
  { id: 'pane.page', name: 'Go to the page', context: 'anywhere' },
  { id: 'drawer.focus', name: 'Go to the drawer', context: 'anywhere' },
  { id: 'drawer.tab-next', name: 'The next tab of the drawer', context: 'drawer' },
  { id: 'drawer.tab-prev', name: 'The tab of the drawer before', context: 'drawer' },
  // A tree of the side panel (`treekeys.ts`), where one of its lines has the keyboard.
  { id: 'tree.down', name: 'The line below in the tree', context: 'tree' },
  { id: 'tree.up', name: 'The line above in the tree', context: 'tree' },
  { id: 'tree.open', name: 'Unfold the line, go into it, or open it', context: 'tree' },
  { id: 'tree.fold', name: 'Fold the line, or go to the line it is under', context: 'tree' },
  { id: 'tree.press', name: 'Open what the line names, or fold it', context: 'tree' },
  { id: 'tree.beside', name: 'Open what the line names beside the page', context: 'tree' },
  { id: 'tree.top', name: 'The first line of the tree', context: 'tree' },
  { id: 'tree.end', name: 'The last line of the tree', context: 'tree' },
  { id: 'tree.menu', name: 'What can be done with the line', context: 'tree' },
  // A message of a channel or a thread (`messagekeys.ts`), where it or one of its actions has the keyboard.
  { id: 'message.down', name: 'The message below', context: 'message' },
  { id: 'message.up', name: 'The message above', context: 'message' },
  { id: 'message.top', name: 'The first message drawn', context: 'message' },
  { id: 'message.end', name: 'The last message drawn', context: 'message' },
  { id: 'message.thread', name: 'Reply to the message in its thread', context: 'message' },
  { id: 'message.save', name: 'Save the message for later, or remove it from Saved', context: 'message' },
  { id: 'message.pin', name: 'Pin the message to the channel, or unpin it', context: 'message' },
  // A line of the inbox, or of Saved, where it or one of its actions has the keyboard (card 992).
  { id: 'inbox.save', name: 'Save the inbox line for later, or remove it from Saved', context: 'side' },
  { id: 'card.new', name: 'Add a card', context: 'board' },
  // A board (`views/boardkeys.tsx`): from card to card, and what is done to the cards.
  { id: 'board.down', name: 'The card below', context: 'board' },
  { id: 'board.up', name: 'The card above', context: 'board' },
  { id: 'board.left', name: 'The column on the left', context: 'board' },
  { id: 'board.right', name: 'The column on the right', context: 'board' },
  { id: 'board.top', name: 'The first card of the column', context: 'board' },
  { id: 'board.end', name: 'The last card of the column', context: 'board' },
  { id: 'board.move', name: 'Move the card to a column', context: 'board' },
  { id: 'board.give', name: 'Give the card to somebody', context: 'board' },
  { id: 'board.pick', name: 'Choose the card among several', context: 'board' },
  { id: 'board.unpick', name: 'Choose no cards', context: 'board' },
  { id: 'board.search', name: 'Search the board', context: 'board' },
  // A table (`gridkeys.ts`): from cell to cell.
  { id: 'table.down', name: 'The cell below', context: 'table' },
  { id: 'table.up', name: 'The cell above', context: 'table' },
  { id: 'table.left', name: 'The cell on the left', context: 'table' },
  { id: 'table.right', name: 'The cell on the right', context: 'table' },
  { id: 'table.next', name: 'The next cell', context: 'table' },
  { id: 'table.prev', name: 'The cell before', context: 'table' },
  { id: 'table.edit', name: 'Change the cell', context: 'table' },
  { id: 'table.open', name: 'Open the row', context: 'table' },
  { id: 'card.open', name: 'Open the card', context: 'card' },
  { id: 'format.bold', name: 'Bold', context: 'selection', bindIn: 'editor' },
  { id: 'format.italic', name: 'Italic', context: 'selection', bindIn: 'editor' },
  { id: 'format.underline', name: 'Underline', context: 'selection', bindIn: 'editor' },
  { id: 'format.strike', name: 'Strikethrough', context: 'selection', bindIn: 'editor' },
  { id: 'format.code', name: 'Code', context: 'selection', bindIn: 'editor' },
  { id: 'format.link', name: 'Link', context: 'selection', bindIn: 'editor' },
  { id: 'format.numbers', name: 'Numbered list', context: 'selection', bindIn: 'editor' },
  { id: 'format.bullets', name: 'Bulleted list', context: 'selection', bindIn: 'editor' },
  { id: 'format.todo', name: 'To-do list', context: 'selection', bindIn: 'editor' },
  { id: 'format.quote', name: 'Quotation', context: 'selection', bindIn: 'editor' },
  { id: 'format.block', name: 'Block of code', context: 'selection', bindIn: 'editor' },
  { id: 'format.text', name: 'Turn into text', context: 'selection', bindIn: 'editor' },
  { id: 'format.h1', name: 'Turn into heading 1', context: 'selection', bindIn: 'editor' },
  { id: 'format.h2', name: 'Turn into heading 2', context: 'selection', bindIn: 'editor' },
  { id: 'format.h3', name: 'Turn into heading 3', context: 'selection', bindIn: 'editor' },
  { id: 'comment.add', name: 'Comment on the words chosen', context: 'selection', bindIn: 'editor' },
  // An agent's turn, so no key of its own: bound in System › Hotkeys, in Vim's Visual mode too (`vim_visual`).
  { id: 'topic.visualise', name: 'Simulate the words chosen', context: 'selection', bindIn: 'editor' },
  { id: 'format.tools', name: 'Go to the tools of what is being written', context: 'editor' },
  // A table, a diagram or a box drawn in a page's editor shows its text only when asked (`write/drawn.ts`).
  { id: 'block.text', name: 'Edit the table, diagram or box here as text, or draw it again', context: 'editor' },
  // Offered while running blocks is on (`coderun.ts`): the block the cursor is in, run as Run under it runs it.
  { id: 'code.run', name: 'Run the block of code', context: 'editor' },
  // A comment that asks an agent, so no key of its own either: bound in System › Hotkeys, Vim's Visual mode too.
  // The thread that has the keyboard, or the card being written in a page's margin (`threadfoldkept.ts`).
  { id: 'comment.fold', name: 'Fold or unfold the comments here', context: 'anywhere' },
  // A design canvas's, each from its one list (`canvascommands.ts`).
  ...CANVAS_COMMANDS.map((command): CommandSpec => ({ id: command.id, name: command.title, context: 'canvas' })),
  // The player a prototype's flow is played in, from its one list too.
  ...PLAYER_COMMANDS.map((command): CommandSpec => ({ id: command.id, name: command.title, context: 'player' })),
  // A page's visuals and simulations (`simframes.ts`): from one to the next on the page, as Vim's `]` motions go, and each
  // played where the keyboard is on it, from its one list too (`simcommands.ts`).
  { id: 'visual.next', name: 'The next visual or simulation on the page', context: 'page' },
  { id: 'visual.prev', name: 'The visual or simulation on the page before', context: 'page' },
  // The outside link that has the keyboard, or that the caret is in (card 1019, `linksopen.ts`).
  { id: 'link.beside', name: 'Open the link beside the page', context: 'page' },
  { id: 'link.browser', name: 'Open the link in a browser tab', context: 'page' },
  ...SIM_COMMANDS.map((command): CommandSpec => ({ id: command.id, name: command.title, context: 'visual' })),
  // A workspace's graph, where the keyboard is on it (`graphcommands.ts`).
  ...GRAPH_COMMANDS.map((command): CommandSpec => ({ id: command.id, name: command.title, context: 'graph' })),
  // A chart's, where the keyboard is on its plot: the graph's context, whose zooms it shares (`chartcommands.ts`).
  ...CHART_COMMANDS.map((command): CommandSpec => ({ id: command.id, name: command.title, context: 'graph' })),
];

const bind = (context: Context, keys: string, command: string, more: Partial<Binding> = {}): Binding => ({ keys, command, context, layer: 'client', ...more });
/** A box answers these itself; where one does not, the command is run on it. */
const boxed = (keys: string, command: string) => bind('editor', keys, command, { native: true, orRun: true });

export const CLIENT_KEYS: Binding[] = [
  bind('anywhere', 'mod+shift+p', 'palette.show'),
  bind('anywhere', 'f1', 'palette.show'),
  bind('anywhere', 'mod+k', 'search.everything'),
  bind('anywhere', 'mod+shift+f', 'search.open'),
  bind('anywhere', 'mod+\\', 'side.fold'),
  // The panel at the right as the side panel at the left, Shift held.
  bind('anywhere', 'mod+shift+\\', 'tools.fold'),
  // The rail beside the side panel, Alt held: Shift is the Tools panel's already.
  bind('anywhere', 'mod+alt+\\', 'rail.fold'),
  // A page turned as a reader's Page Down and Page Up go down and up one, Alt held.
  bind('anywhere', 'alt+pagedown', 'view.page-next'),
  bind('anywhere', 'alt+pageup', 'view.page-prev'),
  // Alt and a number, the rail's places from its top (`RAIL` in `shortcuts.ts`).
  bind('anywhere', 'alt+1', 'side.channels'),
  bind('anywhere', 'alt+2', 'side.topics'),
  bind('anywhere', 'alt+3', 'side.resources'),
  bind('anywhere', 'alt+4', 'side.inbox'),
  bind('anywhere', 'alt+5', 'search.side'),
  bind('anywhere', 'alt+6', 'side.packages'),
  // With the side panel's views, Alt held: the slash alone is the composer's, and a board's search on a board.
  bind('anywhere', 'alt+/', 'side.seek'),
  // The keys with `>` and `<` on them, which a browser leaves to the page; and as a browser and GTK turn their own tabs.
  // As a browser opens its own new tab: in the desktop window alone, a browser keeping the keys for its own.
  bind('anywhere', 'mod+t', 'tab.new', { desktop: true }),
  bind('anywhere', 'ctrl+.', 'tab.next', { desktop: true }),
  bind('anywhere', 'ctrl+shift+.', 'tab.next', { desktop: true }),
  bind('anywhere', 'ctrl+tab', 'tab.next', { desktop: true }),
  bind('anywhere', 'ctrl+pagedown', 'tab.next'),
  bind('anywhere', 'ctrl+,', 'tab.prev', { desktop: true }),
  bind('anywhere', 'ctrl+shift+,', 'tab.prev', { desktop: true }),
  bind('anywhere', 'ctrl+shift+tab', 'tab.prev', { desktop: true }),
  bind('anywhere', 'ctrl+pageup', 'tab.prev'),
  // With Alt, everywhere: a browser keeps Ctrl+W for its own tab, and the desktop window has Ctrl+W begin the keys that
  // go between panes (below).
  bind('anywhere', 'alt+w', 'tab.close'),
  // A letter is never typed with Ctrl and Shift held, so these move the page wherever the keyboard is.
  bind('anywhere', 'ctrl+shift+j', 'page.down'),
  bind('anywhere', 'ctrl+shift+k', 'page.up'),
  bind('anywhere', 'mod+shift+/', 'shortcuts.show'),
  bind('anywhere', 'escape', 'drawer.close'),
  // Each place with a way back answers it, never while something is typed (`views/backline.tsx`).
  bind('anywhere', 'alt+left', 'tools.back', { native: true }),
  // From wherever the keyboard is, the side panel too, so long as nothing is being typed (`resolve`).
  bind('anywhere', '/', 'composer.focus'),
  bind('card', 'enter', 'card.open', { native: true }),
  // Not Ctrl and Enter, with which the editor leaves a block of code.
  bind('editor', 'mod+shift+enter', 'code.run'),
  boxed('mod+b', 'format.bold'),
  boxed('mod+i', 'format.italic'),
  boxed('mod+u', 'format.underline'),
  boxed('mod+shift+x', 'format.strike'),
  // A document's Code is Ctrl and E, a message's Ctrl, Shift and C: each box answers its own, and the other is run on it.
  boxed('mod+e', 'format.code'),
  boxed('mod+shift+c', 'format.code'),
  boxed('mod+shift+u', 'format.link'),
  boxed('mod+shift+7', 'format.numbers'),
  boxed('mod+shift+8', 'format.bullets'),
  boxed('mod+shift+9', 'format.quote'),
  boxed('mod+alt+shift+c', 'format.block'),
  // Vim mode's, heard only while it is on (`vimkeys.ts`): outside a box written in, j and k move the page as Ctrl,
  // Shift and J or K do, and `:` lists the commands, there and in a box in Normal or Visual mode.
  bind('vim', 'j', 'page.down'),
  bind('vim', 'k', 'page.up'),
  bind('vim', 'g g', 'page.top'),
  bind('vim', 'shift+g', 'page.foot'),
  bind('vim', 'shift+;', 'palette.show'),
  bind('vim_normal', 'shift+;', 'palette.show'),
  bind('vim_visual', 'shift+;', 'palette.show'),
  // Between the panes: Vim's keys for its windows, which a browser keeps for closing its tab (so the window's alone), and F6 as a
  // browser goes round its own parts. Escape in the drawer closes it, and the page has the keyboard back (`drawer.close`).
  bind('anywhere', 'ctrl+w h', 'pane.left', { desktop: true }),
  bind('anywhere', 'ctrl+w j', 'pane.down', { desktop: true }),
  bind('anywhere', 'ctrl+w k', 'pane.up', { desktop: true }),
  bind('anywhere', 'ctrl+w l', 'pane.right', { desktop: true }),
  bind('anywhere', 'ctrl+w w', 'pane.next', { desktop: true }),
  bind('anywhere', 'f6', 'pane.next'),
  bind('anywhere', 'shift+f6', 'pane.prev'),
  bind('anywhere', 'alt+shift+d', 'drawer.focus'),
  bind('anywhere', 'alt+shift+p', 'pane.page'),
  bind('anywhere', 'alt+shift+n', 'notifications.show'),
  bind('anywhere', 'alt+shift+s', 'tab.split', { desktop: true }),
  // Beside Alt, Shift and the drawer's, the page's and the notifications' keys; taken by no browser, no system the client
  // runs on, and no other context here (card 783). W for workspace, H for home: the Start page.
  bind('anywhere', 'alt+shift+w', 'workspace.choose'),
  bind('anywhere', 'alt+shift+h', 'start.open'),
  // R for what is at the page's right: no browser keeps it, and nothing here had it.
  bind('anywhere', 'alt+shift+r', 'page.properties'),
  bind('anywhere', 'alt+shift+b', 'page.design'),
  bind('drawer', 'ctrl+pagedown', 'drawer.tab-next'),
  bind('drawer', 'ctrl+pageup', 'drawer.tab-prev'),
  // Where typing is not expected (a tree, a board, a table's cells) the letters are bound beside the arrows, as Vim's; never
  // in a box. Bound after Vim's own, so that of the same keys these are heard there.
  bind('tree', 'down', 'tree.down'),
  bind('tree', 'j', 'tree.down'),
  bind('tree', 'up', 'tree.up'),
  bind('tree', 'k', 'tree.up'),
  bind('tree', 'right', 'tree.open'),
  bind('tree', 'l', 'tree.open'),
  bind('tree', 'left', 'tree.fold'),
  bind('tree', 'h', 'tree.fold'),
  bind('tree', 'enter', 'tree.press', { native: true }),
  bind('tree', 'o', 'tree.beside'),
  bind('tree', 'home', 'tree.top'),
  bind('tree', 'g g', 'tree.top'),
  bind('tree', 'end', 'tree.end'),
  bind('tree', 'shift+g', 'tree.end'),
  bind('tree', 'shift+f10', 'tree.menu'),
  bind('message', 'down', 'message.down'),
  bind('message', 'j', 'message.down'),
  bind('message', 'up', 'message.up'),
  bind('message', 'k', 'message.up'),
  bind('message', 'home', 'message.top'),
  bind('message', 'g g', 'message.top'),
  bind('message', 'end', 'message.end'),
  bind('message', 'shift+g', 'message.end'),
  bind('message', 'r', 'message.thread'),
  bind('message', 's', 'message.save'),
  bind('message', 'p', 'message.pin'),
  bind('side', 's', 'inbox.save'),
  bind('board', 'down', 'board.down'),
  bind('board', 'j', 'board.down'),
  bind('board', 'up', 'board.up'),
  bind('board', 'k', 'board.up'),
  bind('board', 'left', 'board.left'),
  bind('board', 'h', 'board.left'),
  bind('board', 'right', 'board.right'),
  bind('board', 'l', 'board.right'),
  bind('board', 'home', 'board.top'),
  bind('board', 'g g', 'board.top'),
  bind('board', 'end', 'board.end'),
  bind('board', 'shift+g', 'board.end'),
  bind('board', 'm', 'board.move'),
  bind('board', 'a', 'board.give'),
  bind('board', 'x', 'board.pick'),
  bind('board', 'escape', 'board.unpick'),
  bind('board', '/', 'board.search'),
  bind('table', 'down', 'table.down'),
  bind('table', 'j', 'table.down'),
  bind('table', 'up', 'table.up'),
  bind('table', 'k', 'table.up'),
  bind('table', 'left', 'table.left'),
  bind('table', 'h', 'table.left'),
  bind('table', 'right', 'table.right'),
  bind('table', 'l', 'table.right'),
  bind('table', 'tab', 'table.next'),
  bind('table', 'shift+tab', 'table.prev'),
  bind('table', 'f2', 'table.edit'),
  // A cell's button answers Enter itself, as it answers a press.
  bind('table', 'enter', 'table.edit', { native: true }),
  bind('table', 'mod+enter', 'table.open'),
  // Google Docs' keys; a document's editor answers them itself (`write/formatbar.ts`).
  boxed('mod+alt+m', 'comment.add'),
  // A box of a form goes to its own tools by it too (`writebox.tsx`), the same ones.
  bind('editor', 'alt+f10', 'format.tools'),
  bind('editor', 'mod+shift+e', 'block.text'),
  // A design canvas's keys, heard where the keyboard is on it and nothing is being typed (`keyed.ts`).
  ...CANVAS_COMMANDS.flatMap((command) => command.keys.map((keys) => bind('canvas', keys, command.id))),
  // The player's, heard where the keyboard is on it, after the prototype's own keys.
  ...PLAYER_COMMANDS.flatMap((command) => command.keys.map((keys) => bind('player', keys, command.id))),
  // Vim's: outside a box and in one in Normal mode; with Vim off they are bound by whoever wants them (System › Hotkeys).
  bind('page', 'alt+enter', 'link.beside'),
  bind('page', 'alt+shift+enter', 'link.browser'),
  bind('vim', '] v', 'visual.next'),
  bind('vim', '[ v', 'visual.prev'),
  bind('vim_normal', '] v', 'visual.next'),
  bind('vim_normal', '[ v', 'visual.prev'),
  // A visual's or a simulation's, heard where the keyboard is on it (not on a button of it, which answers its own keys).
  ...SIM_COMMANDS.flatMap((command) => command.keys.map((keys) => bind('visual', keys, command.id))),
  // A graph's, heard where the keyboard is on its stage (not in its filter or on its buttons).
  ...GRAPH_COMMANDS.flatMap((command) => command.keys.map((keys) => bind('graph', keys, command.id))),
  ...CHART_COMMANDS.flatMap((command) => command.keys.map((keys) => bind('graph', keys, command.id))),
];

/** Keys a box answers as it is typed in, which are no commands: listed by the shortcuts, and not rebound. */
export const BOX_KEYS: { title: string; rows: { does: string; keys: string }[] }[] = [
  {
    title: 'Writing a message',
    rows: [
      { does: 'Send', keys: 'enter' },
      { does: 'A new line, or the next item of a list', keys: 'shift+enter' },
      { does: 'Mention someone', keys: '@' },
      { does: 'Mark another of the names offered', keys: 'up' },
      { does: 'Take the name that is marked', keys: 'tab' },
    ],
  },
  {
    title: 'A file, as text',
    rows: [
      { does: 'Save', keys: 'mod+s' },
      { does: 'Find in the text', keys: 'mod+f' },
      { does: 'The next match, and with Shift the one before', keys: 'f3' },
      { does: 'Find and replace, where the text may be changed', keys: 'mod+alt+f' },
      { does: 'What can go here', keys: 'ctrl+space' },
      { does: 'Undo', keys: 'mod+z' },
      { does: 'Redo', keys: 'mod+shift+z' },
      { does: 'Further in', keys: 'tab' },
      { does: 'Back out', keys: 'shift+tab' },
    ],
  },
  {
    title: 'A document, as blocks',
    rows: [
      { does: 'Save', keys: 'mod+s' },
      { does: 'Undo', keys: 'mod+z' },
      { does: 'Redo', keys: 'mod+shift+z' },
      { does: 'Another kind of block', keys: '/' },
      { does: 'A new line in the same block', keys: 'shift+enter' },
      { does: 'A list item further in', keys: 'tab' },
      { does: 'A list item back out', keys: 'shift+tab' },
    ],
  },
  {
    title: 'Choosing from options',
    rows: [
      { does: 'Mark another option', keys: 'down' },
      { does: 'Choose the one marked, or make what was typed', keys: 'enter' },
      { does: 'Move the one marked in the order', keys: 'alt+down' },
      { does: 'Take out the last one chosen', keys: 'backspace' },
    ],
  },
];
