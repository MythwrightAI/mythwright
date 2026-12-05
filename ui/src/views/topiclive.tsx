// A topic's page written by several at once, as Google Docs is: who is here,
// their faces at the head, and the doors each document of the page (its
// article, its summary: `topicdoc.tsx`) writes together through.
//
// The daemon is the one authority (`topics::live`): each document open is a
// room with a version; a page joins it (the text and the steps since), sends
// its own steps at the version it has, and hears others' as they are taken
// (`topic.live.steps`, passed on, never kept), which it puts under its own
// (`write/collab.ts`). Who is here, and where their cursors are, is said as
// it changes and every `HERE_EVERY_MS` while the page is open
// (`topic.live.here`), and that the page went as it goes; nothing of it is
// kept. Of the pages that may write a document, one saves it (`leads` in
// `topiclive.ts`), as a page saves itself alone (`topicsaving.ts`), saying
// the version it saved.
//
// Started again, the daemon has no rooms: a page that sends to one is told
// to join afresh, saves what it shows first, and carries on from there.

import { createContext } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import type { DocName } from '../topicediting.ts';
import { facesOf, initialsOf, INK_VAR, inksOf, leads, presentOf, withHere } from '../topiclive.ts';
import type { Face, Present } from '../topiclive.ts';
import { sittingName } from '../topicsaving.ts';
import { topicsApi } from '../topicsread.ts';
import type { Joined, Sent } from '../topicsread.ts';
import { useEvents } from '../ui.tsx';
import type { Cursor } from '../write/collab.ts';
import { useAway } from '../away.ts';

/** How often an open page says it is still here while somebody else is: the daemon counts one not heard from for a
 *  minute gone (`topics::live::GONE_AFTER_MS`). Alone on a page it says nothing, and says it is here at once when
 *  somebody else comes: told every half minute, a page at rest kept the daemon waking twice a minute for nobody
 *  (card 972). */
export const HERE_EVERY_MS = 30_000;

/** Steps others' pages sent, as the page hears them. */
export interface Heard {
  field: string;
  room: string;
  from: number;
  version: number;
  steps: unknown[];
  client: string;
}

/** What a document of the page writes together through. */
export interface Live {
  client: string;
  join(field: DocName): Promise<Joined | null>;
  /** Sends steps, with the sub-pages whose blocks they took out by hand (`took_out`, card 905, B1). */
  send(field: DocName, room: string, version: number, steps: unknown[], tookOut?: string[]): Promise<Sent | null>;
  /** Where the cursor of this page is: in a document (or none), at a version. */
  here(field: DocName | null, anchor: number | null, head: number | null, version: number): void;
  /** Steps others' pages sent to `field`, as they are heard. */
  hear(field: DocName, then: (heard: Heard) => void): () => void;
  /** Whether this page is the one that saves. */
  leads(): boolean;
  /** Told when who is here, or where, changes. */
  watch(then: () => void): () => void;
  /** Others' cursors in `field`, in their colours. */
  cursors(field: DocName): Cursor[];
}

export const LiveOf = createContext<Live | null>(null);

/** Each topic's page that last said it goes, by the topic, until the daemon answered: what a page opened after waits for. */
const going = new Map<string, Promise<unknown>>();

/**
 * A topic's page written together: what its documents write through (`live`, nothing until the topic is known), and
 * the faces of everybody else here. `writes`: whether whoever reads it may change it; `me`: who they are, as an actor.
 */
export function useLive(topic: string | null, writes: boolean, me: string) {
  const client = useMemo(() => `c-${sittingName(Date.now(), Math.random()).slice(2)}`, []);
  const [present, setPresent] = useState<Present[]>([]);
  const now = useRef<Present[]>([]);
  const hearers = useRef(new Map<DocName, Set<(heard: Heard) => void>>());
  const watchers = useRef(new Set<() => void>());
  const last = useRef<Record<string, unknown>>({ field: null, anchor: null, head: null, version: 0 });
  const timer = useRef(0);
  const mounted = useRef(true);
  useEffect(
    () => () => {
      mounted.current = false;
    },
    [],
  );
  const topicNow = useRef(topic);
  topicNow.current = topic;
  const mine = useRef(me);
  mine.current = me;
  const keep = (all: Present[]) => {
    now.current = all;
    setPresent(all);
    for (const then of watchers.current) then();
  };
  // Pages heard going: an answer asked before the daemon heard one go, and come after, does not bring it back (a tab
  // shown again is another page of the same browser, and the one it was is gone; counted here, it would be the one
  // that saves, and nothing would be saved).
  const goneAway = useRef(new Set<string>());
  const said = (answer: { here: unknown[] } | null) => {
    if (answer) keep(answer.here.map(presentOf).filter((one): one is Present => one !== null && !goneAway.current.has(one.client)));
  };
  const told = useRef(0);
  const tell = () => {
    const at = topicNow.current;
    if (!at) return;
    told.current = Date.now();
    // After the page this one takes the place of (the same tab, shown again) has said it goes, so that the daemon does
    // not hand that one back as here.
    void (going.get(at) ?? Promise.resolve()).then(() => topicsApi.here(at, { client, ...last.current }).then(said, () => undefined));
  };
  // Here as the page opens, every so often while it is, and gone as it goes; and gone while its tab is away in the
  // desktop window (`away.ts`), here again as it shows, so nobody sees somebody on a page they are not looking at. Who
  // was here on the topic this page showed before (the same tab, another page) is no one here: the one that saves is
  // worked out from this topic's alone. Shown again after being away, it is the same topic, and who was here stays
  // until the room says otherwise.
  const away = useAway();
  const awayNow = useRef(away);
  awayNow.current = away;
  const heardOf = useRef<string | null>(null);
  useEffect(() => {
    if (!topic || away) return;
    if (heardOf.current !== topic) keep([]);
    heardOf.current = topic;
    tell();
    // Every so often while somebody else is here; alone, nothing, until somebody comes (below).
    const every = window.setInterval(() => {
      if (now.current.some((one) => one.client !== client)) tell();
    }, HERE_EVERY_MS);
    const gone = () => void going.set(topic, topicsApi.here(topic, { client, gone: true }, true).catch(() => undefined));
    window.addEventListener('pagehide', gone);
    return () => {
      window.clearInterval(every);
      // Where its cursor came to, said a moment after it stopped, is not said after it went: that would bring it back.
      window.clearTimeout(timer.current);
      window.removeEventListener('pagehide', gone);
      gone();
    };
  }, [topic, away]);
  useEvents(
    ['topic.live.steps', 'topic.live.here'],
    (event) => {
      const data = (event.data ?? {}) as Record<string, unknown>;
      if (!topic || data.record !== topic) return;
      if (event.topic === 'topic.live.here') {
        const one = presentOf(data);
        if (one && data.gone === true) goneAway.current.add(one.client);
        if (one && one.client !== client) {
          keep(withHere(now.current, one, data.gone === true));
          // Somebody came while this page, alone, said nothing for a while: it says it is here, so they see it.
          if (data.gone !== true && !awayNow.current && Date.now() - told.current >= HERE_EVERY_MS) tell();
        }
        return;
      }
      const heard: Heard = {
        field: String(data.field ?? ''),
        room: String(data.room ?? ''),
        from: Number(data.from ?? 0),
        version: Number(data.version ?? 0),
        steps: Array.isArray(data.steps) ? data.steps : [],
        client: String(data.client ?? ''),
      };
      if (heard.client === client) return;
      for (const then of hearers.current.get(heard.field as DocName) ?? []) then(heard);
    },
    [topic],
  );
  const live = useRef<Live>({
    client,
    join: async (field) => {
      const at = topicNow.current;
      if (!at) return null;
      try {
        await going.get(at);
        const joined = await topicsApi.join(at, field, client);
        said(joined);
        return joined;
      } catch {
        return null;
      }
    },
    send: async (field, room, version, steps, tookOut) => {
      const at = topicNow.current;
      if (!at) return null;
      return topicsApi.steps(at, { field, room, client, version, steps, ...(tookOut?.length ? { took_out: tookOut } : {}) }).catch(() => null);
    },
    here: (field, anchor, head, version) => {
      // An editor put away as the page goes says where its cursor came to after the page said it went: not said.
      if (!mounted.current) return;
      last.current = { field, anchor, head, version };
      // Said a moment after it stops moving, so that a cursor carried across a line says where it came to once.
      window.clearTimeout(timer.current);
      timer.current = window.setTimeout(tell, 150);
    },
    hear: (field, then) => {
      const all = hearers.current.get(field) ?? new Set();
      all.add(then);
      hearers.current.set(field, all);
      return () => all.delete(then);
    },
    leads: () => leads(now.current, client, writes),
    watch: (then) => {
      watchers.current.add(then);
      return () => watchers.current.delete(then);
    },
    cursors: (field) => {
      const inks = inksOf([mine.current, ...now.current.map((one) => one.by)]);
      return now.current
        .filter((one) => one.client !== client && one.field === field && one.head !== null)
        .map((one) => ({ client: one.client, name: one.name, colour: INK_VAR[inks.get(one.by)!], anchor: one.anchor ?? one.head!, head: one.head!, version: one.version }));
    },
  }).current;
  live.leads = () => leads(now.current, client, writes);
  const faces = facesOf(present, client, me);
  return { live: topic ? live : null, faces };
}

/**
 * The faces of everybody else on the page, at its head, each in their colour: pointed at, who and what they are doing.
 * Where a face does something when pressed (`onFace`: a design's canvas follows them), it is a button, pressed while
 * `pressed` says it is.
 */
export function LiveFaces({ faces, onFace, pressed }: { faces: Face[]; onFace?: (face: Face) => void; pressed?: string | null }) {
  if (faces.length === 0) return null;
  return (
    <div class="live-faces" role="list" aria-label="Who is here">
      {faces.map((face) =>
        onFace ? (
          <span key={face.by} role="listitem" class="live-face-item">
            <button type="button" class={face.agent ? 'live-face agent' : 'live-face'} title={face.said} aria-label={face.said} aria-pressed={pressed === face.by} style={{ '--who': INK_VAR[face.ink] }} onClick={() => onFace(face)}>
              {initialsOf(face.name)}
            </button>
          </span>
        ) : (
          <span key={face.by} class={face.agent ? 'live-face agent' : 'live-face'} role="listitem" title={face.said} aria-label={face.said} style={{ '--who': INK_VAR[face.ink] }}>
            {initialsOf(face.name)}
          </span>
        ),
      )}
    </div>
  );
}
