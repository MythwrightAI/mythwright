// A page's editor as Vim works on it (`vim.ts`'s `Buffer`), and the
// plugin that says so and draws Normal mode's cursor on the letter it is on.
//
// Each block of text is a line, a heading, a paragraph or an item of a
// list alike, and its letters are its columns: a picture or a break in it is
// one letter (`LEAF`), as it is one place in the document, so that a column
// is always the same number of places into its block. What Vim deletes,
// yanks and puts keeps its marks: a register holds the slice of the
// document beside its text, and putting it in a page puts the slice. Each
// change Vim begins is a step of its own for undoing (`closeHistory`), so
// `u` takes back `dw`, and a change with what was typed in it, as one.
// Visual mode's choice is the editor's selection, so whatever acts on words
// chosen (the bar over them, Bold, a comment) acts on it.

import { chainCommands, joinBackward, splitBlock } from 'prosemirror-commands';
import { closeHistory, redo, undo } from 'prosemirror-history';
import { Fragment, Slice } from 'prosemirror-model';
import type { Node as Doc } from 'prosemirror-model';
import { splitListItem } from 'prosemirror-schema-list';
import { Plugin, PluginKey, TextSelection } from 'prosemirror-state';
import type { Command, Transaction } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';
import type { EditorView } from 'prosemirror-view';
import { vimOn } from '../keymapkept.ts';
import type { Buffer, Clip, Mode } from '../vim.ts';
import { vimBox } from '../vimkeys.ts';
import { textOf } from '../vimtext.ts';
import type { Pos, Span } from '../vimtext.ts';
import { schema } from './markdown.ts';

/** What a letter that is not text (a picture, a break) is in a line. */
const LEAF = () => '￼';
const key = new PluginKey<Mode>('vim');

interface Line {
  pos: number;
  node: Doc;
}

/** Every block of text, in the order they stand. */
function linesOf(doc: Doc): Line[] {
  const found: Line[] = [];
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    found.push({ pos, node });
    return false;
  });
  return found;
}

/** Text as blocks: one line is words, more are paragraphs, open at both ends to join the block they are put in. */
function sliceOf(text: string): Slice {
  const lines = text.split('\n');
  const words = (line: string) => (line ? Fragment.from(schema.text(line)) : Fragment.empty);
  if (lines.length === 1) return new Slice(words(text), 0, 0);
  return new Slice(Fragment.from(lines.map((line) => schema.nodes.paragraph.create(null, words(line)))), 1, 1);
}

const enter: Command = chainCommands(splitListItem(schema.nodes.list_item), splitBlock);

class PageBuffer implements Buffer {
  readonly blocks = true;
  private view: EditorView;

  constructor(view: EditorView) {
    this.view = view;
  }

  private send(tr: Transaction): void {
    this.view.dispatch(tr.scrollIntoView());
  }

  private run(command: Command): void {
    command(this.view.state, (tr) => this.send(tr));
  }

  private all(): Line[] {
    return linesOf(this.view.state.doc);
  }

  lines(): string[] {
    return this.all().map(({ node }) => node.textBetween(0, node.content.size, undefined, LEAF));
  }

  /** A position as a place in the document. */
  private at(where: Pos, lines = this.all()): number {
    const line = lines[Math.max(0, Math.min(where.line, lines.length - 1))];
    if (!line) return 0;
    return line.pos + 1 + Math.max(0, Math.min(where.col, line.node.content.size));
  }

  /** A place in the document as a position: in the block it is in, or the nearest. */
  private posOf(place: number, lines = this.all()): Pos {
    let nearest = 0;
    for (const [n, line] of lines.entries()) {
      const start = line.pos + 1;
      if (place >= start && place <= start + line.node.content.size) return { line: n, col: place - start };
      if (line.pos < place) nearest = n;
    }
    const line = lines[nearest];
    return { line: nearest, col: line && place > line.pos ? line.node.content.size : 0 };
  }

  cursor(): Pos {
    return this.posOf(this.view.state.selection.head);
  }

  chosen(): { from: Pos; to: Pos } | null {
    const { selection } = this.view.state;
    if (selection.empty) return null;
    const lines = this.all();
    return { from: this.posOf(selection.from, lines), to: this.posOf(selection.to, lines) };
  }

  place(where: Pos): void {
    const { doc } = this.view.state;
    this.send(this.view.state.tr.setSelection(TextSelection.create(doc, this.at(where))));
  }

  choose(anchor: Pos, head: Pos): void {
    const lines = this.all();
    this.send(this.view.state.tr.setSelection(TextSelection.create(this.view.state.doc, this.at(anchor, lines), this.at(head, lines))));
  }

  copy(span: Span): Clip {
    const lines = this.all();
    const text = textOf(this.lines(), span);
    if (span.linewise) return { text, linewise: true, rich: Fragment.from(lines.slice(span.from.line, span.to.line + 1).map((line) => line.node)) };
    return { text, linewise: false, rich: this.view.state.doc.slice(this.at(span.from, lines), this.at(span.to, lines)) };
  }

  remove(span: Span): void {
    const lines = this.all();
    const { tr, doc } = this.view.state;
    if (!span.linewise) return this.send(tr.delete(this.at(span.from, lines), this.at(span.to, lines)));
    const first = lines[span.from.line]!;
    const last = lines[span.to.line]!;
    // Every block gone: what is left is one empty paragraph to write in.
    if (span.from.line === 0 && span.to.line === lines.length - 1) return this.send(tr.replaceWith(0, doc.content.size, schema.nodes.paragraph.create()));
    this.send(tr.deleteRange(first.pos, last.pos + last.node.nodeSize));
  }

  putText(clip: Clip, where: Pos): { from: Pos; to: Pos } {
    const place = this.at(where);
    const slice = clip.rich instanceof Slice ? clip.rich : sliceOf(clip.text);
    const tr = this.view.state.tr.replace(place, place, slice);
    const end = tr.mapping.map(place, 1);
    const start = tr.mapping.map(place, -1);
    this.send(tr);
    return { from: this.posOf(start), to: this.posOf(end) };
  }

  putLines(clip: Clip, line: number, below: boolean): number {
    const lines = this.all();
    const at = lines[Math.max(0, Math.min(line, lines.length - 1))]!;
    const where = below ? at.pos + at.node.nodeSize : at.pos;
    const blocks = clip.rich instanceof Fragment ? clip.rich : Fragment.from(clip.text.split('\n').map((one) => schema.nodes.paragraph.create(null, one ? schema.text(one) : null)));
    this.send(this.view.state.tr.insert(where, blocks));
    return below ? line + 1 : line;
  }

  type(typed: string): void {
    for (const part of typed.split(/([\n\b])/)) {
      if (part === '\n') this.run(enter);
      else if (part === '\b') {
        const { $from, empty } = this.view.state.selection;
        if (empty && $from.parentOffset > 0) this.send(this.view.state.tr.delete($from.pos - 1, $from.pos));
        else this.run(joinBackward);
      } else if (part) this.send(this.view.state.tr.insertText(part));
    }
  }

  openLine(line: number, below: boolean): Pos {
    const lines = this.lines();
    this.place({ line, col: below ? lines[line]!.length : 0 });
    this.run(enter);
    if (below) return this.cursor();
    // Split at its start, the line is the one after the empty one made before it.
    const empty = { line, col: 0 };
    this.place(empty);
    return empty;
  }

  begin(): void {
    // Whatever is written next, by Vim or typed in Insert mode, is a step of its own for undoing.
    this.view.dispatch(closeHistory(this.view.state.tr));
  }

  undo(): void {
    undo(this.view.state, (tr) => this.view.dispatch(tr));
  }

  redo(): void {
    redo(this.view.state, (tr) => this.view.dispatch(tr));
  }

  half(): number {
    // Blocks are lines of every height: half a screen is as many as lie between the cursor and half a window below it.
    const { head } = this.view.state.selection;
    try {
      const from = this.view.coordsAtPos(head);
      const below = this.view.posAtCoords({ left: from.left, top: Math.min(window.innerHeight - 1, from.top + window.innerHeight / 2) });
      const lines = this.all();
      return Math.max(1, (below ? this.posOf(below.pos, lines).line : lines.length - 1) - this.posOf(head, lines).line);
    } catch {
      return 5;
    }
  }

  shown(mode: Mode): void {
    if (key.getState(this.view.state) === mode && this.view.dom.getAttribute('data-vim') === (vimOn.peek() ? mode : null)) return;
    this.view.dispatch(this.view.state.tr.setMeta(key, mode));
  }
}

/** Vim mode in a page's editor: its buffer, said to `vimkeys.ts`, and Normal mode's cursor drawn on its letter. */
export function vimmed(): Plugin {
  return new Plugin<Mode>({
    key,
    state: {
      init: () => 'normal',
      apply: (tr, mode) => (tr.getMeta(key) as Mode | undefined) ?? mode,
    },
    view: (view) => ({ destroy: vimBox(view.dom, new PageBuffer(view)) }),
    props: {
      attributes: (state): Record<string, string> => (vimOn.peek() ? { 'data-vim': key.getState(state) ?? 'normal' } : {}),
      decorations(state) {
        const { selection } = state;
        if (!vimOn.peek() || key.getState(state) !== 'normal' || !selection.empty || !(selection instanceof TextSelection)) return null;
        const { $head } = selection;
        // On the letter after the caret, or where a line is empty or ends, a cursor of its own.
        const on = $head.parent.isTextblock && $head.parentOffset < $head.parent.content.size;
        const cursor = on
          ? Decoration.inline($head.pos, $head.pos + 1, { class: 'vim-cursor' })
          : Decoration.widget($head.pos, () => Object.assign(document.createElement('span'), { className: 'vim-cursor vim-cursor-end' }), { side: 1, key: 'vim-cursor' });
        return DecorationSet.create(state.doc, [cursor]);
      },
    },
  });
}
