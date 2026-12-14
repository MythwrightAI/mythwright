// A page's questions answered where they are written (card 1237): a `decide`
// block of a page, as the daemon reads it (`kernel::topics::decide`), held to
// the same cases (`decidecases.json`): its choices, split by `|` or one a
// line, two to sixteen; `name:`, `asks:`, `who:` and `many:`; the question it stands
// under, which is the text of the block just above it as the page reads it;
// and the id it is known by, its name or its question written small, made
// unique on the page by `-2`, `-3` in the order the blocks stand.
//
// What is answered is kept beside the page by the daemon and read here
// (`decided.ts`); nothing of it is ever written into the page.

// What reads a whole page (where each block stands, a page's words read with its answers) parses the page's Markdown
// with the editor's parser, and is `decideplaced.ts`: fetched with the editor, and never in the client's first script
// (card 1321).

export const DECIDE = 'decide';
export const FEWEST = 2;
export const MOST = 16;
export const LONGEST_CHOICE = 80;
export const LONGEST_NAME = 40;
export const LONGEST_COMMENT = 2000;
export const ID_WORDS = 8;
export const WHO = ['people', 'agents', 'anyone'] as const;
/** What `many:` says: several choices are one answer, or one is (the usual); said with nothing after it, `yes`. */
export const MANY = ['yes', 'no'] as const;

/** A `decide` block as it is written. */
export interface Decide {
  id: string;
  question: string;
  choices: string[];
  asks: string[];
  who: string;
  /** Whether an answer is several of its choices (`many: yes`), not one. */
  many?: boolean;
  /** Why it cannot be answered as it is written, where it cannot. */
  wrong: string | null;
}

/** Whether `name` may name a block: letters, digits, `-` and `_`. */
export const nameOk = (name: string): boolean => name.length > 0 && name.length <= LONGEST_NAME && /^[A-Za-z0-9_-]+$/.test(name);

/** The id a question gives a block: its first words of letters and digits, small, joined by `-`; `decide` for none. */
export function slug(question: string): string {
  const words = question
    .split(/[^\p{L}\p{N}]+/u)
    .filter((word) => word.length > 0)
    .slice(0, ID_WORDS)
    .map((word) => word.toLowerCase());
  return words.length ? words.join('-') : DECIDE;
}

/** A block read from its text, under `question`: its id as its own name or question says it, before it is made unique on its page. */
export function blockOf(text: string, question: string): Decide {
  const choices: string[] = [];
  const asks: string[] = [];
  let who: string | null = null;
  let name: string | null = null;
  let many: string | null = null;
  let wrong: string | null = null;
  for (const line of text.split('\n').map((one) => one.trim()).filter((one) => one.length > 0)) {
    // A key of the block's own, before its first colon: what is no key is words of its choices.
    const keyed = /^([^:]*):(.*)$/.exec(line);
    const key = keyed ? keyed[1]!.trim() : null;
    const value = keyed ? keyed[2]!.trim() : '';
    if (key === 'name') name = value;
    else if (key === 'asks') asks.push(...value.split(',').map((one) => one.trim()).filter((one) => one.length > 0));
    else if (key === 'who') who = value;
    else if (key === 'many') many = value || MANY[0];
    else choices.push(...line.split('|').map((one) => one.trim()).filter((one) => one.length > 0));
  }
  const said = who ?? WHO[0];
  if (!(WHO as readonly string[]).includes(said)) wrong = `\`who: ${said}\` is none of ${WHO.join(', ')}`;
  if (many !== null && !(MANY as readonly string[]).includes(many)) wrong = `\`many: ${many}\` is none of ${MANY.join(', ')}`;
  if (choices.length < FEWEST || choices.length > MOST) wrong = `a \`decide\` block offers ${FEWEST} to ${MOST} choices, split by \`|\`; this one offers ${choices.length}`;
  const long = choices.find((one) => [...one].length > LONGEST_CHOICE);
  if (long) wrong = `a choice is ${LONGEST_CHOICE} characters at most; \`${long}\` is longer`;
  const block: Decide = { id: name !== null && nameOk(name) ? name : slug(question), question, choices, asks, who: said, wrong };
  if (many === MANY[0]) block.many = true;
  return block;
}

/** Whether a block of code says it is a question's block, by the first word after its fence. */
export const isDecide = (params: unknown): boolean => typeof params === 'string' && (params.trim().split(/\s+/)[0] ?? '').toLowerCase() === DECIDE;

/** What a block drawn by the editor carries, beside its words: the block read in its page. */
export const DRAWN = 'decide';

/** A block as a drawing is handed it: read in its page by the editor, or its words alone where nothing says more (a message's). */
export function drawnOf(text: string): { block: Decide; placed: boolean } {
  if (text.startsWith(`{"${DRAWN}":`)) {
    try {
      const read = JSON.parse(text) as Record<string, Decide>;
      if (read[DRAWN]) return { block: read[DRAWN], placed: true };
    } catch {
      // Words that only look so are the block's own.
    }
  }
  return { block: blockOf(text, ''), placed: false };
}

/** The words a new block is put in with, from the `/` menu. */
export const STARTER = 'Yes | No';

/** How many columns a block's choices are drawn in: none for four or fewer (one segmented control), two up to eight, three past that. */
export function gridOf(count: number): number | null {
  if (count <= 4) return null;
  return count <= 8 ? 2 : 3;
}

/** The key that presses the choice at `nth` of a grid: 1 to 9, then 0 for the tenth; none past it. */
export function keyOf(nth: number): string | null {
  if (nth < 9) return String(nth + 1);
  return nth === 9 ? '0' : null;
}

/**
 * Where focus goes in a grid of `count` choices in `columns`, from `at`, for an arrow key (or Home and End): along
 * the row with Left and Right, across rows with Up and Down, staying where a row has no choice beneath or above.
 * Null for any other key.
 */
export function movedTo(key: string, at: number, count: number, columns: number): number | null {
  const steps: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -columns, ArrowDown: columns };
  if (key === 'Home') return 0;
  if (key === 'End') return count - 1;
  const step = steps[key];
  if (step === undefined) return null;
  const to = at + step;
  if (to < 0 || to >= count) return Math.abs(step) === 1 ? Math.min(count - 1, Math.max(0, to)) : at;
  return to;
}
