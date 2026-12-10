// Comments pinned to a spot of a frame (D8), as Figma has them: C (or
// Comment in the toolbar) and a press on a frame pins one there, on the
// node under the pointer, kept by the node's id and where on it, so that
// it follows the node wherever it is moved (`pinned`, `placedOn`). A pin
// is drawn on the board with how many comments it has; opened, it is its
// thread, in the comments of the rest of the factory (`comments.tsx`: @
// names, replies, Markdown) with Resolve. A pin whose node is gone stays
// where it was last seen, and says so. The Comments panel lists every pin
// of the design, the resolved ones shown or not.
//
// Each pin is a record of the project's `design-comments`
// (`topics::designs`); what is said on it is the record's comments.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { ApiError } from '../api.ts';
import { designApi } from '../designread.ts';
import { pinned, placedOn } from '../designtogether.ts';
import { comments } from '../journey.ts';
import { toast } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { classes } from '../util.ts';
import { AddComment, CommentList, comingOf } from './comments.tsx';
import { useJourney } from './journey.tsx';
import { rowsOf } from './within.tsx';
import { TagBox } from './tagbox.tsx';
import type { Box } from '../snapping.ts';

/** The table pins are records of. */
export const PINS = 'design-comments';

/** A comment pinned to a spot, read. */
export interface Pin {
  id: string;
  number: number;
  title: string;
  frame: string;
  node: string;
  x: number;
  y: number;
  px: number;
  py: number;
  resolved: boolean;
}

const num = (value: unknown) => (typeof value === 'number' && Number.isFinite(value) ? value : 0);

function pinOf(row: { id: string; number?: number; data: Record<string, unknown> }): Pin {
  const data = row.data;
  return {
    id: row.id,
    number: row.number ?? 0,
    title: typeof data.title === 'string' ? data.title : '',
    frame: typeof data.frame === 'string' ? data.frame : '',
    node: typeof data.node === 'string' ? data.node : '',
    x: num(data.x),
    y: num(data.y),
    px: num(data.px),
    py: num(data.py),
    resolved: data.resolved === true,
  };
}

const CHANGES = ['record.created', 'record.updated', 'record.removed', 'collection.ensured'];

/** The design's pins, read again as any is changed. */
export function usePins(project: string): Pin[] {
  const kept = rowsOf(project, PINS);
  useEvents(CHANGES, (event) => event.data?.project === project && (event.data?.collection === PINS || event.topic === 'collection.ensured') && kept.read(), [project]);
  const rows = kept.rows.value ?? [];
  return useMemo(() => rows.map((row) => pinOf(row as never)), [rows]);
}

/** Where a pin stands on the board now: on its node, or where it last was (its node gone, or none). */
export interface Placed {
  x: number;
  y: number;
  gone: boolean;
}

/** Where `pin` is drawn, from the tree of its frame (`tree`), where its node is drawn (`rectOf`) and where its frame is. */
export function placeOf(pin: Pin, tree: unknown, frame: { x: number; y: number }, rectOf: (screen: string, id: string) => Box | null): Placed {
  const stands = tree === null ? { gone: true as const } : pinned((tree as { root?: unknown }).root, pin.node || null);
  const rect = 'within' in stands ? rectOf(pin.frame, pin.node) : null;
  if (rect) return { ...placedOn(rect, { x: pin.x, y: pin.y }), gone: false };
  return { x: frame.x + pin.px, y: frame.y + pin.py, gone: 'gone' in stands };
}

/** How many comments a pin has, as its record's history says. */
function useCount(id: string): number {
  const lines = useJourney(id);
  return comments(lines ?? []).filter(({ line }) => line.data?.deleted !== true).length;
}

/** A pin on the board, its count in it; a press opens it. */
export function PinMark({ pin, at, open, onOpen }: { pin: Pin; at: Placed; open: boolean; onOpen: (pin: Pin) => void }) {
  const count = useCount(pin.id);
  const said = `${pin.title}${at.gone ? ' (its node was taken away: it stays where it last was)' : ''}${pin.resolved ? ' (resolved)' : ''}`;
  return (
    <button
      type="button"
      class={classes('canvas-pin', open && 'open', at.gone && 'gone', pin.resolved && 'resolved')}
      data-pin={pin.id}
      style={{ left: `${at.x}px`, top: `${at.y}px` }}
      title={said}
      aria-label={`Comment: ${said}, ${count} ${count === 1 ? 'comment' : 'comments'}`}
      onPointerDown={(event) => event.stopPropagation()}
      onClick={() => onOpen(pin)}
    >
      <span class="canvas-pin-count">{count || '·'}</span>
    </button>
  );
}

/** A pin opened: what was said on it, answered, and resolved or opened again. */
export function PinThread({ project, pin, at, writes, onClose }: { project: string; pin: Pin; at: Placed; writes: boolean; onClose: () => void }) {
  const lines = useJourney(pin.id);
  const said = comments(lines ?? []);
  const first = said[0]?.line.seq;
  // What was said here and is on its way, drawn after the rest until it is read back.
  const coming = lines ? comingOf(pin.id, said) : [];
  const [asked, setAsked] = useState(1);
  useEffect(() => setAsked((was) => was + 1), [pin.id]);
  const stand = async (resolved: boolean) => {
    try {
      await designApi.pinChanged(project, pin.id, { resolved });
      if (resolved) onClose();
    } catch (error) {
      toast(error instanceof ApiError ? error.message : String(error), true);
    }
  };
  return (
    <section class="canvas-thread" data-thread={pin.id} style={{ left: `${at.x}px`, top: `${at.y}px` }} aria-label={`Comments on ${pin.frame}`} onPointerDown={(event) => event.stopPropagation()} onKeyDown={(event) => event.key === 'Escape' && (event.stopPropagation(), onClose())}>
      <div class="canvas-thread-head">
        <span class="faint grow truncate">
          {pin.frame}
          {pin.node ? ` › ${pin.node}` : ''}
        </span>
        {writes && (
          <button type="button" class="ghost" onClick={() => void stand(!pin.resolved)}>
            {pin.resolved ? 'Reopen' : 'Resolve'}
          </button>
        )}
        <button type="button" class="ghost" aria-label="Close the comments" title="Close (Escape)" onClick={onClose}>
          ×
        </button>
      </div>
      {at.gone && <p class="faint canvas-thread-gone">Its node was taken away: it stays where it last was.</p>}
      {pin.resolved && <p class="faint">Resolved.</p>}
      {(said.length > 0 || coming.length > 0) && <CommentList list={said} record={pin.id} coming={coming} />}
      {writes && <AddComment record={pin.id} asked={asked} parent={first} />}
    </section>
  );
}

/** A comment begun on a spot: what is said there, sent to pin it. */
export function NewPin({ project, draft, onDone }: { project: string; draft: { frame: string; node: string; x: number; y: number; px: number; py: number; at: { x: number; y: number } }; onDone: (id: string | null) => void }) {
  const [words, setWords] = useState('');
  const [busy, setBusy] = useState(false);
  const box = useRef<HTMLTextAreaElement>(null);
  useEffect(() => box.current?.focus(), []);
  const send = async () => {
    if (!words.trim()) return;
    setBusy(true);
    try {
      const { at: _at, ...pin } = draft;
      const made = await designApi.pin(project, { ...pin, body: words });
      onDone(made.id);
    } catch (error) {
      toast(error instanceof ApiError ? error.message : String(error), true);
      setBusy(false);
    }
  };
  return (
    <section class="canvas-thread canvas-thread-new" style={{ left: `${draft.at.x}px`, top: `${draft.at.y}px` }} aria-label="New comment" onPointerDown={(event) => event.stopPropagation()}>
      <TagBox
        boxRef={box}
        rows={2}
        value={words}
        label="Comment"
        placeholder="Add a comment… Name somebody with @"
        onInput={setWords}
        onKeyDown={(event) => {
          if (event.key === 'Escape') {
            event.stopPropagation();
            onDone(null);
          }
          if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) {
            event.preventDefault();
            void send();
          }
        }}
      />
      <div class="row">
        <button type="button" class="primary" disabled={busy || !words.trim()} onClick={() => void send()}>
          Comment
        </button>
        <button type="button" onClick={() => onDone(null)}>
          Cancel
        </button>
      </div>
    </section>
  );
}

/** Every pin of the design, listed: the resolved ones shown or not; a press goes to one and opens it. */
export function CommentsPanel({ pins, shown, onShown, onOpen, onClose }: { pins: Pin[]; shown: boolean; onShown: (shown: boolean) => void; onOpen: (pin: Pin) => void; onClose: () => void }) {
  const listed = pins.filter((one) => shown || !one.resolved);
  return (
    <aside class="canvas-panel" aria-label="Comments" onPointerDown={(event) => event.stopPropagation()}>
      <div class="canvas-panel-head">
        <h2 class="grow">Comments</h2>
        <label class="row">
          <input type="checkbox" checked={shown} onChange={(event) => onShown(event.currentTarget.checked)} /> Show resolved
        </label>
        <button type="button" class="ghost" aria-label="Close the comments" onClick={onClose}>
          ×
        </button>
      </div>
      {listed.length === 0 && <p class="muted">{pins.length ? 'Every comment is resolved.' : 'No comments yet. Press C, then a spot of a frame.'}</p>}
      <ol class="canvas-panel-list">
        {listed.map((pin) => (
          <li key={pin.id}>
            <button type="button" class={classes('canvas-panel-item', pin.resolved && 'resolved')} data-pin-item={pin.id} onClick={() => onOpen(pin)}>
              <span class="truncate">{pin.title}</span>
              <span class="faint">
                {pin.frame}
                {pin.resolved ? ' · resolved' : ''}
              </span>
            </button>
          </li>
        ))}
      </ol>
    </aside>
  );
}
