// What every place that attaches files does with many at once (card 1184),
// over the plain values of `attachmany.ts`: a file larger than the daemon
// takes is named in one line and never sent; more files than the reader's
// setting says (*Ask before attaching*, `appearance.ts`) are asked about
// first, by one question over the page (`AttachAsked`, mounted once by
// `app.tsx`); and a channel's box sends what is left through a queue.
//
// The queue is the composer's (`useAttachQueue`): every file waiting is a
// tile at once, one is sent at a time (a thousand pictures never take the
// daemon's memory at once, as `bringing.tsx` says of a project's files),
// each is told on as it goes, and each can be taken out, which stops its
// send. It is kept by what is being written (a channel, or a thread in it),
// not by the box drawn: the box drawn again beside the channel goes on with
// it. Nobody seeing it (the channel left) stops it at once, and so does the
// page going (closing the tab), so that nothing is sent for a draft nobody
// sees. What arrived stays in the draft (`written` in `channel.tsx`).

import { signal } from '@preact/signals';
import type { Signal } from '@preact/signals';
import { useLayoutEffect, useRef } from 'preact/hooks';
import { api } from '../api.ts';
import type { Attachment } from '../api.ts';
import { appearance } from '../appearancekept.ts';
import { askedSaid, asksFirst, inMessages, MOST_BYTES_BEFORE, MOST_PER_MESSAGE_BEFORE, overTheMost } from '../attachmany.ts';
import { meta, toast } from '../store.ts';
import { Modal } from '../ui.tsx';

/** The largest file the daemon takes as an attachment, as it says (`/api/meta`). */
export const mostBytes = (): number => meta.value?.most_attachment_bytes ?? MOST_BYTES_BEFORE;

/** What a message carries, as messages one may carry (`talk::attachments::MAX_PER_MESSAGE`). */
export const asMessages = <T,>(attached: T[]): T[][] => inMessages(attached, meta.value?.most_per_message ?? MOST_PER_MESSAGE_BEFORE);

/** The question being asked, and what answers it. */
const asking = signal<{ count: number; answer: (go: boolean) => void } | null>(null);

function asked(count: number): Promise<boolean> {
  return new Promise((resolve) => {
    asking.value?.answer(false);
    asking.value = {
      count,
      answer: (go) => {
        asking.value = null;
        resolve(go);
      },
    };
  });
}

/**
 * What of `files` is to be attached, by any place that attaches: any larger than `most` named in one line and left
 * out, and, more than the setting says, asked first; nothing where the reader says not to.
 */
export async function toAttach<T extends { name: string; size: number }>(files: T[], most = mostBytes()): Promise<T[]> {
  const { going, said } = overTheMost(files, most);
  if (said) toast(said, true);
  if (going.length > 0 && asksFirst(going.length, appearance.value.attaching) && !(await asked(going.length))) return [];
  return going;
}

/** The question, while one is asked: Attach by Enter, Cancel by Escape. */
export function AttachAsked() {
  const now = asking.value;
  const yes = useRef<HTMLButtonElement>(null);
  // The keyboard on Attach, so that Enter attaches; Escape is the dialog's own.
  useLayoutEffect(() => yes.current?.focus({ preventScroll: true }), [now]);
  if (!now) return null;
  return (
    <Modal onClose={() => now.answer(false)}>
      <div class="stack attach-asked" role="alertdialog" aria-label={askedSaid(now.count)}>
        <h2>{askedSaid(now.count)}</h2>
        <p class="muted">They are sent one at a time, and each can be taken out as it waits. How many are attached before this is asked is Ask before attaching, in Settings › Appearance.</p>
        <div class="row modal-foot">
          <button type="button" onClick={() => now.answer(false)}>
            Cancel
          </button>
          <button type="button" class="primary" ref={yes} onClick={() => now.answer(true)}>
            Attach
          </button>
        </div>
      </div>
    </Modal>
  );
}

/** A file in the queue: waiting, or on its way with how much of it has gone. */
export interface Waiting {
  key: number;
  name: string;
  size: number;
  media: string;
  sent: number;
  going: boolean;
}

/** What is being sent for one draft. */
interface Queue {
  channel: string;
  waiting: Signal<Waiting[]>;
  /** How many have arrived since it was last empty: the line counts from them. */
  arrived: Signal<number>;
  files: Map<number, { file: File; stop: AbortController }>;
  running: boolean;
  /** How many boxes show it now. */
  seen: number;
  /** What takes each that arrives: the draft of the box that shows it last. */
  took: (one: Attachment) => void;
}

const queues = new Map<string, Queue>();
let counted = 0;

function queueOf(kept: string, channel: string): Queue {
  let queue = queues.get(kept);
  if (!queue) {
    queue = { channel, waiting: signal([]), arrived: signal(0), files: new Map(), running: false, seen: 0, took: () => {} };
    queues.set(kept, queue);
  }
  return queue;
}

/** Takes `keys` out of `queue`, stopping any on its way: all of them where none is said. */
function takeOut(queue: Queue, keys?: number[]): void {
  const out = new Set(keys ?? queue.files.keys());
  for (const key of out) queue.files.get(key)?.stop.abort();
  for (const key of out) queue.files.delete(key);
  queue.waiting.value = queue.waiting.value.filter((one) => !out.has(one.key));
  if (queue.waiting.value.length === 0) queue.arrived.value = 0;
}

async function run(queue: Queue): Promise<void> {
  if (queue.running) return;
  queue.running = true;
  try {
    for (let next = queue.waiting.value[0]; next; next = queue.waiting.value[0]) {
      const key = next.key;
      const held = queue.files.get(key);
      if (!held) break;
      const told = (change: Partial<Waiting>) => (queue.waiting.value = queue.waiting.value.map((one) => (one.key === key ? { ...one, ...change } : one)));
      told({ going: true });
      try {
        const one = await api.attach(queue.channel, held.file, { progress: (sent) => told({ sent }), stop: held.stop.signal });
        if (queue.files.delete(key)) {
          queue.arrived.value += 1;
          queue.took(one);
        } else void api.letGo(queue.channel, one.id).catch(() => undefined);
      } catch (err) {
        const kind = (err as { kind?: string }).kind;
        if (kind !== 'stopped') toast(err instanceof Error ? err.message : String(err), true);
        queue.files.delete(key);
      }
      queue.waiting.value = queue.waiting.value.filter((one) => one.key !== key);
    }
  } finally {
    queue.running = false;
    if (queue.waiting.value.length === 0) queue.arrived.value = 0;
  }
}

// Closing the tab or going away from the page stops every send: the browser would, and this says so first.
if (typeof window !== 'undefined') window.addEventListener('pagehide', () => queues.forEach((queue) => takeOut(queue)));

/**
 * The queue of the draft `kept` (a channel, or `channel/thread`) in `channel`, for the box that shows it: what waits,
 * how many arrived, and what adds, takes out and empties it. Each that arrives is handed to `took`. While no box shows
 * it (the channel left), it is stopped.
 */
export function useAttachQueue(kept: string, channel: string, took: (one: Attachment) => void) {
  const queue = queueOf(kept, channel);
  queue.took = took;
  useLayoutEffect(() => {
    queue.seen += 1;
    return () => {
      queue.seen -= 1;
      // After the box drawn in its place has said it shows it: moved beside the channel, it goes on.
      queueMicrotask(() => {
        if (queue.seen === 0) takeOut(queue);
      });
    };
  }, [queue]);
  return {
    waiting: queue.waiting.value,
    arrived: queue.arrived.value,
    add: (files: File[]) => {
      if (files.length === 0) return;
      const added = files.map((file) => {
        const key = (counted += 1);
        queue.files.set(key, { file, stop: new AbortController() });
        return { key, name: file.name || 'A file', size: file.size, media: file.type, sent: 0, going: false };
      });
      queue.waiting.value = [...queue.waiting.value, ...added];
      void run(queue);
    },
    remove: (key: number) => takeOut(queue, [key]),
    empty: () => takeOut(queue),
  };
}
