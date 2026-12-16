// What the row of a tabs block typed in place does beside choosing a tab
// (card 1529): a double press on a tab, or F2 on it, has its name written
// where it stands (Enter keeps it, Escape leaves it); a + after the last adds
// one, its name to be written; a right press, or the menu key, opens what else
// is done to it (Rename, Move left, Move right, Remove); and a tab dragged
// lands where the line shows. What each does to the page is `tabsedit.ts`.
//
// A tab that holds something is asked of before it is removed. The last there
// is cannot be: a block with no tabs is none, and the block itself is removed
// by its grip.

import type { Node } from 'prosemirror-model';
import type { Transaction } from 'prosemirror-state';
import type { EditorView } from 'prosemirror-view';
import { added, holdsWords, landsAt, movedTab, nameOf, NEW_TAB, removed, renamed } from './tabsedit.ts';

/** The row it is for, as `tabsview.ts` draws it. */
export interface Row {
  view: EditorView;
  getPos: () => number | undefined;
  /** The block as it now is. */
  node: () => Node;
  /** The names of its tabs. */
  titles: () => string[];
  /** Which of its tabs is open. */
  open: () => number;
  /** Opens the tab `nth`. */
  choose: (nth: number) => void;
  /** Where the row stands, and the row of tabs in it. */
  top: HTMLElement;
  row: HTMLElement;
}

/** A line of a tab's menu: what it says, and what it does; or only says. */
export type TabLine = { said: string } | { label: string; act: () => void; look?: 'grave'; apart?: boolean };

/** What draws a tab's menu: the page's own menu, said once by what draws the editor (`writer.tsx`), which a test of the editor has none of. */
let draws: (at: { x: number; y: number }, lines: TabLine[], how: { from: HTMLElement; label: string; fit: true }) => void = () => {};
export const tabMenusBy = (by: typeof draws): void => {
  draws = by;
};

/** How far a tab is dragged before it is carried and no longer pressed. */
const CARRIED = 5;

/** What the row's tabs do beside being chosen: told of each button as it is made, and of each drawing. */
export function tabsActing(row: Row): { tab: (button: HTMLButtonElement, nth: number) => void; draw: () => void } {
  const { view, top } = row;
  const plus = document.createElement('button');
  plus.type = 'button';
  plus.className = 'tabs-add';
  plus.textContent = '+';
  plus.title = 'Add a tab';
  plus.setAttribute('aria-label', 'Add a tab');
  const line = document.createElement('div');
  line.className = 'tabs-drop';
  line.hidden = true;
  top.append(plus, line);

  const tabAt = (nth: number) => row.row.children[nth] as HTMLElement | undefined;
  /** One change of the block's tabs, with the tab `open` (by its place after it) shown. */
  const change = (made: (tr: Transaction, at: number) => Transaction, open: number): boolean => {
    const at = row.getPos();
    if (at === undefined || !view.editable) return false;
    const tr = made(view.state.tr, at);
    if (!tr.docChanged) return false;
    view.dispatch(tr);
    row.choose(open);
    return true;
  };

  /** The field a tab's name is written in, over the tab it is of. */
  let field: { box: HTMLInputElement; done: (keep: boolean, back: boolean) => void } | null = null;
  const rename = (nth: number) => {
    const button = tabAt(nth);
    if (!button || !view.editable) return;
    field?.done(true, false);
    const was = row.titles()[nth] ?? '';
    button.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    const [at, over] = [button.getBoundingClientRect(), top.getBoundingClientRect()];
    const box = document.createElement('input');
    box.type = 'text';
    box.className = 'tabs-rename';
    box.value = was;
    box.setAttribute('aria-label', `Name of the tab ${was}`);
    const wide = () => {
      const room = over.right - at.left;
      box.style.width = `${Math.min(room, Math.max(at.width, box.scrollWidth + 2, 96))}px`;
    };
    box.style.left = `${at.left - over.left}px`;
    box.style.top = `${at.top - over.top}px`;
    box.style.height = `${at.height}px`;
    const done = (keep: boolean, back: boolean) => {
      if (field?.box !== box) return;
      field = null;
      box.remove();
      const name = box.value.replace(/\s+/g, ' ').trim();
      const others = row.titles().filter((_title, place) => place !== nth);
      if (keep && name && name !== was) change((tr, place) => renamed(tr, place, nth, nameOf(name, others)), row.open());
      if (back) tabAt(nth)?.focus();
    };
    field = { box, done };
    box.addEventListener('keydown', (event) => {
      // What is typed here is the name's, and no shortcut of the page or of the editor.
      event.stopPropagation();
      if (event.key === 'Enter' && !event.isComposing) {
        event.preventDefault();
        done(true, true);
      } else if (event.key === 'Escape') {
        event.preventDefault();
        done(false, true);
      }
    });
    box.addEventListener('input', wide);
    box.addEventListener('blur', () => done(true, false));
    top.append(box);
    wide();
    box.focus();
    box.select();
  };

  plus.addEventListener('mousedown', (event) => event.preventDefault());
  plus.addEventListener('click', (event) => {
    event.preventDefault();
    const last = row.titles().length;
    if (change((tr, at) => added(tr, at, nameOf(NEW_TAB, row.titles())), last)) rename(last);
  });

  const remove = (nth: number) => {
    const open = row.open();
    const left = row.titles().length - 2;
    if (change((tr, at) => removed(tr, at, nth), Math.min(open > nth ? open - 1 : open, left))) tabAt(Math.min(nth, left))?.focus();
  };
  const move = (nth: number, to: number) => {
    const names = row.titles();
    const open = names[row.open()];
    const [carried] = names.splice(nth, 1);
    names.splice(to, 0, carried!);
    if (change((tr, at) => movedTab(tr, at, nth, to), names.indexOf(open!))) tabAt(to)?.focus();
  };
  const menu = (nth: number, at: { x: number; y: number }) => {
    const from = tabAt(nth);
    const names = row.titles();
    if (!from || !view.editable) return;
    const asks = () =>
      draws(
        at,
        [
          { said: `${names[nth]} holds words, which go with it` },
          { label: `Remove ${names[nth]}`, look: 'grave' as const, act: () => remove(nth) },
          { label: 'Keep it', act: () => from.focus() },
        ],
        { from, label: `Remove ${names[nth]}`, fit: true },
      );
    draws(
      at,
      [
        { label: 'Rename', act: () => rename(nth) },
        ...(nth > 0 ? [{ label: 'Move left', act: () => move(nth, nth - 1) }] : []),
        ...(nth < names.length - 1 ? [{ label: 'Move right', act: () => move(nth, nth + 1) }] : []),
        ...(names.length > 1 ? [{ label: 'Remove', look: 'grave' as const, apart: true, act: () => (holdsWords(row.node(), nth) ? asks() : remove(nth)) }] : []),
      ],
      { from, label: `Tab ${names[nth]}`, fit: true },
    );
  };

  /** The tab dragged: from where, and where it would land. */
  let carry: { nth: number; x: number; going: boolean; to: number } | null = null;
  let dropped = false;
  const ended = () => {
    const was = carry;
    carry = null;
    line.hidden = true;
    row.row.classList.remove('carrying');
    return was;
  };
  const carrying = (x: number) => {
    const rects = [...row.row.children].map((one) => one.getBoundingClientRect());
    const to = landsAt(
      rects.map((rect) => (rect.left + rect.right) / 2),
      carry!.nth,
      x,
    );
    carry!.to = to;
    // Between the two it would stand between: after the one before it, of those that stay.
    const stay = rects.filter((_rect, nth) => nth !== carry!.nth);
    const at = to === 0 ? stay[0]!.left : stay[to - 1]!.right;
    line.hidden = to === carry!.nth;
    line.style.left = `${at - top.getBoundingClientRect().left - 1}px`;
  };

  return {
    tab: (button, nth) => {
      button.addEventListener('dblclick', (event) => {
        event.preventDefault();
        rename(nth);
      });
      button.addEventListener('contextmenu', (event) => {
        if (!view.editable) return;
        event.preventDefault();
        event.stopPropagation();
        const at = button.getBoundingClientRect();
        // From the keyboard it opens under the tab.
        menu(nth, event.button === 2 && event.clientX > 0 ? { x: event.clientX, y: event.clientY } : { x: at.left, y: at.bottom + 2 });
      });
      button.addEventListener('keydown', (event) => {
        if (event.key === 'F2') rename(nth);
        else if (event.key === 'ContextMenu' || (event.key === 'F10' && event.shiftKey)) {
          const at = button.getBoundingClientRect();
          menu(nth, { x: at.left, y: at.bottom + 2 });
        } else return;
        event.preventDefault();
        event.stopPropagation();
      });
      // A finger scrolls the row across, and has the menu by a long press.
      button.addEventListener('pointerdown', (event) => {
        dropped = false;
        if (event.button !== 0 || event.pointerType === 'touch' || !view.editable || row.row.children.length < 2) return;
        carry = { nth, x: event.clientX, going: false, to: nth };
      });
      button.addEventListener('pointermove', (event) => {
        if (!carry || carry.nth !== nth) return;
        if (!carry.going) {
          if (Math.abs(event.clientX - carry.x) < CARRIED) return;
          carry.going = true;
          button.setPointerCapture(event.pointerId);
          row.row.classList.add('carrying');
        }
        carrying(event.clientX);
      });
      button.addEventListener('pointerup', () => {
        const was = ended();
        if (!was?.going) return;
        dropped = true;
        if (was.to !== nth) move(nth, was.to);
      });
      button.addEventListener('pointercancel', () => ended());
      // Let go of after it was carried, it is not pressed too.
      button.addEventListener(
        'click',
        (event) => {
          if (!dropped) return;
          dropped = false;
          event.stopImmediatePropagation();
        },
        true,
      );
    },
    draw: () => {
      plus.hidden = !view.editable;
    },
  };
}
