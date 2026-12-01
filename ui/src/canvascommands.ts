// Every action of a design canvas, by its name as a command
// (`canvas.zoom-in`), with what it is called and the keys the client binds
// to it, as the keymap writes keys (`commands.ts`): the one list of them.
// The factory's command registry takes it up whole in the `canvas` context
// (`commandspecs.ts`), so that each is in the palette, in the shortcuts and
// in Settings › Keys to be bound again, and a key pressed on the canvas is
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
  // Components and their instances (D4), with Figma's keys where it has them.
  c('design.create-component', 'Create a component from the selection', 'mod+alt+k'),
  c('design.detach', 'Detach the instance into plain nodes', 'mod+alt+b'),
  c('design.go-to-main', 'Go to the main component', 'alt+g'),
  c('design.reset-overrides', 'Reset every override of the instance', 'alt+r'),
];

/** A command by its name. */
export const commandNamed = (id: string): CanvasCommand | undefined => CANVAS_COMMANDS.find((command) => command.id === id);

/** What a canvas on the page does with a command, found by its element: whether it did anything. */
const acting = new WeakMap<Element, (id: string) => boolean>();

/** Has the canvas `element` do the canvas's commands, until the function this hands back is called. */
export function actsOn(element: Element, act: (id: string) => boolean): () => void {
  acting.set(element, act);
  return () => acting.delete(element);
}

/** Does the command `id` on the canvas the keyboard is in (or, where it is in none, the one in the pane that has it): whether it did anything. */
export function actOn(element: Element | null, id: string): boolean {
  const canvas = element?.closest('.canvas') ?? document.querySelector('.view[data-focused="true"] .canvas') ?? (document.querySelectorAll('.canvas').length === 1 ? document.querySelector('.canvas') : null);
  const act = canvas ? acting.get(canvas) : undefined;
  return act ? act(id) : false;
}
