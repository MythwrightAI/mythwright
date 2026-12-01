// Where a press puts the cursor is where it stays.
//
// As an editor is given the keyboard, ProseMirror puts back, a moment later
// (20 ms), the selection it had, where the browser's selection then is where
// it was as the keyboard came: meant for the browser that puts the cursor at
// the start of what it gives the keyboard to. Where the press that gave it
// the keyboard had already put the browser's selection where it pressed and
// the editor had not yet heard so (a busy page hears late), that put back the
// old selection over the press: typing then went to the top of the page, or
// replaced words chosen before, a passage among them, which were lost. Here,
// as the keyboard comes with a press (a mouse's or a finger's, a moment
// before), the editor takes the browser's selection as its own at once, so
// that what it puts back is where the press put the cursor.

import { NodeSelection, Plugin, TextSelection } from 'prosemirror-state';
import type { EditorView } from 'prosemirror-view';

/** How long after a press the keyboard coming is taken to be its. */
const PRESS_MS = 400;

/** The browser's selection, as positions of the editor, where it is wholly in it. */
function chosenInDom(view: EditorView): { anchor: number; head: number } | null {
  const chosen = view.dom.ownerDocument.getSelection();
  if (!chosen?.anchorNode || !chosen.focusNode || !view.dom.contains(chosen.anchorNode) || !view.dom.contains(chosen.focusNode)) return null;
  try {
    return { anchor: view.posAtDOM(chosen.anchorNode, chosen.anchorOffset), head: view.posAtDOM(chosen.focusNode, chosen.focusOffset) };
  } catch {
    return null;
  }
}

/** Takes the browser's selection as the editor's where it differs: what a press put there, before anything puts the old one back. */
export function takePressed(view: EditorView): boolean {
  const at = chosenInDom(view);
  if (!at) return false;
  const { selection, doc } = view.state;
  // A block pressed as a whole (a picture, a table drawn) is chosen by the editor as one, and that stays; a press
  // elsewhere, after it, is where the cursor goes.
  if (selection instanceof NodeSelection && [at.anchor, at.head].every((pos) => pos >= selection.from && pos <= selection.to)) return false;
  if (selection.anchor === at.anchor && selection.head === at.head) return false;
  const within = (pos: number) => Math.max(0, Math.min(pos, doc.content.size));
  view.dispatch(view.state.tr.setSelection(TextSelection.between(doc.resolve(within(at.anchor)), doc.resolve(within(at.head)))).setMeta('pointer', true));
  return true;
}

export function pressedStays(): Plugin {
  let pressed = 0;
  const press = () => {
    pressed = Date.now();
    return false;
  };
  return new Plugin({
    props: {
      handleDOMEvents: {
        mousedown: press,
        touchstart: press,
        // Heard before the editor's own: the keyboard came with a press, and where the press put the cursor is taken.
        focus: (view) => {
          if (Date.now() - pressed < PRESS_MS) takePressed(view);
          return false;
        },
        // And as the press ends, where it put the cursor or what it chose, before the editor would hear it of itself.
        mouseup: (view) => {
          if (view.hasFocus()) takePressed(view);
          return false;
        },
      },
    },
  });
}
