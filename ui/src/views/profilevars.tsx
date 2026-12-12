// The variables of this factory's profile, what its owner says is true of it for every blueprint here to read
// (`profile.vars`; card 1323): each changed alone, or taken away, with the rest left as they are, through
// `std/profile` (`set` and `unset`), as `mw profile set` and `mw profile unset` change them. Offered to whoever
// manages the factory, whose they are to say; read once as the section is shown, and again after each change.

import { useEffect, useState } from 'preact/hooks';
import { api, call } from '../api.ts';
import { toast } from '../store.ts';
import { plainOf } from '../profilevars.ts';
import type { Plain } from '../profilevars.ts';

export function ProfileVariables() {
  const [vars, setVars] = useState<Record<string, Plain> | null>(null);
  const [problem, setProblem] = useState('');
  const [name, setName] = useState('');
  const [value, setValue] = useState('');
  const [busy, setBusy] = useState(false);
  const read = () =>
    call<{ vars: Record<string, Plain> }>('GET', '/profile/vars').then(
      (read) => setVars(read.vars ?? {}),
      (err) => setProblem(err instanceof Error ? err.message : String(err)),
    );
  useEffect(() => void read(), []);
  const change = async (params: { set?: Record<string, Plain>; unset?: string[] }, said: string) => {
    setBusy(true);
    setProblem('');
    try {
      const applied = await api.apply({ blueprint: 'std/profile', params, wait: true });
      const finished = (applied as { finished?: { status?: string; error?: string } }).finished;
      if (finished && finished.status !== 'ok') throw new Error(finished.error ?? 'it was not changed');
      toast(said);
      setName('');
      setValue('');
      await read();
    } catch (err) {
      setProblem(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };
  const names = Object.keys(vars ?? {}).sort();
  return (
    <div class="panel profile-vars">
      <div class="panel-head">
        <h2 class="grow">Profile variables</h2>
      </div>
      <div class="stack" style="padding:14px">
        <p class="muted">What is true of this factory, for every blueprint here to read as profile.vars. Changing one leaves the others as they are. They are shown to whoever reads blueprints: not for secrets.</p>
        {problem && (
          <p class="error-text" role="alert">
            {problem}
          </p>
        )}
        {vars && names.length === 0 && <p class="faint">None is set.</p>}
        {names.length > 0 && (
          <ul class="profile-vars-list">
            {names.map((one) => (
              <li key={one} class="row">
                <code class="grow">{one}</code>
                <span>{String(vars?.[one])}</span>
                <button type="button" class="ghost" disabled={busy} onClick={() => void change({ unset: [one] }, `${one} is no longer set.`)}>
                  Remove
                </button>
              </li>
            ))}
          </ul>
        )}
        <form
          class="row"
          onSubmit={(event) => {
            event.preventDefault();
            if (name.trim() && value.trim()) void change({ set: { [name.trim()]: plainOf(value) } }, `${name.trim()} is ${value.trim()} now.`);
          }}
        >
          <input aria-label="Variable" placeholder="Name" value={name} onInput={(event) => setName(event.currentTarget.value)} />
          <input aria-label="Value" placeholder="Value" value={value} onInput={(event) => setValue(event.currentTarget.value)} />
          <button class="primary" type="submit" disabled={busy || !name.trim() || !value.trim()}>
            Set
          </button>
        </form>
      </div>
    </div>
  );
}
