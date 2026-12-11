// A page's tabs (card 1275): a block written as the layout blocks are, in a
// language of its own, whose each second-level heading is a tab, drawn as a
// row of tabs with one tab's words shown at a time:
//
//   ````tabs                        four marks where what it holds has blocks of
//   ## Notes                        code (`codeblocks.ts`), three where it has none
//   What happened today.
//   ## News
//   ```button
//   text: Read more
//   to: /news
//   ```
//   ## Markets
//   ````
//
// The words stay the page's: its headings are the page's headings (its
// Contents, a section's link, a search's heading, what the daemon finds
// under a heading: `paged::topics::tabs`), its links are the page's links,
// and printed, or written out as pages, every tab is there one after
// another under its heading. A function of plain text with nothing of the
// page in it, so that its tests can read it; `prosedrawn.ts` draws it, and
// `views/tabsblock.tsx` makes its row of tabs a row the keyboard chooses in.

import { read } from './prose.ts';
import type { Block } from './prose.ts';

/** The language of a tabs block, as `codeblocks.ts` keeps a language: in small letters. */
export const TABS = 'tabs';

/** What `/` puts in for a new block of tabs: three tabs, each with nothing in it yet. */
export const STARTER = '## Notes\n\n## News\n\n## Markets';

/** A tab: its heading, as the page reads it, and the blocks under it to the next tab. */
export interface Tab {
  heading: Extract<Block, { is: 'heading' }>;
  blocks: Block[];
}

/** A tabs block read as its tabs, or what is wrong with it, in one line. */
export type TabsRead = { tabs: Tab[] } | { wrong: string };

/** Whether a block of code is a tabs block. */
export const isTabs = (block: Block): block is Extract<Block, { is: 'code' }> => block.is === 'code' && block.lang === TABS;

/** The tabs of the blocks a tabs block holds: each second-level heading begins one, and nothing but empty lines stands before the first. */
export function tabsIn(blocks: Block[]): TabsRead {
  const tabs: Tab[] = [];
  for (const block of blocks) {
    if (block.is === 'heading' && block.level === 2) tabs.push({ heading: block, blocks: [] });
    else if (tabs.length > 0) tabs.at(-1)!.blocks.push(block);
    else return { wrong: 'A tab begins at a second-level heading: write ## and its name above the first words.' };
  }
  return tabs.length > 0 ? { tabs } : { wrong: 'Tabs are second-level headings, each a tab: write ## Notes in it.' };
}

/** A tabs block's text read as its tabs. */
export const tabsOf = (text: string): TabsRead => tabsIn(read(text));

/**
 * The blocks of a text with each tabs block opened into the blocks it holds,
 * where it reads as tabs: what its Contents, its sources and its links are
 * read from, since a tab's words are the page's. Only the blocks of the text
 * itself are opened, as only they are tabs of the page.
 */
export function opened(blocks: Block[]): Block[] {
  return blocks.flatMap((block) => {
    if (!isTabs(block)) return [block];
    const inside = read(block.text);
    return 'tabs' in tabsIn(inside) ? inside : [block];
  });
}

/**
 * Where the keyboard goes in a row of `count` tabs from the one at `at`, as
 * the WAI-ARIA tabs pattern has it: the arrows to the next and the one before,
 * round from either end, Home to the first and End to the last; nothing for
 * any other key. Enter or Space then chooses the tab the keyboard is on.
 */
export function tabMoved(key: string, at: number, count: number): number | null {
  if (count <= 0) return null;
  if (key === 'ArrowRight' || key === 'ArrowDown') return (at + 1) % count;
  if (key === 'ArrowLeft' || key === 'ArrowUp') return (at - 1 + count) % count;
  if (key === 'Home') return 0;
  if (key === 'End') return count - 1;
  return null;
}

/** Which of the tabs called `titles` is open: the one last chosen (`kept`, by its name) where it is still one of them, else the first. */
export function openTab(titles: readonly string[], kept: string | null): number {
  const at = kept === null ? -1 : titles.indexOf(kept);
  return at >= 0 ? at : 0;
}

/**
 * What the tab last chosen in a block is kept by for a reader: the page, and the names of its tabs, so that a block
 * whose tabs were renamed starts again at its first; and, for a second block of tabs of the same names on the page,
 * how many such stand before it (`same`), so that each is chosen in apart.
 */
export const tabsKey = (page: string, titles: readonly string[], same = 0): string => `${page}|${titles.join('|')}${same > 0 ? `|#${same + 1}` : ''}`;
