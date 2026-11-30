// Which of a topic's documents (its post, the article, and its summary) are
// open to be written on its page, as the page keeps it by its tab, and what
// pressing Edit, a summary's own Edit, or opening the article at one of its
// headings comes to (`TopicPage`'s `edit`, `views/topicdoc.tsx`). It holds
// nothing of the page, so that its cases can read it.

import type { Anchor } from './anchors.ts';
import type { Act } from './write/barbuilt.ts';

/** A topic's documents that are written in place. */
export type DocName = 'body' | 'summary';

/**
 * Which of a topic's documents are open to be written, as its page keeps
 * it: each until it is saved or left. Each time one is opened by a press
 * (`asked` counts them) the cursor is put in the one said (`focus`), and
 * the article opened at a heading (`at`, the heading's slug: `contents.ts`)
 * has it at the start of that heading's section.
 */
export interface Editing {
  /** Words chosen while it was read, and what was pressed on the bar over them: done as it is opened. */
  chosen?: Chosen | null;
  body?: boolean;
  summary?: boolean;
  at?: string | null;
  focus?: DocName;
  asked?: number;
}

/** Words chosen while a document was read, by what they say, and what was asked of them. */
export interface Chosen {
  anchor: Anchor;
  act: Act;
}

/** What a document is handed of what is open to be written: words chosen as it was read only to the one they were chosen in. */
export function openOf(editing: Editing, name: DocName): { open: boolean; focus?: number; at?: string | null; chosen?: Chosen } {
  const chosen = editing.focus === name && editing.chosen ? { chosen: editing.chosen } : {};
  return { open: editing[name] === true, focus: editing.focus === name ? editing.asked : undefined, at: name === 'body' ? (editing.at ?? null) : null, ...chosen };
}

/** What is open once something is pressed on the bar over words chosen in a document read: that document, the words chosen in it, and that done to them. */
export function choseIn(editing: Editing, name: DocName, chosen: Chosen): Editing {
  return { ...opened(editing, name, true), chosen };
}

/** What is open to be written once one document is opened by a press, or left. */
export function opened(editing: Editing, name: DocName, open: boolean, at: string | null = null): Editing {
  if (!open) return { ...editing, [name]: false, chosen: null, ...(name === 'body' ? { at: null } : {}) };
  return { ...editing, [name]: true, focus: name, asked: (editing.asked ?? 0) + 1, chosen: null, ...(name === 'body' ? { at } : {}) };
}

/**
 * What is open once Edit is pressed at the head, or the article is opened at
 * one of its headings (`at`, its slug): the article, the cursor in it where no heading
 * is said; and its summary with it where it has one and no heading is said.
 */
export function editAll(editing: Editing, at: string | null, summary: boolean): Editing {
  const body = opened(editing, 'body', true, at);
  return at === null && summary ? { ...body, summary: true } : body;
}

/**
 * How a document being written stands, as its field says it to the page:
 * whether it may be left (opened by a press, typed in, or begun where it
 * said nothing), and whether something typed in it is not saved yet.
 */
export interface Held {
  leavable: boolean;
  unsaved: boolean;
}

/**
 * What the page's head says of its documents: whether any is being written
 * (the head shows Editing, Done and Cancel), and whether leaving them would
 * lose something typed (Cancel and Escape ask first).
 */
export function heldOf(fields: Partial<Record<DocName, Held>>): { editing: boolean; unsaved: boolean } {
  const all = Object.values(fields).filter((one): one is Held => one !== undefined && one.leavable);
  return { editing: all.length > 0, unsaved: all.some((one) => one.unsaved) };
}

/**
 * A key pressed while a page's documents may be being written. `used`:
 * something took it already (a menu or picker in the editor, the editor's own
 * keys). `where`: in a document being written, elsewhere on the page, in
 * another field of the page (its title), or outside the page (its drawer).
 * `over`: a dialog or a menu was open as it was pressed; `drawer`: the drawer
 * was, which Escape puts away first.
 */
export interface Press {
  key: string;
  ctrl: boolean;
  meta: boolean;
  alt: boolean;
  shift: boolean;
  used: boolean;
  where: 'doc' | 'page' | 'field' | 'away';
  over: boolean;
  drawer: boolean;
}

/**
 * What a key comes to while the page is being written: Escape leaves
 * (`leave`, which asks first where something is unsaved) only where nothing
 * else used it or would have; Ctrl or Cmd and S saves and stays (`save`),
 * and only keeps the browser from saving the page (`hold`) under a dialog or
 * a menu. Anything else, and anything while nothing is written, is not the
 * page's (`null`).
 */
export function pressOf(press: Press, editing: boolean): 'leave' | 'save' | 'hold' | null {
  if (!editing || press.used) return null;
  if (press.key === 'Escape') {
    const plain = !press.ctrl && !press.meta && !press.alt && !press.shift;
    return plain && !press.over && !press.drawer && (press.where === 'doc' || press.where === 'page') ? 'leave' : null;
  }
  const saves = press.key.toLowerCase() === 's' && (press.ctrl || press.meta) && !press.alt && !press.shift;
  if (!saves || press.where === 'away') return null;
  return press.over ? 'hold' : 'save';
}
