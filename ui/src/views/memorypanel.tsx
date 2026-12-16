// Memory: how much of this machine's memory what the factory starts may use
// (card 1519), in System, for whoever manages the factory. Two limits, each
// the usual, none or an amount, held at once; where this system holds none,
// why; and what was ended for lack of memory.

import { useEffect, useState } from 'preact/hooks';
import { type Limit, type MemoryHeld, holdMemory, limitSaid, memoryHeld, usedSaid } from '../memoryheld.ts';
import { attempt } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { ago } from '../util.ts';

const LIMITS: { which: Limit; name: string; means: string }[] = [
  { which: 'all', name: 'Everything together', means: 'All that the factory starts. Past it, what uses the most is ended.' },
  { which: 'each', name: 'Each thing started', means: "An agent's turn, a step, a service or a page's block of code, with everything that starts in turn." },
];

export function MemoryPanel() {
  const [now, setNow] = useState<MemoryHeld | null>(null);
  const read = () => void memoryHeld().then(setNow).catch(() => {});
  useEffect(read, []);
  useEvents('system.memory,memory.ended', read, []);
  if (!now) return null;
  const say = async (which: Limit, said: string): Promise<boolean> => {
    const answered = await attempt(() => holdMemory(which, said));
    if (answered) setNow(answered);
    return !!answered;
  };
  const used = usedSaid(now);
  return (
    <div class="panel memory-setting">
      <div class="panel-head">
        <h2>Memory</h2>
        <span class="muted grow">how much of this machine's memory what the factory starts may use</span>
      </div>
      <div class="stack" style="gap:14px;padding:12px 16px">
        {now.why && (
          <p class="memory-unheld" role="note">
            No limit is held: {now.why}.
          </p>
        )}
        {LIMITS.map(({ which, name, means }) => (
          <OneLimit key={which} name={name} means={means} said={now[which]} stands={limitSaid(now, which)} say={(said) => say(which, said)} />
        ))}
        {used && <span class="muted memory-used">{used}</span>}
        {now.ended.length > 0 && (
          <div class="stack" style="gap:6px">
            <strong>Ended for lack of memory</strong>
            <ul class="memory-ended">
              {now.ended.map((one) => (
                <li key={`${one.at} ${one.name}`}>
                  {one.said}. <span class="faint">{ago(one.at)}</span>
                </li>
              ))}
            </ul>
          </div>
        )}
      </div>
    </div>
  );
}

/** One limit: how it stands, and the usual, none or an amount said for it. */
function OneLimit({ name, means, said, stands, say }: { name: string; means: string; said: string; stands: string; say: (said: string) => Promise<boolean> }) {
  const [amount, setAmount] = useState('');
  return (
    <form
      class="stack"
      style="gap:4px"
      onSubmit={async (event) => {
        event.preventDefault();
        if (amount.trim() && (await say(amount.trim()))) setAmount('');
      }}
    >
      <div class="row" style="flex-wrap:wrap;gap:8px">
        <strong>{name}</strong>
        <span class="memory-stands">{stands}</span>
      </div>
      <span class="muted">{means}</span>
      <div class="row" style="flex-wrap:wrap;gap:8px">
        <input aria-label={`${name}, at most`} style="flex:1 1 10rem;min-width:0;max-width:16rem" placeholder="An amount, such as 12 GB" value={amount} onInput={(event) => setAmount(event.currentTarget.value)} />
        <button type="submit" disabled={!amount.trim()}>
          Set
        </button>
        {said !== 'usual' && (
          <button type="button" onClick={() => void say('usual')}>
            Use the usual
          </button>
        )}
        {said !== 'none' && (
          <button type="button" onClick={() => void say('none')}>
            No limit
          </button>
        )}
      </div>
    </form>
  );
}
