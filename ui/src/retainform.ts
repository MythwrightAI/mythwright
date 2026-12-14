// A retention pipeline's contract as its Form shows it (card 887): its name, the table it keeps, how many days,
// the date field a row is aged by (or when each was made), when a round keeps it, and whether the rest go to the
// Trash or are let go for good. Read from the text and written back into it changing only what changed
// (`contracttoml.ts`), as the Form of a pipeline that fills a table is (`contractform.ts`). The words each part may
// be are the daemon's (`typed::contract::retained`); a test reads them from there.

import { copyDoc, newSection, putSection, readDoc, setRaw, writeDoc, written } from './contracttoml.ts';
import type { Doc, Section, Toml } from './contracttoml.ts';

/** What becomes of the rows past its days (`typed::contract::retained::DELETES`). */
export const RETAIN_DELETES = ['trash', 'forever'] as const;
/** When a round keeps the table (`typed::when::of_retain`). */
export const RETAIN_WHEN = ['every', 'at'] as const;

export interface RetainForm {
  name: string;
  table: string;
  /** As typed: a whole number of days, checked by the daemon. */
  days: string;
  /** A date field of the table; empty for when each row was made. */
  field: string;
  when: string;
  deletes: string;
}

const said = (section: Section | undefined, name: string): Toml | undefined => section?.entries.find((one) => one.key === name)?.value;
const words = (value: Toml | undefined): string => (value === undefined ? '' : String(value));

/** Whether a contract's text keeps a table to its last days (it says `[retain]`), rather than filling one. */
export function isRetention(text: string): boolean {
  return /^\s*\[retain\]\s*(#.*)?$/m.test(text);
}

/** What the Form shows of a retention contract's text. */
export function retainFormOf(text: string): { doc: Doc; form: RetainForm } {
  const doc = readDoc(text);
  const root = doc.sections[0]!;
  const retain = doc.sections.find((one) => one.kind === 'table' && one.name === 'retain');
  return {
    doc,
    form: {
      name: words(said(root, 'name')),
      table: words(said(retain, 'table')),
      days: words(said(retain, 'days')),
      field: words(said(retain, 'field')),
      when: words(said(retain, 'when')),
      deletes: words(said(retain, 'deletes')) || 'trash',
    },
  };
}

/** The contract's text with the Form's parts written into it; every line it did not change as it was. */
export function writeRetainForm(doc: Doc, was: RetainForm, now: RetainForm): string {
  const out = copyDoc(doc);
  const root = out.sections[0]!;
  if (was.name !== now.name) setRaw(root, 'name', written(now.name));
  let retain = out.sections.find((one) => one.kind === 'table' && one.name === 'retain');
  if (!retain) {
    retain = newSection('table', 'retain');
    putSection(out, out.sections.length, retain);
  }
  if (was.table !== now.table) setRaw(retain, 'table', written(now.table));
  // Days a whole number is written as one; anything else as it was typed, in words, for the daemon to refuse.
  if (was.days !== now.days) setRaw(retain, 'days', /^\d+$/.test(now.days.trim()) ? now.days.trim() : now.days.trim() ? written(now.days) : null);
  if (was.field !== now.field) setRaw(retain, 'field', now.field ? written(now.field) : null);
  if (was.when !== now.when) setRaw(retain, 'when', written(now.when));
  if (was.deletes !== now.deletes) setRaw(retain, 'deletes', written(now.deletes));
  return writeDoc(out);
}

/** Where in the Form a sentence of what the daemon refused belongs: a part of `[retain]` (`retain.days`), the name, or nowhere ('') but under it all. */
export function retainPlaced(message: string): { at: string; said: string }[] {
  return message
    .split(/; (?=[`a-z])/)
    .map((said) => said.trim())
    .filter(Boolean)
    .map((said) => {
      const part = /`\[retain\] (table|days|field|when|deletes)\b/.exec(said);
      if (part) return { at: `retain.${part[1]}`, said };
      if (/^`\[retain\]` says `days`/.test(said)) return { at: 'retain.days', said };
      if (/has no field `|to age its rows by|is a \w+, and a row is aged by a date/.test(said)) return { at: 'retain.field', said };
      if (/holds what the factory itself reads|outside the factory's database/.test(said)) return { at: 'retain.table', said };
      if (/^`name`/.test(said)) return { at: 'name', said };
      return { at: '', said };
    });
}
