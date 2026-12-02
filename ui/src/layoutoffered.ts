// What the `/` menu of a page's editor offers beside the blocks every
// document has (`write/blocks.ts`): the layout blocks of a page and
// anything else a project wants put in as one, each its title, what it
// says, other words for it, and the Markdown it puts in. Data, not code:
// a project says its own in `design/blocks.json`, a file of its design
// library (checked as it is written, `design::blocks`, held to the same
// cases: `layoutofferedcases.json`), and a page of no project, or of one
// that has none, is offered what ships (`layoutblocks.json`, which a new
// library is also given).

import SHIPPED from './layoutblocks.json' with { type: 'json' };

/** Where a project's design library says what the `/` menu offers. */
export const BLOCKS_FILE = 'design/blocks.json';

/** One thing the `/` menu offers: what it is called, what it says, other words for it, and the Markdown it puts in. */
export interface Offered {
  title: string;
  says: string;
  also: string;
  text: string;
}

/** The most the menu is offered by one file, and the longest a title is. */
export const MOST_OFFERED = 100;
export const LONGEST_TITLE = 60;

/** A file's offers, or what is wrong with it, in one sentence (`design::blocks::read`, sentence for sentence). */
export function offeredOf(text: string): Offered[] | { wrong: string } {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return { wrong: 'The blocks are not JSON.' };
  }
  const list = raw && typeof raw === 'object' && !Array.isArray(raw) ? (raw as { blocks?: unknown }).blocks : undefined;
  if (!Array.isArray(list)) return { wrong: 'The blocks are a mapping with `blocks`, a list of what the `/` menu offers.' };
  if (list.length > MOST_OFFERED) return { wrong: `The \`/\` menu is offered ${MOST_OFFERED} blocks at most.` };
  const offered: Offered[] = [];
  for (const [at, one] of list.entries()) {
    const n = at + 1;
    const said = one && typeof one === 'object' && !Array.isArray(one) ? (one as Record<string, unknown>) : null;
    if (!said) return { wrong: `Block ${n} is a mapping of its title, says, also and text.` };
    const title = said.title;
    if (typeof title !== 'string' || title.trim() === '') return { wrong: `Block ${n} needs a \`title\`: what the \`/\` menu calls it.` };
    if ([...title].length > LONGEST_TITLE) return { wrong: `Block ${n}'s title is ${LONGEST_TITLE} letters at most.` };
    if (typeof said.text !== 'string' || said.text.trim() === '') return { wrong: `Block ${n} (${title}) needs its \`text\`: the Markdown it puts in.` };
    for (const key of ['says', 'also'] as const) {
      if (said[key] !== undefined && typeof said[key] !== 'string') return { wrong: `Block ${n}'s \`${key}\` is text.` };
    }
    if (offered.some((other) => other.title === title)) return { wrong: `Two blocks are called ${title}: a title is one block's.` };
    offered.push({ title, says: (said.says as string | undefined) ?? '', also: (said.also as string | undefined) ?? '', text: said.text });
  }
  return offered;
}

/** What ships, offered where a page's project says nothing of its own. */
export const SHIPPED_OFFERED: Offered[] = (() => {
  const read = offeredOf(JSON.stringify(SHIPPED));
  return 'wrong' in read ? [] : read;
})();
