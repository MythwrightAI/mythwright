// The layout blocks of a page: columns, a section across the page, a grid
// of cards, a button, a gallery of pictures, a component of the project's
// design library and a form, read from what was written and written back.
// A function of plain text with nothing of the page in it, so that its
// tests can read it; `layoutdrawn.ts` draws them, in the factory and on a
// project's site alike.
//
// Each is a block of code in a language of its own, as an article's boxes
// are (`boxes.ts`), so that a page stays text an agent can write and a
// person can diff, and goes through the block editor and every revision as
// it was. What it holds is a few lines of `key: value` at its top, and
// blocks as any text has them; a column or a card ends at a line `---`:
//
//   ````columns                         two or three columns, each holding blocks
//   ## Fast                             (four marks round it where what it holds
//   Words.                               has blocks of code: `codeblocks.ts`)
//   ---
//   ## Cheap
//   ```button
//   text: Start
//   to: /pricing
//   ```
//   ````
//
//   ```section                          a band across the page
//   background: color.surface-raised   its keys: tokens of the design library (`blockstyles.ts`)
//   spacing: space.8
//   Words, of any blocks.
//   ```
//
//   ```cards                            a grid of cards, each holding blocks
//   ### One
//   ---
//   ### Two
//   ```
//
//   ```button                           a link that looks like a button
//   text: Read the guide
//   to: /guide                          a route of the site, or an https:// or mailto: address
//   tone: secondary                     (primary where it says none)
//   ```
//
//   ```gallery                          pictures, one a line, in a grid
//   ![A frog](attachment:ratt_1)
//   ```
//
//   ```component                        a component of the design library, drawn
//   name: card                           as the canvas draws it
//   variant: Flat
//   title: Pro                          each other line one of its props
//   ```
//
//   ```form                             a form of the design system, kept as the
//   name: contact                        site's forms are (design.md, Websites)
//   table: leads
//   url: https://example.com/contact
//   sent: Thank you: we will write back.
//   field: Email | email | required
//   field: Plan | select | Free, Pro
//   field: Message | textarea
//   field: The terms | checkbox | required
//   submit: Send
//   ```
//
// Any of them may say its id first, `id: hero` (`blockids.ts`): taken off
// before the block is read as its language, so that it is no prop of a
// component and no words of a column, and kept on what it is read as.
//
// Each reads back to what it was written from, line for line, where it was
// written as `layoutText` writes it (`layouts.test.ts`); one that cannot be
// read says what is wrong with it in a sentence, and is drawn as its code.

import { namedOf } from './blockids.ts';
import { isStyleKey, keysRead } from './blockstyles.ts';
import type { StyleKey, Styled } from './blockstyles.ts';
import { figureOf, written } from './pictures.ts';
import type { Picture } from './pictures.ts';

/** The languages of the blocks that lay a page out, as `codeblocks.ts` keeps a language: in small letters. */
export const LAYOUT_LANGUAGES = ['columns', 'section', 'cards', 'button', 'gallery', 'component', 'form'] as const;
export type LayoutLanguage = (typeof LAYOUT_LANGUAGES)[number];

/** What a form's field may be: an input's types, a box of several lines, a choice among options, a tick. */
export const FIELD_TYPES = ['text', 'email', 'number', 'tel', 'url', 'password', 'search', 'textarea', 'select', 'checkbox'] as const;
export type FieldType = (typeof FIELD_TYPES)[number];

export interface FormField {
  label: string;
  type: FieldType;
  required: boolean;
  /** A select's choices; nothing for any other. */
  options: string[];
}

export type Layout = (
  | { is: 'columns'; keys: StyleKey[]; columns: string[] }
  | { is: 'section'; keys: StyleKey[]; text: string }
  | { is: 'cards'; keys: StyleKey[]; cards: string[] }
  | { is: 'button'; text: string; to: string; tone: 'primary' | 'secondary' }
  | { is: 'gallery'; pictures: Picture[] }
  | { is: 'component'; name: string; variant: string | null; props: [string, string][] }
  | { is: 'form'; name: string; table: string | null; url: string | null; sent: string | null; fields: FormField[]; submit: string | null }
) & {
  /** Its id, where it says one (`blockids.ts`). */
  id?: string;
};

/** A block read as a layout, or what is wrong with it, in one line. */
export type LayoutRead = { layout: Layout } | { wrong: string };

/**
 * Whether a key is one a layout block that holds blocks reads at its top besides its id (`blockids.ts`): its style
 * (`blockstyles.ts`), what the editor keeps out of sight as it types the rest in place (`laidframe.ts`) and the Design
 * panel changes. A line saying any other is words of the block.
 */
export const isHeadKey = (key: string): boolean => isStyleKey(key);

/** How many columns a block of them has, at least and at most. */
export const LEAST_COLUMNS = 2;
export const MOST_COLUMNS = 3;
/** The most cards a grid holds. */
export const MOST_CARDS = 24;

/** Whether a block of code in a language lays a page out. */
export const isLayoutLanguage = (lang: string | undefined): lang is LayoutLanguage => (LAYOUT_LANGUAGES as readonly string[]).includes(lang ?? '');

/** A name a token, a component, a prop or a table is called by: letters, digits, `.`, `-` and `_`. */
const NAME = /^[A-Za-z0-9][A-Za-z0-9._-]*$/;

/** A line as `key: value`, where it is one. */
function keyed(line: string): { key: string; value: string } | null {
  const found = /^([A-Za-z][\w.-]*)[ \t]*:(?:[ \t]+(.*)|[ \t]*)$/.exec(line.trim());
  return found ? { key: found[1]!, value: (found[2] ?? '').trim() } : null;
}

/** The lines that say something, each with its number in the block (from 1). */
const said = (text: string) =>
  text
    .split('\n')
    .map((line, at) => ({ line: line.trim(), n: at + 1 }))
    .filter(({ line }) => line !== '');

/** Text with the empty lines at either end taken off. */
const trimmed = (text: string): string => text.replace(/^(?:[ \t]*\n)+/, '').replace(/(?:\n[ \t]*)+$/, '').replace(/^[ \t]*$/, '');

/**
 * What a block holds, in parts at each line `---` that is not inside a block of code it holds, each as the lines it is,
 * and each line that parts them as it is written: what the editor types a column or a card in, and writes back with
 * the very lines that parted them (`laidframe.ts`).
 */
export function partLines(lines: readonly string[]): { parts: string[][]; seps: string[] } {
  const parts: string[][] = [[]];
  const seps: string[] = [];
  let fence: string | null = null;
  for (const line of lines) {
    const marks = /^\s*(`{3,}|~{3,})/.exec(line)?.[1] ?? null;
    if (fence === null && marks) fence = marks;
    else if (fence !== null && marks && marks[0] === fence[0] && marks.length >= fence.length && line.trim() === marks) fence = null;
    if (fence === null && line.trim() === '---') {
      seps.push(line);
      parts.push([]);
    } else parts.at(-1)!.push(line);
  }
  return { parts, seps };
}

/** What a block holds, in parts at each line `---` that is not inside a block of code it holds. */
export function partsAt(text: string): string[] {
  return partLines(text.split('\n')).parts.map((lines) => trimmed(lines.join('\n')));
}

/** The keys at the top of a block that holds blocks, read (`blockstyles.ts`), and the rest of it: a key said again is words. */
export function headOf(lang: Styled, text: string): { keys: StyleKey[]; rest: string } {
  const lines = text.split('\n');
  const pairs: { key: string; value: string }[] = [];
  let at = 0;
  for (; at < lines.length; at += 1) {
    const pair = keyed(lines[at]!);
    if (!pair || !isHeadKey(pair.key) || pairs.some((one) => one.key === pair.key)) break;
    pairs.push(pair);
  }
  return { keys: keysRead(lang, pairs), rest: trimmed(lines.slice(at).join('\n')) };
}

/** Whether `to` is where a button may lead: a route of the site, or an address somewhere. */
export const isLeading = (to: string): boolean => /^\/(?!\/)\S*$/.test(to) || /^(https?:\/\/|mailto:)\S+$/.test(to);

/** A field's name, as a form sends it and a table keeps it: its label in small letters, its words joined by `-`. */
export function fieldName(label: string): string {
  return (
    label
      .toLowerCase()
      .normalize('NFKD')
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-+|-+$/g, '') || 'field'
  );
}

/** A form's field from its line: `<label> | <type>`, then `required`, and a select's options. */
function fieldOf(value: string, n: number): FormField | string {
  const [label, type, ...more] = value.split('|').map((part) => part.trim());
  if (!label) return `Line ${n} says no label: write it field: <label> | <type>.`;
  if (!type || !(FIELD_TYPES as readonly string[]).includes(type)) return `Line ${n}: a field is one of ${FIELD_TYPES.join(', ')}.`;
  const field: FormField = { label, type: type as FieldType, required: false, options: [] };
  for (const part of more) {
    if (part === 'required' && !field.required) field.required = true;
    else if (field.type === 'select' && field.options.length === 0 && part !== '') field.options = part.split(',').map((one) => one.trim()).filter(Boolean);
    else return `Line ${n} says “${part}”: after its type a field says required, and a select its options, A, B.`;
  }
  if (field.type === 'select' && field.options.length === 0) return `Line ${n} is a select with nothing to choose: write its options after it, | A, B.`;
  return field;
}

/** A form: its keys, its fields a line each, and what sends it. */
function formOf(text: string): LayoutRead {
  let form: Extract<Layout, { is: 'form' }> = { is: 'form', name: '', table: null, url: null, sent: null, fields: [], submit: null };
  for (const { line, n } of said(text)) {
    const pair = keyed(line);
    if (!pair) return { wrong: `Line ${n} is not written as key: value.` };
    if (pair.key === 'field') {
      const field = fieldOf(pair.value, n);
      if (typeof field === 'string') return { wrong: field };
      form.fields.push(field);
      continue;
    }
    if (!['name', 'table', 'url', 'sent', 'submit'].includes(pair.key)) return { wrong: `Line ${n} says ${pair.key}, which a form does not: it says name, table, url, sent, field and submit.` };
    if (pair.value === '') return { wrong: `Line ${n} says nothing after “${pair.key}:”.` };
    form = { ...form, [pair.key]: pair.value };
  }
  if (!NAME.test(form.name)) return { wrong: 'A form needs a name of letters, digits and -: name: contact.' };
  if (form.table !== null && !/^[a-z][a-z0-9-]*$/.test(form.table)) return { wrong: `${form.table} is no table's name: a table is called by small letters, digits and -.` };
  if (form.url !== null && !/^https?:\/\/\S+$/.test(form.url)) return { wrong: `${form.url} is no address: a form is sent to an https:// address.` };
  if (form.fields.length === 0) return { wrong: 'A form needs a field at least: field: Email | email | required.' };
  return { layout: form };
}

/** Columns or cards: what they hold, in parts at each line `---`. */
function partedOf(is: 'columns' | 'cards', text: string): LayoutRead {
  const { keys, rest } = headOf(is, text);
  const parts = partsAt(rest);
  if (is === 'columns' && (parts.length < LEAST_COLUMNS || parts.length > MOST_COLUMNS)) {
    return { wrong: `Columns are two or three, each ended by a line ---: this has ${parts.length}.` };
  }
  if (is === 'cards' && parts.length > MOST_CARDS) return { wrong: `A grid holds ${MOST_CARDS} cards at most: this has ${parts.length}.` };
  const empty = parts.findIndex((part) => part === '');
  if (empty >= 0) return { wrong: `${is === 'columns' ? 'Column' : 'Card'} ${empty + 1} says nothing.` };
  return { layout: is === 'columns' ? { is, keys, columns: parts } : { is, keys, cards: parts } };
}

/** A block in a layout's language, read as its layout, or what is wrong with it: its id taken off first, and kept on it. */
export function layoutOf(lang: LayoutLanguage, text: string): LayoutRead {
  const named = namedOf(text);
  if ('wrong' in named) return named;
  const found = unnamedOf(lang, named.rest);
  return named.id !== null && 'layout' in found ? { layout: { ...found.layout, id: named.id } } : found;
}

/** A block in a layout's language with no id, read as its layout, or what is wrong with it. */
function unnamedOf(lang: LayoutLanguage, text: string): LayoutRead {
  if (lang === 'columns' || lang === 'cards') return partedOf(lang, text);
  if (lang === 'form') return formOf(text);
  if (lang === 'section') {
    const { keys, rest } = headOf('section', text);
    if (rest === '') return { wrong: 'A section says nothing: write what it holds under its keys.' };
    return { layout: { is: 'section', keys, text: rest } };
  }
  if (lang === 'gallery') {
    const pictures: Picture[] = [];
    for (const { line, n } of said(text)) {
      const picture = figureOf(line);
      if (!picture) return { wrong: `Line ${n} is no picture: a gallery is a picture a line, ![what it shows](attachment:<id>).` };
      pictures.push(picture);
    }
    return pictures.length ? { layout: { is: 'gallery', pictures } } : { wrong: 'A gallery holds a picture at least.' };
  }
  const pairs: { key: string; value: string; n: number }[] = [];
  for (const { line, n } of said(text)) {
    const pair = keyed(line);
    if (!pair) return { wrong: `Line ${n} is not written as key: value.` };
    if (pair.value === '') return { wrong: `Line ${n} says nothing after “${pair.key}:”.` };
    if (pairs.some((one) => one.key === pair.key)) return { wrong: `Line ${n} says ${pair.key} a second time.` };
    pairs.push({ ...pair, n });
  }
  const value = (key: string) => pairs.find((one) => one.key === key)?.value ?? null;
  if (lang === 'button') {
    const other = pairs.find((one) => !['text', 'to', 'tone'].includes(one.key));
    if (other) return { wrong: `Line ${other.n} says ${other.key}, which a button does not: it says text, to and tone.` };
    const [words, to, tone] = [value('text'), value('to'), value('tone') ?? 'primary'];
    if (!words) return { wrong: 'A button says what it says: text: Read more.' };
    if (!to || !isLeading(to)) return { wrong: `A button leads to a route of the site, /pricing, or an https:// or mailto: address${to ? `, and not ${to}` : ''}.` };
    if (tone !== 'primary' && tone !== 'secondary') return { wrong: `A button's tone is primary or secondary, and not ${tone}.` };
    return { layout: { is: 'button', text: words, to, tone } };
  }
  const name = value('name');
  if (!name || !NAME.test(name)) return { wrong: 'A component is named first: name: card.' };
  const props = pairs.filter((one) => one.key !== 'name' && one.key !== 'variant').map((one): [string, string] => [one.key, one.value]);
  return { layout: { is: 'component', name, variant: value('variant'), props } };
}

/** A block's keys as lines, as written. */
const keyLines = (keys: readonly StyleKey[]): string[] => keys.map((one) => `${one.key}: ${one.value}`.trimEnd());

/** A layout as its block holds it, its id first where it has one: what `layoutOf` reads back to the same. */
export function layoutText(layout: Layout): string {
  const text = unnamedText(layout);
  return layout.id === undefined ? text : `id: ${layout.id}\n${text}`;
}

function unnamedText(layout: Layout): string {
  switch (layout.is) {
    case 'columns':
      return [...keyLines(layout.keys), layout.columns.join('\n---\n')].join('\n');
    case 'cards':
      return [...keyLines(layout.keys), layout.cards.join('\n---\n')].join('\n');
    case 'section':
      return [...keyLines(layout.keys), layout.text].join('\n');
    case 'button':
      return [`text: ${layout.text}`, `to: ${layout.to}`, ...(layout.tone === 'secondary' ? ['tone: secondary'] : [])].join('\n');
    case 'gallery':
      return layout.pictures.map(written).join('\n');
    case 'component':
      return [`name: ${layout.name}`, ...(layout.variant ? [`variant: ${layout.variant}`] : []), ...layout.props.map(([key, value]) => `${key}: ${value}`)].join('\n');
    case 'form': {
      const said = (['name', 'table', 'url', 'sent'] as const).flatMap((key) => (layout[key] === null ? [] : [`${key}: ${layout[key]}`]));
      const fields = layout.fields.map((field) => `field: ${[field.label, field.type, ...(field.required ? ['required'] : []), ...(field.options.length ? [field.options.join(', ')] : [])].join(' | ')}`);
      return [...said, ...fields, ...(layout.submit ? [`submit: ${layout.submit}`] : [])].join('\n');
    }
  }
}

/** A block of `text` in `lang` as a page keeps it: between marks one longer than any it holds, three at least. */
export function fenced(lang: string, text: string): string {
  const longest = Math.max(2, ...[...text.matchAll(/^\s*(`{3,})/gm)].map((found) => found[1]!.length));
  const marks = '`'.repeat(longest + 1);
  return `${marks}${lang}\n${text}\n${marks}`;
}
