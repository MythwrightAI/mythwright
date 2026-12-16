// The block editor, fetched when a document is first opened for writing.
//
// A document is a Markdown file and stays one. This shows it as blocks:
// what is typed is turned into a heading, a list, a quote as it is typed
// (`# `, `- `, `> `), and `/` at the start of a line offers the blocks by
// name. What comes out when it is saved is Markdown again, written the way
// files here are written, so that an edit is a small change to the file.

import { baseKeymap, chainCommands, exitCode, setBlockType, toggleMark, wrapIn } from 'prosemirror-commands';
import { dropCursor } from 'prosemirror-dropcursor';
import { gapCursor } from 'prosemirror-gapcursor';
import { history, redo, undo } from 'prosemirror-history';
import { inputRules } from 'prosemirror-inputrules';
import { keymap } from 'prosemirror-keymap';
import type { Node as Doc } from 'prosemirror-model';
import { liftListItem, sinkListItem, wrapInList } from 'prosemirror-schema-list';
import { EditorState, Plugin, PluginKey, Selection, TextSelection } from 'prosemirror-state';
import type { Command, Transaction } from 'prosemirror-state';
import { Decoration, DecorationSet, EditorView } from 'prosemirror-view';
import { STARTERS } from '../boxes.ts';
import { DECIDE, STARTER as DECIDE_STARTER } from '../decide.ts';
// What the editor's drawings read a page with, fetched with it and handed to them from here (`writer.tsx`, card 1321).
export { drawnText, tabsDrawnText } from '../decideplaced.ts';
export { pageNotesOf, tableNotesSign } from './noted.ts';
export { tabMenusBy } from './tabsrow.ts';
import { STARTER as TABS_STARTER, TABS } from '../tabsblock.ts';
import { isBox, matching, offeredBlocks, splitHead } from './blocks.ts';
import type { Offered } from '../layoutoffered.ts';
import { pageLinks } from './linked.ts';
import { blocksRun } from './ran.ts';
import type { Running } from './ran.ts';
import { drawnAsRead } from './drawn.ts';
import { blocksById } from './blockmarked.ts';
import { laidBlockView, laidPartView } from './laidview.ts';
import { tabsFollowed } from './tabsview.ts';
import { tabsSplitting } from './tabsplit.ts';
import { placeAtCaret } from './atcaret.ts';
import { carriedOn, confirmed, confirmedDoc, cursors, live, received, restarted, sendable, showCursors, shownAt, theirs, unsentOf, versionOf } from './collab.ts';
import type { Cursor } from './collab.ts';
import type { Drawing } from './drawn.ts';
import { pagesAmong } from './livened.ts';
import { subPagesHeld } from './subpaged.ts';
import type { PagesIn } from './livened.ts';
import type { Linking } from './linked.ts';
import { baseOf, heldApart, parsed, schema } from './markdown.ts';
import { blockTextAt, keptDoc } from './kept.ts';
import { pressedStays } from './pressed.ts';
import { linksClicked } from './clicked.ts';
import { bookmarkFeeds } from './bookmarked.ts';
import { askAddress, asksAddresses, pasteAs } from './pasteas.ts';
import type { Asking as AskingFor } from './pasteas.ts';
import type { Kept } from './kept.ts';
import { footnoteRules, numbered, sourceCards } from './noted.ts';
import type { Block } from './blocks.ts';
import { blockHandle } from './handle.ts';
import { heldOver } from './heldover.ts';
import { keptPlace } from './placed.ts';
import type { Handing } from './handle.ts';
import { choosePicture, pictureView, picturesTaken } from './pictured.ts';
import type { Picturing } from './pictured.ts';
import { blocksOfDoc, commented, markComments, showOpen } from './selected.ts';
import { markVisuals, visualMarks } from './visualmarks.ts';
import type { VisualMark } from './visualmarks.ts';
import { actOn, chooseIn, formatBar } from './formatbar.ts';
import type { Act } from './barbuilt.ts';
import { found, rangeOf } from '../anchors.ts';
import type { Anchor } from '../anchors.ts';
import { backToText, blockRules, markRules } from './typing.ts';
import type { Commenting } from './selected.ts';
import type { OnWords } from '../anchored.ts';
import type { Tool } from '../format.ts';
import { commandOf } from './tooled.ts';
import { vimmed } from './vimmed.ts';
import { backToItem, itemView, splitItem, tickOr, todoList, todoRule } from './todo.ts';

const { nodes, marks } = schema;

const typed = inputRules({ rules: [todoRule, ...blockRules, ...markRules, ...footnoteRules] });

/** What choosing a block from the menu does to the line it was asked on. */
function turnInto(block: Block['id']): Command {
  switch (block) {
    case 'h1':
      return setBlockType(nodes.heading, { level: 1 });
    case 'h2':
      return setBlockType(nodes.heading, { level: 2 });
    case 'h3':
      return setBlockType(nodes.heading, { level: 3 });
    case 'bullets':
      return wrapInList(nodes.bullet_list, { tight: true });
    case 'numbers':
      return wrapInList(nodes.ordered_list, { tight: true });
    case 'todo':
      return todoList;
    case 'quote':
      return wrapIn(nodes.blockquote);
    case 'code':
      return setBlockType(nodes.code_block);
    case 'infobox':
    case 'series':
    case 'note':
      // A block of code in the box's language, with what it is to say begun, the cursor at its end.
      return (state, dispatch) => {
        const { $from } = state.selection;
        const starter = STARTERS[block];
        const tr = state.tr.replaceWith($from.before(), $from.after(), nodes.code_block.create({ params: block }, schema.text(starter)));
        dispatch?.(tr.setSelection(Selection.near(tr.doc.resolve($from.before() + 1 + starter.length))).scrollIntoView());
        return true;
      };
    case 'decide':
      // The question is the line above it: the block is put in after the line it was asked on, its choices chosen to be written over.
      return (state, dispatch) => {
        const { $from } = state.selection;
        const tr = state.tr.replaceWith($from.before(), $from.after(), nodes.code_block.create({ params: DECIDE }, schema.text(DECIDE_STARTER)));
        const start = $from.before() + 1;
        dispatch?.(tr.setSelection(TextSelection.create(tr.doc, start, start + DECIDE_STARTER.length)).scrollIntoView());
        return true;
      };
    case 'tabs':
      // Three tabs, Notes, News and Markets, the caret in the first to be written in (card 1486); renamed with Edit as text.
      // Where it cannot stand typed in place (in a part of a block), a block of code of them, drawn as its row once left.
      return (state, dispatch) => {
        const { $from } = state.selection;
        const made = parsed('```' + TABS + '\n' + TABS_STARTER + '\n```\n').firstChild;
        if ($from.depth === 1 && made?.type === nodes.layout_block) {
          const tr = state.tr.replaceWith($from.before(), $from.after(), made);
          dispatch?.(tr.setSelection(TextSelection.create(tr.doc, $from.before() + 3)).scrollIntoView());
          return true;
        }
        const tr = state.tr.replaceWith($from.before(), $from.after(), nodes.code_block.create({ params: TABS }, schema.text(TABS_STARTER)));
        const start = $from.before() + 1 + '## '.length;
        dispatch?.(tr.setSelection(TextSelection.create(tr.doc, start, start + 'Notes'.length)).scrollIntoView());
        return true;
      };
    case 'divider':
      return (state, dispatch) => {
        const { $from } = state.selection;
        const at = $from.before();
        dispatch?.(state.tr.replaceWith(at, $from.after(), [nodes.horizontal_rule.create(), nodes.paragraph.create()]));
        return true;
      };
    default:
      return setBlockType(nodes.paragraph);
  }
}

// ---- the `/` menu ------------------------------------------------------------------

interface Asking {
  /** Where the `/` is. */
  from: number;
  typed: string;
}

/** Whether the cursor is at the end of a line that is only `/` and a few letters. */
function asking(state: EditorState): Asking | null {
  const { $from, empty } = state.selection;
  if (!empty || $from.parent.type !== nodes.paragraph) return null;
  const before = $from.parent.textBetween(0, $from.parentOffset, undefined, '￼');
  const found = /^\/([a-z0-9 -]{0,20})$/i.exec(before);
  return found ? { from: $from.start(), typed: found[1] ?? '' } : null;
}

const menuKey = new PluginKey('blocks');

/** The `/` menu; it offers a picture or a page only where the document takes them (`picturing`), and an article's boxes only where it links to pages (`boxes`). */
function blockMenu(host: HTMLElement, picturing: Picturing | undefined, boxes: boolean, offered: () => readonly Offered[]): Plugin {
  const box = document.createElement('div');
  box.className = 'block-menu';
  box.hidden = true;
  host.append(box);
  let chosen = 0;
  let shown: Block[] = [];
  let putAway = -1;

  const pick = (view: EditorView, block: Block) => {
    const now = asking(view.state);
    if (!now) return;
    // The `/…` goes, and the line becomes what was asked for.
    view.dispatch(view.state.tr.delete(now.from, view.state.selection.from));
    if (block.id === 'picture') return picturing && choosePicture(view, picturing);
    if (block.id === 'bookmark') return askAddress(view);
    if (block.text !== undefined) {
      // What a design library offers is Markdown, put in as the blocks it reads as, where the line was, drawn as it is
      // read; the caret goes on in a line after it, so that writing goes on (Edit as text changes it).
      const { $from } = view.state.selection;
      const made = parsed(block.text).content.addToEnd(nodes.paragraph.create());
      const tr = view.state.tr.replaceWith($from.before(), $from.after(), made);
      view.dispatch(tr.setSelection(Selection.near(tr.doc.resolve($from.before() + made.size - 1))).scrollIntoView());
      view.focus();
      return;
    }
    turnInto(block.id)(view.state, view.dispatch);
    view.focus();
  };

  // The line chosen is one, whether the keys or the pointer chose it last (card 841), and always shown whole in the menu,
  // which scrolls only as far as that takes and never sideways.
  const mark = (reveal: boolean) => {
    [...box.children].forEach((item, index) => item.classList.toggle('chosen', index === chosen));
    const item = box.children[chosen] as HTMLElement | undefined;
    if (!reveal || !item) return;
    const inside = box.clientTop + parseFloat(getComputedStyle(box).paddingTop || '0');
    if (item.offsetTop - inside < box.scrollTop) box.scrollTop = item.offsetTop - inside;
    else if (item.offsetTop + item.offsetHeight + inside > box.scrollTop + box.clientHeight) box.scrollTop = item.offsetTop + item.offsetHeight + inside - box.clientHeight;
  };

  const draw = (view: EditorView) => {
    const now = asking(view.state);
    shown = now && now.from !== putAway ? matching(now.typed, boxes ? offeredBlocks(offered()) : []).filter((block) => (picturing || block.id !== 'picture') && (boxes || !isBox(block.id)) && (block.id !== 'bookmark' || asksAddresses(view))) : [];
    if (!now || now.from !== putAway) putAway = now ? putAway : -1;
    box.hidden = shown.length === 0;
    if (box.hidden) return;
    chosen = Math.min(chosen, shown.length - 1);
    box.replaceChildren(
      ...shown.map((block, index) => {
        const item = document.createElement('button');
        item.type = 'button';
        item.className = index === chosen ? 'chosen' : '';
        // The pointer chooses as it moves over a line, and not as the list scrolls under it.
        item.addEventListener('mousemove', () => {
          if (chosen === index) return;
          chosen = index;
          mark(false);
        });
        item.innerHTML = '<strong></strong><span></span>';
        item.firstElementChild!.textContent = block.label;
        item.lastElementChild!.textContent = block.hint;
        // Before the editor loses the cursor to the click.
        item.addEventListener('mousedown', (event) => {
          event.preventDefault();
          pick(view, block);
        });
        return item;
      }),
    );
    // Under the line where it fits, over it where it does not, never past the window's foot (card 1216).
    placeAtCaret(box, host, view.coordsAtPos(now!.from));
    mark(true);
  };

  return new Plugin({
    key: menuKey,
    view: (view) => {
      draw(view);
      return { update: draw, destroy: () => box.remove() };
    },
    props: {
      handleKeyDown(view, event) {
        if (shown.length === 0) return false;
        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
          chosen = (chosen + (event.key === 'ArrowDown' ? 1 : shown.length - 1)) % shown.length;
          mark(true);
          return true;
        }
        if (event.key === 'Home' || event.key === 'End') {
          chosen = event.key === 'Home' ? 0 : shown.length - 1;
          mark(true);
          return true;
        }
        if (event.key === 'Enter' || event.key === 'Tab') {
          pick(view, shown[chosen]!);
          return true;
        }
        if (event.key === 'Escape') {
          putAway = asking(view.state)?.from ?? -1;
          draw(view);
          return true;
        }
        return false;
      },
    },
  });
}

/** A mention's chip, as `draw` draws it, or its words as a link where nothing draws it. */
function mentionView(draw: ((host: HTMLElement, url: string, words: string) => () => void) | undefined) {
  return (node: Doc) => {
    const dom = document.createElement('a');
    const url = String(node.attrs.href);
    dom.className = 'link-mention';
    dom.href = url;
    dom.dataset.mention = url;
    dom.contentEditable = 'false';
    const gone = draw ? draw(dom, url, String(node.attrs.words)) : ((dom.textContent = String(node.attrs.words)), () => undefined);
    return { dom, ignoreMutation: () => true, destroy: gone };
  };
}

/** A hint on the empty line the cursor is on, so that the menu is found. */
const hint = new Plugin({
  props: {
    decorations(state) {
      const { $from, empty } = state.selection;
      const line = $from.parent;
      if (!empty || line.type !== nodes.paragraph || line.content.size > 0 || $from.depth !== 1) return null;
      const words = state.doc.childCount === 1 ? 'Write, or type / for a heading, a list, a quote' : 'Type / for blocks';
      return DecorationSet.create(state.doc, [
        Decoration.node($from.before(), $from.after(), { class: 'empty-line', 'data-hint': words }),
      ]);
    },
  },
});

export interface Writer {
  destroy(): void;
  focus(): void;
  /** Marks the words each of these comments is about, where they are found. */
  mark(comments: OnWords[]): void;
  /** Draws the mark of these comments as the one whose card is open. */
  opened(seqs: number[]): void;
  /** Draws a play mark beside the words each of these visuals is of, where they are found. */
  visuals(visuals: VisualMark[]): void;
  /** The words of its headings that a page reads as headings (levels 1 to 3), in the order they stand. */
  headings(): string[];
  /** Puts the cursor at the start of the section under the `nth` of those, with its heading at the top of what shows. */
  toSection(nth: number): void;
  /** Which of those the cursor is under: none (-1) before the first. */
  sectionOf(): number;
  /** Uses one of the composer's tools on what is chosen, as a box written as a document does (`tooled.ts`), and gives it the keyboard back. */
  use(tool: Tool): void;
  /** Chooses the words an anchor is about, where they are found, with the keyboard in the editor: whether they were. */
  choose(anchor: Anchor): boolean;
  /** Puts `markdown` in as blocks of their own after the block that holds the words of `anchor`, or else after the heading that says `heading`, or else at the end; written as typed, so that a page written with others sends it on. */
  putAfter(anchor: Anchor | null, heading: string, markdown: string): void;
  /** Does to the words chosen what the bar over them would (`formatbar.ts`). */
  act(act: Act): void;
  /** What it says now, as it is written back (`markdown.ts`). */
  written(): string;
  /** Where the browser's selection is in it, by its positions, where it is in it: what a press or a choice made in it came to. */
  chosenInPage(): { anchor: number; head: number } | null;
  /** Chooses from `anchor` to `head` (the cursor where they are the same), as near as the document has them, and takes the keyboard. */
  chooseAt(anchor: number, head: number): void;
  /** What `markdown` would say once read into it and written back: the same text in the editor's own way of writing it. */
  normal(markdown: string): string;
  /** Where it says what `markdown` says (steps taken from others came to it), it is written back as that text from now on: whether it does. */
  keepAs(markdown: string): boolean;
  /**
   * Shows `markdown` in place of what it says, changing only the blocks that differ, as one step that undoing does not
   * take back (it is what somebody else wrote, or what a save was put together as): the rest of the document, the
   * cursor and what is chosen stay where they were, and nothing is drawn anew but what changed. Written with others,
   * it is a change of this page's to send them (`mine`), or one they have already (the room's own text).
   */
  replace(markdown: string, mine?: boolean): void;
  /** Written with others (`live`): its own steps not yet taken by the room, at its version. */
  sendable(): { version: number; steps: unknown[] } | null;
  /** The first `taken` of them were taken. */
  confirm(taken: number): void;
  /** Steps of others the room took after its version: false where they do not go onto what it has. */
  receive(steps: unknown[]): boolean;
  /** Set to the room's text at `version` (the document it is, where the room was handed one: `baseOf`), with nothing unsent: joined afresh. */
  restart(markdown: string, version: number, doc?: unknown): void;
  /** The version of the room it is at. */
  version(): number;
  /** How many of its own steps are not yet taken. */
  unsent(): number;
  /** What it says at the version it has, as the room has it there (its own steps not yet taken undone), written back as it is saved; nothing where that cannot be worked out. */
  confirmedText(): string | null;
  /** The document at the version it has, as JSON, where what it is saved as (`confirmedText`) would be read as another: what the room hands a page that joins (`heldApart`, card 1209). */
  confirmedApart(): Record<string, unknown> | null;
  /** Carried on in a room joined afresh at `version` whose text is `markdown` (the document `doc`, where the room has one), made from what it said as it was saved. */
  carryOn(markdown: string, version: number, doc?: unknown): void;
  /** The version what it shows will be at once its own steps are taken: what places in it are said at. */
  shownAt(): number;
  /** Others' cursors and selections, drawn in their colours. */
  cursors(all: Cursor[]): void;
}

/** The headings a page reads as headings (`prose.ts` reads `#` to `###`), where each is in the document, in order. */
function headingsIn(doc: Doc): { pos: number; node: Doc }[] {
  const found: { pos: number; node: Doc }[] = [];
  doc.descendants((node, pos) => {
    if (node.type !== nodes.heading) return true;
    if ((node.attrs.level as number) <= 3) found.push({ pos, node });
    return false;
  });
  return found;
}

export function createWriter(options: {
  parent: HTMLElement;
  markdown: string;
  onChange: (markdown: string) => void;
  onSave: () => void;
  /** What the page does for the handle beside each block: its menu, and a comment. */
  handing: Handing;
  /** What the page does with comments on words chosen and on words marked. */
  commenting: Commenting;
  /** Where the document takes pictures: what they are attached to, and how. */
  picturing?: Picturing;
  /** Where the document links to other pages as `[[` is typed (a topic's): the page it is, which is not offered. */
  linking?: Linking;
  /** What its `/` menu offers beside every document's blocks, where it links pages: its project's design library's (`layoutoffered.ts`). */
  offered?: () => readonly Offered[];
  /** Where its links are written, and what draws a page among its words where a line is nothing but a link to one. */
  pages?: PagesIn;
  /** What draws a block the page read draws in place of its text (a table, a diagram, a box) so wherever the caret is not in it (`drawn.ts`). */
  drawing?: Drawing;
  /** Written with others, at this version of the room's document (`collab.ts`). */
  live?: number;
  /** Written with others, the document the room's text is, where it was handed one (`baseOf`): what it goes from. */
  liveDoc?: unknown;
  /** Where its blocks of code may be run: the page it is, and what draws each block's Run (`ran.ts`). */
  running?: Running;
  /** Shown and not written in: what it says cannot be changed here, and it takes no keyboard. */
  readOnly?: boolean;
  /** Where an address pasted on a line of its own is offered as a mention, a bookmark or an embed (card 1217): what asks the factory for its page. */
  asking?: AskingFor;
  /** What draws a mention of a page outside among the words (`views/mention.tsx`); what takes it away. */
  mentioning?: (host: HTMLElement, url: string, words: string) => () => void;
  /** Told where the cursor and the other end of the selection are as they move. */
  onSelect?: (anchor: number, head: number) => void;
}): Writer {
  const { head, body } = splitHead(options.markdown);
  // What it was given, kept so that what is written back is that text where nobody changed it, byte for byte, and only
  // the blocks somebody changed written again (`kept.ts`): made again whenever it is given a text whole.
  let keeping: Kept = keptDoc(body);
  const writtenNow = (): string => head + keeping.written(view.state.doc);
  // A typed block at the top of the document as the page's text says it now (Edit as text shows it so, `laidview.ts`).
  const laidWritten = (pos: number): string | null => {
    const $pos = view.state.doc.resolve(pos);
    return $pos.depth === 0 ? blockTextAt(keeping.written(view.state.doc), $pos.index(0)) : null;
  };
  const view = new EditorView(options.parent, {
    editable: () => !options.readOnly,
    state: EditorState.create({
      doc: options.live !== undefined ? baseOf(body, options.liveDoc) : parsed(body),
      plugins: [
        // First, so that Ctrl and / is its own and anything typed puts the handle away.
        blockHandle(options.parent, options.handing),
        // Given the keyboard, the reader's place on a long page is kept (`placed.ts`).
        keptPlace(),
        blockMenu(options.parent, options.picturing, Boolean(options.linking), () => options.offered?.() ?? []),
        // Before the keys of everything after it: the arrows, Enter and Escape are its own while it is open.
        ...(options.asking ? [pasteAs(options.parent, options.asking)] : []),
        ...(options.picturing ? [picturesTaken(options.picturing)] : []),
        ...(options.linking ? [pageLinks(options.parent, options.linking)] : []),
        // A link opens as it is clicked, with its site's icon before it; Ctrl or Cmd and a click never choose a block whole.
        linksClicked(options.linking?.page ?? null),
        ...(options.pages ? [pagesAmong(options.pages)] : []),
        ...(options.linking?.subPages ? [subPagesHeld(options.linking.subPages)] : []),
        ...(options.running ? [blocksRun(options.running)] : []),
        ...(options.live !== undefined ? [live(options.live), cursors()] : []),
        numbered,
        sourceCards,
        commented(options.parent, options.commenting),
        visualMarks(),
        formatBar(options.parent, options.commenting),
        // After the bar, so that Escape puts the bar away before it draws again a block being written.
        ...(options.drawing ? [drawnAsRead(options.drawing)] : []),
        ...(options.drawing ? [bookmarkFeeds()] : []),
        // Each layout block's id worn where its text is, and the one chosen marked (card 1221, `blockmarked.ts`).
        ...(options.drawing ? [blocksById(options.linking?.page ?? null)] : []),
        // Vim mode, where the person turned it on: its keys are heard before the editor's (`keyed.ts`).
        vimmed(),
        typed,
        // Where a press puts the cursor, before anything puts back what the editor had (`pressed.ts`).
        pressedStays(),
        keymap({
          'Mod-z': undo,
          'Shift-Mod-z': redo,
          'Mod-y': redo,
          'Mod-b': toggleMark(marks.strong),
          'Mod-i': toggleMark(marks.em),
          'Mod-e': toggleMark(marks.code),
          'Mod-u': toggleMark(marks.underline),
          'Shift-Mod-x': toggleMark(marks.strike),
          'Mod-s': () => {
            options.onSave();
            return true;
          },
          Enter: splitItem,
          // A thing to do ticked or not; anywhere else, out of a block of code as before.
          'Mod-Enter': tickOr(exitCode),
          Tab: sinkListItem(nodes.list_item),
          'Shift-Tab': liftListItem(nodes.list_item),
          'Shift-Enter': chainCommands(exitCode, (state, dispatch) => {
            dispatch?.(state.tr.replaceSelectionWith(nodes.hard_break.create()).scrollIntoView());
            return true;
          }),
          Backspace: chainCommands(backToItem, backToText),
        }),
        keymap(baseKeymap),
        history(),
        dropCursor(),
        gapCursor(),
        hint,
        // A `##` heading written in a tab is a tab of its own as the caret leaves it (card 1486).
        tabsSplitting(),
        tabsFollowed(),
      ],
    }),
    // A picture is drawn as the page draws it, and nothing at an address somewhere else is fetched.
    // An item of a list that is a thing to do is drawn with its box (`todo.ts`).
    // A mention of a page outside is a chip of its site and headline (card 1217), drawn by the page.
    // A section's, a column's and a card's words are typed in place, the block drawn as the page draws it (`laidview.ts`).
    nodeViews: { image: pictureView(options.picturing?.record ?? null, options.picturing?.files ?? null), list_item: itemView, link_mention: mentionView(options.mentioning), layout_block: (node, editor, getPos) => laidBlockView(node, editor, getPos, laidWritten, options.linking?.page ?? null), layout_part: laidPartView },
    // The cursor is kept clear of what stays in sight over the page as it scrolls (a page's top row, and its tools while it is written).
    scrollMargin: {
      get top() {
        return 5 + heldOver(options.parent);
      },
      bottom: 5,
      left: 5,
      right: 5,
    },
    dispatchTransaction(transaction: Transaction) {
      // What the room answers may come after the page that asked is gone (its tab closed or turned): a destroyed editor takes nothing.
      if (view.isDestroyed) return;
      view.updateState(view.state.apply(transaction));
      // Only a change to the document is a change to the file: opening one
      // and moving about in it must not rewrite it.
      if (transaction.docChanged) options.onChange(writtenNow());
      if (transaction.docChanged || transaction.selectionSet) options.onSelect?.(view.state.selection.anchor, view.state.selection.head);
    },
  });
  // A click in the margin round the document, or below its last line, is a
  // click to carry on writing at the end.
  const toEnd = (event: MouseEvent) => {
    if (event.target !== options.parent) return;
    event.preventDefault();
    view.dispatch(view.state.tr.setSelection(Selection.atEnd(view.state.doc)));
    view.focus();
  };
  options.parent.addEventListener('mousedown', toEnd);
  return {
    destroy: () => {
      options.parent.removeEventListener('mousedown', toEnd);
      view.destroy();
    },
    focus: () => view.focus(),
    mark: (comments) => markComments(view, comments),
    visuals: (visuals) => markVisuals(view, visuals),
    opened: (seqs) => showOpen(view, seqs),
    headings: () => headingsIn(view.state.doc).map(({ node }) => node.textContent.trim()),
    toSection: (nth) => {
      const heading = headingsIn(view.state.doc)[nth];
      if (!heading) return view.focus();
      const { doc } = view.state;
      const after = heading.pos + heading.node.nodeSize;
      // Where the section says something before its next heading, at the start of what it says; else at the end of its heading.
      const next = doc.resolve(after).nodeAfter;
      const inside = next && next.type !== nodes.heading ? Selection.findFrom(doc.resolve(after), 1, true) : null;
      const cursor = inside ?? TextSelection.create(doc, after - 1);
      view.dispatch(view.state.tr.setSelection(cursor));
      view.focus();
      (view.nodeDOM(heading.pos) as HTMLElement | null)?.scrollIntoView({ block: 'start' });
    },
    sectionOf: () => {
      const at = view.state.selection.from;
      return headingsIn(view.state.doc).filter((heading) => heading.pos < at).length - 1;
    },
    use: (tool) => {
      commandOf(tool)?.(view.state, view.dispatch);
      view.focus();
    },
    choose: (anchor) => {
      const blocks = blocksOfDoc(view.state.doc);
      const at = found(anchor, blocks);
      if (!at) return false;
      const { from, to } = rangeOf(at, blocks);
      chooseIn(view, from, to);
      return true;
    },
    putAfter: (anchor, heading, markdown) => {
      const { doc } = view.state;
      const blocks = blocksOfDoc(doc);
      const at = anchor ? found(anchor, blocks) : null;
      let place = doc.content.size;
      const inside = at ? blocks[at.block]!.at[at.from] : undefined;
      if (inside !== undefined) place = doc.resolve(inside).after(1);
      else if (heading.trim()) {
        doc.forEach((node, offset) => {
          if (place === doc.content.size && node.type.name === 'heading' && node.textContent.trim() === heading.trim()) place = offset + node.nodeSize;
        });
      }
      view.dispatch(view.state.tr.insert(place, parsed(markdown).content).scrollIntoView());
    },
    act: (act) => actOn(view, act),
    written: writtenNow,
    keepAs: (markdown) => {
      const text = keptDoc(splitHead(markdown).body);
      if (!text.doc.eq(view.state.doc)) return false;
      keeping = text;
      return true;
    },
    chosenInPage: () => {
      const chosen = document.getSelection();
      if (!chosen || !chosen.anchorNode || !chosen.focusNode || !view.dom.contains(chosen.anchorNode) || !view.dom.contains(chosen.focusNode)) return null;
      try {
        return { anchor: view.posAtDOM(chosen.anchorNode, chosen.anchorOffset), head: view.posAtDOM(chosen.focusNode, chosen.focusOffset) };
      } catch {
        return null;
      }
    },
    chooseAt: (anchor, head) => {
      const { doc } = view.state;
      const within = (at: number) => Math.max(0, Math.min(at, doc.content.size));
      const chosen = TextSelection.between(doc.resolve(within(anchor)), doc.resolve(within(head)));
      view.dispatch(view.state.tr.setSelection(chosen));
      view.focus();
    },
    normal: (markdown) => {
      const split = splitHead(markdown);
      const text = keptDoc(split.body);
      return split.head + text.written(text.doc);
    },
    replace: (markdown, mine = false) => {
      const next = parsed(splitHead(markdown).body);
      // What it is written back as is that text from now on, whatever of it changes here.
      keeping = keptDoc(splitHead(markdown).body);
      const { doc } = view.state;
      const start = doc.content.findDiffStart(next.content);
      if (start === null) return;
      let { a: endA, b: endB } = doc.content.findDiffEnd(next.content)!;
      // Where the two ends cross (a run repeated), the shorter side is taken past the start.
      const overlap = start - Math.min(endA, endB);
      if (overlap > 0) {
        endA += overlap;
        endB += overlap;
      }
      const tr = view.state.tr.replace(start, endA, next.slice(start, endB)).setMeta('addToHistory', false);
      view.dispatch(mine ? tr : theirs(tr));
    },
    sendable: () => sendable(view.state),
    confirm: (taken) => view.dispatch(confirmed(view.state, taken)),
    receive: (steps) => {
      // Steps that do not go onto the document it has (it went another way than the room): the page joins afresh.
      try {
        view.dispatch(received(view.state, schema, steps));
        return true;
      } catch {
        return false;
      }
    },
    restart: (markdown, version, roomDoc) => {
      const next = baseOf(splitHead(markdown).body, roomDoc);
      keeping = keptDoc(splitHead(markdown).body);
      // Only what differs is replaced, so that the cursor stays where it was in what did not change.
      const { doc } = view.state;
      const tr = view.state.tr;
      const start = doc.content.findDiffStart(next.content);
      if (start !== null) {
        let { a: endA, b: endB } = doc.content.findDiffEnd(next.content)!;
        const overlap = start - Math.min(endA, endB);
        if (overlap > 0) {
          endA += overlap;
          endB += overlap;
        }
        tr.replace(start, endA, next.slice(start, endB));
      }
      view.dispatch(restarted(tr, version));
    },
    version: () => versionOf(view.state),
    shownAt: () => shownAt(view.state),
    unsent: () => unsentOf(view.state),
    confirmedText: () => {
      const doc = confirmedDoc(view.state);
      return doc ? head + keeping.written(doc) : null;
    },
    confirmedApart: () => {
      const doc = confirmedDoc(view.state);
      return doc ? heldApart(doc, keeping.written(doc)) : null;
    },
    carryOn: (markdown, version, roomDoc) => {
      keeping = keptDoc(splitHead(markdown).body);
      view.dispatch(carriedOn(view.state, baseOf(splitHead(markdown).body, roomDoc), version));
    },
    cursors: (all) => view.dispatch(showCursors(view.state, all)),
  };
}
