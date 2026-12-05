// What a conductor's message offers to begin (`conducting::offered`): a button for each. Pressed, it says first what it
// begins (the blueprint, as whoever pressed, and with what), or that it was begun for them already; only once that is
// confirmed is it begun, through the same door as `mw apply`, and what it began is opened.

import { useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { Message } from '../api.ts';
import { openTab, toast } from '../store.ts';

/** What the daemon says an offer begins, for whoever asks. */
interface Shown {
  key: string;
  title: string;
  begins: string;
  process: { id: string; status: string } | null;
}

const at = (message: string, key: string) => `/messages/${encodeURIComponent(message)}/offers/${encodeURIComponent(key)}`;

export function Offers({ message }: { message: Message }) {
  const [shown, setShown] = useState<Shown | null>(null);
  const [busy, setBusy] = useState(false);
  const offers = message.offers ?? [];
  const ask = (key: string) =>
    void call<Shown>('GET', at(message.id, key)).then(setShown, (refused: Error) => toast(refused.message, true));
  const take = () => {
    if (!shown || busy) return;
    setBusy(true);
    void call<{ instance: string; found: boolean }>('POST', at(message.id, shown.key), {})
      .then(
        (taken) => {
          setShown(null);
          openTab({ kind: 'instance', id: taken.instance });
        },
        (refused: Error) => toast(refused.message, true),
      )
      .finally(() => setBusy(false));
  };
  return (
    <div class="offers" data-offers={message.id} style="display:flex;flex-direction:column;gap:6px;margin-top:6px">
      <div class="row" style="gap:6px;flex-wrap:wrap">
        {offers.map((one) => (
          <button key={one.key} data-offer={one.key} title={one.says ?? ''} aria-pressed={shown?.key === one.key} onClick={() => ask(one.key)}>
            {one.title}
          </button>
        ))}
      </div>
      {shown && (
        <div class="panel" data-confirm={shown.key} style="padding:8px 10px">
          <div class="muted">{shown.process ? `Begun for you already (${shown.process.status}).` : shown.begins}</div>
          <div class="row" style="gap:6px;margin-top:6px">
            {shown.process ? (
              <button class="primary" onClick={() => (openTab({ kind: 'instance', id: shown.process!.id }), setShown(null))}>
                Open it
              </button>
            ) : (
              <button class="primary" data-begin={shown.key} disabled={busy} onClick={take}>
                Begin
              </button>
            )}
            <button class="ghost" onClick={() => setShown(null)}>
              Cancel
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
