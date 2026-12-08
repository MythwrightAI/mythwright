// Every action of a design canvas, by its name as a command
// (`canvas.zoom-in`), with what it is called and the keys the client binds
// to it, as the keymap writes keys (`commands.ts`): the one list of them.
// The factory's command registry takes it up whole in the `canvas` context
// (`commandspecs.ts`), so that each is in the palette, in the shortcuts and
// in System › Hotkeys to be bound again, and a key pressed on the canvas is
// heard by the keymap like any other (`keyed.ts`). The canvas does each by
// its name (`views/designcanvas.tsx`, `act`); nothing else here knows how.

export interface CanvasCommand {
  id: string;
  title: string;
  /** The keys the client binds to it in the canvas, as they are kept (`mod+z`, `shift+1`). */
  keys: string[];
}

const c = (id: string, title: string, ...keys: string[]): CanvasCommand => ({ id, title, keys });

export const CANVAS_COMMANDS: CanvasCommand[] = [
  // `+` is typed with Shift on most keyboards and by itself on a keypad; `_` is Shift and `-`.
  c('canvas.zoom-in', 'Zoom in', 'shift+plus', 'plus', '='),
  c('canvas.zoom-out', 'Zoom out', '-', 'shift+-'),
  c('canvas.zoom-fit', 'Zoom to fit', 'shift+1'),
  c('canvas.zoom-selection', 'Zoom to selection', 'shift+2'),
  c('canvas.zoom-actual', 'Zoom to 100%', 'shift+0'),
  c('canvas.left', 'Move the selection left, or the view', 'left'),
  c('canvas.right', 'Move the selection right, or the view', 'right'),
  c('canvas.up', 'Move the selection up, or the view', 'up'),
  c('canvas.down', 'Move the selection down, or the view', 'down'),
  c('canvas.left-far', 'Move the selection ten left, or the view further', 'shift+left'),
  c('canvas.right-far', 'Move the selection ten right, or the view further', 'shift+right'),
  c('canvas.up-far', 'Move the selection ten up, or the view further', 'shift+up'),
  c('canvas.down-far', 'Move the selection ten down, or the view further', 'shift+down'),
  c('canvas.next-frame', 'Select the next frame', 'alt+right'),
  c('canvas.previous-frame', 'Select the frame before', 'alt+left'),
  c('canvas.deselect', 'Select nothing', 'escape'),
  c('canvas.remove', 'Take away what is selected: its nodes, or the frame', 'delete', 'backspace'),
  c('canvas.next-page', 'The next page of the canvas', 'pagedown'),
  c('canvas.previous-page', 'The page of the canvas before', 'pageup'),
  c('canvas.add-phone', 'Add a phone screen', 'alt+1'),
  c('canvas.add-tablet', 'Add a tablet screen', 'alt+2'),
  c('canvas.add-desktop', 'Add a desktop screen', 'alt+3'),
  c('canvas.add-page', 'Add a page to the canvas', 'alt+n'),
  c('canvas.add-breakpoints', 'Frame the selected screen at each breakpoint, side by side', 'alt+b'),
  c('canvas.toggle-minimap', 'Show or hide the minimap', 'alt+m'),
  c('canvas.toggle-theme', 'Draw the frames in light or dark', 'alt+d'),
  c('canvas.focus-layers', 'Go to the layers', 'alt+l'),
  // What the visual editor does to the nodes of a frame (`views/designedit.tsx`).
  c('design.undo', 'Undo the last edit of the design', 'mod+z'),
  c('design.redo', 'Redo the edit of the design undone', 'mod+shift+z', 'mod+y'),
  c('design.copy', 'Copy the selected nodes', 'mod+c'),
  c('design.cut', 'Cut the selected nodes', 'mod+x'),
  c('design.paste', 'Paste the nodes copied', 'mod+v'),
  c('design.duplicate', 'Duplicate the selected nodes', 'mod+d'),
  c('design.select-child', 'Select inside, or write the selected text', 'enter'),
  c('design.select-parent', 'Select the parent', 'shift+enter'),
  c('design.next-sibling', 'Select the next node beside it', 'alt+down'),
  c('design.previous-sibling', 'Select the node before it', 'alt+up'),
  c('design.edit-text', 'Write the selected text in place', 'f2'),
  c('design.insert-frame', 'Put in a frame', 'alt+f'),
  c('design.insert-text', 'Put in a text', 'alt+t'),
  c('design.insert-image', 'Put in an image', 'alt+i'),
  c('design.focus-insert', 'Go to what can be put in, the components among it', 'alt+c'),
  c('design.focus-inspector', 'Go to the inspector', 'alt+e'),
  // Auto layout first (card 910, C10): flow is the default, placing at a point asked for by name. Shift+A wraps, as
  // Figma's does; Remove auto layout is not Figma's Alt+Shift+A, which asks the designer here.
  c('design.wrap', 'Wrap the selection in auto layout', 'shift+a'),
  c('design.unwrap', "Remove auto layout: the frame's children in its place", 'mod+alt+shift+a'),
  c('design.place-freely', 'Place the selection freely, where it is drawn', 'alt+shift+f'),
  c('design.place-in-flow', 'Put the selection back in flow', 'alt+shift+l'),
  c('design.stack-here', 'Stack the row here, at this breakpoint alone', 'alt+shift+s'),
  // Components and their instances (D4), with Figma's keys where it has them.
  c('design.create-component', 'Create a component from the selection', 'mod+alt+k'),
  c('design.detach', 'Detach the instance into plain nodes', 'mod+alt+b'),
  c('design.go-to-main', 'Go to the main component', 'alt+g'),
  c('design.reset-overrides', 'Reset every override of the instance', 'alt+r'),
  // Prototypes (D5): what a node does as the design is played, flows, and Play, with Figma's keys where it has them.
  c('canvas.toggle-prototype', "Show the prototype: its connections on the canvas, and the inspector's Prototype tab", 'alt+p'),
  c('design.add-interaction', 'Add an interaction to the selected node', 'alt+a'),
  c('canvas.add-flow', 'Make the selected frame the start of a flow', 'alt+s'),
  c('canvas.play', 'Play the flow of the selected frame, or the first', 'mod+alt+enter'),
  // The project's designer (D6, `std/design`): asked for screens, or for a change to what is selected.
  c('design.ask', 'Ask the designer…', 'alt+shift+a'),
  c('design.change-selection', 'Change selection with the designer…', 'alt+shift+c'),
  // The site made of the screens (D7): drawn live by the factory, and published as plain files.
  c('design.preview-site', 'Open the live preview of the site', 'mod+alt+o'),
  c('design.publish', "Publish the site into the project's site folder", 'mod+alt+p'),
  // Designing together (D8), with Figma's keys where it has them: C comments, Shift+C shows the comments.
  c('design.comment', 'Comment: pin a comment to a spot of a frame', 'c'),
  c('canvas.toggle-comments', 'Show or hide the comments of the design', 'shift+c'),
  c('canvas.toggle-versions', "Show the design's history and versions", 'mod+alt+h'),
  c('design.name-version', 'Name the design as it is a version…', 'mod+alt+s'),
];

/**
 * Every action of the player a flow is played in (`views/designplayer.tsx`),
 * taken up whole in the `player` context, as the canvas's are in `canvas`:
 * heard where the keyboard is on the player, after what the prototype's own
 * keys do (an interaction on Escape is the prototype's first).
 */
export const PLAYER_COMMANDS: CanvasCommand[] = [
  c('player.restart', 'Start the flow again', 'alt+r'),
  c('player.back', 'Back: close the overlay, or go to the screen before', 'backspace'),
  c('player.close', 'Stop playing, back to the canvas', 'escape'),
  c('player.phone', "Play at a phone's size", 'alt+1'),
  c('player.tablet', "Play at a tablet's size", 'alt+2'),
  c('player.desktop', "Play at a desktop's size", 'alt+3'),
  c('player.next-screen', 'Go to the next screen of the flow', 'pagedown'),
  c('player.previous-screen', 'Go to the screen of the flow before', 'pageup'),
  c('player.next-flow', 'Play the next flow', 'alt+down'),
  c('player.previous-flow', 'Play the flow before', 'alt+up'),
  c('player.toggle-theme', 'Play in light or dark', 'alt+d'),
  c('player.focus-screens', "Go to the list of the flow's screens", 'alt+l'),
  c('player.new-tab', 'Play the flow in a tab of its own', 'alt+o'),
];

/** A command by its name: the canvas's or the player's. */
export const commandNamed = (id: string): CanvasCommand | undefined => CANVAS_COMMANDS.find((command) => command.id === id) ?? PLAYER_COMMANDS.find((command) => command.id === id);

/** What a canvas on the page does with a command, found by its element: whether it did anything. */
const acting = new WeakMap<Element, (id: string) => boolean>();

/** Has the canvas (or the player) `element` do its commands, until the function this hands back is called. */
export function actsOn(element: Element, act: (id: string) => boolean): () => void {
  acting.set(element, act);
  return () => acting.delete(element);
}

/** Does the command `id` on the player the keyboard is in, or the one shown: whether it did anything. */
export function actOnPlayer(element: Element | null, id: string): boolean {
  const player = element?.closest('.player') ?? document.querySelector('.view[data-focused="true"] .player') ?? document.querySelector('.player');
  const act = player ? acting.get(player) : undefined;
  return act ? act(id) : false;
}

/** Does the command `id` on the canvas the keyboard is in (or, where it is in none, the one in the pane that has it): whether it did anything. */
export function actOn(element: Element | null, id: string): boolean {
  const canvas = element?.closest('.canvas') ?? document.querySelector('.view[data-focused="true"] .canvas') ?? (document.querySelectorAll('.canvas').length === 1 ? document.querySelector('.canvas') : null);
  const act = canvas ? acting.get(canvas) : undefined;
  return act ? act(id) : false;
}
