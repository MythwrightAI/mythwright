// What a topic's page keeps of its documents as they are written in place
// (`DocField` in `topicdoc.tsx`), for whoever may change it: there is no
// editing to begin or end. The head says how saving stands (`Saving…`,
// `Saved`, `Not saved`: `savedSaid` in `topicsaving.ts`); while a document
// has the keyboard the head stays in sight as the page scrolls, with the
// composer's tools on a line of their own used on that document
// (`.topic-page-head.is-writing`, its height said as `--held-head` to what
// else stays in sight: the Contents column, the editor's headings scrolled
// to, the bar over words chosen).
//
// Each document says to the page how it stands and hands it what saves it
// and uses a tool on it. The page saves them as they ask (a second after
// typing stops), all at once on Ctrl or Cmd and S, and as it is left: the
// tab hidden, the window closed, another tab shown. Each save says the
// page's sitting, named afresh as the page is opened and each time it is
// left, so that one sitting is one revision (`kernel::topics::folds`).
// Where a save was put together with a change made elsewhere and both
// changed the same lines, both are kept, the page's first, and the page
// says so (`.topic-merged`).

import { createContext } from 'preact';
import type { RefObject } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import type { Tool } from '../format.ts';
import { pressOf } from '../topicediting.ts';
import type { DocName } from '../topicediting.ts';
import { savedSaid, sittingName } from '../topicsaving.ts';
import type { SaveState } from '../topicsaving.ts';
import type { Version } from '../topicsread.ts';
import { Formatting } from './formatting.tsx';
import { runCommand } from '../commandlist.ts';
import { contextsAt } from '../keyed.ts';

/** What a document hands the page: how it stands as to saving, what saves it now (`leaving`: as the page goes), and what uses a tool on it. */
export interface Field {
  state: SaveState;
  save(leaving: boolean): Promise<void>;
  use(tool: Tool): void;
}

/** What a save of one document came to: the text as the daemon keeps it, and how many places both it and a change made elsewhere changed. */
export interface Kept {
  text: string;
  conflicts: number;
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

/** The composer's tools that a document's block editor takes: a link there is to a page, written with `[[`. */
const TOOLS: Tool[] = ['bold', 'italic', 'numbers', 'bullets', 'quote', 'code', 'block', 'text', 'h1', 'h2', 'h3'];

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
 * is handed to them (`HeldBy`); `head` is the page's head; `saver` sends a
 * save; `writes` is whether whoever reads it may change it.
 */
export function useHolding(head: RefObject<HTMLElement | null>, saver: Saver, writes: boolean) {
  const fields = useRef(new Map<DocName, { current: Field }>());
  const [states, setStates] = useState<Partial<Record<DocName, SaveState>>>({});
  const [ever, setEver] = useState(false);
  const [writing, setWriting] = useState(false);
  const [merged, setMerged] = useState(0);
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
    save: async (name, text, base, leaving, live) => {
      const kept = await saving.current(name, text, base, sitting.current, leaving, live);
      if (kept && kept.conflicts > 0) setMerged((was) => was + kept.conflicts);
      return kept;
    },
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
  // Whether a document has the keyboard: the head then holds the tools, and stays in sight.
  useEffect(() => {
    const page = head.current?.closest<HTMLElement>('.topic-page');
    if (!page || !writes) return;
    let frame = 0;
    const look = () => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => {
        const now = document.activeElement;
        const doc = now?.closest('.topic-doc[data-field]');
        if (doc && page.contains(doc)) last.current = (doc.getAttribute('data-field') as DocName) ?? 'body';
        // The tools themselves hold the keyboard only for a moment; a menu of theirs is on the page's body.
        const held = (doc !== null && doc !== undefined && page.contains(doc)) || Boolean(now?.closest('.topic-editing-tools, .format-menu'));
        setWriting(held);
      });
    };
    page.addEventListener('focusin', look);
    page.addEventListener('focusout', look);
    look();
    return () => {
      cancelAnimationFrame(frame);
      page.removeEventListener('focusin', look);
      page.removeEventListener('focusout', look);
    };
  }, [writes, head.current]);
  // What else stays in sight as the page scrolls keeps below the head while it does.
  useEffect(() => {
    const at = head.current;
    const page = at?.closest<HTMLElement>('.topic-page');
    if (!at || !page || !writing) return;
    const said = () => page.style.setProperty('--held-head', `${at.offsetHeight}px`);
    const watching = new ResizeObserver(said);
    watching.observe(at);
    said();
    return () => {
      watching.disconnect();
      page.style.removeProperty('--held-head');
    };
  }, [writing]);
  // Ctrl or Cmd and S saves at once, wherever on the page it is pressed, and never the browser's way.
  useEffect(() => {
    if (!writes) return;
    let over = false;
    const first = () => {
      over = document.querySelector('.scrim, [role="menu"]') !== null;
    };
    const then = (event: KeyboardEvent) => {
      const where = whereOf(event.target, head.current?.closest('.topic-page') ?? null);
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
  const use = (tool: Tool) => (fields.current.get(last.current) ?? [...fields.current.values()][0])?.current.use(tool);
  const said = savedSaid(Object.values(states).filter((state): state is SaveState => state !== undefined), ever);
  return { holding, said, writing, merged, settled: () => setMerged(0), use };
}

/** How saving stands, at the head: nothing until something is typed. */
export function SavedMark({ held }: { held: ReturnType<typeof useHolding> }) {
  return (
    <span class="topic-saved" role="status" data-said={held.said ?? ''}>
      {held.said}
    </span>
  );
}

/**
 * The tools of what is being written, on a line of their own at the foot of the head, in sight wherever the page is;
 * at its end, where the page takes comments (an article's), Comment: on the words chosen in it, as the bar over them
 * and Ctrl or Cmd, Alt and M do (`comment.add`), and with none chosen on the page as a whole (`onComment`: its drawer's
 * Comments, the box there given the keyboard).
 */
export function EditingTools({ held, onComment }: { held: ReturnType<typeof useHolding>; onComment?: () => void }) {
  const comment = () => {
    // Pressed, the keyboard stays where it was (`onMouseDown` below): in a document, with what is chosen in it.
    const at = document.activeElement;
    const inDoc = at?.closest('.topic-doc .ProseMirror') ?? null;
    if (inDoc && runCommand('comment.add', { el: inDoc, here: contextsAt(inDoc) })) return;
    onComment?.();
  };
  return (
    <div class="topic-editing-tools">
      <Formatting apply={held.use} offers={TOOLS} />
      {onComment && (
        <>
          <span class="format-rule" aria-hidden="true" />
          <button type="button" class="ghost topic-comment-tool" data-tip="Comment on the words chosen (Ctrl+Alt+M), or on the page" onMouseDown={(event) => event.preventDefault()} onClick={comment}>
            <svg width="15" height="15" viewBox="0 0 16 16" aria-hidden="true">
              <path d="M2.5 3.5h11v7h-6l-3 2.5v-2.5h-2z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round" />
            </svg>
            Comment
          </button>
        </>
      )}
    </div>
  );
}

/** Said where a save was put together with a change made elsewhere and both changed the same lines: both are kept, and nothing is lost. */
export function MergedNotice({ held }: { held: ReturnType<typeof useHolding> }) {
  if (held.merged === 0) return null;
  return (
    <p class="topic-merged" role="status">
      <span>
        Somebody else changed the same lines while you wrote. Both are kept, yours first: take out what is not wanted. The page's History has each as it was.
      </span>
      <button type="button" class="ghost" onClick={held.settled}>
        OK
      </button>
    </p>
  );
}
