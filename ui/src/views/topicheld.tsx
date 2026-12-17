// What a topic's page keeps of its documents as they are written in place
// (`DocField` in `topicdoc.tsx`), for whoever may change it: there is no
// editing to begin or end. A save that failed is said after the title, at
// the end of the page's path (`Not saved`; how saving stands is `savedSaid`
// in `topicsaving.ts`, said by nothing on the page while it saves or once
// saved, card 844; `pagewhere.tsx`). The page has no row of tools over it:
// what is done to words is on the bar over them (`write/barbuilt.ts`) and
// by its keys, Comment is a button of the page's head, and what that bar
// does not offer is in the page's Design panel, which asks the page to use
// it (`askTool`, `write/blockasked.ts`) on the document last written in.
//
// Each document says to the page how it stands and hands it what saves it
// and uses a tool on it. The page saves them as they ask (a second after
// typing stops), all at once on Ctrl or Cmd and S, and as it is left: the
// tab hidden, the window closed, another tab shown. Each save says the
// page's sitting, named afresh as the page is opened and each time it is
// left, so that one sitting is one revision (`kernel::topics::folds`).
// Where a save and a change made elsewhere changed the same lines
// differently, nothing is written: the document asks whoever writes it to
// choose (`topicchoose.tsx`).

import { createContext } from 'preact';
import type { RefObject } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import type { Tool } from '../format.ts';
import { pressOf } from '../topicediting.ts';
import type { DocName } from '../topicediting.ts';
import { NOT_SAVED, savedSaid, sittingName } from '../topicsaving.ts';
import type { SaveState } from '../topicsaving.ts';
import type { Choosing, Version } from '../topicsread.ts';
import { useAwayRef } from '../away.ts';
import { TOOL_ASKED } from '../write/blockasked.ts';
import type { Asked } from '../write/blockasked.ts';

/** What a document hands the page: how it stands as to saving, what saves it now (`leaving`: as the page goes), and what uses a tool on it. */
export interface Field {
  state: SaveState;
  save(leaving: boolean): Promise<void>;
  use(tool: Tool): void;
}

/** What a save of one document came to: the text as the daemon keeps it, and, where it and a change made elsewhere changed the same lines differently and nothing was written, what to choose between. */
export interface Kept {
  text: string;
  choose: Choosing | null;
}

/** What the page hands each of its documents. */
export interface Holding {
  /** Says the document is there (with what saves it), or gone. */
  say(name: DocName, field: { current: Field } | null): void;
  /** Says how it stands now. */
  stated(name: DocName, state: SaveState): void;
  /** Saves every document now: Ctrl or Cmd and S. */
  saveAll(): void;
  /** Saves `text` of the document `name`, which began from `base` (written with others, as the room has it at `live`): what it came to, or nothing where it was not kept. */
  save(name: DocName, text: string, base: string, leaving: boolean, live?: Version): Promise<Kept | null>;
}

export const HeldBy = createContext<Holding | null>(null);

/** Where a key was pressed, as `pressOf` reads it: in a document on this page, elsewhere on it, in another field of it, or outside it. */
function whereOf(target: EventTarget | null, page: Element | null): 'doc' | 'page' | 'field' | 'away' {
  const at = target instanceof Element ? target : null;
  if (!at || at === document.body || at === document.documentElement) return 'page';
  if (!page || !page.contains(at)) return 'away';
  if (at.closest('.topic-doc')) return 'doc';
  return at.closest('input, textarea, select, [contenteditable="true"]') ? 'field' : 'page';
}

/** How the page saves one of its documents: the topic's fields as its page sends them, from what each began from, in its sitting. */
export type Saver = (name: DocName, text: string, base: string, sitting: string, leaving: boolean, live?: Version) => Promise<Kept | null>;

/**
 * What a topic's page keeps of its documents as they are written: `holding`
 * is handed to them (`HeldBy`); `page` is the page's element; `saver` sends a
 * save; `writes` is whether whoever reads it may change it; `id` is the page
 * its Design panel names when it asks for a tool to be used (`askTool`).
 */
export function useHolding(page: RefObject<HTMLElement | null>, saver: Saver, writes: boolean, id: string | null = null) {
  const awayRef = useAwayRef();
  const fields = useRef(new Map<DocName, { current: Field }>());
  const [states, setStates] = useState<Partial<Record<DocName, SaveState>>>({});
  const [ever, setEver] = useState(false);
  const sitting = useRef(sittingName(Date.now(), Math.random()));
  const saving = useRef(saver);
  saving.current = saver;
  const last = useRef<DocName>('body');
  const all = (leaving: boolean) => Promise.all([...fields.current.values()].map((field) => field.current.save(leaving))).then(() => undefined);
  const holding = useRef<Holding>({
    say: (name, field) => {
      if (field) fields.current.set(name, field);
      else fields.current.delete(name);
    },
    stated: (name, state) => {
      setStates((was) => (was[name] === state ? was : { ...was, [name]: state }));
      if (state === 'saving') setEver(true);
    },
    saveAll: () => void all(false),
    save: (name, text, base, leaving, live) => saving.current(name, text, base, sitting.current, leaving, live),
  }).current;
  // Left (hidden, closed, put away), everything typed is saved, and what is typed after is another sitting.
  useEffect(() => {
    if (!writes) return;
    const leave = () => {
      void all(true);
      sitting.current = sittingName(Date.now(), Math.random());
    };
    const hidden = () => document.visibilityState === 'hidden' && leave();
    document.addEventListener('visibilitychange', hidden);
    window.addEventListener('pagehide', leave);
    return () => {
      document.removeEventListener('visibilitychange', hidden);
      window.removeEventListener('pagehide', leave);
      leave();
    };
  }, [writes]);
  // The document of the page last given the keyboard: the one a tool asked of the page is used on.
  useEffect(() => {
    if (!writes) return;
    const given = (event: FocusEvent) => {
      const doc = event.target instanceof Element ? event.target.closest('.topic-doc[data-field]') : null;
      if (doc && page.current?.contains(doc)) last.current = (doc.getAttribute('data-field') as DocName) ?? 'body';
    };
    document.addEventListener('focusin', given);
    return () => document.removeEventListener('focusin', given);
  }, [writes]);
  // A tool asked of the page by its Design panel (`askTool`): used where the caret of that document is, as its keys use it.
  useEffect(() => {
    if (!writes || id === null) return;
    const asked = (event: Event) => {
      const detail = (event as CustomEvent<Asked<never> & { tool: Tool }>).detail;
      if (detail.page !== id || detail.done) return;
      const field = fields.current.get(last.current) ?? [...fields.current.values()][0];
      if (!field) return;
      field.current.use(detail.tool);
      detail.done = true;
    };
    document.addEventListener(TOOL_ASKED, asked);
    return () => document.removeEventListener(TOOL_ASKED, asked);
  }, [writes, id]);
  // Ctrl or Cmd and S saves at once, wherever on the page it is pressed, and never the browser's way.
  useEffect(() => {
    if (!writes) return;
    let over = false;
    const first = () => {
      over = document.querySelector('.scrim, [role="menu"]') !== null;
    };
    const then = (event: KeyboardEvent) => {
      if (awayRef.current) return;
      const where = whereOf(event.target, page.current);
      const act = pressOf({ key: event.key, ctrl: event.ctrlKey, meta: event.metaKey, alt: event.altKey, shift: event.shiftKey, used: event.defaultPrevented, where, over }, true);
      if (act === null) return;
      event.preventDefault();
      if (act === 'save') void all(false);
    };
    window.addEventListener('keydown', first, true);
    window.addEventListener('keydown', then);
    return () => {
      window.removeEventListener('keydown', first, true);
      window.removeEventListener('keydown', then);
    };
  }, [writes]);
  const said = savedSaid(Object.values(states).filter((state): state is SaveState => state !== undefined), ever);
  return { holding, said };
}

/**
 * How saving stands, at the head of a topic's page and a document's (`docpage.tsx`): said in words only where a save
 * failed, which is not to be missed; saving and saved are said by nothing on the page (the owner, card 844: the words
 * were a distraction), and kept as what the mark stands for (`data-said`), which a check reads.
 */
export function SavedMark({ said }: { said: string | null }) {
  return (
    <span class="topic-saved" role="status" data-said={said ?? ''}>
      {said === NOT_SAVED ? said : null}
    </span>
  );
}
