// A value read as JSON written in another form, for Copy's menu beside a
// value shown Raw or as a tree (card 1084; the owner: "copy should also be
// available here as json or xml"): JSON, YAML (how the Raw view reads),
// TOML (how a project's settings files are written), XML and CSV. Each is
// written here by hand, with no library: what each form can say is small,
// and each is held to it by the cases in `copyas.test.ts`.
//
// A form that cannot say a value says why instead (`cannot`), and the menu
// offers it disabled with that as its tip: nothing copies text that says
// something other than the value.
//
// - TOML has no null and needs a table at the top. A null that is an
//   object's value is left out, and the menu says how many: a key that is
//   not there is how TOML says nothing, and a settings file reads them so.
//   A null in a list is not left out: every item after it would move, so a
//   value with one cannot be written as TOML at all.
// - CSV is a list of rows, each an object whose values are no objects or
//   lists. The header is every key of every row, in the order first seen;
//   a row without a key, or with it null, has an empty cell there.
// - XML has one root, `value`. A key that is no XML name (a space, a dot
//   first, a colon, `xml` first) is an `<item key="…">`, as is the key
//   `item`, so that an `<item>` with no key is always a list's. A null is
//   `null="true"`; an empty object or list an empty element.

/** The forms a value can be copied as, in the order the menu offers them. */
export type Form = 'json' | 'yaml' | 'toml' | 'xml' | 'csv';

/** Each form with its name as the menu says it. */
export const FORMS: readonly { form: Form; name: string }[] = [
  { form: 'json', name: 'JSON' },
  { form: 'yaml', name: 'YAML' },
  { form: 'toml', name: 'TOML' },
  { form: 'xml', name: 'XML' },
  { form: 'csv', name: 'CSV' },
];

/** A value written in a form, with what was left out of it where something was; or why the form cannot say it. */
export type Written = { text: string; left?: string } | { cannot: string };

/** `value` written as `form`. */
export function writtenAs(form: Form, value: unknown): Written {
  switch (form) {
    case 'json':
      return asJson(value);
    case 'yaml':
      return { text: asYaml(value) };
    case 'toml':
      return asToml(value);
    case 'xml':
      return asXml(value);
    case 'csv':
      return asCsv(value);
  }
}

type Fields = Record<string, unknown>;

const isFields = (value: unknown): value is Fields => typeof value === 'object' && value !== null && !Array.isArray(value);

/** What a value is, as a sentence says it: "a list", "a number". */
export function whatItIs(value: unknown): string {
  if (value === null || value === undefined) return 'nothing (null)';
  if (Array.isArray(value)) return 'a list';
  if (typeof value === 'object') return 'an object';
  if (typeof value === 'string') return 'a text';
  if (typeof value === 'number') return 'a number';
  if (typeof value === 'boolean') return 'a yes or no';
  return 'something else';
}

/** Whether a text holds half of a character (a surrogate alone), which TOML and XML, written as UTF-8, cannot carry. */
const halfCharacter = /[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/;

/** Every text in `value`, its keys and its strings. */
function* textsIn(value: unknown): Generator<string> {
  if (typeof value === 'string') yield value;
  else if (Array.isArray(value)) for (const one of value) yield* textsIn(one);
  else if (isFields(value))
    for (const [key, one] of Object.entries(value)) {
      yield key;
      yield* textsIn(one);
    }
}

// ── JSON ──────────────────────────────────────────────────────────────────

function asJson(value: unknown): Written {
  const text = JSON.stringify(value, null, 2);
  return text === undefined ? { cannot: 'There is no value to write.' } : { text: `${text}\n` };
}

// ── YAML ──────────────────────────────────────────────────────────────────

/** Words a YAML reader takes for something other than text, in YAML 1.2 or the 1.1 many still read: quoted. */
const YAML_WORDS = /^(?:null|Null|NULL|~|true|True|TRUE|false|False|FALSE|yes|Yes|YES|no|No|NO|on|On|ON|off|Off|OFF|y|Y|n|N)$/;

/** Characters YAML cannot hold as they are (outside its printable set), written as escapes in quotes. */
const YAML_UNPRINTABLE = /[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f-\u0084\u0086-\u009f\ufffe\uffff]/;

/** Whether a text can be written bare in YAML and read back as the same text. */
function yamlBare(text: string): boolean {
  if (text === '' || text !== text.trim() || YAML_WORDS.test(text)) return false;
  // A number, a date or a time first: read as one, or as text only by some readers.
  if (/^[-+]?\.?\d/.test(text) || /^[-+]?\.(?:inf|nan)$/i.test(text)) return false;
  // A sign that begins something else in YAML (a list, a mapping, a comment, an anchor, a tag, a block, a quote; `<<`).
  if (/^[-?:,[\]{}#&*!|>'"%@`<=]/.test(text)) return false;
  // A mapping or a comment inside, or a line break, a tab or anything unprintable.
  if (/: |:$| #|[\u0000-\u001f\u0085\u2028\u2029]/.test(text) || YAML_UNPRINTABLE.test(text) || halfCharacter.test(text)) return false;
  return true;
}

/** A text in YAML's double quotes: JSON's escapes, which YAML reads, and its own for what it cannot hold as it is. */
function yamlQuoted(text: string): string {
  return JSON.stringify(text).replace(new RegExp(YAML_UNPRINTABLE.source, 'g'), (one) => {
    const code = one.charCodeAt(0);
    return code <= 0xff ? `\\x${code.toString(16).padStart(2, '0')}` : `\\u${code.toString(16)}`;
  });
}

/** Whether a text with line breaks can be written as a block (`|`): its lines as they are, under its key. */
function yamlBlock(text: string): boolean {
  if (!text.includes('\n') || text.trim() === '' || text.includes('\r')) return false;
  if (/[\u0085\u2028\u2029]/.test(text) || YAML_UNPRINTABLE.test(text) || halfCharacter.test(text)) return false;
  // Its first line with words in it says how far in its lines are: one that begins with a space would say it wrong.
  const first = text.split('\n').find((line) => line !== '') ?? '';
  return !/^[ \t]/.test(first);
}

/** A number in YAML: an exponent's number with a point in it (`1.0e-7`), which readers of YAML 1.1 read as a number too. */
function yamlNumber(value: number): string {
  if (Number.isNaN(value)) return '.nan';
  if (!Number.isFinite(value)) return value > 0 ? '.inf' : '-.inf';
  return String(value).replace(/^(-?\d+)e/, '$1.0e');
}

/** A value that is no object or list with something in it, in YAML: what follows its key or its dash, and its lines under it at `pad`. */
function yamlScalar(value: unknown, pad: string): { head: string; rest: string[] } {
  if (value === null || value === undefined) return { head: 'null', rest: [] };
  if (typeof value === 'number') return { head: yamlNumber(value), rest: [] };
  if (typeof value === 'boolean') return { head: String(value), rest: [] };
  if (Array.isArray(value)) return { head: '[]', rest: [] };
  if (typeof value === 'object') return { head: '{}', rest: [] };
  const text = String(value);
  if (yamlBlock(text)) {
    const trailing = text.length - text.replace(/\n+$/, '').length;
    const lines = text.replace(/\n+$/, '').split('\n');
    const chomp = trailing === 0 ? '-' : trailing === 1 ? '' : '+';
    return { head: `|${chomp}`, rest: [...lines.map((line) => (line === '' ? '' : `${pad}${line}`)), ...Array<string>(Math.max(0, trailing - 1)).fill('')] };
  }
  return { head: yamlBare(text) ? text : yamlQuoted(text), rest: [] };
}

const hasEntries = (value: unknown): boolean => typeof value === 'object' && value !== null && Object.keys(value).length > 0;

/** An object or a list with something in it, as YAML's lines, each beginning with `pad`. */
function yamlLines(value: object, pad: string): string[] {
  const lines: string[] = [];
  const inner = `${pad}  `;
  if (Array.isArray(value)) {
    for (const one of value) {
      if (hasEntries(one)) {
        // An object or list in a list begins on its dash's line, the rest of it under its first.
        const [first, ...rest] = yamlLines(one as object, inner);
        lines.push(`${pad}- ${first!.slice(inner.length)}`, ...rest);
      } else {
        const said = yamlScalar(one, inner);
        lines.push(`${pad}- ${said.head}`, ...said.rest);
      }
    }
    return lines;
  }
  for (const [key, one] of Object.entries(value)) {
    const named = yamlBare(key) ? key : yamlQuoted(key);
    if (hasEntries(one)) lines.push(`${pad}${named}:`, ...yamlLines(one as object, inner));
    else {
      const said = yamlScalar(one, inner);
      lines.push(`${pad}${named}: ${said.head}`, ...said.rest);
    }
  }
  return lines;
}

function asYaml(value: unknown): string {
  if (hasEntries(value)) return `${yamlLines(value as object, '').join('\n')}\n`;
  const said = yamlScalar(value, '  ');
  return `${[said.head, ...said.rest].join('\n')}\n`;
}

// ── TOML ──────────────────────────────────────────────────────────────────

/** A key in TOML: bare where it is letters, figures, `_` and `-` only, else quoted (a dot or a space in it kept). */
const tomlKey = (key: string): string => (/^[A-Za-z0-9_-]+$/.test(key) ? key : tomlString(key));

/** A text in TOML's basic quotes, on one line. */
function tomlString(text: string): string {
  return `"${text.replace(/[\\"\u0000-\u001f\u007f]/g, tomlEscape)}"`;
}

const TOML_ESCAPES: Record<string, string> = { '\\': '\\\\', '"': '\\"', '\b': '\\b', '\t': '\\t', '\n': '\\n', '\f': '\\f', '\r': '\\r' };
const tomlEscape = (one: string): string => TOML_ESCAPES[one] ?? `\\u${one.charCodeAt(0).toString(16).padStart(4, '0')}`;

/** A text with line breaks in TOML's triple quotes, its lines as they are: what else it cannot hold escaped. */
function tomlLong(text: string): string {
  return `"""\n${text.replace(/[\\"\u0000-\u0008\u000b-\u001f\u007f]/g, tomlEscape)}"""`;
}

/** A number in TOML: a whole number JavaScript holds exactly as an integer, any other as a float. */
function tomlNumber(value: number): string {
  if (Number.isNaN(value)) return 'nan';
  if (!Number.isFinite(value)) return value > 0 ? 'inf' : '-inf';
  const said = String(value);
  if (Number.isSafeInteger(value)) return said;
  return /[.e]/.test(said) ? said : `${said}.0`;
}

/** Whether a list is written as TOML's tables one after another (`[[key]]`): every item an object. */
const isTables = (value: unknown): value is Fields[] => Array.isArray(value) && value.length > 0 && value.every(isFields);

interface TomlWriting {
  lines: string[];
  /** The keys left out for being null, as dotted paths. */
  nulls: string[];
}

/** A value on its key's line, or in a list or an inline table: `path` is where it is, for what is left out. */
function tomlInline(value: unknown, path: string, writing: TomlWriting): string {
  if (typeof value === 'string') return tomlString(value);
  if (typeof value === 'number') return tomlNumber(value);
  if (typeof value === 'boolean') return String(value);
  if (Array.isArray(value)) return `[${value.map((one, at) => tomlInline(one, `${path}[${at}]`, writing)).join(', ')}]`;
  if (isFields(value)) {
    const said: string[] = [];
    for (const [key, one] of Object.entries(value)) {
      if (one === null) writing.nulls.push(`${path}.${key}`);
      else said.push(`${tomlKey(key)} = ${tomlInline(one, `${path}.${key}`, writing)}`);
    }
    return said.length === 0 ? '{}' : `{ ${said.join(', ')} }`;
  }
  return '""';
}

/** A table's keys, then its tables, then its lists of tables, under a head where it needs one. */
function tomlTable(table: Fields, path: string[], head: 'none' | 'table' | 'list', writing: TomlWriting): void {
  const plain: [string, unknown][] = [];
  const tables: [string, Fields][] = [];
  const lists: [string, Fields[]][] = [];
  for (const [key, one] of Object.entries(table)) {
    if (one === null) writing.nulls.push([...path, key].join('.'));
    else if (isFields(one) && Object.keys(one).length > 0) tables.push([key, one]);
    else if (isTables(one)) lists.push([key, one]);
    else plain.push([key, one]);
  }
  const named = path.map(tomlKey).join('.');
  // A table with only tables in it needs no head of its own: theirs make it.
  if (head === 'list') writing.lines.push('', `[[${named}]]`);
  else if (head === 'table' && (plain.length > 0 || (tables.length === 0 && lists.length === 0))) writing.lines.push('', `[${named}]`);
  for (const [key, one] of plain) {
    const at = [...path, key].join('.');
    writing.lines.push(`${tomlKey(key)} = ${typeof one === 'string' && one.includes('\n') ? tomlLong(one) : tomlInline(one, at, writing)}`);
  }
  for (const [key, one] of tables) tomlTable(one, [...path, key], 'table', writing);
  for (const [key, list] of lists) for (const one of list) tomlTable(one, [...path, key], 'list', writing);
}

/** Where a list holds a null, which TOML cannot say: the first such place, or nothing. */
function nullInList(value: unknown, path: string): string | null {
  if (Array.isArray(value)) {
    for (const [at, one] of value.entries()) {
      if (one === null) return `${path}[${at}]`;
      const deeper = nullInList(one, `${path}[${at}]`);
      if (deeper !== null) return deeper;
    }
  } else if (isFields(value)) {
    for (const [key, one] of Object.entries(value)) {
      const deeper = nullInList(one, path ? `${path}.${key}` : key);
      if (deeper !== null) return deeper;
    }
  }
  return null;
}

function asToml(value: unknown): Written {
  if (!isFields(value)) return { cannot: `TOML needs a table at the top, and this is ${whatItIs(value)}.` };
  if (Object.keys(value).length === 0) return { cannot: 'It is empty: TOML writes an empty table as nothing at all.' };
  const listed = nullInList(value, '');
  if (listed !== null) return { cannot: `A list holds a null (${listed}), which TOML cannot say: leaving it out would move what comes after it.` };
  if ([...textsIn(value)].some((one) => halfCharacter.test(one))) return { cannot: 'A text holds half of a character, which TOML cannot carry.' };
  const writing: TomlWriting = { lines: [], nulls: [] };
  tomlTable(value, [], 'none', writing);
  while (writing.lines[0] === '') writing.lines.shift();
  if (writing.lines.length === 0) return { cannot: 'Every key in it is null, and TOML cannot say null.' };
  const text = `${writing.lines.join('\n')}\n`;
  const count = writing.nulls.length;
  return count === 0 ? { text } : { text, left: `Leaves out ${count} ${count === 1 ? 'key' : 'keys'} that ${count === 1 ? 'is' : 'are'} null: TOML has no null.` };
}

// ── XML ───────────────────────────────────────────────────────────────────

const NAME_START = 'A-Za-z_\\u00c0-\\u00d6\\u00d8-\\u00f6\\u00f8-\\u02ff\\u0370-\\u037d\\u037f-\\u1fff\\u200c\\u200d\\u2070-\\u218f\\u2c00-\\u2fef\\u3001-\\ud7ff\\uf900-\\ufdcf\\ufdf0-\\ufffd';
/** An XML name with no colon in it (a colon would say a namespace): what a key must be to be its element's name. */
const XML_NAME = new RegExp(`^[${NAME_START}][${NAME_START}\\-.0-9\\u00b7\\u0300-\\u036f\\u203f\\u2040]*$`);

/** Whether a key is its element's name: an XML name, not one XML keeps for itself, and not `item`, which a list's items are. */
const xmlNamed = (key: string): boolean => XML_NAME.test(key) && !/^xml/i.test(key) && key !== 'item';

/** What XML 1.0 cannot carry at all, not even as a reference. */
const XML_FORBIDDEN = /[\u0000-\u0008\u000b\u000c\u000e-\u001f\ufffe\uffff]/;

const xmlText = (text: string): string => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/\r/g, '&#13;');
const xmlAttribute = (text: string): string => xmlText(text).replace(/"/g, '&quot;').replace(/\n/g, '&#10;').replace(/\t/g, '&#9;');

/** One element: `name` with `attributes`, holding `value`, its lines beginning with `pad`. */
function xmlElement(name: string, attributes: string, value: unknown, pad: string): string[] {
  const open = `${pad}<${name}${attributes}`;
  if (value === null || value === undefined) return [`${open} null="true"/>`];
  if (typeof value !== 'object') return [`${open}>${xmlText(String(value))}</${name}>`];
  const entries: [string, unknown][] = Array.isArray(value) ? value.map((one) => ['', one]) : Object.entries(value);
  if (entries.length === 0) return [`${open}/>`];
  const inner = `${pad}  `;
  const lines = [`${open}>`];
  for (const [key, one] of entries) {
    if (Array.isArray(value)) lines.push(...xmlElement('item', '', one, inner));
    else if (xmlNamed(key)) lines.push(...xmlElement(key, '', one, inner));
    else lines.push(...xmlElement('item', ` key="${xmlAttribute(key)}"`, one, inner));
  }
  lines.push(`${pad}</${name}>`);
  return lines;
}

function asXml(value: unknown): Written {
  for (const one of textsIn(value)) {
    if (XML_FORBIDDEN.test(one)) return { cannot: 'A text holds a control character, which XML 1.0 cannot carry.' };
    if (halfCharacter.test(one)) return { cannot: 'A text holds half of a character, which XML cannot carry.' };
  }
  return { text: `<?xml version="1.0" encoding="UTF-8"?>\n${xmlElement('value', '', value, '').join('\n')}\n` };
}

// ── CSV ───────────────────────────────────────────────────────────────────

/** A cell: quoted where a comma, a quote, a line break or a space at either end would be read otherwise. */
function csvCell(value: unknown): string {
  if (value === null || value === undefined) return '';
  const text = String(value);
  return /[",\r\n]/.test(text) || text !== text.trim() ? `"${text.replace(/"/g, '""')}"` : text;
}

/** The nth, as a sentence counts: 1st, 2nd, 3rd, 4th, 11th. */
export function nth(n: number): string {
  const tens = n % 100;
  const end = tens >= 11 && tens <= 13 ? 'th' : ({ 1: 'st', 2: 'nd', 3: 'rd' } as Record<number, string>)[n % 10] ?? 'th';
  return `${n}${end}`;
}

function asCsv(value: unknown): Written {
  if (!Array.isArray(value)) return { cannot: `CSV needs a list of rows, and this is ${whatItIs(value)}.` };
  if (value.length === 0) return { cannot: 'The list is empty: there are no rows to write.' };
  const header: string[] = [];
  const seen = new Set<string>();
  for (const [at, row] of value.entries()) {
    if (!isFields(row)) return { cannot: `CSV needs each row to be an object of fields, and the ${nth(at + 1)} is ${whatItIs(row)}.` };
    for (const [key, one] of Object.entries(row)) {
      if (typeof one === 'object' && one !== null) return { cannot: `A cell holds no ${Array.isArray(one) ? 'list' : 'object'}, and the ${nth(at + 1)} row's ${JSON.stringify(key)} is one.` };
      if (!seen.has(key)) {
        seen.add(key);
        header.push(key);
      }
    }
  }
  if (header.length === 0) return { cannot: 'The rows have no fields: there are no columns to write.' };
  const rows = value.map((row: Fields) => header.map((key) => csvCell(row[key])).join(','));
  return { text: `${[header.map(csvCell).join(','), ...rows].join('\r\n')}\r\n` };
}
