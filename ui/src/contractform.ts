// A pipeline's contract as the Form of New pipeline that fills a table shows it (card 1292): the parts a designer
// sets (its name, the table it fills, where its rows come from, when, and each field), read from the text and
// written back into it (`contracttoml.ts`), every other part left as it is written and counted (`more`) for the Text
// tab. What the daemon refused is put at the part of the form it names (`placed`). The words each part may be are the
// daemon's (`typed::contract`: KINDS, SOURCES, and what `check` takes of `[sync]`); a test reads them from there.

import { copyDoc, newSection, putSection, readDoc, readValue, setRaw, writeDoc, written } from './contracttoml.ts';
import type { Doc, Section, Toml } from './contracttoml.ts';

/** What a field may be (`typed::contract::KINDS`). */
export const KINDS = ['text', 'number', 'flag', 'date', 'list', 'choice', 'record', 'records'] as const;
/** Where rows may come from that a pipeline fills from today; the others the daemon refuses as not yet. */
export const SOURCE_KINDS = ['event', 'file'] as const;
/** When a file is read again (`typed::when::of_file`); an event's is each. */
export const FILE_WHEN = ['once', 'asked', 'every', 'at', 'watch'] as const;
export const APPROVE = ['shape', 'every'] as const;
export const DELETES = ['trash', 'keep'] as const;

export interface FieldRow {
  /** Which `[[fields]]` of the text it was read from; null for one added in the form. */
  block: number | null;
  from: string;
  to: string;
  kind: string;
  /** For a choice its options, for a record or records its table: as typed, options split by commas. */
  of: string;
  description: string;
}

export interface Form {
  name: string;
  fills: string;
  kind: string;
  topic: string;
  path: string;
  when: string;
  key: string;
  approve: string;
  deletes: string;
  history: boolean;
  blueprint: string;
  /** `[shape] with` as it is written, an inline table. */
  with: string;
  fields: FieldRow[];
  /** How many settings of the text the form does not show. */
  more: number;
}

const KNOWN: Record<string, string[]> = {
  '': ['name', 'fills'],
  source: ['kind', 'topic', 'path'],
  sync: ['when', 'key', 'approve', 'deletes', 'history'],
  shape: ['blueprint', 'with'],
  fields: ['from', 'to', 'kind', 'of', 'description'],
};

const USUAL = { when: 'each', approve: 'shape', deletes: 'trash', history: true };

function table(doc: Doc, name: string): Section | undefined {
  return doc.sections.find((one) => one.kind === 'table' && one.name === name);
}

function blocks(doc: Doc): Section[] {
  return doc.sections.filter((one) => one.kind === 'array' && one.name === 'fields');
}

const said = (section: Section | undefined, name: string): Toml | undefined => section?.entries.find((one) => one.key === name)?.value;
const words = (value: Toml | undefined): string => (typeof value === 'string' ? value : value === undefined ? '' : String(value));
const listed = (value: Toml | undefined): string => (Array.isArray(value) ? value.map((one) => words(one)).join(', ') : words(value));

function known(section: Section): boolean {
  if (section.kind === 'root') return true;
  return (section.kind === 'table' && ['source', 'sync', 'shape'].includes(section.name)) || (section.kind === 'array' && section.name === 'fields');
}

/** What the form shows of a contract's text, or why it cannot be shown as one. */
export function formOf(text: string): { doc: Doc; form: Form } {
  const doc = readDoc(text);
  const root = doc.sections[0]!;
  const source = table(doc, 'source');
  const sync = table(doc, 'sync');
  const shape = table(doc, 'shape');
  let more = 0;
  for (const section of doc.sections) {
    if (!known(section)) more += Math.max(1, section.entries.length);
    else more += section.entries.filter((one) => !KNOWN[section.kind === 'root' ? '' : section.name]!.includes(one.key)).length;
  }
  const history = said(sync, 'history');
  const form: Form = {
    name: words(said(root, 'name')),
    fills: words(said(root, 'fills')),
    kind: words(said(source, 'kind')),
    topic: words(said(source, 'topic')),
    path: words(said(source, 'path')),
    when: words(said(sync, 'when')) || USUAL.when,
    key: words(said(sync, 'key')),
    approve: words(said(sync, 'approve')) || USUAL.approve,
    deletes: words(said(sync, 'deletes')) || USUAL.deletes,
    history: typeof history === 'boolean' ? history : USUAL.history,
    blueprint: words(said(shape, 'blueprint')),
    with: shape?.entries.find((one) => one.key === 'with')?.raw ?? '',
    fields: blocks(doc).map((block, at) => ({
      block: at,
      from: words(said(block, 'from')),
      to: words(said(block, 'to')),
      kind: words(said(block, 'kind')),
      of: listed(said(block, 'of')),
      description: words(said(block, 'description')),
    })),
    more,
  };
  return { doc, form };
}

/** Sets a part to `now` where it is not what it was read as, `shown` (what the form showed of it); none where `raw` is null. */
function put(section: Section, name: string, shown: string, now: string, raw: string | null): void {
  if (shown === now) return;
  setRaw(section, name, raw);
}

function ofRaw(kind: string, of: string): string | null {
  const parts = of
    .split(',')
    .map((one) => one.trim())
    .filter(Boolean);
  if (parts.length === 0) return null;
  return kind === 'choice' ? written(parts) : written(parts.join(', '));
}

function field(section: Section, was: FieldRow | null, now: FieldRow): void {
  const before = was ?? { block: null, from: '', to: '', kind: '', of: '', description: '' };
  put(section, 'from', before.from, now.from, now.from ? written(now.from) : null);
  put(section, 'to', before.to, now.to, now.to ? written(now.to) : null);
  put(section, 'kind', before.kind, now.kind, now.kind ? written(now.kind) : null);
  // A choice's options are a list, a record's table one name: written again where the kind changed between them.
  const ofWritten = before.kind === now.kind || (before.kind !== 'choice') === (now.kind !== 'choice');
  put(section, 'of', ofWritten ? before.of : `${before.of} `, now.of, ofRaw(now.kind, now.of));
  put(section, 'description', before.description, now.description, now.description ? written(now.description) : null);
}

function ensure(doc: Doc, name: string, after: string[]): Section {
  const found = table(doc, name);
  if (found) return found;
  const made = newSection('table', name);
  // After the last of those it goes after, else before the first field, else at the end.
  let at = -1;
  doc.sections.forEach((one, index) => {
    if (index === 0 || (one.kind === 'table' && after.includes(one.name))) at = index;
  });
  const firstField = doc.sections.findIndex((one) => one.kind === 'array');
  if (after.includes('*')) at = firstField > 0 ? firstField - 1 : doc.sections.length - 1;
  putSection(doc, at + 1, made);
  return made;
}

/** The contract's text with the form's parts written into it; every line the form did not change as it was. */
export function writeForm(doc: Doc, was: Form, now: Form): string {
  const out = copyDoc(doc);
  const root = out.sections[0]!;
  put(root, 'name', was.name, now.name, written(now.name));
  put(root, 'fills', was.fills, now.fills, written(now.fills));

  const sourceChanged = was.kind !== now.kind || was.topic !== now.topic || was.path !== now.path;
  if (sourceChanged) {
    const source = ensure(out, 'source', ['']);
    put(source, 'kind', was.kind, now.kind, now.kind ? written(now.kind) : null);
    if (now.kind === 'event') {
      put(source, 'topic', was.topic, now.topic, now.topic ? written(now.topic) : null);
      if (was.kind !== now.kind) setRaw(source, 'path', null);
    } else if (now.kind === 'file') {
      put(source, 'path', was.path, now.path, now.path ? written(now.path) : null);
      if (was.kind !== now.kind) setRaw(source, 'topic', null);
    }
  }

  const syncChanged = was.when !== now.when || was.key !== now.key || was.approve !== now.approve || was.deletes !== now.deletes || was.history !== now.history;
  if (syncChanged) {
    const sync = ensure(out, 'sync', ['source']);
    put(sync, 'when', was.when, now.when, written(now.when));
    put(sync, 'key', was.key, now.key, now.key ? written(now.key) : null);
    put(sync, 'approve', was.approve, now.approve, written(now.approve));
    put(sync, 'deletes', was.deletes, now.deletes, written(now.deletes));
    put(sync, 'history', String(was.history), String(now.history), written(now.history));
  }

  if (was.blueprint !== now.blueprint || was.with !== now.with) {
    const there = table(out, 'shape');
    if (!now.blueprint && !now.with.trim() && there && there.entries.every((one) => KNOWN.shape!.includes(one.key))) {
      out.sections.splice(out.sections.indexOf(there), 1);
    } else {
      const shape = ensure(out, 'shape', ['*']);
      put(shape, 'blueprint', was.blueprint, now.blueprint, now.blueprint ? written(now.blueprint) : null);
      if (now.with.trim()) readValue(now.with);
      put(shape, 'with', was.with, now.with, now.with.trim() ? now.with.trim() : null);
    }
  }

  const old = blocks(out);
  const inPlace = now.fields.length === old.length && now.fields.every((one, at) => one.block === at);
  if (inPlace) {
    now.fields.forEach((one, at) => field(old[at]!, was.fields[at]!, one));
  } else {
    const made = now.fields.map((one) => {
      if (one.block === null) {
        const fresh = newSection('array', 'fields');
        field(fresh, null, one);
        return fresh;
      }
      const kept = { ...old[one.block]!, lead: [...old[one.block]!.lead], body: [...old[one.block]!.body] };
      field(kept, was.fields[one.block]!, one);
      return kept;
    });
    const first = out.sections.findIndex((one) => one.kind === 'array' && one.name === 'fields');
    out.sections = out.sections.filter((one) => !(one.kind === 'array' && one.name === 'fields'));
    const at = first < 0 ? out.sections.length : first;
    // Each a blank line from the next, as they were.
    for (const block of made) {
      while (block.body.length && block.body.at(-1)!.trim() === '') block.body.pop();
      while (block.lead.length && block.lead[0]!.trim() === '') block.lead.shift();
    }
    made.forEach((block, nth) => {
      if (nth < made.length - 1 || at < out.sections.length) block.body.push('');
    });
    const before = out.sections[at - 1];
    if (made.length && before && before.body.at(-1)?.trim() !== '') before.body.push('');
    out.sections.splice(at, 0, ...made);
  }
  return writeDoc(out);
}

/** A new field, as the form adds one. */
export function newField(): FieldRow {
  return { block: null, from: '', to: '', kind: 'text', of: '', description: '' };
}

/** Where in the form a sentence of what the daemon refused belongs: a part (`source.topic`), a field by its place (`field:2`) or by the name it is written to (`to:seconds`), or nowhere ('') but under it all. */
export function placed(message: string): { at: string; said: string }[] {
  return message
    .split(/; (?=[`a-z])/)
    .map((said) => said.trim())
    .filter(Boolean)
    .map((said) => {
      const part = /`\[(source|sync|shape)\] (\w+)`/.exec(said);
      if (part && KNOWN[part[1]!]!.includes(part[2]!)) return { at: `${part[1]}.${part[2]}`, said };
      const fieldNamed = /the field `([^`]+)`/.exec(said);
      if (fieldNamed) return { at: `to:${fieldNamed[1]}`, said };
      const fieldAt = /\bfield (\d+)\b/.exec(said);
      if (fieldAt) return { at: `field:${Number(fieldAt[1]) - 1}`, said };
      if (/^`name`/.test(said)) return { at: 'name', said };
      if (/^`fills`/.test(said)) return { at: 'fills', said };
      if (/not yet: a pipeline fills a table from an event/.test(said)) return { at: 'source.kind', said };
      if (/not yet: a pipeline is filled as each event comes|a file kept in sync knows each row by a key/.test(said)) return { at: /knows each row/.test(said) ? 'sync.key' : 'sync.when', said };
      if (/at least one field/.test(said)) return { at: 'fields', said };
      return { at: '', said };
    });
}
