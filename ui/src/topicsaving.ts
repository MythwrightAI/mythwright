// How a topic's page saves itself as it is written (`views/topicdoc.tsx`,
// `views/topicheld.tsx`): there is no editing to begin or end. Each
// document saves what was typed `SAVE_AFTER_MS` after typing stops, at
// once on Ctrl or Cmd and S, and as the page is left (hidden, closed,
// another tab shown), each save saying what it began from, so that what
// was changed elsewhere meanwhile is put together with it by the daemon
// (`Topics::save`), and the sitting it is part of, so that one sitting is
// one revision (`kernel::topics::folds`). A sitting is the page's own: named
// afresh as the page is opened, and again each time it is left.
//
// What the head says of it is `savedSaid`. Nothing of the page is here, so
// that its cases can read it (`topicsaving.test.ts`).

/** How long after typing stops a document saves what was typed. */
export const SAVE_AFTER_MS = 1000;

/** How one document stands as to saving. */
export type SaveState = 'saved' | 'waiting' | 'saving' | 'failed';

/** A name for a sitting at the page, as the daemon takes one: letters, digits and dashes. */
export function sittingName(now: number, random: number): string {
  return `s-${now.toString(36)}-${Math.floor(random * 36 ** 6).toString(36)}`;
}

/** What is said of a save that failed: the one state the head says in words (`SavedMark`). */
export const NOT_SAVED = 'Not saved';

/**
 * How saving stands for the page's documents: nothing before anything was
 * typed; `Saving…` while anything typed is waiting or being sent; `Not
 * saved` where a save failed (and is tried again by the next typing or
 * Ctrl and S); `Saved` once all is.
 */
export function savedSaid(states: SaveState[], ever: boolean): string | null {
  if (states.includes('failed')) return NOT_SAVED;
  if (states.some((state) => state === 'waiting' || state === 'saving')) return 'Saving…';
  return ever ? 'Saved' : null;
}

/**
 * What a document does with what a save came to (`text`, as the daemon
 * keeps it), where `sent` is what it sent and `showing` what it shows now:
 * where nothing was typed since it was sent, it takes the text as kept as
 * its base (and shows it, where it was put together with a change made
 * elsewhere); where something was, it keeps what it sent as the base of
 * the next save, so that the daemon puts that change together again
 * rather than the page writing over it.
 */
export function afterSave(sent: string, showing: string, text: string): { base: string; show: string | null; again: boolean } {
  if (showing !== sent) return { base: sent, show: null, again: true };
  return { base: text, show: text === sent ? null : text, again: false };
}
