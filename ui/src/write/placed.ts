// Where the caret goes as a document's editor is given the keyboard, so
// that the reader's place on a long page is kept (card 758).
//
// The editor of a long article is as tall as the article, and the reader
// is somewhere in the middle of it. Given the keyboard, it took up the
// caret where it last was, which for an article only read so far is its
// first line: the next key typed brought the page back to the top. And
// given it by a `focus()` with nothing said, or by Tab from above it, the
// browser brought its top into view first. So, as it is given the
// keyboard by anything but a press inside it (Tab, F6 back to the page,
// anything calling `focus()` on it), the page stays where it was, and a
// caret that is not in sight and was not put anywhere while the editor did
// not have the keyboard goes to the first block that begins in sight (or,
// where one block fills the sight, to its first line in sight). A caret
// in sight, or put somewhere on purpose before the editor was given the
// keyboard (a section of the Contents, the end where the margin is
// pressed), or a stretch of words chosen, stays.
//
// Which block that is goes by boxes alone, and is worked out with its
// cases (`placed.test.ts`); the plugin reads the boxes and puts the caret.

import { Plugin, Selection } from 'prosemirror-state';
import type { EditorView } from 'prosemirror-view';
import { heldOver } from './heldover.ts';

/**
 * What a page says as a head comes to be held over it (`--held-head`): an
 * editor given the keyboard a moment before puts a caret it put in sight
 * again, below the head (a topic's head is held only once a document of it
 * has the keyboard, and then covered the first block in sight).
 */
export const HELD_HEAD = 'held-head';

/**
 * The editors whose caret stays where it is as they are next given the
 * keyboard, in sight or not: given back to one by what took it only for a
 * press (a page's title in its breadcrumb), the caret is where it was.
 */
export const CARET_STAYS = new WeakSet<Element>();

/** What a box covers, from the top of the window down. */
export interface Span {
  top: number;
  bottom: number;
}

/** Whether what covers `caret` is in sight: some of it between the top and the bottom of what is seen. */
export function inSight(caret: Span, sight: Span): boolean {
  return caret.bottom > sight.top && caret.top < sight.bottom;
}

/**
 * Which of the blocks (in order, by their boxes) the caret goes to the
 * start of: the first that begins in sight. `null` where none does: then
 * one block fills the sight, or none is in it, and the caret goes to the
 * first line in sight, where there is one.
 */
export function firstInSight(blocks: readonly Span[], sight: Span): number | null {
  const at = blocks.findIndex((block) => block.top >= sight.top && block.top < sight.bottom);
  return at >= 0 ? at : null;
}

/** The part of the window `scroller` shows, under a head held over it (`held` pixels) where one is. */
export function sightOf(scroller: Span, window: Span, held: number): Span {
  return { top: Math.max(scroller.top, window.top) + held, bottom: Math.min(scroller.bottom, window.bottom) };
}

/** What scrolls the editor: the nearest box round it that scrolls up and down, else the page. */
function scrollerOf(dom: HTMLElement): HTMLElement {
  for (let at = dom.parentElement; at; at = at.parentElement) {
    if (/(auto|scroll)/.test(getComputedStyle(at).overflowY) && at.scrollHeight > at.clientHeight) return at;
  }
  return (document.scrollingElement as HTMLElement | null) ?? document.documentElement;
}

/** What the reader sees of the editor's page now. */
function sightNow(view: EditorView): Span {
  const scroller = scrollerOf(view.dom);
  const box = scroller === document.scrollingElement ? { top: 0, bottom: window.innerHeight } : scroller.getBoundingClientRect();
  return sightOf(box, { top: 0, bottom: window.innerHeight }, heldOver(view.dom));
}

/** Puts a caret out of sight at the first block in sight, or the first line in sight, with nothing scrolled: whether it did. */
function placeInSight(view: EditorView): boolean {
  const { selection, doc } = view.state;
  if (!selection.empty) return false;
  const sight = sightNow(view);
  let caret: Span;
  try {
    caret = view.coordsAtPos(selection.head);
  } catch {
    return false;
  }
  if (inSight(caret, sight)) return false;
  const blocks = [...view.dom.children].filter((one): one is HTMLElement => one instanceof HTMLElement);
  const nth = firstInSight(
    blocks.map((one) => one.getBoundingClientRect()),
    sight,
  );
  let at: number | null = null;
  try {
    if (nth !== null) at = view.posAtDOM(blocks[nth]!, 0);
    else at = view.posAtCoords({ left: view.dom.getBoundingClientRect().left + 1, top: sight.top + 1 })?.pos ?? null;
  } catch {
    at = null;
  }
  if (at === null) return false;
  view.dispatch(view.state.tr.setSelection(Selection.near(doc.resolve(Math.min(at, doc.content.size)), 1)));
  return true;
}

/** Keeps the reader's place as the editor is given the keyboard (what this file is for). */
export function keptPlace(): Plugin {
  // A press inside puts the caret where it lands; Tab, pressed outside, is followed by where the page stood as it was.
  let pressed = false;
  let tabbed: { scroller: HTMLElement; top: number } | null = null;
  // Whether the caret was put somewhere while the editor did not have the keyboard (the document itself unchanged).
  let put = false;
  // The caret this put in sight, while nothing has moved it since.
  let placed: Selection | null = null;
  return new Plugin({
    view: (view) => {
      const tab = (event: KeyboardEvent) => {
        if (event.key !== 'Tab' || view.dom.contains(event.target as Node | null)) return;
        const scroller = scrollerOf(view.dom);
        tabbed = { scroller, top: scroller.scrollTop };
        // The keyboard is given in the same task as the key, or not by this key at all.
        window.setTimeout(() => (tabbed = null));
      };
      document.addEventListener('keydown', tab, true);
      const held = () => {
        if (placed && view.hasFocus() && view.state.selection.eq(placed) && placeInSight(view)) placed = view.state.selection;
      };
      document.addEventListener(HELD_HEAD, held);
      // Given the keyboard by whatever calls `focus()` on it, it is never brought into view by that: whoever wants it
      // brought somewhere says where (a section of the Contents scrolls to its heading itself).
      const own = view.dom.focus;
      view.dom.focus = (options?: FocusOptions) => own.call(view.dom, { ...options, preventScroll: true });
      return {
        update: (now, was) => {
          if (!now.hasFocus() && now.state.doc === was.doc && !now.state.selection.eq(was.selection)) put = true;
        },
        destroy: () => {
          document.removeEventListener('keydown', tab, true);
          document.removeEventListener(HELD_HEAD, held);
        },
      };
    },
    props: {
      handleDOMEvents: {
        mousedown: () => {
          pressed = true;
          window.setTimeout(() => (pressed = false));
          return false;
        },
        focus: (view) => {
          if (tabbed && tabbed.scroller.scrollTop !== tabbed.top) tabbed.scroller.scrollTop = tabbed.top;
          tabbed = null;
          const stays = CARET_STAYS.delete(view.dom);
          placed = !pressed && !put && !stays && placeInSight(view) ? view.state.selection : null;
          put = false;
          return false;
        },
        blur: () => {
          put = false;
          placed = null;
          return false;
        },
      },
    },
  });
}
