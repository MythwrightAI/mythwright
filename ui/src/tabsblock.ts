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

import type { Node as Doc } from 'prosemirror-model';
import { read, saidOf } from './prose.ts';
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

/** Why tabs inside a tab are not drawn as tabs: they are shown as their code with it (`proseDrawn`), as the daemon reads them as code. */
export const NESTED = 'Tabs inside a tab are not drawn as tabs: put them beside this block, or make each a heading under the tab.';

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

/** The names of a tabs block's tabs, one a line, as a page read tells blocks of the same names apart; nothing where it reads as no tabs. */
export function namesOf(text: string): string | null {
  const found = tabsOf(text);
  return 'tabs' in found ? found.tabs.map((tab) => saidOf(tab.heading.spans).trim()).join('\n') : null;
}

/**
 * How many tabs blocks of the same tabs' names stand before the one at `pos` among a document's blocks, as a page
 * read counts them (`same`, `proseDrawn`): what the editor draws the block at `pos` with, so that two blocks of the
 * same names keep the tab chosen in each apart there too.
 */
export function sameBefore(doc: Doc, pos: number, text: string): number {
  const names = namesOf(text);
  let same = 0;
  doc.forEach((child, at) => {
    if (names !== null && at < pos && namesOf(tabsTextOf(child) ?? '') === names) same += 1;
  });
  return same;
}

/**
 * What a block of the editor's document says of its tabs, where it is a tabs block: a block of code's text, or, for one
 * typed in place (card 1486, a `layout_block` whose parts keep their headings), its tabs' headings one a line.
 */
export function tabsTextOf(node: Doc): string | null {
  const lang = typeof node.attrs.params === 'string' ? (node.attrs.params.trim().split(/\s+/)[0] ?? '').toLowerCase() : '';
  if (lang !== TABS) return null;
  if (node.type.name === 'code_block') return node.textContent;
  if (node.type.name !== 'layout_block') return null;
  const heads: string[] = [];
  node.forEach((part) => heads.push(String(part.attrs.tab ?? '')));
  return heads.join('\n');
}

/**
 * What a tabs block is drawn from in the editor: its text, and how many blocks of the same names stand before it
 * (`sameBefore`); and whether it stands in a tab of a tabs block typed in place (card 1486), where it is no tabs.
 */
export const tabsPlaced = (text: string, same: number, nested = false): string => JSON.stringify({ [TABS]: { text, same, ...(nested ? { nested } : {}) } });

/** A tabs block's text, how many of the same names stand before it and whether it is in a tab, from what the editor hands it (`tabsPlaced`), or from its words alone (none before it). */
export function tabsPlacedOf(text: string): { text: string; same: number; nested: boolean } {
  if (text.startsWith(`{"${TABS}":`)) {
    try {
      const placed = (JSON.parse(text) as Record<string, { text?: unknown; same?: unknown; nested?: unknown }>)[TABS];
      if (placed && typeof placed.text === 'string' && typeof placed.same === 'number') return { text: placed.text, same: placed.same, nested: placed.nested === true };
    } catch {
      // Words that only look so are the block's own.
    }
  }
  return { text, same: 0, nested: false };
}
