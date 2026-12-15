// What the block editor reads a document as and writes it back as: the
// schema of Markdown that `prosemirror-markdown` has, with a footnote's
// marker (`[^1]`) and a footnote's source (`[^1]: …` on a line of its own)
// beside it, so that a topic's sources go through the editor as they were
// written (`cited.ts` says the form). A link to a page (`[words](topic:…)`,
// `pagelinks.ts`), or to a project's library (`[words](library:…)`), is a link
// as any other, kept as it was written. A table
// (`tables.ts`) is kept as the text it was written as, as a box's block of
// code is: no editor of tables is built in, and one that read it into cells
// would write it back laid out its own way. It is edited as its lines.
// Words struck through (`~~`) and underlined (`++`) are kept as the
// composer writes them and the page reads them (`prose.ts`), and words in a
// colour of the palette, or on one, as the one piece of HTML read
// (`inks.ts`): only that form and only those names, never HTML of any
// other kind, which stays the text it was. An item of a list may be a thing
// to do (`checked`: ticked or not; `null` for an item that is none), kept as
// a task list of Markdown is written (`- [ ] words`, `- [x] words`) and read so by a
// rule of our own (`tasks`). An empty line a writer leaves between the
// blocks of a document (card 927) is an empty paragraph, which Markdown
// has none of: it is kept as a line holding only `&nbsp;` (`BLANK`), which
// other readers show as an empty line, and read back as an empty paragraph
// (`blanks`); in a list or a quote it is nothing, as before. A mention of a
// page outside (card 1217) is a node of its own among the words
// (`link_mention`), written `@[words](https://…)` as the daemon and the page
// read one (`kernel::bookmarks`, `bookmarkcases.json`), and drawn as a chip
// of the site's icon and the page's headline (`mentioned.ts`).
//
// Nothing of the page is in it, so that what goes in and comes out can be
// tried as plain text (`markdown.test.ts`).

import type MarkdownIt from 'markdown-it';
import type StateBlock from 'markdown-it/lib/rules_block/state_block.mjs';
import type StateInline from 'markdown-it/lib/rules_inline/state_inline.mjs';
import { MarkdownParser, MarkdownSerializer, MarkdownSerializerState, defaultMarkdownParser, defaultMarkdownSerializer, schema as plain } from 'prosemirror-markdown';
import { Schema } from 'prosemirror-model';
import type { Node } from 'prosemirror-model';
import { fenceFor } from '../laidframe.ts';
import { tableAt } from '../tables.ts';
import { CLOSES, OPENING, closingAt, inkOf, openOf } from '../inks.ts';
import type { Ink, Side } from '../inks.ts';
import { laidOut } from './laidread.ts';
import { layoutWritten, parted } from './laidwrite.ts';

/** The labels a footnote's marker may have: anything but a space or a bracket. */
const LABEL = String.raw`[^\]\s]+`;
const MARKER = new RegExp(String.raw`^\[\^(${LABEL})\]`);
const SOURCE = new RegExp(String.raw`^\[\^(${LABEL})\]:[ \t]*`);

type Named<T> = T extends Schema<infer N, infer M> ? [N, M] : never;
/** The kinds of node and of mark there are: Markdown's, the two of a footnote, and a table kept as its text. */
type Nodes = Named<typeof plain>[0] | 'footnote_ref' | 'footnote_def' | 'pipe_table' | 'link_mention' | 'layout_block' | 'layout_part';
type Marks = Named<typeof plain>[1] | 'strike' | 'underline' | 'color' | 'bg';

/** A colour of the palette, read from what was pasted or copied: anything else is no colour. */
const inkAt = (dom: HTMLElement | string, name: string) => {
  const ink = typeof dom === 'string' ? null : inkOf(dom.getAttribute(name));
  return ink ? { ink } : false;
};

/** What begins the words of an item that is a thing to do: `[ ]` or `[x]`, then a space or nothing more. */
const TASK = /^\[([ xX])\](?:[ \t]+|$)/;

export const schema: Schema<Nodes, Marks> = new Schema<Nodes, Marks>({
  nodes: plain.spec.nodes
    // A typed layout block stands at the top of a document or in a part of one, and in nothing else (`laidread.ts`).
    .update('doc', { ...plain.spec.nodes.get('doc')!, content: '(block | laid)+' })
    // A block of code keeps the marks it was fenced with, so that it is written back fenced so (`fenceFor`).
    .update('code_block', { ...plain.spec.nodes.get('code_block')!, attrs: { params: { default: '' }, fence: { default: '```' } } })
    .update('list_item', {
    ...plain.spec.nodes.get('list_item')!,
    attrs: { checked: { default: null } },
    toDOM: (node) => (node.attrs.checked === null ? ['li', 0] : ['li', { class: 'todo-item', 'data-checked': String(node.attrs.checked) }, 0]),
    parseDOM: [{ tag: 'li', getAttrs: (dom) => ({ checked: (dom as HTMLElement).hasAttribute('data-checked') ? (dom as HTMLElement).getAttribute('data-checked') === 'true' : null }) }],
  }).append({
    footnote_ref: {
      inline: true,
      group: 'inline',
      atom: true,
      attrs: { label: { default: '1' } },
      toDOM: (node) => ['sup', { class: 'cite writer-cite', 'data-cite': node.attrs.label }],
      parseDOM: [{ tag: 'sup[data-cite]', getAttrs: (dom) => ({ label: (dom as HTMLElement).getAttribute('data-cite') ?? '1' }) }],
    },
    footnote_def: {
      content: 'inline*',
      group: 'block',
      defining: true,
      attrs: { label: { default: '1' } },
      toDOM: (node) => ['div', { class: 'writer-note', 'data-note-label': node.attrs.label }, 0],
      parseDOM: [{ tag: 'div[data-note-label]', getAttrs: (dom) => ({ label: (dom as HTMLElement).getAttribute('data-note-label') ?? '1' }) }],
    },
    link_mention: {
      inline: true,
      group: 'inline',
      atom: true,
      attrs: { href: {}, words: {} },
      toDOM: (node) => ['a', { class: 'link-mention', href: node.attrs.href, 'data-mention': node.attrs.href }, String(node.attrs.words)],
      parseDOM: [{ tag: 'a[data-mention]', getAttrs: (dom) => ({ href: (dom as HTMLElement).getAttribute('data-mention'), words: mentionWords((dom as HTMLElement).textContent ?? '') }) }],
    },
    pipe_table: {
      content: 'text*',
      marks: '',
      group: 'block',
      code: true,
      defining: true,
      toDOM: () => ['pre', { class: 'writer-table', 'data-table': '' }, ['code', 0]],
      parseDOM: [{ tag: 'pre[data-table]', preserveWhitespace: 'full', priority: 60 }],
    },
    // A section, columns or cards whose words are typed in place (card 1221): its fence, language and keys kept on it,
    // its parts in it. Drawn by its own view in the editor (`laidview.ts`); this is what a copy of it carries.
    layout_block: {
      content: 'layout_part+',
      group: 'laid',
      isolating: true,
      defining: true,
      attrs: { params: { default: '' }, fence: { default: '```' }, keys: { default: '' } },
      toDOM: (node) => ['div', { 'data-laid': node.attrs.params, 'data-fence': node.attrs.fence, 'data-keys': node.attrs.keys }, 0],
      parseDOM: [
        {
          tag: 'div[data-laid]',
          getAttrs: (dom) => ({ params: (dom as HTMLElement).getAttribute('data-laid') ?? '', fence: (dom as HTMLElement).getAttribute('data-fence') || '```', keys: (dom as HTMLElement).getAttribute('data-keys') ?? '' }),
        },
      ],
    },
    // A tab of a tabs block (card 1486) keeps its heading line as written (`tab`), drawn as the row of tabs, not as words.
    layout_part: {
      content: '(block | laid)+',
      isolating: true,
      defining: true,
      attrs: { tab: { default: '' } },
      toDOM: (node) => ['div', { 'data-laid-part': node.attrs.tab }, 0],
      parseDOM: [{ tag: 'div[data-laid-part]', getAttrs: (dom) => ({ tab: (dom as HTMLElement).getAttribute('data-laid-part') ?? '' }) }],
    },
  }),
  // Colours outermost, then as the library has them, struck and underlined before a link and code.
  marks: plain.spec.marks
    .addToStart('bg', {
      attrs: { ink: {} },
      parseDOM: [{ tag: 'mark[data-bg]', getAttrs: (dom) => inkAt(dom, 'data-bg') }],
      toDOM: (mark) => ['mark', { class: 'ink-ground', 'data-bg': mark.attrs.ink }, 0],
    })
    .addToStart('color', {
      attrs: { ink: {} },
      parseDOM: [{ tag: 'span[data-color]', getAttrs: (dom) => inkAt(dom, 'data-color') }],
      toDOM: (mark) => ['span', { class: 'ink', 'data-color': mark.attrs.ink }, 0],
    })
    .addBefore('link', 'strike', {
      parseDOM: [{ tag: 's' }, { tag: 'del' }, { tag: 'strike' }],
      toDOM: () => ['s', 0],
    })
    .addBefore('link', 'underline', {
      parseDOM: [{ tag: 'u' }],
      toDOM: () => ['u', 0],
    }),
});

/** A mention of a page outside as it is written (`kernel::bookmarks::mentions`): its words, and its address. */
export const MENTION = /^@\[([^[\]\n]+)\]\((https?:\/\/[^\s()"<>]+)\)/;

/** What a mention may be called: no bracket and no line's end, which would end it. */
export const mentionWords = (words: string): string => words.replace(/[[\]\n]+/g, ' ').trim() || 'link';

/** A mention, read where its `@` is, before a link could take its bracket. */
function mentionAt(state: StateInline, silent: boolean): boolean {
  if (state.src.charCodeAt(state.pos) !== 0x40) return false;
  const found = MENTION.exec(state.src.slice(state.pos));
  if (!found) return false;
  if (!silent) state.push('link_mention', '', 0).meta = { href: found[2], words: found[1] };
  state.pos += found[0].length;
  return true;
}

/** Mentions of pages outside, as they are written (card 1217). */
export function mentioned(md: MarkdownIt): void {
  md.inline.ruler.before('link', 'link_mention', mentionAt);
}

/** A footnote's marker, read before a link could take its bracket. */
function marker(state: StateInline, silent: boolean): boolean {
  if (state.src.charCodeAt(state.pos) !== 0x5b || state.src.charCodeAt(state.pos + 1) !== 0x5e) return false;
  const found = MARKER.exec(state.src.slice(state.pos));
  if (!found) return false;
  if (!silent) state.push('footnote_ref', '', 0).meta = { label: found[1] };
  state.pos += found[0].length;
  return true;
}

/** A footnote's source: a line of its own, read before a link's definition could take it, and its words read as a line's are. */
function source(state: StateBlock, start: number, _end: number, silent: boolean): boolean {
  if (state.sCount[start]! - state.blkIndent >= 4) return false;
  const line = state.src.slice(state.bMarks[start]! + state.tShift[start]!, state.eMarks[start]);
  const found = SOURCE.exec(line);
  if (!found) return false;
  if (silent) return true;
  const open = state.push('footnote_def_open', 'div', 1);
  open.meta = { label: found[1] };
  open.map = [start, start + 1];
  const words = state.push('inline', '', 0);
  words.content = line.slice(found[0].length).trim();
  words.map = [start, start + 1];
  words.children = [];
  state.push('footnote_def_close', 'div', -1);
  state.line = start + 1;
  return true;
}

/** A table, read where `tables.ts` reads one, as the lines it was written as. */
function table(state: StateBlock, start: number, end: number, silent: boolean): boolean {
  if (state.sCount[start]! - state.blkIndent >= 4) return false;
  const line = (at: number) => state.src.slice(state.bMarks[at]! + state.tShift[at]!, state.eMarks[at]);
  const lines = Array.from({ length: Math.min(end, start + 2) - start }, (_, at) => line(start + at));
  if (!tableAt(lines, 0)) return false;
  if (silent) return true;
  const all = Array.from({ length: end - start }, (_, at) => line(start + at));
  const found = tableAt(all, 0)!;
  const token = state.push('pipe_table', 'pre', 0);
  token.content = all.slice(0, found.lines).join('\n');
  token.map = [start, start + found.lines];
  state.line = start + found.lines;
  return true;
}

/** Words in a colour of the palette, or on one, written as `inks.ts` says, and what is inside them read as anything is. */
function inked(state: StateInline, silent: boolean): boolean {
  if (state.src.charCodeAt(state.pos) !== 0x3c) return false;
  const rest = state.src.slice(state.pos, state.posMax);
  const open = OPENING.exec(rest);
  if (!open) return false;
  const side: Side = open[1] ? 'text' : 'ground';
  const end = closingAt(rest, side, open[0].length);
  if (end === null) return false;
  const start = state.pos;
  if (!silent) {
    const max = state.posMax;
    const name = side === 'text' ? 'color' : 'bg';
    state.push(`${name}_open`, '', 1).meta = { ink: (open[1] ?? open[2]) as Ink };
    state.pos = start + open[0].length;
    state.posMax = start + end;
    state.md.inline.tokenize(state);
    state.push(`${name}_close`, '', -1);
    state.posMax = max;
  }
  state.pos = start + end + CLOSES[side].length;
  return true;
}

/** Words underlined, as the page reads them (`prose.ts`): between `++` and `++`, on one line, neither end a space or a `+`. */
function underlined(state: StateInline, silent: boolean): boolean {
  const { src, pos, posMax } = state;
  if (src.charCodeAt(pos) !== 0x2b || src.charCodeAt(pos + 1) !== 0x2b) return false;
  const edge = (char: string | undefined) => char !== undefined && !/[\s+]/.test(char);
  if (!edge(src[pos + 2])) return false;
  for (let end = src.indexOf('++', pos + 3); end > 0 && end + 2 <= posMax; end = src.indexOf('++', end + 1)) {
    if (src.slice(pos + 2, end).includes('\n')) return false;
    if (!edge(src[end - 1]) || src[end + 2] === '+') continue;
    if (!silent) {
      state.push('underline_open', 'u', 1);
      state.pos = pos + 2;
      state.posMax = end;
      state.md.inline.tokenize(state);
      state.push('underline_close', 'u', -1);
      state.posMax = posMax;
    }
    state.pos = end + 2;
    return true;
  }
  return false;
}

/** An empty paragraph of a document, as it is kept: what any reader of Markdown shows as an empty line. */
export const BLANK = '&nbsp;';

/** A line holding only `&nbsp;` between the blocks of a document: an empty paragraph, as it was written (`BLANK`). */
export function blanks(md: MarkdownIt): void {
  md.core.ruler.after('block', 'blanks', (state) => {
    const tokens = state.tokens;
    for (let at = 0; at + 1 < tokens.length; at++) {
      if (tokens[at]!.type !== 'paragraph_open' || tokens[at]!.level !== 0 || tokens[at + 1]!.type !== 'inline') continue;
      if (tokens[at + 1]!.content === BLANK) tokens[at + 1]!.content = '';
    }
  });
}

/**
 * Items that are things to do, as a task list of Markdown is read: an item whose words begin `[ ]` or `[x]`. Read after the
 * blocks and before their words, so that the box is no part of the words.
 */
export function tasks(md: MarkdownIt): void {
  md.core.ruler.after('block', 'tasks', (state) => {
    const tokens = state.tokens;
    for (let at = 0; at + 2 < tokens.length; at++) {
      if (tokens[at]!.type !== 'list_item_open' || tokens[at + 1]!.type !== 'paragraph_open' || tokens[at + 2]!.type !== 'inline') continue;
      const words = tokens[at + 2]!;
      const found = TASK.exec(words.content);
      if (!found) continue;
      tokens[at]!.meta = { ...tokens[at]!.meta, checked: found[1] !== ' ' };
      words.content = words.content.slice(found[0].length);
    }
  });
}

/** Colours, underlining and striking through, as the page reads them. */
export function marked(md: MarkdownIt): void {
  md.enable('strikethrough');
  md.inline.ruler.before('autolink', 'inked', inked);
  md.inline.ruler.before('emphasis', 'underlined', underlined);
}

/**
 * Footnotes, as markdown-it reads them for this editor: no package of them
 * is taken in for two rules. And a link to a page is kept as it was
 * written: read as an address of the web, its `@` would be taken for the
 * name of somebody signing in, and dropped.
 */
export function footnotes(md: MarkdownIt): void {
  md.inline.ruler.before('link', 'footnote_ref', marker);
  md.block.ruler.before('reference', 'footnote_def', source, { alt: ['paragraph'] });
  md.block.ruler.before('paragraph', 'pipe_table', table, { alt: ['paragraph'] });
  const normal = md.normalizeLink.bind(md);
  md.normalizeLink = (url) => (url.startsWith('topic:') || url.startsWith('library:') ? url : normal(url));
}

// A reader of its own, made as the library makes its own, so that the library's is left as it was.
export const Reader = defaultMarkdownParser.tokenizer.constructor as typeof MarkdownIt;

// Typed layout blocks last, so that they are read first after the blocks, before the tasks and words in them.
export const parser = new MarkdownParser(schema, new Reader('commonmark', { html: false }).use(footnotes).use(marked).use(tasks).use(blanks).use(mentioned).use(laidOut), {
  ...defaultMarkdownParser.tokens,
  fence: { block: 'code_block', getAttrs: (token) => ({ params: token.info || '', fence: token.markup || '```' }), noCloseToken: true },
  layout_block: { block: 'layout_block', getAttrs: (token) => token.meta as Record<string, string> },
  layout_part: { block: 'layout_part', getAttrs: (token) => ({ tab: (token.meta?.tab as string | undefined) ?? '' }) },
  s: { mark: 'strike' },
  underline: { mark: 'underline' },
  color: { mark: 'color', getAttrs: (token) => ({ ink: token.meta?.ink }) },
  bg: { mark: 'bg', getAttrs: (token) => ({ ink: token.meta?.ink }) },
  footnote_ref: { node: 'footnote_ref', getAttrs: (token) => ({ label: token.meta?.label ?? '1' }) },
  footnote_def: { block: 'footnote_def', getAttrs: (token) => ({ label: token.meta?.label ?? '1' }) },
  pipe_table: { block: 'pipe_table', noCloseToken: true },
  link_mention: { node: 'link_mention', noCloseToken: true, getAttrs: (token) => ({ href: token.meta?.href, words: token.meta?.words }) },
  list_item: { block: 'list_item', getAttrs: (token) => ({ checked: (token.meta?.checked as boolean | undefined) ?? null }) },
});

/** What the library's writer keeps of the block it closed last, which it does not offer by name. */
type Closing = MarkdownSerializerState & { closed: Node | false; flushClose(size: number): void };

const PUNCTUATION = /[!-/:-@[-`{-~]/;
const space = (char: string | undefined) => char !== undefined && /\s/.test(char);
const wordy = (char: string | undefined) => char !== undefined && /[\p{L}\p{N}]/u.test(char);

/**
 * Words of a text node as they are written in Markdown, a mark put before a
 * character only where it would otherwise be read as something else: a
 * `~` beside another (struck through), a `*` or `_` that could open or
 * close emphasis, a backslash before what it would mark, a `[` with a `]`
 * after it, a `` ` ``, two `+` that could begin underlined words, what would read
 * as an entity, an address in `<` and `>`, or a colour's tag; and at the
 * start of a line, what would begin a list, a heading, a quotation or a
 * rule. The library's own marks every `~`, `*`, `_`, `[`, `]` and `\`,
 * which rewrites lines nobody changed. `str` is one text of a block, what
 * is beside it unknown, so what could matter at either end is marked.
 */
export function escaped(str: string, startOfLine = false): string {
  let out = '';
  for (let at = 0; at < str.length; at++) {
    const char = str[at]!;
    // Either side of it: nothing at an end, where what is beside it is not known, and it is marked if it could matter.
    const before: string | undefined = str[at - 1];
    const after: string | undefined = str[at + 1];
    let mark = false;
    switch (char) {
      case '\\':
        mark = after === undefined || PUNCTUATION.test(after);
        break;
      case '`':
        mark = true;
        break;
      case '~':
        mark = before === '~' || after === '~';
        break;
      case '+':
        // Two that could begin underlined words: with something that is no space and no `+` just after them.
        mark = before !== '+' && after === '+' && !/^[\s+]/.test(str[at + 2] ?? 'a');
        break;
      case '*':
        mark = !(space(before) && space(after));
        break;
      case '_':
        mark = !(space(before) && space(after)) && !(wordy(before) && wordy(after));
        break;
      case '[':
        mark = str.indexOf(']', at + 1) >= 0;
        break;
      case ']':
        mark = at > 0 && str.lastIndexOf('[', at - 1) >= 0;
        break;
      case '&':
        mark = /^&(#\d{1,7}|#[xX][0-9a-fA-F]{1,6}|[A-Za-z][A-Za-z0-9]{1,31});/.test(str.slice(at));
        break;
      case '<':
        mark = /^<([A-Za-z][A-Za-z0-9+.-]{1,31}:[^\s<>]*|[^\s<>@]+@[^\s<>]+|\/?(span|mark)\b)/.test(str.slice(at));
        break;
    }
    out += mark ? `\\${char}` : char;
  }
  if (!startOfLine) return out;
  // What would begin a block of its own at the start of a line.
  if (/^\s*([-*_])(\s*\1){2,}\s*$/.test(out)) return out.replace(/^(\s*)/, '$1\\');
  return out
    .replace(/^(\s*)([-+*])(\s|$)/, '$1\\$2$3')
    .replace(/^(\s*)>/, '$1\\>')
    .replace(/^(\s*)(#{1,6})(\s|$)/, '$1\\$2$3')
    .replace(/^(\s*\d{1,9})([.)])(\s|$)/, '$1\\$2$3');
}

/** The library's writing state, made as its own writer makes it: its constructor is not offered by name. */
const State = MarkdownSerializerState as unknown as new (nodes: MarkdownSerializer['nodes'], marks: MarkdownSerializer['marks'], options: MarkdownSerializer['options']) => MarkdownSerializerState & { out: string };

/** A writer of Markdown that marks characters only where they would be read otherwise (`escaped`). */
export class Sparing extends MarkdownSerializer {
  override serialize(content: Node, options: { tightLists?: boolean } = {}): string {
    const state = new State(this.nodes, this.marks, { ...this.options, ...options });
    state.esc = (str: string, startOfLine = false) => escaped(str, startOfLine);
    state.renderContent(content);
    return state.out;
  }
}

// Lists are written with dashes, as the files here already are; the
// library's own choice of `*` would rewrite every list it touched. Sources
// one after another are written on lines one after another, as they are
// written by hand.
export const serializer = new Sparing(
  {
    ...defaultMarkdownSerializer.nodes,
    bullet_list(state, node) {
      state.renderList(node, '  ', () => '- ');
    },
    // An empty line left between the blocks of a document is kept as one (`BLANK`); in a list or a quote, as Markdown has it.
    paragraph(state, node, parent) {
      if (node.content.size === 0 && parent.type === schema.nodes.doc) state.write(BLANK);
      else state.renderInline(node);
      state.closeBlock(node);
    },
    // A thing to do says whether it is done before its words; with none yet, the box alone, no space after it.
    list_item(state, node) {
      if (node.attrs.checked !== null) state.write(`${node.attrs.checked ? '[x]' : '[ ]'}${node.firstChild?.content.size ? ' ' : ''}`);
      state.renderContent(node);
    },
    footnote_ref(state, node) {
      state.write(`[^${node.attrs.label}]`);
    },
    footnote_def(state, node) {
      const closing = state as Closing;
      if (closing.closed && closing.closed.type.name === 'footnote_def') closing.flushClose(1);
      state.write(`[^${node.attrs.label}]: `);
      state.renderInline(node);
      state.closeBlock(node);
    },
    pipe_table(state, node) {
      state.text(node.textContent, false);
      state.closeBlock(node);
    },
    // Fenced as it was where what it holds cannot close that fence; else as long as it takes.
    code_block(state, node) {
      const fence = fenceFor(String(node.attrs.fence || '```'), node.textContent);
      state.write(`${fence}${String(node.attrs.params || '')}\n`);
      state.text(node.textContent, false);
      state.write('\n');
      state.write(fence);
      state.closeBlock(node);
    },
    // A typed layout block written whole (no text it was read from to keep: `laidkept.ts` keeps one that has).
    layout_block(state, node) {
      state.text(layoutWritten(node, (part) => partWritten(part, parted(node))), false);
      state.closeBlock(node);
    },
    link_mention(state, node) {
      state.write(`@[${mentionWords(String(node.attrs.words))}](${String(node.attrs.href)})`);
    },
  },
  {
    ...defaultMarkdownSerializer.marks,
    strike: { open: '~~', close: '~~', mixable: true, expelEnclosingWhitespace: true },
    underline: { open: '++', close: '++', mixable: true, expelEnclosingWhitespace: true },
    color: { open: (_state, mark) => openOf('text', mark.attrs.ink as Ink), close: CLOSES.text, mixable: true, expelEnclosingWhitespace: true },
    bg: { open: (_state, mark) => openOf('ground', mark.attrs.ink as Ink), close: CLOSES.ground, mixable: true, expelEnclosingWhitespace: true },
  },
);

/** A writer of a column or a card, in which a rule is written `***`: a line `---` there would end it. */
let partWriter: Sparing | null = null;

/** A part of a typed layout block written whole: its blocks but the empty lines at its end, a rule `***` where a line `---` parts them. */
export function partWritten(part: Node, splits: boolean): string {
  const blocks: Node[] = [];
  part.forEach((block) => blocks.push(block));
  // A part left with nothing but an empty line (its last block moved out of it, `laidmoves.ts`) keeps that line, as
  // `&nbsp;` (`BLANK`): a part that says nothing would not read as its block's part.
  const kept = untrailed(blocks);
  return blocksWritten(kept.length > 0 ? kept : blocks.slice(0, 1), splits);
}

/** Blocks of a part of a typed layout block written as they are (`partWritten`). */
export function blocksWritten(blocks: Node[], splits: boolean): string {
  partWriter ??= new Sparing(
    {
      ...serializer.nodes,
      horizontal_rule(state, node) {
        state.write('***');
        state.closeBlock(node);
      },
    },
    serializer.marks,
  );
  // Written close, as a part is written by hand and as a design library offers one (`### One` and its words on the next
  // line): a block that ends where its line does (a heading, a block of code, a rule) is followed on the next line, and
  // anything else after an empty one, which keeps two paragraphs, or a list and what follows it, apart.
  const writer = splits ? partWriter : serializer;
  return blocks
    .map((block, nth) => {
      const one = writer.serialize(schema.node('doc', null, [block]));
      if (nth === 0) return one;
      return (CLOSED_BY_LINE.has(blocks[nth - 1]!.type.name) ? '\n' : '\n\n') + one;
    })
    .join('');
}

/** The blocks whose last line ends them, so that the next may begin on the line after: nothing of it is read into them. */
const CLOSED_BY_LINE = new Set(['heading', 'code_block', 'horizontal_rule', 'layout_block']);

/** A document read from its Markdown. */
export const parsed = (markdown: string): Node => parser.parse(markdown) ?? schema.node('doc', null, [schema.node('paragraph')]);

/**
 * The document itself, as JSON, where `text`, what it is written as, is read back as another (card 1209); nothing where
 * it is read as it. Markdown cannot write every document the editor holds: lists one after another are written as lines
 * read as one list, an empty line inside an item or at the very end as nothing. Written with others, a page that went
 * from such a text held another document than the pages it wrote with, and each place one of them said (where a step
 * puts its words, where a cursor is) was another place in it: words typed at the start of an item went in at the end of
 * the one before. So the room is handed the document beside the text, and a page that joins goes from that (`baseOf`).
 */
export const heldApart = (doc: Node, text: string): Record<string, unknown> | null => (parsed(text).eq(doc) ? null : (doc.toJSON() as Record<string, unknown>));

/** The document a page written with others goes from: the one the room was handed (`heldApart`), where it is one this editor reads, else what `text` is read as. */
export function baseOf(text: string, doc?: unknown): Node {
  if (doc && typeof doc === 'object') {
    try {
      const node = schema.nodeFromJSON(doc);
      node.check();
      return node;
    } catch {
      // A document of a kind this editor does not have (written by another version of it): its text, as before.
    }
  }
  return parsed(text);
}

/** The blocks of a document but the empty lines at its very end, which keep nothing apart and are not kept. */
export function untrailed(blocks: readonly Node[]): Node[] {
  let end = blocks.length;
  while (end > 0 && blocks[end - 1]!.type === schema.nodes.paragraph && blocks[end - 1]!.content.size === 0) end--;
  return blocks.slice(0, end);
}

/** A document written as Markdown, ending with one line's end, as files here do. */
export const written = (doc: Node): string => {
  const blocks: Node[] = [];
  doc.forEach((block) => blocks.push(block));
  return `${serializer.serialize(doc.type.create(doc.attrs, untrailed(blocks)))}\n`;
};
