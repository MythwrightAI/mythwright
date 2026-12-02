// The project's designer on the Design page (D6, `std/design`): asked from
// the canvas for new screens or for a change to what is selected (the
// commands `design.ask` and `design.change-selection`, so the palette and
// the keymap have them); the frames it is making marked with who is making
// them and where it stands, as any other editor of the same files would be;
// and each card of the project's `designs` reviewed in the drawer, every
// file it changed drawn before and after by the one renderer with the
// nodes it changed outlined, to be accepted (the files land, merged by node
// id over the person's own edits), sent back with changes, or rejected.
//
// Nothing here decides: each is the blueprint applied, as `mw design` does.

import { readSite, SITE_FILE } from '../designsite.ts';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api, ApiError } from '../api.ts';
import type { Rect } from '../canvasview.ts';
import { placeNew } from '../canvasview.ts';
import type { Ask, Held } from '../designagent.ts';
import { asking, BLUEPRINT, changedNodes, DESIGNS, frameOfFile, makingFrames, makingNew, outlined, readAsk, standing, verdict } from '../designagent.ts';
import { componentsIn, TOKENS } from '../designlib.ts';
import type { Library } from '../designrender.ts';
import { componentPage, screenPage } from '../designrender.ts';
import { componentOfKey, DEVICES, readScreen } from '../designscreen.ts';
import { checkedTokens } from '../designtokens.ts';
import type { Component } from '../designtree.ts';
import { readComponent } from '../designtree.ts';
import { toast, trees } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { rowsOf } from './within.tsx';

const CHANGES = ['record.created', 'record.updated', 'record.removed', 'collection.ensured'];

/** The project's designer's cards, newest first, read again as any is changed. */
export function useAsks(project: string): Ask[] {
  const kept = rowsOf(project, DESIGNS);
  useEvents(CHANGES, (event) => event.data?.project === project && (event.data?.collection === DESIGNS || event.topic === 'collection.ensured') && kept.read(), [project]);
  const rows = kept.rows.value ?? [];
  return useMemo(() => rows.map(readAsk).reverse(), [rows]);
}

/** Applies the designer's blueprint with `params`: whether it was started. */
async function applied(project: string, params: Record<string, unknown>): Promise<boolean> {
  try {
    await api.apply({ blueprint: BLUEPRINT, project, key: `design-${Date.now()}`, params: params as never });
    return true;
  } catch (error) {
    toast(error instanceof ApiError ? error.message : String(error), true);
    return false;
  }
}

/**
 * What the designer is asked on the canvas: new screens, or, with nodes
 * selected, a change to them. When it was asked is kept on its card.
 */
export function AskDesigner({ project, selection, onClose }: { project: string; selection: { screen: string; nodes: string[] } | null; onClose: () => void }) {
  const [words, setWords] = useState('');
  const [busy, setBusy] = useState(false);
  const field = useRef<HTMLTextAreaElement>(null);
  useEffect(() => field.current?.focus(), []);
  const changing = selection !== null && selection.nodes.length > 0;
  const label = changing ? 'What to change' : 'What to make';
  const ask = async () => {
    if (!words.trim() || busy) return;
    setBusy(true);
    const at = Date.now();
    const done = await applied(project, asking(words, changing ? selection : null, at));
    setBusy(false);
    if (done) onClose();
  };
  return (
    <div
      class="canvas-ask design-asking"
      role="dialog"
      aria-label={changing ? 'Change selection with the designer' : 'Ask the designer'}
      onPointerDown={(event) => event.stopPropagation()}
      onKeyDown={(event) => {
        event.stopPropagation();
        if (event.key === 'Escape') onClose();
        if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) void ask();
      }}
    >
      <p>{changing ? `Change ${selection!.nodes.length === 1 ? `\`${selection!.nodes[0]}\`` : `${selection!.nodes.length} nodes`} of ${selection!.screen} with the designer.` : 'Ask the designer for screens: they come back as a card to review.'}</p>
      <label class="stack">
        <span>{label}</span>
        <textarea ref={field} rows={3} aria-label={label} placeholder={changing ? 'Make this card denser' : 'A sign-in flow for the shop, phone and desktop'} value={words} onInput={(event) => setWords(event.currentTarget.value)} />
      </label>
      <div class="canvas-ask-acts">
        <button type="button" class="primary" disabled={!words.trim() || busy} onClick={() => void ask()}>
          Ask
        </button>
        <button type="button" onClick={onClose}>
          Cancel
        </button>
      </div>
    </div>
  );
}

/**
 * Over the board: each frame being made marked with who is making it and
 * where it stands, a frame of its own for screens asked for that are not
 * made yet, and the latest cards with how each stands, a refusal in its
 * sentence; each opens its card.
 */
export function MakingMarks({ asks, frames, onOpen }: { asks: readonly Ask[]; frames: { screen: string; rect: Rect }[]; onOpen: (ask: Ask) => void }) {
  const making = makingFrames(asks);
  const fresh = makingNew(asks);
  const next = placeNew(frames.map((one) => one.rect));
  return (
    <>
      {frames.flatMap(({ screen, rect }) => {
        const ask = making.get(screen);
        return ask
          ? [
              // Over the frame, and not in the way of it: the person goes on working there as the designer does.
              <div key={`making-${screen}`} class="canvas-making" data-making={screen} style={{ left: `${rect.x}px`, top: `${rect.y}px`, width: `${rect.width}px`, height: `${rect.height}px` }}>
                <button type="button" class="canvas-making-said" title={ask.words} onPointerDown={(event) => event.stopPropagation()} onClick={() => onOpen(ask)}>
                  {standing(ask)}
                </button>
              </div>,
            ]
          : [];
      })}
      {fresh.map((ask, at) => (
        <div key={`new-${ask.id}`} class="canvas-making canvas-making-new" data-making-new={ask.id} style={{ left: `${next.x + at * (DEVICES.phone!.width + 80)}px`, top: `${next.y}px`, width: `${DEVICES.phone!.width}px`, height: `${DEVICES.phone!.height}px` }}>
          <span class="canvas-making-title">{ask.title}</span>
          <button type="button" class="canvas-making-said" title={ask.words} onPointerDown={(event) => event.stopPropagation()} onClick={() => onOpen(ask)}>
            {standing(ask)}
          </button>
        </div>
      ))}
    </>
  );
}

/** The latest cards of the designer, how each stands, a refusal in its sentence: over the board's corner. */
export function AsksStrip({ asks, onOpen }: { asks: readonly Ask[]; onOpen: (ask: Ask) => void }) {
  const shown = asks.filter((ask) => ask.status === 'making' || ask.status === 'review' || ask.status === 'failed').slice(0, 4);
  if (!shown.length) return null;
  return (
    <ul class="canvas-asks" aria-label="The designer's cards" onPointerDown={(event) => event.stopPropagation()}>
      {shown.map((ask) => (
        <li key={ask.id} data-ask={ask.id} data-status={ask.status}>
          <button type="button" class="link" onClick={() => onOpen(ask)}>
            {ask.title}
          </button>
          <span class="faint"> {standing(ask)}</span>
          {ask.why && <p class="design-why">{ask.why}</p>}
        </li>
      ))}
    </ul>
  );
}

/** The library as the files of the project are, with `held` laid over it: what a file before and after is drawn with. */
function useLibrary(project: string, held: readonly Held[]): { before: Library; after: Library } | null {
  const names = componentsIn(trees.value[project] ?? []);
  const [texts, setTexts] = useState<{ tokens: string | null; components: Record<string, string> } | null>(null);
  const changed = held.map((one) => one.path).join();
  useEffect(() => {
    let gone = false;
    void Promise.all([
      api.readFile(project, TOKENS).catch(() => null),
      ...names.map((one) => api.readFile(project, `design/components/${one}.json`).then((text) => [one, text] as const, () => [one, '{}'] as const)),
    ]).then(([tokens, ...components]) => !gone && setTexts({ tokens: tokens as string | null, components: Object.fromEntries(components as (readonly [string, string])[]) }));
    return () => void (gone = true);
  }, [project, names.join(), changed]);
  return useMemo(() => {
    if (!texts) return null;
    let raw: unknown = null;
    try {
      raw = texts.tokens === null ? null : JSON.parse(texts.tokens);
    } catch {
      raw = null;
    }
    const read = raw === null ? null : checkedTokens(raw);
    const tokens = read && !('wrong' in read) ? read : null;
    const library = (all: Record<string, string>): Library => ({
      tokens,
      components: new Map(Object.entries(all).flatMap(([name, text]): [string, Component][] => {
        const one = readComponent(name, text, tokens);
        return 'wrong' in one ? [] : [[name, one]];
      })),
    });
    const after = { ...texts.components };
    for (const file of held) {
      const frame = frameOfFile(file.path);
      const component = frame === null ? null : componentOfKey(frame);
      if (component !== null) after[component] = file.after;
    }
    return { before: library(texts.components), after: library(after) };
  }, [texts, changed]);
}

/** How wide a side of a file's before and after is drawn, at most, and the room between the two. */
const SIDE = 320;
const BETWEEN = 12;

/** One side of a file, `side` wide at most: its page drawn small, the nodes changed outlined; or why it is not drawn. */
export function Side({ path, text, library, nodes, label, side }: { path: string; text: string | null; library: Library; nodes: readonly string[]; label: string; side: number }) {
  const frame = frameOfFile(path);
  if (text === null) return <figure class="design-side design-side-none"><figcaption>{label}</figcaption><p class="faint">Not there yet.</p></figure>;
  const component = frame === null ? null : componentOfKey(frame);
  const read = component !== null ? readComponent(component, text, library.tokens) : readScreen(frame ?? 'screen', text, library.tokens);
  if ('wrong' in read) return <figure class="design-side"><figcaption>{label}</figcaption><p class="design-why">{read.wrong}</p></figure>;
  const size = 'device' in read ? read.device : { width: 360, height: 240 };
  const scale = Math.min(1, side / size.width);
  const html = ('device' in read ? screenPage(read.root, library, 'light') : componentPage(read, library, 'light')) + outlined(nodes);
  return (
    <figure class="design-side" data-side={label.toLowerCase()}>
      <figcaption>{label}</figcaption>
      <div class="design-side-frame" style={{ width: `${Math.round(size.width * scale)}px`, height: `${Math.round(size.height * scale)}px` }}>
        <iframe title={`${path}, ${label.toLowerCase()}`} sandbox="allow-same-origin" srcdoc={html} width={size.width} height={size.height} tabIndex={-1} style={{ transform: `scale(${scale})` }} />
      </div>
    </figure>
  );
}

/** What changed of the canvas, said: the frames it places that were not there, and those it moves. */
/** What a site changed comes to: the routes it adds and takes away. */
function siteSaid(before: string | null, after: string): string {
  const routes = (text: string | null): string[] => {
    const read = text === null ? null : readSite(text, null);
    return read && !('wrong' in read) ? read.pages.map((page) => page.route) : [];
  };
  const [was, now] = [routes(before), routes(after)];
  const added = now.filter((one) => !was.includes(one));
  const gone = was.filter((one) => !now.includes(one));
  const said = [added.length ? `adds ${added.join(', ')}` : '', gone.length ? `takes away ${gone.join(', ')}` : ''].filter(Boolean);
  return said.length ? `The site ${said.join(' and ')}.` : 'The site, its pages as they are.';
}

function canvasSaid(before: string | null, after: string): string {
  const frames = (text: string | null): Map<string, string> => {
    const out = new Map<string, string>();
    try {
      const pages = (JSON.parse(text ?? '{}') as { pages?: { frames?: { screen?: string; component?: string; x?: number; y?: number }[] }[] }).pages ?? [];
      for (const page of pages) for (const frame of page.frames ?? []) out.set(frame.screen ?? `component:${frame.component}`, `${frame.x},${frame.y}`);
    } catch {
      return out;
    }
    return out;
  };
  const was = frames(before);
  const now = frames(after);
  const placed = [...now.keys()].filter((one) => !was.has(one));
  const moved = [...now.keys()].filter((one) => was.has(one) && was.get(one) !== now.get(one));
  const parts = [placed.length ? `places ${placed.join(', ')}` : '', moved.length ? `moves ${moved.join(', ')}` : ''].filter(Boolean);
  return parts.length ? `The canvas ${parts.join(' and ')}.` : 'The canvas, otherwise as it is.';
}

/**
 * A card of the designer's, reviewed: how it stands and why, what the
 * designer said, every file it changed before and after with what changed
 * outlined, and Accept, Ask for changes and Reject while it is in review.
 */
export function DesignReview({ project, id }: { project: string; id: string }) {
  const [row, setRow] = useState<{ id: string; data: Record<string, unknown> } | null>(null);
  const reread = () => void api.record(id).then((read) => setRow(read as never), () => setRow(null));
  useEffect(reread, [id]);
  useEvents(['record.updated'], (event) => (event.data?.id === id || event.data?.record === id) && reread(), [id]);
  const ask = row ? readAsk(row) : null;
  const library = useLibrary(project, ask?.files ?? []);
  const [busy, setBusy] = useState(false);
  const [asking, setAsking] = useState<string | null>(null);
  // Before and after side by side however wide the drawer is: each half of it.
  const shown = useRef<HTMLElement>(null);
  const [wide, setWide] = useState(2 * SIDE + BETWEEN);
  useEffect(() => {
    const element = shown.current;
    if (!element) return;
    const measured = new ResizeObserver(() => setWide(element.clientWidth));
    measured.observe(element);
    return () => measured.disconnect();
  }, [ask !== null]);
  if (!ask) return null;
  const side = Math.max(60, Math.min(SIDE, Math.floor((wide - BETWEEN) / 2)));
  const act = async (said: 'accept' | 'changes' | 'reject') => {
    setBusy(true);
    if (await applied(project, verdict(ask.id, said, asking ?? ''))) setAsking(null);
    setBusy(false);
  };
  return (
    <section ref={shown} class="design-review stack" data-ask={ask.id} data-status={ask.status} aria-label="The designer's work">
      <p class="design-standing">
        <strong>{standing(ask)}</strong>
      </p>
      <p class="design-words">{ask.words}</p>
      {ask.changes && <p class="faint">Changes asked: {ask.changes}</p>}
      {ask.why && (
        <p class="design-why" role="alert">
          {ask.why}
        </p>
      )}
      {ask.said && <p class="design-said">{ask.said}</p>}
      {ask.status === 'review' && (
        <div class="design-acts row">
          <button type="button" class="primary" disabled={busy} onClick={() => void act('accept')}>
            Accept
          </button>
          <button type="button" disabled={busy} onClick={() => setAsking(asking === null ? '' : null)}>
            Ask for changes
          </button>
          <button type="button" class="danger" disabled={busy} onClick={() => void act('reject')}>
            Reject
          </button>
        </div>
      )}
      {ask.status === 'review' && asking !== null && (
        <div class="design-changes stack">
          <textarea rows={2} aria-label="What to change" value={asking} onInput={(event) => setAsking(event.currentTarget.value)} />
          <div class="row">
            <button type="button" class="primary" disabled={busy || !asking.trim()} onClick={() => void act('changes')}>
              Ask
            </button>
          </div>
        </div>
      )}
      {library &&
        ask.files.map((file) => {
          const frame = frameOfFile(file.path);
          if (frame === null) return <p key={file.path} class="design-file faint" data-file={file.path}>{file.path === SITE_FILE ? siteSaid(file.before, file.after) : canvasSaid(file.before, file.after)}</p>;
          const changed = changedNodes(file.before, file.after);
          return (
            <div key={file.path} class="design-file" data-file={file.path}>
              <p class="design-file-head">
                {file.path} <span class="faint">{file.before === null ? 'new' : `${changed.after.length} changed${changed.gone.length ? `, ${changed.gone.length} taken away` : ''}`}</span>
              </p>
              <div class="design-sides">
                <Side path={file.path} text={file.before} library={library.before} nodes={changed.gone} label="Before" side={side} />
                <Side path={file.path} text={file.after} library={library.after} nodes={file.before === null ? [] : changed.after} label="After" side={side} />
              </div>
            </div>
          );
        })}
    </section>
  );
}
