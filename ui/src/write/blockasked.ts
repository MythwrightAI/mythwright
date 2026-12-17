// What the Design panel asks a page's editor (card 1221, P5), and each change of an editor's words it reads again on:
// the asking half of `blockkeyed.ts`, which the panel takes without fetching the editor's code (card 1321). The editor
// that hears it is `blockkeyed.ts`'s `blockKeyed`.

import { signal } from '@preact/signals';
import type { Tool } from '../format.ts';

/** What the panel asks an editor of a page. */
export const KEY_ASKED = 'block-key-asked';
export const PUT_ASKED = 'block-put-asked';
export const TEXT_ASKED = 'block-text-asked';
/** What the panel asks a page of its writing: a tool used where its caret is (`askTool`), heard by the page (`topicheld.tsx`). */
export const TOOL_ASKED = 'page-tool-asked';

/** Each change of an editor's words, by the page it is of: what the panel reads the chosen block again on. */
export const editorChanged = signal<Record<string, number>>({});

/** What an asking carries, and what the editor that heard it says back. */
export interface Asked<T> {
  page: string;
  done: boolean;
  said?: T;
}

/** Asks the editor of `page` to have its block `id` say `value` for `key` (nothing: take it out); whether one did. */
export function askBlockKey(page: string, id: string, key: string, value: string | null): boolean {
  const detail: Asked<never> & { id: string; key: string; value: string | null } = { page, id, key, value, done: false };
  document.dispatchEvent(new CustomEvent(KEY_ASKED, { detail }));
  return detail.done;
}

/** Asks the editor of `page` to put `text` (Markdown) after its block `after`, else where its caret is; whether one did. */
export function askBlockPut(page: string, text: string, after: string | null): boolean {
  const detail: Asked<never> & { text: string; after: string | null } = { page, text, after, done: false };
  document.dispatchEvent(new CustomEvent(PUT_ASKED, { detail }));
  return detail.done;
}

/** Asks the page `page` to use `tool` (`format.ts`) on the document of it last written in, where its caret is; whether one did. */
export function askTool(page: string, tool: Tool): boolean {
  const detail: Asked<never> & { tool: Tool } = { page, tool, done: false };
  document.dispatchEvent(new CustomEvent(TOOL_ASKED, { detail }));
  return detail.done;
}

/** The block `id`'s whole text as the editor of `page` holds it now; nothing where no editor holds it. */
export function blockTextNow(page: string, id: string): string | null {
  const detail: Asked<string | null> & { id: string } = { page, id, done: false };
  document.dispatchEvent(new CustomEvent(TEXT_ASKED, { detail }));
  return detail.done ? (detail.said ?? null) : null;
}

