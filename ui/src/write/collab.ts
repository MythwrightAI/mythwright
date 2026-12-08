// Writing a document with others at once, as Google Docs does: our own
// layer on `prosemirror-transform`, with the daemon as the one authority
// (`topics::live`). The page sends the steps it made at the version it has
// (`sendable`); taken, they are confirmed (`confirmed`), the version moving
// on by as many. Steps of others arrive at the versions they made
// (`received`): where the page has steps of its own not yet taken, its own
// are taken back, theirs done, and its own done again over them, mapped, so
// that every page comes to the same document. A page that must start again
// from what the room holds (the daemon started again) is set at a version
// with nothing unsent (`restarted`).
//
// Others' cursors and selections are drawn in their colours, each caret
// with a flag that names them (`cursors`), their places mapped from the
// version they were said at to the page's own through the steps it has
// taken since (`seen`).

import { Plugin, PluginKey, TextSelection } from 'prosemirror-state';
import type { EditorState, Transaction } from 'prosemirror-state';
import { ReplaceStep, Step } from 'prosemirror-transform';
import type { Mappable, StepMap } from 'prosemirror-transform';
import type { Node, Schema } from 'prosemirror-model';
import { Decoration, DecorationSet } from 'prosemirror-view';

/** What the layer keeps: the version the document is at, its own steps not yet taken (each with its inverse), and the maps of the steps taken lately, by the version each made. */
interface Live {
  version: number;
  unsent: { step: Step; inverted: Step }[];
  seen: { version: number; map: StepMap }[];
}

/** How many maps of steps taken are kept, to put others' places at the page's own version. */
const SEEN = 500;

export const liveKey = new PluginKey<Live>('live');
const THEIRS = 'live:theirs';

const seeing = (seen: Live['seen'], from: number, maps: readonly StepMap[]) =>
  [...seen, ...maps.map((map, at) => ({ version: from + at + 1, map }))].slice(-SEEN);

/** The layer, at `version`: the document it is made with is the room's at that version. */
export function live(version: number): Plugin<Live> {
  return new Plugin<Live>({
    key: liveKey,
    state: {
      init: () => ({ version, unsent: [], seen: [] }),
      apply(tr: Transaction, was: Live): Live {
        const said = tr.getMeta(liveKey) as Live | undefined;
        if (said) return said;
        if (!tr.docChanged || tr.getMeta(THEIRS)) return was;
        const unsent = [...was.unsent];
        tr.steps.forEach((step, at) => unsent.push({ step, inverted: step.invert(tr.docs[at]!) }));
        return { ...was, unsent };
      },
    },
  });
}

/** The version the document is at. */
export const versionOf = (state: EditorState): number => liveKey.getState(state)?.version ?? 0;

/** The version the document as it shows will be at once its own steps are taken: what places in it are said at. */
export const shownAt = (state: EditorState): number => {
  const now = liveKey.getState(state);
  return now ? now.version + now.unsent.length : 0;
};

/** What the page has to send: its own steps not yet taken, at the version it has; nothing where it has none. */
export function sendable(state: EditorState): { version: number; steps: unknown[] } | null {
  const now = liveKey.getState(state);
  if (!now || now.unsent.length === 0) return null;
  return { version: now.version, steps: now.unsent.map((one) => one.step.toJSON()) };
}

/** The first `taken` of its own steps were taken by the room: the version moves on by as many. */
export function confirmed(state: EditorState, taken: number): Transaction {
  const now = liveKey.getState(state)!;
  const maps = now.unsent.slice(0, taken).map((one) => one.step.getMap());
  return state.tr.setMeta(liveKey, { version: now.version + taken, unsent: now.unsent.slice(taken), seen: seeing(now.seen, now.version, maps) });
}

/**
 * One of the page's own steps not yet taken, put over others' that were: as ProseMirror maps it, but that words it put
 * in where others put theirs in too go before theirs. The page that types goes on after its own words, so what each
 * types stays together where two type at one place at once, and every page comes to the same order, since the room
 * takes the steps as each page sent them.
 */
function mappedOwn(step: Step, over: Mappable): Step | null {
  if (!(step instanceof ReplaceStep) || step.from !== step.to) return step.map(over);
  const at = over.mapResult(step.from, -1);
  if (at.deleted) return null;
  return new ReplaceStep(at.pos, at.pos, step.slice, (step as unknown as { structure: boolean }).structure);
}

/** Steps of others the room took after the page's version, in order: put under what the page has not sent yet. */
export function received(state: EditorState, schema: Schema, steps: unknown[]): Transaction {
  const now = liveKey.getState(state)!;
  const theirs = steps.map((one) => Step.fromJSON(schema, one));
  const tr = state.tr;
  // Its own not yet taken, taken back; theirs done; its own done again over them.
  for (let at = now.unsent.length - 1; at >= 0; at--) tr.step(now.unsent[at]!.inverted);
  const from = tr.steps.length;
  for (const step of theirs) tr.step(step);
  const maps = tr.mapping.maps.slice(from, from + theirs.length);
  const unsent: Live['unsent'] = [];
  let mapFrom = now.unsent.length;
  for (const one of now.unsent) {
    const mapped = mappedOwn(one.step, tr.mapping.slice(mapFrom));
    mapFrom--;
    if (mapped && stepped(tr, mapped)) {
      // The step taken back and the same step done again are one another's mirror, so that what maps over both stays put.
      (tr.mapping as unknown as { setMirror(n: number, m: number): void }).setMirror(mapFrom, tr.steps.length - 1);
      unsent.push({ step: mapped, inverted: mapped.invert(tr.docs[tr.docs.length - 1]!) });
    }
  }
  // The cursor stays where its own words go on: right after the last of them where it was there (they are done again
  // over theirs), and on the near side of words others put in at it where nothing of its own was on its way, so that
  // what each types stays together where two type at one place at once.
  const last = now.unsent.at(-1)?.step;
  const redoneLast = unsent.at(-1)?.step;
  const { selection } = state;
  if (theirs.length > 0 && selection instanceof TextSelection && selection.empty) {
    if (now.unsent.length === 0) tr.setSelection(TextSelection.create(tr.doc, tr.mapping.map(selection.head, -1)));
    else if (last instanceof ReplaceStep && redoneLast instanceof ReplaceStep && selection.head === last.from + last.slice.size) {
      tr.setSelection(TextSelection.create(tr.doc, Math.min(redoneLast.from + redoneLast.slice.size, tr.doc.content.size)));
    }
  }
  return tr
    .setMeta(liveKey, { version: now.version + theirs.length, unsent, seen: seeing(now.seen, now.version, maps) })
    .setMeta(THEIRS, true)
    .setMeta('addToHistory', false);
}

/** Set at `version` with nothing unsent: the document is the room's there (joined afresh). */
export function restarted(tr: Transaction, version: number): Transaction {
  return tr.setMeta(liveKey, { version, unsent: [], seen: [] }).setMeta(THEIRS, true).setMeta('addToHistory', false);
}

/** How many of its own steps are not yet taken. */
export const unsentOf = (state: EditorState): number => liveKey.getState(state)?.unsent.length ?? 0;

/**
 * The document at the version it has, as the room has it there: what it shows with its own steps not yet taken undone,
 * the last first. What a save names as the room's text at that version (card 1063): the text it saves holds those
 * steps too, and a page that joined from that would do them again. Nothing where they cannot be undone.
 */
export function confirmedDoc(state: EditorState): Node | null {
  const now = liveKey.getState(state);
  let doc = state.doc;
  if (!now) return doc;
  for (let at = now.unsent.length - 1; at >= 0; at--) {
    let undone;
    try {
      undone = now.unsent[at]!.inverted.apply(doc);
    } catch {
      return null;
    }
    if (!undone.doc) return null;
    doc = undone.doc;
  }
  return doc;
}

/**
 * Carried on in a room joined afresh at `version`, whose text (`base`) is what the document said as it was saved: the
 * document is set to the room's, and goes back to what it shows by the least step there is (what was typed since, and
 * anything the text came to otherwise as it was read again), which is the one it has to send. A step made from the
 * document as it was could be out of the room's text's range; this one never is. The cursor stays where it was.
 */
export function carriedOn(state: EditorState, base: Node, version: number): Transaction {
  const shown = state.doc;
  const tr = state.tr.replaceWith(0, shown.content.size, base.content);
  const unsent: Live['unsent'] = [];
  const start = tr.doc.content.findDiffStart(shown.content);
  if (start !== null) {
    let { a: endA, b: endB } = tr.doc.content.findDiffEnd(shown.content)!;
    const overlap = start - Math.min(endA, endB);
    if (overlap > 0) {
      endA += overlap;
      endB += overlap;
    }
    const step = new ReplaceStep(start, endA, shown.slice(start, endB));
    const before = tr.doc;
    if (!tr.maybeStep(step).failed) unsent.push({ step, inverted: step.invert(before) });
  }
  const { anchor, head } = state.selection;
  const size = tr.doc.content.size;
  if (state.selection instanceof TextSelection && anchor <= size && head <= size) tr.setSelection(TextSelection.create(tr.doc, anchor, head));
  return tr.setMeta(liveKey, { version, unsent, seen: [] }).setMeta(THEIRS, true).setMeta('addToHistory', false);
}

/** A step done where it may be out of range of the document: whether it was (a position out of range throws, where a step that does not fit fails). */
function stepped(tr: Transaction, step: Step): boolean {
  try {
    return !tr.maybeStep(step).failed;
  } catch {
    return false;
  }
}

/** A change that is no step of this page's to send: what the room already has. */
export const theirs = (tr: Transaction): Transaction => tr.setMeta(THEIRS, true);

/** Somebody else's cursor and selection in the document, at the version they said them at, and how they are drawn. */
export interface Cursor {
  client: string;
  name: string;
  /** A CSS colour, from the theme. */
  colour: string;
  anchor: number;
  head: number;
  version: number;
}

const cursorsKey = new PluginKey<Cursor[]>('cursors');

/** Where a place said at `version` is at the page's own version: through the maps of the steps taken since, as far as they are kept. */
function placed(state: EditorState, at: number, version: number): number {
  const now = liveKey.getState(state);
  let place = at;
  if (now && version < now.version) for (const one of now.seen) if (one.version > version) place = one.map.map(place);
  return Math.max(0, Math.min(place, state.doc.content.size));
}

/** Others' carets and selections, each in their colour, the caret with a flag naming them. */
export function cursors(): Plugin<Cursor[]> {
  return new Plugin<Cursor[]>({
    key: cursorsKey,
    state: {
      init: () => [],
      apply: (tr, was) => (tr.getMeta(cursorsKey) as Cursor[] | undefined) ?? was,
    },
    props: {
      decorations(state) {
        const all = cursorsKey.getState(state) ?? [];
        const drawn: Decoration[] = [];
        for (const one of all) {
          const head = placed(state, one.head, one.version);
          const anchor = placed(state, one.anchor, one.version);
          if (head !== anchor) {
            drawn.push(Decoration.inline(Math.min(head, anchor), Math.max(head, anchor), { class: 'live-chosen', style: `--who: ${one.colour}` }));
          }
          const caret = () => {
            const mark = document.createElement('span');
            mark.className = 'live-caret';
            // No words of the document: not written in, chosen or read out as its words.
            mark.contentEditable = 'false';
            mark.setAttribute('aria-hidden', 'true');
            mark.style.setProperty('--who', one.colour);
            mark.dataset.client = one.client;
            // The flag is drawn from the name (`::after`), so that it is no words of the document's, read or copied.
            mark.dataset.name = one.name;
            return mark;
          };
          drawn.push(Decoration.widget(head, caret, { key: `caret:${one.client}:${one.name}:${one.colour}`, side: 1, ignoreSelection: true }));
        }
        return DecorationSet.create(state.doc, drawn);
      },
    },
  });
}

/** Others' cursors as they are now. */
export const showCursors = (state: EditorState, all: Cursor[]): Transaction => state.tr.setMeta(cursorsKey, all).setMeta(THEIRS, true).setMeta('addToHistory', false);
