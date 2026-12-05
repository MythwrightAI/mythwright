// The frame meter's readout (card 960): a small box in a corner, while the meter is on, saying how far apart this
// page's frames come while the pointer moves over a table and while nothing happens, and its longest drawing with
// what set it off; with what the factory keeps of it, and a press to turn it off.

import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { meterOn, meterShown, turnMeter } from '../meter.ts';
import type { Figures } from '../metered.ts';
import { attempt } from '../store.ts';

const said = (figures: Figures) => (figures.frames === 0 ? 'none yet' : `${figures.middle} · ${figures.p95} · ${figures.slowest} ms`);

export function MeterReadout() {
  const [kept, setKept] = useState<boolean | null>(null);
  useEffect(() => {
    if (!meterOn.value) return;
    void call<{ kept: boolean }>('GET', '/client/frames/kept')
      .then((read) => setKept(read.kept))
      .catch(() => setKept(null));
  }, [meterOn.value]);
  if (!meterOn.value) return null;
  const now = meterShown.value;
  const keep = (on: boolean) =>
    void attempt(async () => {
      const read = await call<{ kept: boolean }>('PUT', '/client/frames/kept', { on });
      setKept(read.kept);
    });
  return (
    <aside class="meter-readout" aria-label="Frames of this page">
      <div class="meter-readout-head">
        <strong>Frames</strong>
        <span class="faint">middle · 95th · slowest</span>
        <button type="button" class="ghost meter-readout-off" aria-label="Stop measuring frames" onClick={() => turnMeter(false)}>
          ×
        </button>
      </div>
      <dl>
        <dt>Over a table</dt>
        <dd data-meter="pointer">{now ? said(now.pointer) : 'none yet'}</dd>
        <dt>At rest</dt>
        <dd data-meter="rest">{now ? said(now.rest) : 'none yet'}</dd>
        <dt>Longest drawing</dt>
        <dd data-meter="render">{now && now.longest > 0 ? `${Math.round(now.longest * 10) / 10} ms${now.cause ? ` after ${now.cause}` : ''}` : 'none yet'}</dd>
      </dl>
      {kept !== null && (
        <label class="row meter-readout-keep">
          <input type="checkbox" checked={kept} onChange={(event) => keep(event.currentTarget.checked)} />
          Keep a minute at a time in Client frames
        </label>
      )}
    </aside>
  );
}
