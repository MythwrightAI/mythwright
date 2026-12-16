// The handle beside a block: pointed at (or with the
// cursor in it, where nothing points), a block of the document has a `+`
// and a grip in the margin to its left. The `+` adds an empty block under
// it with the `/` menu open there; the grip carried moves the block, and
// pressed opens a menu of what can be done to it. Ctrl and / opens the same
// menu for the block the cursor is in.
//
// The handle and the line that says where a carried block lands lie over
// the page in the editor's own scrolling box and are no part of the
// document, so nothing of the text moves as they come and go; they are
// there, and only hidden, before anything is pressed. Whatever is done is
// a change of the document like any typed one, saved as any is. What is
// decided (which block, where it lands, what it becomes, which lines the
// menu has) is `handled.ts`, a function with its cases.
//
// A block of a section's, a column's or a card's words has a handle of its
// own, beside itself, and is carried into and out of sections and columns,
// or stepped there by Move up and Move down (card 1221): where it may go is
// `laidmoves.ts`. A block is known by where it begins, not by its place
// among the page's blocks, since it may be inside one.

import { schema } from './markdown.ts';
import { Fragment } from 'prosemirror-model';
import type { Node } from 'prosemirror-model';
import { Plugin, PluginKey, Selection, TextSelection } from 'prosemirror-state';
import type { Transaction } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';
import type { EditorView } from 'prosemirror-view';
import { blockAt, commentOn, kindOf, landing, lineAt, linesOf, turning } from './handled.ts';
import { fits, gapsOf, movableAt, moveTo, movesOf, stepped } from './laidmoves.ts';
import type { Gap } from './laidmoves.ts';
import { asksAddresses, linkOf, turnLink } from './pasteas.ts';
import { drawnTextAt } from './drawn.ts';
import { laidText } from './laidview.ts';
import type { Kind, Line, Span } from './handled.ts';

const { nodes } = schema;

/** What the page round the editor does for the handle: draws its menu, and adds a comment where the document takes them. */
export interface Handing {
  /** Opens the menu under the grip; `chose` is told which line was pressed. */
  menu(grip: HTMLElement, lines: Line[], chose: (line: Line) => void): void;
  /** Whether the menu the grip opened is still open. */
  open(grip: HTMLElement): boolean;
  /** Puts that menu away: the grip pressed again does. */
  close(): void;
  /** Begins a comment on the document, saying which block it is about. Where there is none, the document takes no comments. */
  comment?: (begun: (draft: string) => string) => void;
  /** What a heading's or a diagram's menu does with visuals, where the page asks agents for them: whether one is known for that part, showing it, and asking for a simulation of it. */
  visual?: {
    knows(part: Part): boolean;
    see(part: Part): void;
    simulate(part: Part): void;
  };
}

/** A part of a document a visual may be of: the heading of its section, and its words (the section under a heading, or a diagram's text). */
export interface Part {
  heading: string;
  passage: string;
}

/** The part the block at `index` stands for: under a heading, its section to the next heading as great; a diagram, its text, under the heading before it. */
export function partOf(doc: Node, index: number): Part {
  const node = doc.child(index);
  if (node.type.name === 'heading') {
    const level = Number(node.attrs.level);
    const words: string[] = [];
    for (let at = index + 1; at < doc.childCount; at++) {
      const next = doc.child(at);
      if (next.type.name === 'heading' && Number(next.attrs.level) <= level) break;
      words.push(next.textContent);
    }
    return { heading: node.textContent, passage: words.filter(Boolean).join('\n\n') };
  }
  let heading = '';
  for (let at = index - 1; at >= 0 && !heading; at--) if (doc.child(at).type.name === 'heading') heading = doc.child(at).textContent;
  return { heading, passage: node.textContent };
}

const carriedKey = new PluginKey<number | null>('carried');

/** The lines a block holds, in order: each paragraph, heading, item and line of code, with what is marked in it. */
function linesIn(node: Node): Fragment[] {
  const code = (one: Node) => one.textContent.split('\n').map((text) => (text ? Fragment.from(schema.text(text)) : Fragment.empty));
  // A table kept as its text is held as lines, as code is.
  if (node.type.spec.code) return code(node);
  if (node.isTextblock) return [node.content];
  const lines: Fragment[] = [];
  node.descendants((child) => {
    if (child.type.spec.code) lines.push(...code(child));
    else if (child.isTextblock) lines.push(child.content);
    else return true;
    return false;
  });
  return lines;
}

/** The blocks that what a block held is turned into. */
function built(to: Kind, lines: Fragment[]): Node[] {
  const plain = (line: Fragment) => line.textBetween(0, line.size, '\n', '\n');
  const para = (line: Fragment) => nodes.paragraph.create(null, line);
  return turning(to, lines.length).map(({ kind, lines: held }) => {
    const mine = held.map((at) => lines[at] ?? Fragment.empty);
    switch (kind) {
      case 'h1':
      case 'h2':
      case 'h3':
        return nodes.heading.create({ level: Number(kind.slice(1)) }, mine[0]);
      case 'bullets':
      case 'numbers':
      case 'todo':
        return (kind === 'numbers' ? nodes.ordered_list : nodes.bullet_list).create(
          { tight: true },
          mine.map((line) => nodes.list_item.create({ checked: kind === 'todo' ? false : null }, para(line))),
        );
      case 'quote':
        return nodes.blockquote.create(null, mine.map(para));
      case 'code': {
        const text = mine.map(plain).join('\n');
        return nodes.code_block.create(null, text ? schema.text(text) : null);
      }
      default:
        return para(mine[0] ?? Fragment.empty);
    }
  });
}

/** The cursor at the start of the block that begins at `pos` now. */
function near(tr: Transaction, pos: number): Transaction {
  return tr.setSelection(Selection.near(tr.doc.resolve(Math.min(pos + 1, tr.doc.content.size))));
}

/** A block taken from where it is and put at a place (`laidmoves.ts`: into a section or a column, or out of one), as one change. */
function move(view: EditorView, from: number, gap: Gap): void {
  view.dispatch(moveTo(view.state.tr, from, gap).scrollIntoView());
}

function turn(view: EditorView, begins: number, to: Kind): void {
  const node = view.state.doc.nodeAt(begins);
  if (!node) return;
  const lists = [nodes.bullet_list, nodes.ordered_list];
  // A list turned into the other kind of list keeps its items as they are, nested ones with them; turned into a to-do list
  // or out of one, its items are things to do or no longer.
  const listed = to === 'bullets' || to === 'numbers' || to === 'todo';
  const items: Node[] = [];
  node.forEach((item) => items.push(item.type === nodes.list_item ? item.type.create({ ...item.attrs, checked: to === 'todo' ? (item.attrs.checked ?? false) : null }, item.content) : item));
  const into =
    lists.includes(node.type) && listed
      ? [(to === 'numbers' ? nodes.ordered_list : nodes.bullet_list).create({ tight: node.attrs.tight ?? true }, items)]
      : built(to, linesIn(node));
  view.dispatch(near(view.state.tr.replaceWith(begins, begins + node.nodeSize, into), begins));
}

function duplicate(view: EditorView, begins: number): void {
  const node = view.state.doc.nodeAt(begins);
  if (!node) return;
  const ends = begins + node.nodeSize;
  view.dispatch(near(view.state.tr.insert(ends, node), ends).scrollIntoView());
}

function remove(view: EditorView, begins: number): void {
  const { doc } = view.state;
  const node = doc.nodeAt(begins);
  if (!node) return;
  const ends = begins + node.nodeSize;
  // A document, or a part of a section or of columns, is never nothing: its last block goes, and an empty line is left to write in.
  const alone = doc.resolve(begins).parent.childCount === 1;
  const tr = alone ? view.state.tr.replaceWith(begins, ends, nodes.paragraph.create()) : view.state.tr.delete(begins, ends);
  const $after = tr.doc.resolve(Math.min(begins, tr.doc.content.size));
  view.dispatch(near(tr, $after.nodeAfter ? begins : Math.max(0, begins - ($after.nodeBefore?.nodeSize ?? 0))));
}

/** A new empty line under the block, with the `/` menu open on it. */
function addUnder(view: EditorView, begins: number): void {
  const node = view.state.doc.nodeAt(begins);
  if (!node) return;
  const ends = begins + node.nodeSize;
  const tr = view.state.tr.insert(ends, nodes.paragraph.create(null, schema.text('/')));
  view.dispatch(tr.setSelection(TextSelection.create(tr.doc, ends + 2)).scrollIntoView());
  view.focus();
}

/** Whether the keys pressed are the ones that open a block's menu. */
const opensMenu = (event: KeyboardEvent) => event.key === '/' && (event.ctrlKey || event.metaKey) && !event.shiftKey && !event.altKey;

/** How far left of a part of a section or of columns its blocks' grip reaches: a part takes the pointer there too, on its way to the grip. */
const REACH = 28;

export function blockHandle(host: HTMLElement, handing: Handing): Plugin {
  const box = document.createElement('div');
  box.className = 'block-handle';
  box.dataset.shown = 'false';
  const add = document.createElement('button');
  add.type = 'button';
  add.className = 'block-add';
  add.setAttribute('aria-label', 'Add a block below');
  add.title = 'Add a block below';
  add.textContent = '+';
  const grip = document.createElement('button');
  grip.type = 'button';
  grip.className = 'block-grip';
  grip.setAttribute('aria-label', 'Drag to move, or open the menu');
  grip.setAttribute('aria-haspopup', 'menu');
  grip.title = 'Drag to move · Click to open the menu';
  grip.innerHTML = '<svg viewBox="0 0 10 16" aria-hidden="true"><circle cx="2.5" cy="3" r="1.3"/><circle cx="7.5" cy="3" r="1.3"/><circle cx="2.5" cy="8" r="1.3"/><circle cx="7.5" cy="8" r="1.3"/><circle cx="2.5" cy="13" r="1.3"/><circle cx="7.5" cy="13" r="1.3"/></svg>';
  box.append(add, grip);
  const drop = document.createElement('div');
  drop.className = 'block-drop';
  drop.hidden = true;
  // The section or column a carried block would be let go into, outlined while it would.
  const into = document.createElement('div');
  into.className = 'block-drop-into';
  into.hidden = true;
  host.append(box, drop, into);
  // Where nothing points (a finger), the handle is of the block the cursor is in.
  const touched = window.matchMedia('(hover: none)');

  let view: EditorView | null = null;
  /** The block the handle is beside, by where it begins, or none. */
  let shown: number | null = null;
  let pointerY: number | null = null;
  let pointerX: number | null = null;
  let frame = 0;
  /** A carry under way: the block (where it begins), where the pointer began, and where it would land. */
  let carry: { from: number; x: number; y: number; going: boolean; gap: Gap | null } | null = null;
  /** The click that ends a carry opens nothing (and the next press of the grip forgets it, should no click have come). */
  let carried = false;

  const rectOf = (pos: number): DOMRect | null => {
    const dom = view?.nodeDOM(pos);
    return dom instanceof HTMLElement ? dom.getBoundingClientRect() : null;
  };
  /** The blocks the page holds (`holder` nothing) or a part holds, each where it begins and what it is. */
  const blocksOf = (holder: number | null): { pos: number; node: Node }[] => {
    if (!view) return [];
    const doc = view.state.doc;
    const of = holder === null ? doc : doc.nodeAt(holder);
    const inside = holder === null ? 0 : holder + 1;
    const found: { pos: number; node: Node }[] = [];
    of?.forEach((node, offset) => found.push({ pos: inside + offset, node }));
    return found;
  };
  const spansOf = (blocks: { pos: number }[]): Span[] =>
    blocks.map((one) => {
      const rect = rectOf(one.pos);
      return { top: rect?.top ?? 0, bottom: rect?.bottom ?? 0 };
    });
  /** The part of the layout block at `pos` that a point is in (or just left of, on its way to its blocks' grip); nothing for none. */
  const partAt = (pos: number, node: Node, x: number, y: number): number | null => {
    let best: number | null = null;
    node.forEach((_part, offset) => {
      const part = pos + 1 + offset;
      const rect = rectOf(part);
      if (!rect || y < rect.top || y > rect.bottom) return;
      if (x >= rect.left && x <= rect.right) best = part;
      else if (best === null && x >= rect.left - REACH && x < rect.left) best = part;
    });
    return best;
  };
  /** The innermost block a point is at: one of the page's, or one of a section's or a column's where the point is in it. */
  const pointed = (x: number, y: number, skip: number | null = null): number | null => {
    if (!view) return null;
    let holder: number | null = null;
    let chosen: number | null = null;
    // In the margin left of the page's words a block of the page is pointed at, unless the pointer is on its way from a
    // block of a section or a column to that block's grip.
    const margin = x < view.dom.getBoundingClientRect().left;
    if (margin && shown !== null && view.state.doc.resolve(shown).depth > 0) {
      const rect = rectOf(shown);
      if (rect && y >= rect.top - 4 && y <= rect.bottom + 4 && x >= box.getBoundingClientRect().left - 2) return shown;
    }
    for (;;) {
      const blocks = blocksOf(holder);
      const index = blockAt(spansOf(blocks), y);
      if (index === null) return chosen;
      const one = blocks[index]!;
      chosen = one.pos;
      if (margin || one.node.type !== nodes.layout_block || one.pos === skip) return chosen;
      const part = partAt(one.pos, one.node, x, y);
      if (part === null) return chosen;
      holder = part;
    }
  };

  /** Where the padding box of the editor's scrolling box begins, which is what what lies in it is placed from. */
  const origin = () => {
    box.style.left = '0px';
    box.style.top = '0px';
    const rect = box.getBoundingClientRect();
    return { left: rect.left, top: rect.top };
  };

  const hide = () => {
    if (shown === null && box.dataset.shown === 'false') return;
    shown = null;
    box.dataset.shown = 'false';
  };

  /** The middle of a block's first line, down the page. */
  const firstLine = (begins: number): number => {
    const v = view!;
    const node = v.state.doc.nodeAt(begins)!;
    // A tabs block is beside its row of tabs: its first words may be a tab's that is not shown.
    const row = (v.nodeDOM(begins) as HTMLElement | null)?.querySelector?.(':scope > .writer-tabs-block > .tabs-top')?.getBoundingClientRect();
    if (row) return (row.top + row.bottom) / 2;
    let inside: number | null = node.isTextblock ? begins + 1 : null;
    if (inside === null)
      node.descendants((child, offset) => {
        if (inside !== null) return false;
        if (child.isTextblock) inside = begins + 1 + offset + 1;
        return inside === null;
      });
    if (inside !== null) {
      const line = v.coordsAtPos(inside);
      return (line.top + line.bottom) / 2;
    }
    const rect = (v.nodeDOM(begins) as HTMLElement).getBoundingClientRect();
    return (rect.top + rect.bottom) / 2;
  };

  /** Whether `pos` is where a block that may be moved begins: one of the page's, or a part's. */
  const isBlock = (pos: number | null): pos is number => {
    if (!view || pos === null || pos < 0 || pos >= view.state.doc.content.size) return false;
    const $pos = view.state.doc.resolve(pos);
    return $pos.nodeAfter !== null && ($pos.depth === 0 || $pos.parent.type === nodes.layout_part);
  };

  /**
   * Where the margin the handle may stand in begins: the editor's own padding where it scrolls by itself (a document),
   * else what holds it and scrolls (a page's view, where the editor is in the flow of the page and has no padding).
   */
  const marginLeft = (from: { left: number }): number => {
    if (getComputedStyle(host).overflowX !== 'visible') return from.left;
    for (let up = host.parentElement; up; up = up.parentElement) if (getComputedStyle(up).overflowX !== 'visible') return Math.min(from.left, up.getBoundingClientRect().left + up.clientLeft);
    return from.left;
  };

  const show = (begins: number | null) => {
    // Nothing is moved or turned in what cannot be written.
    if (!view || !view.editable || !isBlock(begins)) return hide();
    shown = begins;
    const from = origin();
    const limit = marginLeft(from);
    // A block of the page has its handle in the margin left of the words; a block of a section or a column, left of itself.
    const inner = view.state.doc.resolve(begins).depth > 0;
    const column = inner ? (rectOf(begins)?.left ?? view.dom.getBoundingClientRect().left) : view.dom.getBoundingClientRect().left;
    // Both where there is room in the margin for both; the grip alone where there is room for that (and always beside a
    // block of a part, between the columns); else none, since nothing lies over the text.
    box.dataset.room = inner ? 'grip' : 'both';
    delete box.dataset.tight;
    let wide = box.offsetWidth;
    if (!inner && column - limit < wide + 4) {
      box.dataset.room = 'grip';
      wide = box.offsetWidth;
    }
    // The room between the grip and the words gives way before the grip does: in a margin with room for the grip and
    // not for both, the grip stands against the words, as it did before that room was made (`handle.css`).
    if (column - limit < wide + 1) {
      box.dataset.tight = 'true';
      wide = box.offsetWidth;
    }
    if (column - limit < wide + 1 && !(carry || handing.open(grip))) return hide();
    // Where the margin is outside the editor (a page's), the handle touches the words, so that the pointer going to it
    // never leaves the editor on the way.
    const gap = limit < from.left ? 0 : Math.max(1, Math.min(4, column - limit - wide));
    box.dataset.inner = inner ? 'true' : 'false';
    box.style.left = `${Math.max(limit - from.left, column - from.left - wide - gap)}px`;
    box.style.top = `${firstLine(begins) - from.top - box.offsetHeight / 2}px`;
    box.dataset.shown = 'true';
  };

  const follow = () => {
    frame = 0;
    if (carry || pointerY === null || pointerX === null || !view) return;
    show(pointed(pointerX, pointerY));
  };

  const onMove = (event: PointerEvent) => {
    if (event.pointerType === 'touch' || carry) return;
    // Over the handle itself it stays where it is, whatever room between two blocks the pointer crosses.
    if (box.contains(event.target as globalThis.Node)) return;
    pointerY = event.clientY;
    pointerX = event.clientX;
    if (!frame) frame = requestAnimationFrame(follow);
  };
  const onLeave = (event: PointerEvent) => {
    // A finger lifted leaves everything it was on: the handle is the cursor's there, and stays.
    if (event.pointerType === 'touch') return;
    pointerY = null;
    pointerX = null;
    if (carry || box.contains(document.activeElement) || handing.open(grip)) return;
    hide();
  };
  host.addEventListener('pointermove', onMove);
  host.addEventListener('pointerleave', onLeave);

  const chose = (begins: number) => (line: Line) => {
    const v = view;
    if (!v || !isBlock(begins)) return;
    if ('turn' in line) turn(v, begins, line.turn);
    else if ('link' in line) turnLink(v, begins, line.link);
    else if ('act' in line) {
      if (line.act === 'duplicate') duplicate(v, begins);
      else if (line.act === 'up' || line.act === 'down') {
        const gap = stepped(v.state.doc, begins, line.act === 'up' ? -1 : 1);
        if (gap) move(v, begins, gap);
        // The handle stays with the block where it went, for the next Move up or down.
        const now = movableAt(v.state.doc, v.state.selection.from);
        if (now !== null) show(now);
      } else if (line.act === 'delete') remove(v, begins);
      else if (line.act === 'text') {
        hide();
        return textOf(v, begins)?.();
      }
      else if (line.act === 'comment') {
        const words = v.state.doc.nodeAt(begins)?.textContent ?? '';
        hide();
        handing.comment?.((draft) => commentOn(words, draft));
        return;
      } else if (line.act === 'see' || line.act === 'simulate') {
        const part = partOf(v.state.doc, v.state.doc.resolve(begins).index(0));
        hide();
        if (line.act === 'see') handing.visual?.see(part);
        else handing.visual?.simulate(part);
        return;
      }
    }
    v.focus();
  };

  /** What shows the text of the block at `begins`, where it is drawn and not shown as it is written. */
  const textOf = (v: EditorView, begins: number) => laidText(v.nodeDOM(begins)) ?? drawnTextAt(v, begins);

  const openMenu = (begins: number | null) => {
    const v = view;
    if (!v || !isBlock(begins)) return;
    show(begins);
    const node = v.state.doc.nodeAt(begins)!;
    const top = v.state.doc.resolve(begins).depth === 0;
    // Visuals are of the page's own headings and diagrams, not of the words in a section or a column.
    const visual = top ? handing.visual : undefined;
    const visuals = visual ? { known: visual.knows(partOf(v.state.doc, v.state.doc.resolve(begins).index(0))) } : undefined;
    // A line that is only a link offers the other ways it is shown where the editor may ask for its page (card 1217).
    const link = asksAddresses(v) ? (linkOf(node)?.as ?? null) : null;
    const moves = movesOf(v.state.doc, begins);
    const lines = linesOf({ kind: kindOf({ type: node.type.name, level: node.attrs.level, todo: node.type === nodes.bullet_list && node.firstChild?.attrs.checked !== null }), at: 0, of: 1, ...moves, text: textOf(v, begins) !== null, comments: Boolean(handing.comment), visuals, link });
    handing.menu(grip, lines, chose(begins));
  };

  add.addEventListener('mousedown', (event) => event.preventDefault());
  add.addEventListener('click', () => {
    if (view && shown !== null) addUnder(view, shown);
  });

  const ending = () => {
    const was = carry;
    carry = null;
    drop.hidden = true;
    into.hidden = true;
    host.classList.remove('block-carrying');
    if (was?.going && view) view.dispatch(view.state.tr.setMeta(carriedKey, null));
    return was;
  };
  /**
   * Where the carried block would land with the pointer at (`x`, `y`): among the blocks of the innermost section or column
   * it is over (never the carried block itself, nor anything in it), else among the page's; and the line and box that say so.
   */
  const landingAt = (x: number, y: number): { gap: Gap; line: number; across: DOMRect; holder: DOMRect | null } | null => {
    if (!view || !carry) return null;
    let holder: number | null = null;
    for (;;) {
      const blocks = blocksOf(holder);
      const over = blocks.find((one) => {
        if (one.node.type !== nodes.layout_block || one.pos === carry!.from) return false;
        const rect = rectOf(one.pos);
        return rect !== null && y >= rect.top && y <= rect.bottom;
      });
      const part = over ? partAt(over.pos, over.node, x, y) : null;
      if (part === null) break;
      holder = part;
    }
    const blocks = blocksOf(holder);
    const spans = spansOf(blocks);
    const index = landing(spans, y);
    const gap = gapsOf(view.state.doc).find((one) => one.holder === holder && one.index === index);
    if (!gap) return null;
    const across = (holder === null ? null : rectOf(holder)) ?? view.dom.getBoundingClientRect();
    return { gap, line: lineAt(spans, index), across, holder: holder === null ? null : across };
  };
  grip.addEventListener('pointerdown', (event) => {
    carried = false;
    if (event.button !== 0 || shown === null) return;
    // No text is chosen by it, and the pointer stays the grip's until it is let go.
    event.preventDefault();
    grip.setPointerCapture(event.pointerId);
    carry = { from: shown, x: event.clientX, y: event.clientY, going: false, gap: null };
  });
  grip.addEventListener('pointermove', (event) => {
    if (!carry || !view) return;
    if (!carry.going) {
      if (Math.hypot(event.clientX - carry.x, event.clientY - carry.y) < 4) return;
      carry.going = true;
      host.classList.add('block-carrying');
      view.dispatch(view.state.tr.setMeta(carriedKey, carry.from));
    }
    // Near the top or the foot of what scrolls, it scrolls, so that a block can be carried further than the page shows.
    const within = host.getBoundingClientRect();
    if (event.clientY < within.top + 32) host.scrollTop -= 12;
    else if (event.clientY > within.bottom - 32) host.scrollTop += 12;
    const landed = landingAt(event.clientX, event.clientY);
    const from = origin();
    // Back where the block was, nothing would move, and no line says otherwise.
    carry.gap = landed && fits(view.state.doc, carry.from, landed.gap) ? landed.gap : null;
    drop.hidden = carry.gap === null;
    into.hidden = carry.gap === null || landed?.holder === null;
    if (landed) {
      drop.style.left = `${landed.across.left - from.left}px`;
      drop.style.width = `${landed.across.width}px`;
      drop.style.top = `${landed.line - from.top - 1}px`;
      if (landed.holder) {
        into.style.left = `${landed.holder.left - from.left}px`;
        into.style.top = `${landed.holder.top - from.top}px`;
        into.style.width = `${landed.holder.width}px`;
        into.style.height = `${landed.holder.height}px`;
      }
    }
    show(carry.from);
  });
  grip.addEventListener('pointerup', () => {
    const was = ending();
    if (!was?.going || !view) return;
    carried = true;
    if (was.gap && isBlock(was.from)) {
      move(view, was.from, was.gap);
      show(movableAt(view.state.doc, view.state.selection.from));
    } else show(was.from);
  });
  grip.addEventListener('pointercancel', () => {
    ending();
  });
  grip.addEventListener('click', () => {
    if (carried) {
      carried = false;
      return;
    }
    if (handing.open(grip)) handing.close();
    else if (shown !== null) openMenu(shown);
  });
  grip.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape' || !view) return;
    event.preventDefault();
    view.focus();
  });
  const onEscape = (event: KeyboardEvent) => {
    if (event.key !== 'Escape' || !carry) return;
    // Put back where it was; the press that is let go after this opens nothing either.
    event.stopPropagation();
    carried = carry.going;
    ending();
    show(shown);
  };
  window.addEventListener('keydown', onEscape, true);

  return new Plugin({
    key: carriedKey,
    state: {
      init: (): number | null => null,
      apply: (tr, value: number | null): number | null => {
        // The block the handle is beside, and the one carried, stay theirs as the document changes round them.
        if (tr.docChanged) {
          if (shown !== null) shown = tr.mapping.map(shown, 1);
          if (carry) carry.from = tr.mapping.map(carry.from, 1);
        }
        const said = tr.getMeta(carriedKey);
        if (said !== undefined) return said as number | null;
        return value === null || !tr.docChanged ? value : tr.mapping.map(value, 1);
      },
    },
    view: (editor) => {
      view = editor;
      return {
        update(editor, before) {
          view = editor;
          const finger = touched.matches && editor.hasFocus();
          if (finger && (!before.selection.eq(editor.state.selection) || !before.doc.eq(editor.state.doc))) return show(movableAt(editor.state.doc, editor.state.selection.from));
          if (shown !== null && !before.doc.eq(editor.state.doc)) show(isBlock(shown) ? shown : movableAt(editor.state.doc, Math.min(shown, editor.state.doc.content.size)));
        },
        destroy() {
          cancelAnimationFrame(frame);
          host.removeEventListener('pointermove', onMove);
          host.removeEventListener('pointerleave', onLeave);
          window.removeEventListener('keydown', onEscape, true);
          box.remove();
          drop.remove();
          into.remove();
        },
      };
    },
    props: {
      decorations(state) {
        const begins = carriedKey.getState(state);
        if (begins === null || begins === undefined) return null;
        const node = state.doc.nodeAt(begins);
        if (!node) return null;
        return DecorationSet.create(state.doc, [Decoration.node(begins, begins + node.nodeSize, { class: 'block-carried' })]);
      },
      handleKeyDown(editor, event) {
        if (opensMenu(event)) {
          openMenu(movableAt(editor.state.doc, editor.state.selection.from));
          return true;
        }
        // Writing puts the handle away until the pointer moves again; a finger's handle stays with the cursor.
        if (!touched.matches) hide();
        return false;
      },
    },
  });
}
