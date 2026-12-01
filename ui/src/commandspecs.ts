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
import { CHANNELS_CALLED } from './sidepanel.ts';

export const COMMANDS: CommandSpec[] = [
  { id: 'palette.show', name: 'Show all commands', context: 'anywhere' },
  { id: 'search.everything', name: 'Search everything', context: 'anywhere' },
  { id: 'search.open', name: 'Search everything, as an editor searches its files', context: 'anywhere' },
  { id: 'search.side', name: 'Search in the side panel', context: 'anywhere' },
  { id: 'side.fold', name: 'Collapse or expand the side panel', context: 'anywhere' },
  { id: 'side.channels', name: `Show ${CHANNELS_CALLED} in the side panel`, context: 'anywhere' },
  { id: 'side.resources', name: 'Show Resources in the side panel', context: 'anywhere' },
  { id: 'side.inbox', name: 'Show the inbox in the side panel', context: 'anywhere' },
  { id: 'side.packages', name: 'Show Packages in the side panel', context: 'anywhere' },
  { id: 'side.topics', name: 'Show Topics in the side panel', context: 'anywhere' },
  { id: 'tab.next', name: 'Next tab', context: 'anywhere' },
  { id: 'tab.prev', name: 'Tab before', context: 'anywhere' },
  { id: 'page.down', name: 'Down the page', context: 'anywhere' },
  { id: 'page.up', name: 'Up the page', context: 'anywhere' },
  { id: 'page.top', name: 'Top of the page', context: 'anywhere' },
  { id: 'page.foot', name: 'Foot of the page', context: 'anywhere' },
  { id: 'shortcuts.show', name: 'Keyboard shortcuts', context: 'anywhere' },
  { id: 'drawer.close', name: 'Close what is open over the page', context: 'anywhere' },
  { id: 'tools.back', name: 'Back to what the Tools panel showed before', context: 'anywhere' },
  { id: 'settings.open', name: 'Open Settings', context: 'anywhere' },
  { id: 'settings.keys', name: 'Open Settings at Keys', context: 'anywhere' },
  { id: 'colour.light', name: 'Colour: light', context: 'anywhere' },
  { id: 'colour.dark', name: 'Colour: dark', context: 'anywhere' },
  { id: 'colour.automatic', name: 'Colour: as the system asks', context: 'anywhere' },
  { id: 'composer.focus', name: 'Write a message', context: 'anywhere' },
  { id: 'vim.toggle', name: 'Vim mode: turn on or off', context: 'anywhere' },
  { id: 'vim.normal', name: 'Vim: back to Normal mode', context: 'editor', bindIn: 'vim_insert' },
  { id: 'card.new', name: 'Add a card', context: 'board' },
  { id: 'card.open', name: 'Open the card', context: 'card' },
  { id: 'format.bold', name: 'Bold', context: 'selection', bindIn: 'editor' },
  { id: 'format.italic', name: 'Italic', context: 'selection', bindIn: 'editor' },
  { id: 'format.underline', name: 'Underline', context: 'selection', bindIn: 'editor' },
  { id: 'format.strike', name: 'Strikethrough', context: 'selection', bindIn: 'editor' },
  { id: 'format.code', name: 'Code', context: 'selection', bindIn: 'editor' },
  { id: 'format.link', name: 'Link', context: 'selection', bindIn: 'editor' },
  { id: 'format.numbers', name: 'Numbered list', context: 'selection', bindIn: 'editor' },
  { id: 'format.bullets', name: 'Bulleted list', context: 'selection', bindIn: 'editor' },
  { id: 'format.quote', name: 'Quotation', context: 'selection', bindIn: 'editor' },
  { id: 'format.block', name: 'Block of code', context: 'selection', bindIn: 'editor' },
  { id: 'format.text', name: 'Turn into text', context: 'selection', bindIn: 'editor' },
  { id: 'format.h1', name: 'Turn into heading 1', context: 'selection', bindIn: 'editor' },
  { id: 'format.h2', name: 'Turn into heading 2', context: 'selection', bindIn: 'editor' },
  { id: 'format.h3', name: 'Turn into heading 3', context: 'selection', bindIn: 'editor' },
  { id: 'comment.add', name: 'Comment on the words chosen', context: 'selection', bindIn: 'editor' },
  // An agent's turn, so no key of its own: bound in Settings › Keys, in Vim's Visual mode too (`vim_visual`).
  { id: 'topic.visualise', name: 'Visualise the words chosen', context: 'selection', bindIn: 'editor' },
  // A design canvas's, each from its one list (`canvascommands.ts`).
  ...CANVAS_COMMANDS.map((command): CommandSpec => ({ id: command.id, name: command.title, context: 'canvas' })),
  // The player a prototype's flow is played in, from its one list too.
  ...PLAYER_COMMANDS.map((command): CommandSpec => ({ id: command.id, name: command.title, context: 'player' })),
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
  bind('anywhere', 'alt+1', 'side.channels'),
  bind('anywhere', 'alt+2', 'side.resources'),
  bind('anywhere', 'alt+3', 'side.inbox'),
  bind('anywhere', 'alt+4', 'side.packages'),
  bind('anywhere', 'alt+5', 'side.topics'),
  // The keys with `>` and `<` on them, which a browser leaves to the page; and as a browser and GTK turn their own tabs.
  bind('anywhere', 'ctrl+.', 'tab.next', { desktop: true }),
  bind('anywhere', 'ctrl+shift+.', 'tab.next', { desktop: true }),
  bind('anywhere', 'ctrl+tab', 'tab.next', { desktop: true }),
  bind('anywhere', 'ctrl+pagedown', 'tab.next'),
  bind('anywhere', 'ctrl+,', 'tab.prev', { desktop: true }),
  bind('anywhere', 'ctrl+shift+,', 'tab.prev', { desktop: true }),
  bind('anywhere', 'ctrl+shift+tab', 'tab.prev', { desktop: true }),
  bind('anywhere', 'ctrl+pageup', 'tab.prev'),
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
  // Google Docs' keys; a document's editor answers them itself (`write/formatbar.ts`).
  boxed('mod+alt+m', 'comment.add'),
  // A design canvas's keys, heard where the keyboard is on it and nothing is being typed (`keyed.ts`).
  ...CANVAS_COMMANDS.flatMap((command) => command.keys.map((keys) => bind('canvas', keys, command.id))),
  // The player's, heard where the keyboard is on it, after the prototype's own keys.
  ...PLAYER_COMMANDS.flatMap((command) => command.keys.map((keys) => bind('player', keys, command.id))),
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
