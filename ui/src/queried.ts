// What is typed into the search, read for the filters it says, each to be
// shown as a chip of its own under the box and taken out again by its ×.
// The daemon reads the whole of what is typed (`search::query` in Rust,
// with the same words); here only the pieces a chip is made of are found,
// where they are in the text, so that taking one out leaves the rest as
// it was typed.

/** The filters that are not a table's own fields. */
export const FILTERS = ['kind', 'project', 'by', 'label', 'before', 'after'] as const;

/** A filter, a phrase or a word left out, as it stands in what was typed. */
export interface Chip {
  /** `kind`, `project`, `by`, `label`, `before`, `after`, a field's name; `phrase` for a phrase, `without` for what is left out. */
  key: string;
  /** What it says: a kind, a project, a day, a phrase, the word left out. */
  value: string;
  /** Where it begins and ends in what was typed. */
  start: number;
  end: number;
}

/** What a chip says, in a few words: `kind: card`, `"reserves stock"`, `not stock`. */
export function said(chip: Chip): string {
  if (chip.key === 'phrase') return `“${chip.value}”`;
  if (chip.key === 'without') return `not ${chip.value}`;
  return `${chip.key}: ${chip.value}`;
}

const KEY = /^[\p{L}][\p{L}\p{N}_-]*$/u;

/** The pieces of `text`, cut at its spaces but those in quotes, each where it stands. */
function pieces(text: string): { start: number; end: number; piece: string }[] {
  const out: { start: number; end: number; piece: string }[] = [];
  let at = 0;
  while (at < text.length) {
    if (/\s/.test(text[at]!)) {
      at += 1;
      continue;
    }
    const start = at;
    let quoted = false;
    while (at < text.length && (quoted || !/\s/.test(text[at]!))) {
      if (text[at] === '"') quoted = !quoted;
      at += 1;
    }
    out.push({ start, end: at, piece: text.slice(start, at) });
  }
  return out;
}

function unquoted(value: string): string {
  return value.replace(/"/g, '').trim();
}

/** The chips of what was typed, in the order they stand. */
export function chips(text: string): Chip[] {
  const out: Chip[] = [];
  for (const { start, end, piece } of pieces(text)) {
    const left = piece.startsWith('-');
    const rest = left ? piece.slice(1) : piece;
    const colon = rest.indexOf(':');
    const key = colon > 0 && !rest.slice(0, colon).includes('"') ? rest.slice(0, colon) : null;
    if (key !== null && KEY.test(key) && !left) {
      const value = unquoted(rest.slice(colon + 1));
      if (value) out.push({ key: key.toLowerCase(), value, start, end });
      continue;
    }
    if (left) {
      const value = unquoted(rest);
      if (/[\p{L}\p{N}]/u.test(value)) out.push({ key: 'without', value, start, end });
      continue;
    }
    if (rest.startsWith('"') && rest.endsWith('"') && rest.length > 1) {
      const value = unquoted(rest);
      if (/[\p{L}\p{N}]/u.test(value)) out.push({ key: 'phrase', value, start, end });
    }
  }
  return out;
}

/** What was typed with `chip` taken out of it, and the spaces it leaves closed up. */
export function without(text: string, chip: Chip): string {
  return `${text.slice(0, chip.start)}${text.slice(chip.end)}`.replace(/\s{2,}/g, ' ').replace(/^\s+/, '');
}

/** The words of what was typed that are not chips: what the search looks for. */
export function words(text: string): string {
  let rest = text;
  for (const chip of [...chips(text)].reverse()) rest = `${rest.slice(0, chip.start)}${rest.slice(chip.end)}`;
  return rest.replace(/\s+/g, ' ').trim();
}
