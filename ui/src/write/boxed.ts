// A box of a form written in as a document is (a card's details, a long
// field of a row), fetched with the editor the first time one is drawn.
//
// What is typed is shown as what it means as it is typed, as in a
// document's editor (`# ` a heading, `- ` a list, `**…**` bold), and the
// composer's tools and keys work on it (`tooled.ts`). What the box holds
// is Markdown, written back keeping every block nobody changed as it was
// written (`kept.ts`). It is one input of a form among others: Tab goes on
// to the next, and a list is taken in and out with Ctrl and ] or [.

import { baseKeymap, chainCommands, exitCode, toggleMark } from 'prosemirror-commands';
import { dropCursor } from 'prosemirror-dropcursor';
import { gapCursor } from 'prosemirror-gapcursor';
import { history, redo, undo } from 'prosemirror-history';
import { InputRule, inputRules } from 'prosemirror-inputrules';
import { keymap } from 'prosemirror-keymap';
import { liftListItem, sinkListItem, splitListItem } from 'prosemirror-schema-list';
import { EditorState, Plugin, Selection, TextSelection } from 'prosemirror-state';
import type { Command, Transaction } from 'prosemirror-state';
import { EditorView } from 'prosemirror-view';
import { answers } from '../answering.ts';
import { toolFor } from '../format.ts';
import type { Tool } from '../format.ts';
import { drawnAsRead } from './drawn.ts';
import type { Drawing } from './drawn.ts';
import { kept } from './kept.ts';
import type { Kept } from './kept.ts';
import { schema } from './markdown.ts';
import { pictureView, picturesTaken } from './pictured.ts';
import type { Picturing } from './pictured.ts';
import { BOX_TOOLS, commandOf, linkAt, linkTo } from './tooled.ts';
import { backToText, blockRules, markRules } from './typing.ts';

const { nodes, marks } = schema;

/** `[words](where)` typed is a link on the words. */
const linkRule = new InputRule(/\[([^\]\n]+)\]\(([^)\s]+)\)$/, (state, match, start, end) =>
  state.tr.replaceWith(start, end, schema.text(match[1]!, [marks.link.create({ href: match[2], title: null })])).removeStoredMark(marks.link),
);

/** Shift and Enter ends the line and stays in the paragraph, as the end of a line in the text: out of a block of code, it leaves it. */
const lineEnd: Command = chainCommands(exitCode, (state, dispatch) => {
  dispatch?.(state.tr.insertText('\n').scrollIntoView());
  return true;
});

export interface Box {
  destroy(): void;
  focus(): void;
  /** Uses one of the composer's tools on what is chosen; a link is `link`. */
  use(tool: Tool): void;
  /** Where the link the selection is in leads, if it is in one. */
  linkAt(): string | null;
  /** Links what is chosen to `href`, or takes the link away where it is empty, and gives the box the keyboard back. */
  link(href: string): void;
  /** Shows `markdown`, given from elsewhere: what is written back keeps its blocks as they are in it. */
  replace(markdown: string): void;
  /** Whether it may be written in: not in a form closed to whoever reads it. */
  editable(may: boolean): void;
}

export function createBox(options: {
  parent: HTMLElement;
  markdown: string;
  /** What it is called, said by whatever reads the page aloud. */
  label: string;
  onChange: (markdown: string) => void;
  /** The link tool was asked for: the page asks where it leads, and says with `link`. */
  onLink: () => void;
  /** Where the box takes pictures and files pasted and dropped: what they are attached to, and how. */
  picturing?: Picturing;
  /** What of its blocks is drawn as the page read draws it while the caret is elsewhere (a block of code in the language `diff`, as a change). */
  drawing?: Drawing;
  editable: boolean;
}): Box {
  let keeping: Kept = kept(options.markdown);
  let may = options.editable;
  // The editor hears of a selection the browser made a moment after it is made: a key pressed straight after
  // choosing words with the keyboard (Shift and an arrow, then Ctrl and B) is used on what the browser shows chosen.
  const caughtUp = () => {
    const chosen = document.getSelection();
    if (!chosen?.anchorNode || !chosen.focusNode || !view.dom.contains(chosen.anchorNode) || !view.dom.contains(chosen.focusNode)) return;
    const anchor = view.posAtDOM(chosen.anchorNode, chosen.anchorOffset);
    const head = view.posAtDOM(chosen.focusNode, chosen.focusOffset);
    const { selection } = view.state;
    if (anchor === selection.anchor && head === selection.head) return;
    view.dispatch(view.state.tr.setSelection(TextSelection.between(view.state.doc.resolve(anchor), view.state.doc.resolve(head))));
  };
  const run = (command: Command) => {
    caughtUp();
    command(view.state, view.dispatch);
    view.focus();
  };
  // The composer's keys, ahead of anything else: each is the tool it is there.
  const tools = new Plugin({
    props: {
      handleKeyDown(_view, event) {
        const tool = toolFor(event);
        if (!tool) return false;
        if (tool === 'link') {
          caughtUp();
          options.onLink();
        }
        else if (BOX_TOOLS.includes(tool)) run(commandOf(tool)!);
        // Underline and strikethrough have no Markdown here: the browser is not to make its own.
        return true;
      },
    },
  });
  const plugins = [
    tools,
    ...(options.picturing ? [picturesTaken(options.picturing)] : []),
    ...(options.drawing ? [drawnAsRead(options.drawing)] : []),
    inputRules({ rules: [...blockRules, ...markRules, linkRule] }),
    keymap({
      'Mod-z': undo,
      'Shift-Mod-z': redo,
      'Mod-y': redo,
      'Mod-b': toggleMark(marks.strong),
      'Mod-i': toggleMark(marks.em),
      'Mod-e': toggleMark(marks.code),
      Enter: splitListItem(nodes.list_item),
      'Mod-]': sinkListItem(nodes.list_item),
      'Mod-[': liftListItem(nodes.list_item),
      'Shift-Enter': lineEnd,
      Backspace: backToText,
    }),
    keymap(baseKeymap),
    history(),
    dropCursor(),
    gapCursor(),
  ];
  const stateOf = (doc: typeof keeping.doc) => EditorState.create({ doc, plugins });
  const view: EditorView = new EditorView(options.parent, {
    state: stateOf(keeping.doc),
    editable: () => may,
    attributes: { role: 'textbox', 'aria-multiline': 'true', 'aria-label': options.label, class: 'write-box-text' },
    nodeViews: { image: pictureView(options.picturing?.record ?? null, options.picturing?.files ?? null) },
    dispatchTransaction(transaction: Transaction) {
      view.updateState(view.state.apply(transaction));
      // Only a change to what it says is a change: opening it and moving about in it rewrite nothing.
      if (transaction.docChanged) options.onChange(keeping.written(view.state.doc));
    },
  });
  const use = (tool: Tool) => {
    if (tool === 'link') return options.onLink();
    const command = commandOf(tool);
    if (command) run(command);
  };
  // What the formatting commands do to it, run from their keys or the palette (`answering.ts`): the tools it has.
  const unanswered = answers(view.dom, { tool: (tool) => (BOX_TOOLS.includes(tool) ? (use(tool), true) : false), focus: () => view.focus() });
  return {
    destroy: () => {
      unanswered();
      view.destroy();
    },
    focus: () => view.focus(),
    use,
    linkAt: () => linkAt(view.state)?.href ?? null,
    link: (href) => run(linkTo(href)),
    replace: (markdown) => {
      keeping = kept(markdown);
      const had = view.hasFocus();
      view.updateState(stateOf(keeping.doc));
      if (had) view.dispatch(view.state.tr.setSelection(Selection.atEnd(view.state.doc)));
    },
    editable: (now) => {
      if (now === may) return;
      may = now;
      view.setProps({});
    },
  };
}
