// When a file kept in sync is read again, chosen (card 822): each time
// somebody presses Sync now, every so long, every day at a time in a zone,
// or as the file changes. Smart connect's Keep in sync offers it
// (`connect.tsx`), and a pipeline's drawer changes it (`pipelinedrawer.tsx`),
// which sets its contract's next version, as Edit would. What it comes to is
// a contract's `[sync] when` (`whenText` of `fills.ts`); a time of day is
// in the zone of whoever chooses it unless they choose another, since the
// daemon knows no zone of its own.

import { useState } from 'preact/hooks';
import { worn, zoneKnown } from '../clock.ts';
import { setWhen, whenGoesOn, whenOf, whenText } from '../fills.ts';
import type { Fill, When, WhenKind } from '../fills.ts';
import { drawer, toast } from '../store.ts';
import type { Drawer } from '../store.ts';

/** What each way is called where it is chosen. */
const KINDS: { kind: WhenKind; words: string }[] = [
  { kind: 'asked', words: 'When I press Sync now' },
  { kind: 'every', words: 'Every so long' },
  { kind: 'at', words: 'Every day at a time' },
  { kind: 'watch', words: 'When the file changes' },
];

/** A way chosen afresh: an hour, or two in the morning where whoever chooses is. */
export function whenChosen(kind: WhenKind, was: When): When {
  return {
    ...was,
    kind,
    every: was.every || '1h',
    at: was.at || '02:00',
    zone: was.zone || worn.value.zone,
  };
}

/** When it syncs, chosen: the way, and how long or what time and zone where it needs one. */
export function WhenPicker({ value, onChange }: { value: When; onChange: (when: When) => void }) {
  return (
    <div class="sync-when" data-when={value.kind}>
      <label>
        When it syncs
        <select aria-label="When it syncs" value={value.kind} onChange={(event) => onChange(whenChosen(event.currentTarget.value as WhenKind, value))}>
          {KINDS.map((one) => (
            <option key={one.kind} value={one.kind}>
              {one.words}
            </option>
          ))}
        </select>
      </label>
      {value.kind === 'every' && (
        <label>
          Every
          <input aria-label="Every" value={value.every} placeholder="1h" onInput={(event) => onChange({ ...value, every: event.currentTarget.value })} />
          <span class="faint">As 30m, 1h or 1d: a minute at the least.</span>
        </label>
      )}
      {value.kind === 'at' && (
        <div class="sync-when-at">
          <label>
            At
            <input type="time" aria-label="At" value={value.at} onInput={(event) => onChange({ ...value, at: event.currentTarget.value })} />
          </label>
          <label>
            Zone
            <input aria-label="Zone" value={value.zone} onInput={(event) => onChange({ ...value, zone: event.currentTarget.value.trim() })} />
          </label>
        </div>
      )}
      {value.kind === 'watch' && <p class="faint">Once it has been quiet two seconds, so a file written in bursts is read once.</p>}
    </div>
  );
}

/** Why what was chosen cannot be sent yet, in a sentence; nothing where it can. */
export function whenWrong(when: When): string {
  if (when.kind === 'every' && !/^\s*\d/.test(when.every)) return 'Say how long between rounds, as 1h.';
  if (when.kind === 'at' && !/^\d\d:\d\d$/.test(when.at)) return 'Say the time of day, as 02:00.';
  if (when.kind === 'at' && !zoneKnown(when.zone)) return `${when.zone || 'No zone'} is no zone this browser knows: write one as Europe/Zagreb.`;
  return '';
}

/** Changes when a pipeline kept in sync syncs: its contract's next version. */
export function whenForm(project: string, fill: Fill): void {
  const mine: Drawer = { title: `When ${fill.name} syncs`, body: () => <WhenForm project={project} fill={fill} onDone={() => drawer.value === mine && (drawer.value = null)} /> };
  drawer.value = mine;
}

function WhenForm({ project, fill, onDone }: { project: string; fill: Fill; onDone: () => void }) {
  const [when, setWhenChosen] = useState<When>(whenOf(fill.contract?.sync.when ?? 'asked'));
  const [wrong, setWrong] = useState('');
  const [busy, setBusy] = useState(false);
  const save = async () => {
    const said = whenWrong(when);
    if (said) return setWrong(said);
    setBusy(true);
    setWrong('');
    try {
      await setWhen(project, fill.name, whenText(when));
      toast(`${fill.name} syncs ${whenGoesOn(whenText(when), worn.value.zone)}: its contract's next version.`);
      onDone();
    } catch (err) {
      setWrong((err instanceof Error ? err.message : String(err)).replaceAll('`', ''));
      setBusy(false);
    }
  };
  return (
    <div class="stack sync-when-form">
      <p class="faint">Each round reads {fill.contract?.source.path ?? 'the file'} as Sync now does, as whoever sets this, and asks them where it waits for somebody.</p>
      <WhenPicker value={when} onChange={setWhenChosen} />
      {wrong && (
        <p class="pipeline-step-why" role="alert">
          {wrong}
        </p>
      )}
      <div class="row">
        <button type="button" class="primary" disabled={busy} onClick={() => void save()}>
          Set
        </button>
      </div>
    </div>
  );
}
