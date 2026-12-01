// Every action of a design canvas, by its name as a command (`canvas.zoomIn`),
// with what it is called and the keys that do it: one list, which the
// canvas reads its keys from and which the factory's command registry
// (card 663) takes up as it is. The canvas does each by its name
// (`views/designcanvas.tsx`); nothing else here knows how.

export interface Keys {
  /** What `KeyboardEvent.key` says, where a key is known by what it types. */
  key?: string;
  /** What `KeyboardEvent.code` says, where a key is known by where it is (a digit with Shift types something else). */
  code?: string;
  shift?: boolean;
  alt?: boolean;
  /** Ctrl, or ⌘ on a Mac. */
  mod?: boolean;
  /** How the keys are written for a person. */
  said: string;
}

export interface Command {
  id: string;
  title: string;
  keys: Keys[];
}

const k = (said: string, keys: Omit<Keys, 'said'>): Keys => ({ said, ...keys });

export const CANVAS_COMMANDS: Command[] = [
  { id: 'canvas.zoomIn', title: 'Zoom in', keys: [k('+', { key: '+' }), k('=', { key: '=' })] },
  { id: 'canvas.zoomOut', title: 'Zoom out', keys: [k('-', { key: '-' }), k('_', { key: '_' })] },
  { id: 'canvas.zoomFit', title: 'Zoom to fit', keys: [k('Shift+1', { code: 'Digit1', shift: true })] },
  { id: 'canvas.zoomSelection', title: 'Zoom to selection', keys: [k('Shift+2', { code: 'Digit2', shift: true })] },
  { id: 'canvas.zoomActual', title: 'Zoom to 100%', keys: [k('Shift+0', { code: 'Digit0', shift: true })] },
  { id: 'canvas.left', title: 'Move the selected frame left, or the view', keys: [k('←', { key: 'ArrowLeft', shift: false }), k('Shift+←', { key: 'ArrowLeft', shift: true })] },
  { id: 'canvas.right', title: 'Move the selected frame right, or the view', keys: [k('→', { key: 'ArrowRight', shift: false }), k('Shift+→', { key: 'ArrowRight', shift: true })] },
  { id: 'canvas.up', title: 'Move the selected frame up, or the view', keys: [k('↑', { key: 'ArrowUp', shift: false }), k('Shift+↑', { key: 'ArrowUp', shift: true })] },
  { id: 'canvas.down', title: 'Move the selected frame down, or the view', keys: [k('↓', { key: 'ArrowDown', shift: false }), k('Shift+↓', { key: 'ArrowDown', shift: true })] },
  { id: 'canvas.nextFrame', title: 'Select the next frame', keys: [k('Alt+→', { key: 'ArrowRight', alt: true, shift: false })] },
  { id: 'canvas.previousFrame', title: 'Select the frame before', keys: [k('Alt+←', { key: 'ArrowLeft', alt: true, shift: false })] },
  { id: 'canvas.deselect', title: 'Select nothing', keys: [k('Escape', { key: 'Escape' })] },
  { id: 'canvas.removeFrame', title: 'Take away what is selected: its nodes, or the frame', keys: [k('Delete', { key: 'Delete' }), k('Backspace', { key: 'Backspace' })] },
  { id: 'canvas.nextPage', title: 'The next page', keys: [k('PageDown', { key: 'PageDown' })] },
  { id: 'canvas.previousPage', title: 'The page before', keys: [k('PageUp', { key: 'PageUp' })] },
  { id: 'canvas.addPhone', title: 'Add a phone screen', keys: [k('Alt+1', { code: 'Digit1', alt: true })] },
  { id: 'canvas.addTablet', title: 'Add a tablet screen', keys: [k('Alt+2', { code: 'Digit2', alt: true })] },
  { id: 'canvas.addDesktop', title: 'Add a desktop screen', keys: [k('Alt+3', { code: 'Digit3', alt: true })] },
  { id: 'canvas.addPage', title: 'Add a page', keys: [k('Alt+N', { code: 'KeyN', alt: true })] },
  { id: 'canvas.toggleMinimap', title: 'Show or hide the minimap', keys: [k('Alt+M', { code: 'KeyM', alt: true })] },
  { id: 'canvas.toggleTheme', title: 'Draw the frames in light or dark', keys: [k('Alt+D', { code: 'KeyD', alt: true })] },
  { id: 'canvas.focusLayers', title: 'Go to the layers', keys: [k('Alt+L', { code: 'KeyL', alt: true })] },
  // What the visual editor does to the nodes of a frame's screen (`views/designedit.tsx`).
  { id: 'design.undo', title: 'Undo', keys: [k('Ctrl+Z', { code: 'KeyZ', mod: true, shift: false })] },
  { id: 'design.redo', title: 'Redo', keys: [k('Ctrl+Shift+Z', { code: 'KeyZ', mod: true, shift: true }), k('Ctrl+Y', { code: 'KeyY', mod: true })] },
  { id: 'design.copy', title: 'Copy the selected nodes', keys: [k('Ctrl+C', { code: 'KeyC', mod: true })] },
  { id: 'design.cut', title: 'Cut the selected nodes', keys: [k('Ctrl+X', { code: 'KeyX', mod: true })] },
  { id: 'design.paste', title: 'Paste what was copied', keys: [k('Ctrl+V', { code: 'KeyV', mod: true })] },
  { id: 'design.duplicate', title: 'Duplicate the selected nodes', keys: [k('Ctrl+D', { code: 'KeyD', mod: true })] },
  { id: 'design.selectChild', title: 'Select inside, or write the selected text', keys: [k('Enter', { key: 'Enter', shift: false })] },
  { id: 'design.selectParent', title: 'Select the parent', keys: [k('Shift+Enter', { key: 'Enter', shift: true })] },
  { id: 'design.nextSibling', title: 'Select the next node beside it', keys: [k('Alt+↓', { key: 'ArrowDown', alt: true, shift: false })] },
  { id: 'design.previousSibling', title: 'Select the node before it', keys: [k('Alt+↑', { key: 'ArrowUp', alt: true, shift: false })] },
  { id: 'design.editText', title: 'Write the selected text in place', keys: [k('F2', { key: 'F2' })] },
  { id: 'design.insertFrame', title: 'Put in a frame', keys: [k('Alt+F', { code: 'KeyF', alt: true })] },
  { id: 'design.insertText', title: 'Put in a text', keys: [k('Alt+T', { code: 'KeyT', alt: true })] },
  { id: 'design.insertImage', title: 'Put in an image', keys: [k('Alt+I', { code: 'KeyI', alt: true })] },
  { id: 'design.focusInsert', title: 'Go to what can be put in, the components among it', keys: [k('Alt+C', { code: 'KeyC', alt: true })] },
  { id: 'design.focusInspector', title: 'Go to the inspector', keys: [k('Alt+E', { code: 'KeyE', alt: true })] },
];

/** What a key pressed says: as `KeyboardEvent` has it. */
export interface Pressed {
  key: string;
  code: string;
  shiftKey: boolean;
  altKey: boolean;
  ctrlKey: boolean;
  metaKey: boolean;
}

/** Whether `pressed` is `keys`: the key, and every modifier as it says (none it does not say). */
export function isKeys(keys: Keys, pressed: Pressed): boolean {
  const same = keys.code !== undefined ? pressed.code === keys.code : pressed.key === keys.key;
  // `+` and `_` are typed with Shift: where a key is known by what it types, Shift is what it took.
  const shifted = keys.key !== undefined && keys.shift === undefined ? true : !!keys.shift === pressed.shiftKey;
  return same && shifted && !!keys.alt === pressed.altKey && !!keys.mod === (pressed.ctrlKey || pressed.metaKey);
}

/** The command `pressed` does, with whether Shift made it a longer move: none where it does none. */
export function commandOf(pressed: Pressed): { id: string; more: boolean } | null {
  for (const command of CANVAS_COMMANDS) {
    const keys = command.keys.find((one) => isKeys(one, pressed));
    if (keys) return { id: command.id, more: !!keys.shift && (keys.key ?? '').startsWith('Arrow') };
  }
  return null;
}

/** A command by its name. */
export const commandNamed = (id: string): Command | undefined => CANVAS_COMMANDS.find((command) => command.id === id);
