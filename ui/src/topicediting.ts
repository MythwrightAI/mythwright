// A topic's documents (its post, the article, and its summary) as its page
// writes them: always, in place, for whoever may change the topic, with no
// editing to begin or end (`views/topicdoc.tsx`, saving: `topicsaving.ts`).
// What the page keeps by its tab of them is only where it asked the cursor
// to go: into a document that was just begun (Add summary, Write an
// article, Add post). And what a key comes to there: Ctrl or Cmd and S
// saves at once. It holds nothing of the page, so that its cases can read
// it.

/** A topic's documents that are written in place, and a row's page (card 1114, `rowpage.ts`). */
export type DocName = 'body' | 'summary' | 'page';

/**
 * Where the page asked the cursor to go, as it keeps it by its tab: into
 * `focus`, once for each press (`asked` counts them).
 */
export interface Editing {
  focus?: DocName;
  asked?: number;
}

/** What a document is handed of it: the press that puts the cursor in it, where one is for it. */
export function openOf(editing: Editing, name: DocName): { focus?: number } {
  return { focus: editing.focus === name ? editing.asked : undefined };
}

/** The cursor asked into `name` by a press. */
export function focusIn(editing: Editing, name: DocName): Editing {
  return { focus: name, asked: (editing.asked ?? 0) + 1 };
}

/**
 * A key pressed on a topic's page. `used`: something took it already (the
 * editor saved on its own Ctrl and S). `where`: in a document, elsewhere on
 * the page, in another field of the page (its title), or outside the page
 * (its drawer). `over`: a dialog or a menu was open as it was pressed.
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
}

/**
 * What a key comes to on a page whoever may change it writes: Ctrl or Cmd
 * and S saves at once (`save`), and only keeps the browser from saving the
 * page (`hold`) under a dialog or a menu. Anything else is not the page's.
 */
export function pressOf(press: Press, writes: boolean): 'save' | 'hold' | null {
  if (!writes || press.used) return null;
  const saves = press.key.toLowerCase() === 's' && (press.ctrl || press.meta) && !press.alt && !press.shift;
  if (!saves || press.where === 'away') return null;
  return press.over ? 'hold' : 'save';
}
