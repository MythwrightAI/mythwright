// A layout block's id (card 1221): the name the Design panel, the editor,
// the drawn page, the daemon and an agent all point at one block of a page
// by, across edits, live editing by several people and Edit as text.
//
// It is written in the block's own text, as a line `id: <id>` among the
// `key: value` lines at its top, and nowhere else (the page's design stays
// its text, spec 1246 q3):
//
//   ```section
//   id: hero                          letters, digits, - and _, 40 at most
//   background: color.surface-raised
//   # Who we are
//   ```
//
// So it is what the block says, not where the block stands: it stays as
// words inside are changed, as the block is moved, as others are put
// before it, and as an agent writes the block again keeping that line. A
// block says one only where something must point at it (the panel gives the
// block it chooses one: `newBlockId`); a block that says none is no less a
// block, known only by where it stands until it is named. Taken off before
// the block's own language reads the rest (`layouts.ts`), so that it is no
// prop of a component and no words of a column.
//
// A function of plain text with nothing of the page in it, read the same
// by the daemon (`paged::topics::laid`), held together by the cases of
// `blockidcases.json`.

/** What an id is: letters, digits, `-` and `_`, beginning with a letter or digit, 40 at most. */
export const BLOCK_ID = /^[A-Za-z0-9][A-Za-z0-9_-]{0,39}$/;

/** A line written `key: value`, as the layout blocks' own keys are. */
const KEYED = /^([A-Za-z][\w.-]*)[ \t]*:(?:[ \t]+(.*)|[ \t]*)$/;

/** A block's text read for its id: the id (none where it says none) and the rest, that line taken out; or what is wrong. */
export type Named = { id: string | null; rest: string } | { wrong: string };

/** Where the line saying a block's id is among its lines, with what it says; nothing where it says none. */
function idLines(lines: string[]): { at: number; value: string }[] {
  const found: { at: number; value: string }[] = [];
  let begun = false;
  for (let at = 0; at < lines.length; at += 1) {
    const line = lines[at]!.trim();
    // Empty lines at the very top are passed over; after that the keys at the top end at the first line that is none.
    if (line === '' && !begun) continue;
    const pair = KEYED.exec(line);
    if (!pair) break;
    begun = true;
    if (pair[1] === 'id') found.push({ at, value: (pair[2] ?? '').trim() });
  }
  return found;
}

/** A block's text read for its id. */
export function namedOf(text: string): Named {
  const lines = text.split('\n');
  const found = idLines(lines);
  if (found.length === 0) return { id: null, rest: text };
  if (found.length > 1) return { wrong: 'A block says its id once: take out the second line id:.' };
  const { at, value } = found[0]!;
  if (!BLOCK_ID.test(value)) return { wrong: `${value || 'Nothing'} is no id: an id is letters, digits, - and _, 40 at most, as id: hero.` };
  return { id: value, rest: [...lines.slice(0, at), ...lines.slice(at + 1)].join('\n') };
}

/** A block's text saying `id` as its id: the line that said one changed where it has one, else one put first. */
export function withBlockId(text: string, id: string): string {
  const lines = text.split('\n');
  const found = idLines(lines);
  if (found.length > 0) {
    const line = lines[found[0]!.at]!;
    lines[found[0]!.at] = `${line.slice(0, line.length - line.trimStart().length)}id: ${id}`;
    return lines.join('\n');
  }
  return text === '' ? `id: ${id}` : `id: ${id}\n${text}`;
}

const FIRST = 'abcdefghijkmnpqrstuvwxyz';
const REST = 'abcdefghijkmnpqrstuvwxyz23456789';

/** A short id no block of `taken` has: six letters and digits, none that reads as another (no l, o, 0 or 1). */
export function newBlockId(taken: Iterable<string>, random: () => number = Math.random): string {
  const had = new Set(taken);
  const pick = (from: string) => from[Math.floor(random() * from.length) % from.length]!;
  for (;;) {
    const id = pick(FIRST) + Array.from({ length: 5 }, () => pick(REST)).join('');
    if (!had.has(id)) return id;
  }
}
