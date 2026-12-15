// The layout blocks whose words are typed in place in the block editor
// (card 1221, spec 1246 q4: a section's and each column's and card's words
// are written as the page's are, not as code), and what of each block's
// text is its frame: kept as written while only its words change.
//
// A block's text is its frame and its words:
//
//   ````columns                  the line that opens it, as written
//   id: plans                    its keys (`isHeadKey`, and `id:`), out of sight
//   ## Fast                      a part: typed in place
//   Words.
//   ---                          a line that parts two of them, as written
//   ## Cheap
//   ````                         the line that closes it, as written
//
// The editor holds the frame beside the words, and writes a block nobody
// changed back as the very text it was read from, and one whose words
// changed with only those words written again (`write/laidkept.ts`). A
// block that cannot be read as its layout (`layouts.ts` says what is
// wrong), or whose id stands where the editor would show it as words, is
// drawn as it was, its text shown with Edit as text.
//
// A tabs block (card 1486, `tabsblock.ts`) is typed in place too, at the top
// of a page: its parts are its tabs, each begun by its heading line
// (`## Notes`), kept on the part as written (`heads`) and shown as the row of
// tabs, not as words; what stands under it to the next is the tab's words.
//
// A function of plain text with nothing of the page in it (`laidframe.test.ts`).

import { namedOf } from './blockids.ts';
import { isHeadKey, layoutOf, partLines } from './layouts.ts';

/** The layout blocks whose words are typed in place: those that hold blocks, and a page's tabs (card 1486). */
export const TYPED_IN_PLACE = ['section', 'columns', 'cards', 'tabs'] as const;
export type TypedLanguage = (typeof TYPED_IN_PLACE)[number];

/** Whether a block of code's language is one whose words are typed in place. */
export const isTypedInPlace = (lang: string | null | undefined): lang is TypedLanguage => (TYPED_IN_PLACE as readonly string[]).includes(lang ?? '');

/** The language a block of code says first, in small letters. */
export const langOf = (params: string): string => (params.trim().split(/\s+/)[0] ?? '').toLowerCase();

/** What a typed block holds inside its fences: its keys' lines, its parts' lines, and the lines that part them; a tabs block's tabs' headings, one a part. */
export interface Inside {
  keys: string[];
  parts: string[][];
  seps: string[];
  heads?: string[];
}

/** A line that begins a tab, as the page reads a second-level heading (`prose.ts`): `## ` and its name. */
export const TAB_HEAD = /^## +\S/;

/**
 * A tabs block's lines (`inner`) as its tabs: each begun by its heading line, with the lines under it to the next one
 * outside a block of code; nothing where anything but empty lines stands before the first, or it has none, which the
 * page shows as its code with what is wrong (`tabsblock.ts`).
 */
export function tabsInside(inner: string): Inside | null {
  const heads: string[] = [];
  const parts: string[][] = [];
  let fence: string | null = null;
  for (const line of inner.split('\n')) {
    const marks = /^\s*(`{3,}|~{3,})/.exec(line)?.[1] ?? null;
    if (fence === null && TAB_HEAD.test(line)) {
      heads.push(line);
      parts.push([]);
      continue;
    }
    if (fence === null && marks) fence = marks;
    else if (fence !== null && marks && marks[0] === fence[0] && marks.length >= fence.length && line.trim() === marks) fence = null;
    if (parts.length === 0) {
      if (line.trim() !== '') return null;
      continue;
    }
    parts.at(-1)!.push(line);
  }
  // Empty lines before the first tab keep nothing apart: a block changed is written without them.
  if (heads.length === 0) return null;
  return { keys: [], parts, seps: [], heads };
}

/** The name a tab's heading line says, as its row shows it: the line without its marks. */
export const tabName = (head: string): string => head.replace(/^##\s+/, '').replace(/\s+#+\s*$/, '').trim();

/** A line `key: value`, as the layout blocks' keys are written (`blockids.ts`). */
const KEYED = /^([A-Za-z][\w.-]*)[ \t]*:(?:[ \t]+.*|[ \t]*)$/;

/**
 * What a block in `lang` holds (`inner`, its text between its fences), as its keys and its parts; nothing where it is
 * not read as its layout, or says its id where the editor would show it as words.
 */
export function insideOf(lang: TypedLanguage, inner: string): Inside | null {
  if (lang === 'tabs') return tabsInside(inner);
  if ('wrong' in layoutOf(lang, inner)) return null;
  const lines = inner.split('\n');
  const keys: string[] = [];
  const said = new Set<string>();
  for (const line of lines) {
    const key = KEYED.exec(line.trim())?.[1];
    if (key === undefined || !(key === 'id' || isHeadKey(key)) || said.has(key)) break;
    said.add(key);
    keys.push(line);
  }
  // Its id, where it says one, is among the keys kept out of sight: else it would be words in the editor.
  const named = namedOf(inner);
  if ('wrong' in named || (named.id !== null && !said.has('id'))) return null;
  const rest = lines.slice(keys.length);
  const { parts, seps } = lang === 'section' ? { parts: [rest], seps: [] } : partLines(rest);
  return { keys, parts, seps };
}

/** What a block holds, written from its keys, parts and the lines that part them. */
export const insideText = (inside: Inside): string =>
  inside.heads
    ? inside.parts.flatMap((part, nth) => [inside.heads![nth] ?? '## Tab', ...part]).join('\n')
    : [...inside.keys, ...inside.parts.flatMap((part, nth) => (nth === 0 ? part : [inside.seps[nth - 1] ?? '---', ...part]))].join('\n');

/** A block's whole text read as its frame: the lines that open and close it, its fence, its language, and what it holds. */
export interface Frame extends Inside {
  open: string;
  close: string;
  fence: string;
  params: string;
}

/** The lines at the very start of a line that would close a block fenced by `fence`, or open another in it. */
const FENCES = /^ {0,3}(`{3,}|~{3,})/gm;

/** A whole block's text (`fence` and language, what it holds, its closing fence) read as its frame; nothing where it is no typed block. */
export function frameOf(text: string): Frame | null {
  const lines = text.split('\n');
  if (lines.length < 3) return null;
  const fence = /^(`{3,}|~{3,})/.exec(lines[0]!)?.[1];
  if (!fence) return null;
  const params = lines[0]!.slice(fence.length);
  const lang = langOf(params);
  const close = lines.at(-1)!;
  if (!isTypedInPlace(lang) || !closes(close, fence)) return null;
  const inside = insideOf(lang, lines.slice(1, -1).join('\n'));
  return inside && { ...inside, open: lines[0]!, close, fence, params };
}

/** Whether a line closes a block fenced by `fence`: as many of its marks or more, and nothing else but spaces. */
export function closes(line: string, fence: string): boolean {
  const found = /^ {0,3}(`{3,}|~{3,})[ \t]*$/.exec(line);
  return found !== null && found[1]![0] === fence[0] && found[1]!.length >= fence.length;
}

/**
 * The fence a block holding `inner` is written between: `fence`, as it was written, where nothing it holds could close
 * it; else backticks one more than any run at a line's start it holds, three at least, as `layouts.ts` fences one.
 */
export function fenceFor(fence: string, inner: string): string {
  const runs = [...inner.matchAll(FENCES)].map((found) => found[1]!);
  const longest = (char: string) => Math.max(0, ...runs.filter((run) => run[0] === char).map((run) => run.length));
  if (/^(`{3,}|~{3,})$/.test(fence) && fence.length > longest(fence[0]!)) return fence;
  return '`'.repeat(Math.max(3, longest('`') + 1));
}

/** What a typed block's keys (`id: hero` a line) say of `key`, the first that says it; nothing where none does. */
export function keyIn(keys: string, key: string): string | null {
  for (const line of keys.split('\n')) {
    const found = /^([A-Za-z][\w.-]*)[ \t]*:(?:[ \t]+(.*)|[ \t]*)$/.exec(line.trim());
    if (found && found[1] === key) return (found[2] ?? '').trim();
  }
  return null;
}
