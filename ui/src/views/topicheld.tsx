// What a topic's page shows while its documents are being written, and how
// writing them is left: plainly, from the head, wherever the page is
// scrolled to.
//
// Each document being written (`DocField` in `topicdoc.tsx`) says to the page
// how it stands (`Held` in `topicediting.ts`: whether it may be left, whether
// something typed in it is unsaved) and hands it what saves it and leaves it.
// While any is being written the head says Editing and offers Done (save
// what is unsaved, then leave) and Cancel (leave, asking first where
// something would go), with the composer's tools under them, used on the
// document that last had the keyboard; and the head stays in sight as the
// page scrolls (`.topic-page-head.is-editing`, its height said to the page as
// `--held-head` for what else stays in sight there: the Contents column, and
// a heading of the editor scrolled to). Escape leaves, and Ctrl or Cmd and S saves and
// stays, as `pressOf` says: Escape only where nothing else used it or would
// have (a menu or picker in the editor, a dialog, the drawer). The editor
// takes every Escape pressed in it from the browser, so one it passed on is
// said apart (`write/passed.ts`).
//
// A document's own Save and Cancel at its foot stay: they act on that one
// alone, the summary apart from the article.

import { createContext } from 'preact';
import type { RefObject } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import type { Tool } from '../format.ts';
import { drawer } from '../store.ts';
import { heldOf, pressOf } from '../topicediting.ts';
import type { Chosen, DocName, Held } from '../topicediting.ts';
import { Modal } from '../ui.tsx';
import { Formatting } from './formatting.tsx';
import { wasPassed } from '../write/passed.ts';

/**
 * What a document being written hands the page, as it was last drawn: how it stands (ahead of what it says to the page,
 * which follows a moment after), what saves it (and leaves it, `closing`), what leaves it, and what uses a tool on it.
 */
export interface Field {
  held: Held;
  save(closing: boolean): Promise<boolean>;
  leave(): void;
  use(tool: Tool): void;
}

/** What the page hands each of its documents: where it says how it stands, that it has the keyboard, and what saves them all and stays. */
export interface Holding {
  say(name: DocName, held: Held | null, field: { current: Field } | null): void;
  focused(name: DocName): void;
  saveAll(): void;
  /** Something pressed on the bar over words chosen as a document was read: it opens with them chosen and that done. */
  chose(name: DocName, chosen: Chosen): void;
}

export const HeldBy = createContext<Holding | null>(null);

/** The composer's tools that a document's block editor takes: a link there is to a page, written with `[[`. */
const TOOLS: Tool[] = ['bold', 'italic', 'numbers', 'bullets', 'quote', 'code', 'block', 'text', 'h1', 'h2', 'h3'];

/** Asked before what was typed goes: kept, or let go. */
export function Discarding({ onKeep, onDiscard }: { onKeep: () => void; onDiscard: () => void }) {
  return (
    <Modal onClose={onKeep}>
      <h2>Discard your changes?</h2>
      <p style="margin:0 0 12px">What you typed here is not saved, and goes if you leave it.</p>
      <div class="row" style="justify-content:flex-end">
        <button type="button" onClick={onKeep}>
          Keep editing
        </button>
        <button type="button" class="primary" onClick={onDiscard}>
          Discard
        </button>
      </div>
    </Modal>
  );
}

/** Where a key was pressed, as `pressOf` reads it: in a document being written on this page, elsewhere on it, in another field of it, or outside it. */
function whereOf(target: EventTarget | null, page: Element | null): 'doc' | 'page' | 'field' | 'away' {
  const at = target instanceof Element ? target : null;
  if (!at || at === document.body || at === document.documentElement) return 'page';
  if (!page || !page.contains(at)) return 'away';
  if (at.closest('.topic-doc')) return 'doc';
  return at.closest('input, textarea, select, [contenteditable="true"]') ? 'field' : 'page';
}

/**
 * What a topic's page keeps of its documents being written, as its head
 * draws it: `holding` is handed to them (`HeldBy`); `head` is the page's head.
 */
export function useHolding(head: RefObject<HTMLElement | null>, onChosen: (name: DocName, chosen: Chosen) => void) {
  const chosenTo = useRef(onChosen);
  chosenTo.current = onChosen;
  const fields = useRef(new Map<DocName, { current: Field }>());
  const now = useRef<Partial<Record<DocName, Held>>>({});
  const [held, setHeld] = useState(now.current);
  const [asking, setAsking] = useState(false);
  const last = useRef<DocName>('body');
  const turn = useRef<Promise<void>>(Promise.resolve());
  // As each was last drawn: a key pressed straight after typing finds it as typed.
  const being = () => [...fields.current.values()].filter((field) => field.current.held.leavable);
  // One after another, each as things stand when its turn comes: Done pressed twice, or Ctrl and S held, saves nothing twice.
  const saving = (closing: boolean) => {
    turn.current = turn.current.then(async () => {
      for (const field of being()) {
        if (field.current.held.unsaved) await field.current.save(closing);
        else if (closing) field.current.leave();
      }
    });
    return turn.current;
  };
  const leaveAll = () => {
    setAsking(false);
    for (const field of being()) field.current.leave();
  };
  const cancel = () => (being().some((field) => field.current.held.unsaved) ? setAsking(true) : leaveAll());
  const holding = useRef<Holding>({
    say: (name, said, field) => {
      if (field && said) fields.current.set(name, field);
      else fields.current.delete(name);
      const was = now.current[name];
      if (was?.leavable === said?.leavable && was?.unsaved === said?.unsaved) return;
      now.current = { ...now.current, [name]: said ?? undefined };
      setHeld(now.current);
    },
    focused: (name) => (last.current = name),
    saveAll: () => void saving(false),
    chose: (name, chosen) => chosenTo.current(name, chosen),
  }).current;
  const { editing, unsaved } = heldOf(held);
  // What else stays in sight as the page scrolls keeps below the head while it does.
  useEffect(() => {
    const at = head.current;
    const page = at?.closest<HTMLElement>('.topic-page');
    if (!at || !page || !editing) return;
    const said = () => page.style.setProperty('--held-head', `${at.offsetHeight}px`);
    const watching = new ResizeObserver(said);
    watching.observe(at);
    said();
    return () => {
      watching.disconnect();
      page.style.removeProperty('--held-head');
    };
  }, [editing]);
  useEffect(() => {
    if (!editing) return;
    // What was open as the key went down, before whatever it was for put itself away.
    let over = false;
    let drawn = false;
    const first = () => {
      over = document.querySelector('.scrim, [role="menu"]') !== null;
      drawn = drawer.peek() !== null;
    };
    const then = (event: KeyboardEvent) => {
      const where = whereOf(event.target, head.current?.closest('.topic-page') ?? null);
      const press = {
        key: event.key,
        ctrl: event.ctrlKey,
        meta: event.metaKey,
        alt: event.altKey,
        shift: event.shiftKey,
        used: event.defaultPrevented && !wasPassed(event),
        where,
        over,
        drawer: drawn,
      };
      const act = pressOf(press, true);
      if (act === null) return;
      event.preventDefault();
      if (act === 'leave') cancel();
      else if (act === 'save') void saving(false);
    };
    window.addEventListener('keydown', first, true);
    window.addEventListener('keydown', then);
    return () => {
      window.removeEventListener('keydown', first, true);
      window.removeEventListener('keydown', then);
    };
  }, [editing]);
  const use = (tool: Tool) => (fields.current.get(last.current) ?? being()[0])?.current.use(tool);
  return {
    holding,
    editing,
    unsaved,
    asking,
    done: () => void saving(true),
    cancel,
    keep: () => setAsking(false),
    leaveAll,
    use,
  };
}

/** What the head says and offers while the page is being written: Editing, Cancel and Done; and the dialog Cancel opens where something is unsaved. */
export function EditingActs({ held }: { held: ReturnType<typeof useHolding> }) {
  return (
    <>
      <span class="topic-editing-mark" role="status">
        Editing
      </span>
      <button type="button" class="topic-editing-cancel" onClick={held.cancel}>
        Cancel
      </button>
      <button type="button" class="primary topic-editing-done" onClick={held.done}>
        Done
      </button>
      {held.asking && <Discarding onKeep={held.keep} onDiscard={held.leaveAll} />}
    </>
  );
}

/** The tools of what is being written, on a line of their own at the foot of the head, in sight wherever the page is. */
export function EditingTools({ held }: { held: ReturnType<typeof useHolding> }) {
  return (
    <div class="topic-editing-tools">
      <Formatting apply={held.use} offers={TOOLS} />
    </div>
  );
}
