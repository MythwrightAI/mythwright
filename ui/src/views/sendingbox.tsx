// What a box that sends something does while it is on its way (`onway.ts`):
// its button busy, and where the daemon refuses it, its words back in the box
// and what the daemon said under it. Each box that says something on a record
// or in a channel uses this one, so that none of them says it otherwise.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { OnWay, Said } from '../onway.ts';
import type { Id } from '../sending.ts';
import { toast } from '../store.ts';

export interface Sender<K extends Id, W> {
  /** Whether what it sent is still on its way: its button says so, and sends nothing more meanwhile. */
  busy: boolean;
  /** What the daemon said of the last it refused, said under the box until the next is sent. */
  failed: string | null;
  /**
   * Sends `said`, drawn where it lands meanwhile. `back` puts its words back in the box where it is refused; where the
   * box is no longer there, what the daemon said is told as any failure is. Answers whether it was kept.
   */
  send: (said: Said<K, W>, post: () => Promise<K | null>, back: (body: string) => void, after?: K | null) => Promise<boolean>;
}

export function useSender<K extends Id, W>(way: OnWay<K, W>): Sender<K, W> {
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const here = useRef(true);
  useEffect(
    () => () => {
      here.current = false;
    },
    [],
  );
  const send = async (said: Said<K, W>, post: () => Promise<K | null>, back: (body: string) => void, after?: K | null) => {
    setFailed(null);
    setBusy(true);
    const refused = await way.send(said, post, after);
    if (!here.current) {
      if (refused !== null) {
        back(said.body);
        toast(refused, true);
      }
      return refused === null;
    }
    setBusy(false);
    if (refused === null) return true;
    back(said.body);
    setFailed(refused);
    return false;
  };
  return { busy, failed, send };
}

/** What the daemon said of what it refused, under the box its words went back into. */
export function Refused({ failed, class: also }: { failed: string | null; class?: string }) {
  if (!failed) return null;
  return (
    <p class={also ? `error-text sent-refused ${also}` : 'error-text sent-refused'} role="alert">
      {failed}
    </p>
  );
}
