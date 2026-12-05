// The bar over words chosen in the block editor (`barbuilt.ts` draws it):
// shown once a selection that holds words is made, the pointer let go, and
// the editor has the keyboard; following it; put away by Escape (which is
// then the bar's, and leaves nothing else), a press elsewhere, or nothing
// chosen. It shows what the words are (bold pressed where all of them are
// bold), never lies over them (over their first line, or under their last
// where there is no room over it), and stays inside the window.
//
// What each press does is `actOn`, which the page also asks for through the
// editor's handle (`act`), for something chosen on a topic's article while
// it was read (`views/readbar.ts`).

import { toggleMark } from 'prosemirror-commands';
import type { MarkType, Node as Piece } from 'prosemirror-model';
import { NodeSelection, Plugin, TextSelection } from 'prosemirror-state';
import type { EditorState } from 'prosemirror-state';
import type { EditorView } from 'prosemirror-view';
import { answers } from '../answering.ts';
import { runCommand } from '../commandlist.ts';
import { contextsAt } from '../keyed.ts';
import type { Tool } from '../format.ts';
import type { Ink } from '../inks.ts';
import { makeBar, placeBar } from './barbuilt.ts';
import { HELD_HEAD } from './placed.ts';
import type { Act, Bar, Shown } from './barbuilt.ts';
import { turnDrawn } from './drawn.ts';
import { schema } from './markdown.ts';
import { between, chosen } from './selected.ts';
import type { Commenting } from './selected.ts';
import { commandOf, linkAt, linkTo } from './tooled.ts';

const { marks, nodes } = schema;

/** The marks the bar presses, by the tool that is each. */
const MARKED: Partial<Record<Tool, MarkType>> = { bold: marks.strong, italic: marks.em, underline: marks.underline, strike: marks.strike, code: marks.code };

/** Each editor's bar, for what the page asks of it through the handle. */
const bars = new WeakMap<EditorView, Bar>();

/** The pieces of text chosen. */
function textsIn(state: EditorState): Piece[] {
  const { from, to } = state.selection;
  const found: Piece[] = [];
  state.doc.nodesBetween(from, to, (node) => {
    if (node.isText) found.push(node);
  });
  return found;
}

/** Whether every piece of text chosen has a mark of this kind. */
function allHave(state: EditorState, type: MarkType): boolean {
  const texts = textsIn(state);
  return texts.length > 0 && texts.every((text) => type.isInSet(text.marks) !== undefined);
}

/** The colour every piece of text chosen has of this kind, where they all have the same. */
function inkAcross(state: EditorState, type: MarkType): Ink | null {
  const inks = new Set(textsIn(state).map((text) => (type.isInSet(text.marks)?.attrs.ink as Ink | undefined) ?? null));
  return inks.size === 1 ? [...inks][0]! : null;
}

/** What the line the selection begins in is, of what Turn into offers. */
function lineOf(state: EditorState): Tool | null {
  const { $from } = state.selection;
  for (let depth = $from.depth; depth > 0; depth--) {
    const type = $from.node(depth).type;
    if (type === nodes.list_item && $from.node(depth).attrs.checked !== null) return 'todo';
    if (type === nodes.bullet_list) return 'bullets';
    if (type === nodes.ordered_list) return 'numbers';
    if (type === nodes.blockquote) return 'quote';
  }
  if ($from.parent.type === nodes.heading) return `h${$from.parent.attrs.level as number}` as Tool;
  return $from.parent.type === nodes.paragraph ? 'text' : null;
}

/** What the words chosen are now, as the bar shows it. */
function shownOf(state: EditorState, comment: boolean, visualise: boolean): Shown {
  const pressed: Shown['pressed'] = {};
  for (const [tool, type] of Object.entries(MARKED)) pressed[tool as Tool] = allHave(state, type);
  pressed.link = linkAt(state) !== null;
  return { pressed, color: inkAcross(state, marks.color), bg: inkAcross(state, marks.bg), line: lineOf(state), comment, visualise };
}

/** Whether something chosen holds words the bar can be used on. */
function wordsChosen(state: EditorState): boolean {
  const { selection } = state;
  if (selection.empty || selection instanceof NodeSelection) return false;
  return state.doc.textBetween(selection.from, selection.to, ' ', ' ').trim() !== '';
}

/**
 * Does what a press asks to the words chosen: a mark on all of them, or off
 * all of them where all have it; a colour, or none (`Default`); the line
 * turned into another kind; a link asked for in the bar. Comment is the
 * bar's own (`formatBar`).
 */
export function actOn(view: EditorView, act: Act): void {
  const { state } = view;
  const { from, to } = state.selection;
  if ('comment' in act || 'visualise' in act) return;
  if ('ink' in act) {
    const type = act.ink === 'text' ? marks.color : marks.bg;
    const tr = act.colour ? state.tr.addMark(from, to, type.create({ ink: act.colour })) : state.tr.removeMark(from, to, type);
    view.dispatch(tr);
    view.focus();
    return;
  }
  const type = MARKED[act.tool];
  if (type) {
    const all = allHave(state, type);
    if (type === marks.code) toggleMark(type)(state, view.dispatch);
    else view.dispatch(all ? state.tr.removeMark(from, to, type) : state.tr.addMark(from, to, type.create()));
    view.focus();
    return;
  }
  if (act.tool === 'link') {
    bars.get(view)?.askLink(linkAt(state)?.href ?? '');
    return;
  }
  commandOf(act.tool)?.(state, view.dispatch);
  view.focus();
}

/** A press on the bar for a tool: the command of its name, run on the editor. */
function runTool(view: EditorView, tool: Tool): void {
  runCommand(`format.${tool}`, { el: view.dom, here: contextsAt(view.dom) });
}

/** What the bar says over a picture chosen, which takes no comment. */
const PICTURE = 'A picture takes no comment: choose words beside it to comment on them.';

/** The bar over words chosen in the editor whose box is `host`. */
export function formatBar(host: HTMLElement, commenting: Commenting): Plugin {
  // Whether the pointer is held: nothing is drawn under it while a selection is dragged out.
  let held = false;
  // The words the bar was put away from (by Escape, or a comment begun on them): not drawn over them again until something else is chosen.
  let away: string | null = null;
  let view: EditorView | null = null;
  const keyOf = (state: EditorState) => `${state.selection.from}:${state.selection.to}`;

  /** A comment begun on the words chosen, the bar put away from them: whether there were words to comment on. */
  const comment = (): boolean => {
    const now = view && commenting.takes() ? chosen(view) : null;
    if (!view || !now) return false;
    const { from, to } = now;
    commenting.begin(now.anchor, () => between(view!, from, to));
    away = keyOf(view.state);
    bar.hide();
    return true;
  };
  /** A visual asked for of the words chosen, the bar put away from them: whether there were words, and a page that asks for visuals. */
  const visualise = (): boolean => {
    const now = view && commenting.visualises?.() ? chosen(view) : null;
    if (!view || !now) return false;
    commenting.visualise?.(now.anchor, view.state.doc.textBetween(now.from, now.to, ' '));
    away = keyOf(view.state);
    bar.hide();
    return true;
  };
  const bar = makeBar(
    (act) => {
      if (!view) return;
      if ('comment' in act) comment();
      // Visualise is a command too, so that it is in the palette and may be given keys (Vim's Visual mode among them).
      else if ('visualise' in act) runCommand('topic.visualise', { el: view.dom, here: contextsAt(view.dom) });
      // A mark, a link or a kind of line is the command of its name, as its keys and the palette run it (`answers` below).
      else if ('tool' in act) runTool(view, act.tool);
      else actOn(view, act);
    },
    (href) => {
      if (!view) return;
      linkTo(href)(view.state, view.dispatch);
      view.focus();
    },
    () => view?.focus(),
  );
  // On the page's body, fixed to the window: no part of the document's words, and cut off by nothing that scrolls.
  document.body.append(bar.el);

  const draw = () => {
    if (!view) return;
    const { state } = view;
    if (away !== null && away !== keyOf(state)) away = null;
    // A picture chosen takes no comment, where the page takes them: said, rather than nothing shown.
    const { selection } = state;
    if (!held && commenting.takes() && view.hasFocus() && selection instanceof NodeSelection && selection.node.type.name === 'image') {
      bar.show({ ...shownOf(state, false, false), said: PICTURE });
      const drawn = view.nodeDOM(selection.from);
      if (drawn instanceof Element) placeBar(bar.el, host, drawn.getBoundingClientRect());
      return;
    }
    const showing = !held && away === null && wordsChosen(state) && (view.hasFocus() || bar.holds());
    if (!showing) return bar.hide();
    const words = chosen(view) !== null;
    bar.show(shownOf(state, commenting.takes() && words, Boolean(commenting.visualises?.()) && words));
    const { from, to } = state.selection;
    placeBar(bar.el, host, between(view, Math.max(from, 1), to));
  };

  return new Plugin({
    view: (editor) => {
      view = editor;
      bars.set(editor, bar);
      // What the commands of the bar do to this editor, run from their keys, the palette or a press on the bar.
      const unanswered = answers(editor.dom, {
        tool: (tool) => (actOn(view ?? editor, { tool }), true),
        comment,
        visualise,
        drawn: () => turnDrawn(view ?? editor),
        focus: () => (view ?? editor).focus(),
      });
      const down = (event: MouseEvent) => {
        if (bar.el.contains(event.target as Node | null)) return;
        held = true;
        draw();
      };
      const up = () => {
        if (!held) return;
        held = false;
        // The selection a press makes is the editor's a moment after the pointer lets go.
        requestAnimationFrame(draw);
      };
      // The keyboard gone elsewhere (a press outside, the head's Done) puts the bar away; gone into the bar, it stays.
      const left = () => requestAnimationFrame(draw);
      editor.dom.addEventListener('mousedown', down);
      window.addEventListener('mouseup', up);
      editor.dom.addEventListener('focusout', left);
      editor.dom.addEventListener('focusin', left);
      // Fixed to the window: placed again as whatever is round the words scrolls.
      const scrolled = () => bar.isShown() && draw();
      window.addEventListener('scroll', scrolled, true);
      // A topic's head is held at the top only once a document of it has the keyboard, a frame or more after words may
      // have been chosen: placed before, the bar stood over the words where the head then came to lie over it (train
      // 101, `selectbar.mjs`). Placed again as the head is held, and as it changes size, as it is placed as anything scrolls.
      document.addEventListener(HELD_HEAD, scrolled);
      draw();
      return {
        update: (now) => {
          view = now;
          draw();
        },
        destroy: () => {
          unanswered();
          editor.dom.removeEventListener('mousedown', down);
          window.removeEventListener('mouseup', up);
          editor.dom.removeEventListener('focusout', left);
          editor.dom.removeEventListener('focusin', left);
          window.removeEventListener('scroll', scrolled, true);
          document.removeEventListener(HELD_HEAD, scrolled);
          bar.el.remove();
        },
      };
    },
    props: {
      handleKeyDown(editor, event) {
        // Ctrl or Cmd, Alt and M begins a comment on the words chosen, as Comment on the bar does (Google Docs' keys).
        if ((event.ctrlKey || event.metaKey) && event.altKey && !event.shiftKey && event.code === 'KeyM') {
          return comment();
        }
        // Escape is the bar's while it shows: its menu first, then the bar itself. Nothing else is left by it.
        if (event.key !== 'Escape' || !bar.isShown()) return false;
        if (!bar.putAway()) {
          away = keyOf(editor.state);
          bar.hide();
        }
        return true;
      },
    },
  });
}

/** Chooses the words at `from`..`to` and brings them into view, the keyboard in the editor. */
export function chooseIn(view: EditorView, from: number, to: number): void {
  view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, from, to)).scrollIntoView());
  view.focus();
}
