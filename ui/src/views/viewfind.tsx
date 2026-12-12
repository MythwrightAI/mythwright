// What a view has in the row under its tabs, on the left, as Notion has it
// under a view: a magnifier that opens a box whose words narrow the view's
// cards or rows in every way it is laid out (Ctrl+F on the page goes to it;
// Escape clears it), and after it Filter and Sort (`viewtune.tsx`). Each view
// keeps its own search (`viewtools.ts`): what is typed on one is not
// another's.

import type { ComponentChildren } from 'preact';
import { useContext, useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { QueryLine, qualified, unreadSaid } from '../queryline.ts';
import { attempt } from '../store.ts';
import { keepView, viewsKept } from '../viewtools.ts';
import type { ViewKept } from '../viewtools.ts';
import { daySaid } from '../filtering.ts';
import { thingSaid } from '../stamps.ts';
import type { Field, Named } from '../table.ts';
import { marks } from '../viewfind.ts';
import { newNamed, newSaid } from '../sits.ts';
import { classes, many } from '../util.ts';
import { calledIn } from './layouts.tsx';
import { useScope } from './returned.tsx';
import { signs } from './signs.tsx';
import { useAwayRef, SHOWN_VIEW } from '../away.ts';

/** Whether a key pressed there is being typed into something. */
function typingIn(target: EventTarget | null): boolean {
  return target instanceof HTMLElement && (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName));
}

/** Whether a key press asks for the board's search: Ctrl (or ⌘) and F, alone. */
export function asksToFind(event: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'shiftKey' | 'altKey'>): boolean {
  return (event.ctrlKey || event.metaKey) && !event.shiftKey && !event.altKey && event.key.toLowerCase() === 'f';
}

/** What the reader has of one view, and what changes it by what it was, so that two changes in one moment both stand. */
export type KeptView = [ViewKept, (change: (was: ViewKept) => ViewKept) => void];

/**
 * What the reader has of each view of the page, by where it is kept (`<project>.<table>.<view>`): kept by the page's tab
 * in this browser (`viewtools.ts`), and outside a tab while the page is. Asked for before the page knows its view.
 */
export function useViewsKept(): (at: string) => KeptView {
  const scope = useScope();
  const [own, setOwn] = useState<Record<string, ViewKept>>({});
  if (scope === null) return (at) => [own[at] ?? {}, (change) => setOwn((was) => ({ ...was, [at]: change(was[at] ?? {}) }))];
  const all = viewsKept.value[scope];
  return (at) => [all?.[at] ?? {}, (change) => keepView(scope, at, change(viewsKept.peek()[scope]?.[at] ?? {}))];
}

/** The row under a view's tabs, on its left, that holds the view's search, Filter and Sort. */
export function ViewTools({ children }: { children: ComponentChildren }) {
  return (
    <div class="view-tools" role="toolbar" aria-label="Filter, sort and search this view">
      {children}
    </div>
  );
}

/**
 * The magnifier, and the box it opens: what is typed narrows the view's cards (or rows, `what`), and is the reader's alone.
 * A table read a window at a time has the same, its words looked for by the daemon (`rowsfind.tsx`, card 877).
 */
export function FindBox({ typed, onTyped, what = 'card', label }: { typed: string; onTyped: (typed: string) => void; what?: string; label?: string }) {
  const awayRef = useAwayRef();
  const [open, setOpen] = useState(typed !== '');
  // In a view's row of tools, a line in the syntax of issue trackers' search is read on Enter into the view's filter
  // (`QueryLine`, `queryline.ts`); what of it could not be read is said beside the box until something else is typed.
  const query = useContext(QueryLine);
  const [unread, setUnread] = useState('');
  // Each time the box is asked for, it takes the keyboard as it is drawn, before anything is pressed in it.
  const [asked, setAsked] = useState(0);
  const box = useRef<HTMLInputElement>(null);
  const here = useRef<HTMLDivElement>(null);
  const toBox = () => {
    setOpen(true);
    setAsked((was) => was + 1);
  };
  useLayoutEffect(() => {
    if (asked === 0) return;
    box.current?.focus();
    box.current?.select();
  }, [asked]);
  // Ctrl+F on the board, where nothing is being typed into and the board is in the pane that has the keyboard, or alone.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (awayRef.current) return;
      if (!asksToFind(event) || typingIn(event.target)) return;
      const el = here.current;
      if (!el || el.offsetParent === null) return;
      const pane = el.closest('.view');
      if (pane && pane.getAttribute('data-focused') !== 'true' && document.querySelectorAll(SHOWN_VIEW).length > 1) return;
      // Nor where the keyboard is in what lies over the page or beside it (the drawer, a dialog), which may find in its own.
      const at = document.activeElement;
      const over = at instanceof Element ? at.closest('.drawer, [role="dialog"]') : null;
      if (over && !over.contains(el)) return;
      event.preventDefault();
      toBox();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
  return (
    <div class={classes('view-find', open && 'open')} ref={here}>
      <button type="button" class="ghost icon board-act view-find-button" aria-label={`Search ${many(what)}`} title={`Search ${many(what)} (Ctrl F)`} aria-expanded={open}
        // Pressed, the box keeps the keyboard until the press is done: it would otherwise put itself away as it lost it, and
        // the press open it again. Pressed while open, it is put away and what was typed with it, as Escape does.
        onMouseDown={(event) => open && event.preventDefault()}
        onClick={() => {
          if (!open) return toBox();
          onTyped('');
          setOpen(false);
        }}>
        {signs.seek()}
      </button>
      {open && (
        <input
          ref={box}
          type="search"
          class="view-find-box"
          aria-label={label ?? `Search the ${many(what)} of this view`}
          placeholder={query ? 'Search or filter…' : 'Type to search…'}
          title={query ? 'Words narrow the view; qualifiers such as is:open, label:bug, assignee:@me, kind:bug, no:assignee or -label:ops become its filters on Enter' : undefined}
          value={typed}
          onInput={(event) => {
            setUnread('');
            onTyped(event.currentTarget.value);
          }}
          onFocusOut={() => typed === '' && setOpen(false)}
          onKeyDown={(event) => {
            if (event.key === 'Enter' && query && qualified(typed)) {
              event.preventDefault();
              void attempt(async () => {
                const read = await query(typed);
                onTyped(read.find);
                setUnread(unreadSaid(read.unread));
              });
              return;
            }
            if (event.key !== 'Escape') return;
            // The box's alone: nothing else is put away by it, the drawer included.
            event.preventDefault();
            event.stopPropagation();
            onTyped('');
            setOpen(false);
            box.current?.blur();
          }}
        />
      )}
      {unread && (
        <span class="view-find-unread faint" role="status">
          Not read: {unread}
        </span>
      )}
    </div>
  );
}

/**
 * A new row of the view's table, at the right end of the row of tools in every layout, as Notion's New (card 885): it
 * says New (card 1313), and is called after the table's rows where it is read out or pointed at (`newNamed`). The draft
 * note stands beside it (`drafted.tsx`).
 */
export function NewButton({ what, onNew }: { what: string; onNew: (from: HTMLElement) => void }) {
  return (
    <button type="button" class="primary view-new" aria-label={newNamed(what)} title={`${newNamed(what)}: add ${/^[aeiou]/.test(what) ? 'an' : 'a'} ${what} to this table`} onClick={(event) => onNew(event.currentTarget)}>
      {newSaid()}
    </button>
  );
}

/** A card's words with what was typed marked wherever it is. */
export function Marked({ text, words }: { text: string; words: string[] }): ComponentChildren {
  if (words.length === 0) return text;
  return marks(text, words).map((piece, at) => (piece.marked ? <mark key={at} class="found">{piece.text}</mark> : piece.text));
}

/** What a thing a view is held to is called, as the Filter and the chips say it. */
export function thingCalled(fields: Field[], named: Named | undefined, people: { value: string; name: string }[]): (field: string, thing: string) => string {
  const who = (actor: string) => people.find((one) => one.value === actor)?.name ?? actor.replace(/^[a-z]+:/, '');
  return (name, thing) => {
    const field = fields.find((one) => one.name === name);
    if (!field) return thing;
    if (field.stamp) return thingSaid(field, thing, who);
    if (field.kind === 'actor') return who(thing);
    if (field.kind === 'date') return daySaid(thing);
    return calledIn(thing, field, named);
  };
}
