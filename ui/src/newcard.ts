// A card before it is one: what is written of it in the drawer that the
// board's Add card opens (`views/newcard.tsx`), and what is said to the
// board when it is added.
//
// Adding takes a card's title, what it says, its column, its labels and
// what else its board keeps of a card (`POST /board/<project>/items`,
// `studio::board::adding::New`). Whom it is assigned to and the day it is
// wanted by are a card's own and adding takes neither, so they are given
// it right after, as a change to the card it then is. Nothing is said to
// the board until Add is pressed: a form that is put away has added
// nothing.

/** What is written of a card in its form, each as its input holds it. */
export interface Filled {
  title: string;
  body: string;
  labels: string[];
  /** The column it is to stand in. */
  status: string;
  /** `agent:<name>`, or nothing for nobody. */
  assignee: string;
  /** `2026-11-30`, or nothing for no day. */
  due: string;
  /** What else its board keeps of a card: only the fields somebody gave a value here. */
  more: Record<string, unknown>;
}

/** A new card's form as it opens: nothing written, and standing in `column`, the board's first. */
export function blank(column: string): Filled {
  return { title: '', body: '', labels: [], status: column, assignee: '', due: '', more: {} };
}

/** Whether what is written can be added: a card needs a title, and one of spaces is none. */
export function addable(filled: Filled): boolean {
  return filled.title.trim() !== '';
}

/** What adding a card is said with. */
export interface Adding {
  title: string;
  body?: string;
  status?: string;
  labels?: string[];
  fields?: Record<string, unknown>;
}

/** Whether a field was given something: one filled in and cleared again says nothing of itself. */
const said = (value: unknown): boolean => value !== undefined && value !== null && value !== '' && !(Array.isArray(value) && value.length === 0);

/**
 * What the board is told to add: the card in the column its form says,
 * with what was written. What was left empty is not said, so that the
 * board gives it what it gives a card that says nothing of it.
 */
export function adding(filled: Filled): Adding {
  const fields = Object.fromEntries(Object.entries(filled.more).filter(([, value]) => said(value)));
  return {
    title: filled.title.trim(),
    ...(filled.body.trim() ? { body: filled.body } : {}),
    ...(filled.status ? { status: filled.status } : {}),
    ...(filled.labels.length ? { labels: filled.labels } : {}),
    ...(Object.keys(fields).length ? { fields } : {}),
  };
}

/**
 * What the card is given right after it is added, which adding takes none
 * of: whom it is assigned to, and its day where the board keeps one
 * (`dated`). Nothing where neither was said, and then nothing is changed.
 */
export function givenAfter(filled: Filled, dated: boolean): { assignee?: string; due?: string } | null {
  const after = { ...(filled.assignee ? { assignee: filled.assignee } : {}), ...(dated && filled.due ? { due: filled.due } : {}) };
  return Object.keys(after).length ? after : null;
}
