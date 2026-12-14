// A pipeline's contract as the text it is written in (TOML, `typed::contract::read` in the daemon), read into its
// parts and written back changing only the lines whose values changed, so that its comments, its order and every
// part nobody changed stay as they were written (card 1292: the Form beside the Text of New pipeline that fills a
// table). It reads the TOML contracts are written in: `key = value` lines under `[table]` and `[[array]]` heads,
// strings in either quote, numbers, true and false, dates, lists (over many lines too) and inline tables. A text it
// cannot read (a string over many lines, say) is refused in a sentence with its line, and stays the Text's alone. The
// daemon checks what is saved; this only reads and writes.

export type Toml = string | number | boolean | Toml[] | { [key: string]: Toml };

/** One `key = value` of a section, by its lines in the section's body. */
export interface Entry {
  key: string;
  value: Toml;
  /** The value as it is written. */
  raw: string;
  /** The body's lines it is on, the first and the last (one for most). */
  first: number;
  last: number;
  /** Where its value begins on the first line, and ends on the last. */
  at: number;
  end: number;
}

export interface Section {
  kind: 'root' | 'table' | 'array';
  name: string;
  /** The comments right above its head, which go with it wherever it goes. */
  lead: string[];
  header: string;
  body: string[];
  entries: Entry[];
}

export interface Doc {
  sections: Section[];
  /** Whether the text ended with a line's end. */
  ended: boolean;
}

class Unread extends Error {}

const BARE = /^[A-Za-z0-9_-]+/;

function space(s: string, i: number, lines: boolean): number {
  for (;;) {
    const c = s[i];
    if (c === ' ' || c === '\t' || (lines && (c === '\n' || c === '\r'))) i++;
    else if (lines && c === '#') while (i < s.length && s[i] !== '\n') i++;
    else return i;
  }
}

function key(s: string, i: number): [string, number] {
  const parts: string[] = [];
  for (;;) {
    i = space(s, i, false);
    if (s[i] === '"' || s[i] === "'") {
      const [part, next] = text(s, i);
      parts.push(part);
      i = next;
    } else {
      const bare = BARE.exec(s.slice(i));
      if (!bare) throw new Unread('a key is letters, digits, `_` and `-`, or words in quotes');
      parts.push(bare[0]);
      i += bare[0].length;
    }
    i = space(s, i, false);
    if (s[i] !== '.') return [parts.join('.'), i];
    i++;
  }
}

const ESCAPED: Record<string, string> = { b: '\b', t: '\t', n: '\n', f: '\f', r: '\r', '"': '"', '\\': '\\' };

function text(s: string, i: number): [string, number] {
  const quote = s[i];
  if (s.startsWith(quote!.repeat(3), i)) throw new Unread('words over many lines (in three quotes) are kept in Text');
  let out = '';
  for (i++; i < s.length; i++) {
    const c = s[i]!;
    if (c === quote) return [out, i + 1];
    if (c === '\n') break;
    if (c === '\\' && quote === '"') {
      const next = s[++i]!;
      if (ESCAPED[next] !== undefined) out += ESCAPED[next];
      else if (next === 'u' || next === 'U') {
        const long = next === 'u' ? 4 : 8;
        out += String.fromCodePoint(parseInt(s.slice(i + 1, i + 1 + long), 16));
        i += long;
      } else throw new Unread(`\`\\${next}\` is no escape in words`);
    } else out += c;
  }
  throw new Unread('words in quotes end with their quote on the same line');
}

const NUMBER = /^[+-]?(?:inf|nan|0x[0-9A-Fa-f_]+|0o[0-7_]+|0b[01_]+|[0-9_]+(?:\.[0-9_]+)?(?:[eE][+-]?[0-9_]+)?)/;
const DATE = /^\d{4}-\d{2}-\d{2}(?:[T ]\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(?:Z|[+-]\d{2}:\d{2})?)?|^\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?/;

function value(s: string, i: number): [Toml, number] {
  const c = s[i];
  if (c === '"' || c === "'") return text(s, i);
  if (c === '[') {
    const items: Toml[] = [];
    i = space(s, i + 1, true);
    while (s[i] !== ']') {
      const [item, next] = value(s, i);
      items.push(item);
      i = space(s, next, true);
      if (s[i] === ',') i = space(s, i + 1, true);
      else if (s[i] !== ']') throw new Unread('a list says its items with commas between them, in `[` and `]`');
    }
    return [items, i + 1];
  }
  if (c === '{') {
    const table: Record<string, Toml> = {};
    i = space(s, i + 1, false);
    while (s[i] !== '}') {
      const [name, after] = key(s, i);
      if (s[after] !== '=') throw new Unread(`\`${name}\` is followed by \`=\` and its value`);
      const [item, next] = value(s, space(s, after + 1, false));
      table[name] = item;
      i = space(s, next, false);
      if (s[i] === ',') i = space(s, i + 1, false);
      else if (s[i] !== '}') throw new Unread('an inline table says its parts with commas between them, in `{` and `}`');
    }
    return [table, i + 1];
  }
  const rest = s.slice(i, i + 64);
  if (rest.startsWith('true')) return [true, i + 4];
  if (rest.startsWith('false')) return [false, i + 5];
  const date = DATE.exec(rest);
  if (date) return [date[0], i + date[0].length];
  const number = NUMBER.exec(rest);
  if (number) return [Number(number[0].replaceAll('_', '')), i + number[0].length];
  throw new Unread('a value is words in quotes, a number, true or false, a date, a list or a table');
}

/** The entries of a section's body, or why one cannot be read and on which of its lines. */
function entries(body: string[]): Entry[] {
  const found: Entry[] = [];
  for (let line = 0; line < body.length; line++) {
    const trimmed = body[line]!.trim();
    if (trimmed === '' || trimmed.startsWith('#')) continue;
    try {
      const [name, after] = key(body[line]!, 0);
      if (body[line]![after] !== '=') throw new Unread(`\`${name}\` is followed by \`=\` and its value`);
      const at = space(body[line]!, after + 1, false);
      // A list may go on over the lines after it: read from here to the end, and count the lines it took.
      const rest = body.slice(line).join('\n');
      const [parsed, end] = value(rest, at);
      const tail = rest.slice(end).split('\n')[0]!;
      if (tail.trim() !== '' && !tail.trim().startsWith('#')) throw new Unread(`\`${name}\` says something after its value`);
      const lines = rest.slice(0, end).split('\n');
      const last = line + lines.length - 1;
      const endAt = lines.length === 1 ? end : lines.at(-1)!.length;
      found.push({ key: name, value: parsed, raw: rest.slice(at, end), first: line, last, at, end: endAt });
      line = last;
    } catch (err) {
      if (err instanceof Unread) throw new Unread(`${err.message} (${JSON.stringify(trimmed.slice(0, 40))})`);
      throw err;
    }
  }
  return found;
}

const HEAD = /^\s*(\[\[?)\s*([A-Za-z0-9_.-]+)\s*(\]\]?)\s*(#.*)?$/;

/** A contract's text read into its sections, or an error that says what it could not read. */
export function readDoc(source: string): Doc {
  const ended = source.endsWith('\n') || source === '';
  const lines = (source.endsWith('\n') ? source.slice(0, -1) : source).split('\n').map((line) => line.replace(/\r$/, ''));
  const sections: Section[] = [{ kind: 'root', name: '', lead: [], header: '', body: [], entries: [] }];
  for (const line of lines) {
    const head = line.trimStart().startsWith('[') ? HEAD.exec(line) : null;
    if (line.trimStart().startsWith('[') && !head) throw new Error(`it cannot be read as a form: ${JSON.stringify(line.trim().slice(0, 40))} is no table's head`);
    if (!head) {
      sections.at(-1)!.body.push(line);
      continue;
    }
    if (head[1]!.length !== head[3]!.length) throw new Error(`it cannot be read as a form: ${JSON.stringify(line.trim())} opens and closes with different brackets`);
    // The comments right above the head are its own.
    const before = sections.at(-1)!.body;
    let at = before.length;
    while (at > 0 && before[at - 1]!.trim().startsWith('#')) at--;
    const lead = before.splice(at);
    sections.push({ kind: head[1] === '[[' ? 'array' : 'table', name: head[2]!, lead, header: line, body: [], entries: [] });
  }
  for (const section of sections) {
    try {
      section.entries = entries(section.body);
    } catch (err) {
      const where = section.kind === 'root' ? 'at its top' : `under ${section.header.trim()}`;
      throw new Error(`it cannot be read as a form ${where}: ${err instanceof Error ? err.message : String(err)}`);
    }
  }
  return { sections, ended };
}

export function writeDoc(doc: Doc): string {
  const lines: string[] = [];
  for (const section of doc.sections) {
    lines.push(...section.lead);
    if (section.kind !== 'root') lines.push(section.header);
    lines.push(...section.body);
  }
  return lines.join('\n') + (doc.ended ? '\n' : '');
}

/** A value written as TOML says it. */
export function written(value: Toml): string {
  if (typeof value === 'string') return JSON.stringify(value);
  if (typeof value === 'number' || typeof value === 'boolean') return String(value);
  if (Array.isArray(value)) return `[${value.map(written).join(', ')}]`;
  const parts = Object.entries(value).map(([name, one]) => `${BARE.exec(name)?.[0] === name ? name : JSON.stringify(name)} = ${written(one)}`);
  return parts.length ? `{ ${parts.join(', ')} }` : '{}';
}

/** Reads one value written as TOML says it (`{ shapes = "build" }`), or says why it cannot. */
export function readValue(raw: string): Toml {
  try {
    const [read, end] = value(raw.trim(), 0);
    if (raw.trim().slice(end).trim() !== '') throw new Unread('it says something after its value');
    return read;
  } catch (err) {
    throw new Error(err instanceof Error ? err.message : String(err));
  }
}

export function copyDoc(doc: Doc): Doc {
  return { ended: doc.ended, sections: doc.sections.map((one) => ({ ...one, lead: [...one.lead], body: [...one.body], entries: [...one.entries] })) };
}

/** Sets `name` of a section to the value written `raw`, or takes it out where `raw` is null; its other lines stay as they are. */
export function setRaw(section: Section, name: string, raw: string | null): void {
  const entry = section.entries.find((one) => one.key === name);
  if (entry) {
    const replaced = raw === null ? [] : [section.body[entry.first]!.slice(0, entry.at) + raw + section.body[entry.last]!.slice(entry.end)];
    section.body.splice(entry.first, entry.last - entry.first + 1, ...replaced);
  } else if (raw !== null) {
    const last = section.entries.at(-1);
    let at = last ? last.last + 1 : section.body.length;
    if (!last) while (at > 0 && section.body[at - 1]!.trim() === '') at--;
    section.body.splice(at, 0, `${name} = ${raw}`);
  }
  section.entries = entries(section.body);
}

/** A section put in at `at`, with a blank line between it and what is either side of it. */
export function putSection(doc: Doc, at: number, section: Section): void {
  const before = doc.sections[at - 1];
  if (before && before.body.at(-1)?.trim() !== '' && (before.kind !== 'root' || before.body.length > 0)) before.body.push('');
  if (at < doc.sections.length && section.body.at(-1)?.trim() !== '') section.body.push('');
  doc.sections.splice(at, 0, section);
}

export function newSection(kind: 'table' | 'array', name: string): Section {
  return { kind, name, lead: [], header: kind === 'table' ? `[${name}]` : `[[${name}]]`, body: [], entries: [] };
}
