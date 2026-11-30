// The colours words may be written in, and on, in a document or a topic:
// the theme's palette by name, the tag colours (`.tag-<n>`, `kinds.ts`),
// so that each reads in the light and in the dark.
//
// Markdown has no colour of its own, so a colour is kept as the one piece of
// HTML the client reads in somebody's words, written one way only:
//
//   <span data-color="blue">words in blue</span>
//   <mark data-bg="amber">words on amber</mark>
//
// Why this form: it is HTML any Markdown reader already knows how to pass
// over, so elsewhere the words read as words (a renderer that strips HTML
// shows them plain, one that keeps it shows `mark` as a highlight), and an
// agent reading the text sees plainly what it is. A form of our own
// (`{blue}[words]`) would be drawn as stray brackets everywhere else. Two
// tags, so that a colour and a ground never close each other, and a data
// attribute, so that what is kept is a name of the palette and never CSS.
//
// Only that form is read, and only with a name of the palette: anything
// else (another attribute, a style, a name not here) is shown as it was
// written. The renderer (`prose.ts`) and the block editor (`write/markdown.ts`)
// both read it with `INKED` and the openings here, and the editor writes it
// with `openOf` and `CLOSES`. The daemon's search drops it the same way
// (`kernel::inked`). Nothing of the page is here (`inks.test.ts`).

/** The palette, in the order it is offered. */
export const INKS = ['grey', 'amber', 'green', 'blue', 'red', 'purple', 'rose', 'olive'] as const;
export type Ink = (typeof INKS)[number];

/** Whether words are coloured themselves (`text`) or on a colour (`ground`). */
export type Side = 'text' | 'ground';

/** A name of the palette, or nothing for anything else. */
export function inkOf(name: unknown): Ink | null {
  return typeof name === 'string' && (INKS as readonly string[]).includes(name) ? (name as Ink) : null;
}

/** What a colour is called where it is offered. */
export const inkSaid = (ink: Ink): string => ink[0]!.toUpperCase() + ink.slice(1);

/** How a colour opens in Markdown. */
export function openOf(side: Side, ink: Ink): string {
  return side === 'text' ? `<span data-color="${ink}">` : `<mark data-bg="${ink}">`;
}

/** How each closes. */
export const CLOSES: Record<Side, string> = { text: '</span>', ground: '</mark>' };

const NAMES = INKS.join('|');

/** An opening at the start of a text, with its name: `text` is the first group, `ground` the second. */
export const OPENING = new RegExp(`^(?:<span data-color="(${NAMES})">|<mark data-bg="(${NAMES})">)`);

/**
 * Coloured words inside a line, for a reader's pattern: groups are the text
 * colour and its words, then the ground and its words. The words are at
 * least one character, on one line, up to the first closing of their kind.
 */
export const INKED = `<span data-color="(${NAMES})">([^\\n]+?)</span>|<mark data-bg="(${NAMES})">([^\\n]+?)</mark>`;

/** Where the words opened at `open` (the opening's length) close in `text`, which starts with the opening: nothing where they never do on that line, or say nothing. */
export function closingAt(text: string, side: Side, open: number): number | null {
  const end = text.indexOf(CLOSES[side], open);
  if (end <= open || text.slice(open, end).includes('\n')) return null;
  return end;
}
