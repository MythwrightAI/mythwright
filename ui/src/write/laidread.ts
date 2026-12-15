// A section's, a column's and a card's words read into the block editor as
// blocks to type in, not as a block of code (card 1221, spec 1246 q4): what
// markdown-it reads a typed layout block as (`laidframe.ts` says which and
// what of each is its frame), before its words are read.
//
// A fenced block in one of those languages, at the top of a text or of a
// part of one, closed, and read as its layout, becomes a `layout_block`
// holding a `layout_part` for each section, column or card, and what each
// holds is read as any text is, so that a block inside a column (a button,
// a section in a card) is what it would be at the top. Its fence, its
// language and its keys are kept on the block (`fence`, `params`, `keys`),
// and nothing else of its frame: a block nobody changed is written back as
// the text it was read from, and one that changed with that text's frame
// (`laidkept.ts`). Any other is a block of code, as before.
//
// A tabs block (card 1486) is read so at the top of a text alone, its parts its
// tabs, each with its heading line kept on it (`tab`) and drawn as the row of
// tabs (`tabsview.ts`): a tabs block in a part (in a column, or tabs inside a
// tab, which the page refuses) stays a block of code, drawn as before.

import type MarkdownIt from 'markdown-it';
import type StateCore from 'markdown-it/lib/rules_core/state_core.mjs';
import type Token from 'markdown-it/lib/token.mjs';
import { closes, insideOf, isTypedInPlace, langOf } from '../laidframe.ts';

/** An empty line of a document, as it is kept (`BLANK` in `markdown.ts`), said again here so that this reads nothing of it. */
const BLANK = '&nbsp;';

type Made = new (type: string, tag: string, nesting: 1 | 0 | -1) => Token;

/** The tokens of a text, each typed layout block at its top made the blocks that hold its parts. */
function laid(tokens: Token[], src: string, md: MarkdownIt, env: unknown, Made: Made, top = true): Token[] {
  const lines = src.split('\n');
  const out: Token[] = [];
  for (const token of tokens) {
    const lang = token.type === 'fence' ? langOf(token.info) : '';
    const [first, end] = token.map ?? [0, 0];
    // Only one that opens at a line's start (not indented, nothing of a list's round it) and is closed.
    const fits = isTypedInPlace(lang) && (top || lang !== 'tabs') && token.level === 0 && end - first >= 2 && lines[first] === token.markup + token.info && closes(lines[end - 1] ?? '', token.markup);
    const inside = fits ? insideOf(lang, token.content.replace(/\n$/, '')) : null;
    if (!inside) {
      out.push(token);
      continue;
    }
    const open = new Made('layout_block_open', 'div', 1);
    open.block = true;
    open.map = token.map;
    open.meta = { params: token.info, fence: token.markup, keys: inside.keys.join('\n') };
    out.push(open);
    inside.parts.forEach((part, nth) => {
      const begun = new Made('layout_part_open', 'div', 1);
      begun.block = true;
      begun.level = 1;
      begun.meta = { tab: inside.heads?.[nth] ?? '' };
      out.push(begun);
      const text = part.join('\n');
      const held: Token[] = [];
      md.block.parse(text, md, env, held);
      const read = laid(held, text, md, env, Made, false);
      // An empty line of a part, kept as one, as at the top of a document (`blanks` reads those at the top only).
      read.forEach((one, at) => {
        const words = read[at + 1];
        if (one.type === 'paragraph_open' && one.level === 0 && words?.type === 'inline' && words.content === BLANK) words.content = '';
      });
      for (const one of read) one.level += 2;
      out.push(...read);
      const ended = new Made('layout_part_close', 'div', -1);
      ended.block = true;
      ended.level = 1;
      out.push(ended);
    });
    const close = new Made('layout_block_close', 'div', -1);
    close.block = true;
    out.push(close);
  }
  return out;
}

/** Typed layout blocks read as blocks that hold their parts, after the blocks are read and before anything reads them further. */
export function laidOut(md: MarkdownIt): void {
  md.core.ruler.after('block', 'laid', (state: StateCore) => {
    state.tokens = laid(state.tokens, state.src, state.md, state.env, state.Token as unknown as Made);
  });
}
