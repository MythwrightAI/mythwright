// "Needs a key", with Set beside it, wherever something names a secret nobody has set (card 939): on an agent's line
// in the Agents list, and at the head of its project's Environments page. Read from what the owner is told of the
// factory's secrets (`needskey.ts`), and only for whoever manages them (`managesSecrets`): nobody else could set one.
// Set asks for the value as the Secrets page does (`SetSecret`): typed once, in a field that hides it, never shown again.

import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Secret } from '../api.ts';
import { unsetForProject, unsetOf } from '../needskey.ts';
import { useEvents } from '../ui.tsx';
import { managesSecrets, SetSecret } from './secrets.tsx';

/** What is named somewhere and set nowhere, read once and again as what names a secret changes; nothing for whoever may not set one. */
export function useUnset(): { unset: Secret[]; read: () => void } {
  const may = managesSecrets();
  const [unset, setUnset] = useState<Secret[]>([]);
  // One reading at a time, as the Secrets page reads: what names a secret changes as instances come and go.
  const reading = useRef({ now: false, again: false });
  const read = () => {
    if (!may) return;
    if (reading.current.now) {
      reading.current.again = true;
      return;
    }
    reading.current = { now: true, again: false };
    void api
      .secrets()
      .then((all) => setUnset(unsetOf(all)))
      .catch(() => {})
      .finally(() => {
        const again = reading.current.again;
        reading.current = { now: false, again: false };
        if (again) read();
      });
  };
  useEffect(read, [may]);
  useEvents(['secret.*', 'agent.slot.*', 'service.started', 'service.stopped', 'instance.active', 'instance.finished'], read, [may]);
  return { unset: may ? unset : [], read };
}

/** One secret nobody has set, said where it is wanted, with Set beside it. */
export function NeedsKey({ secret, onSet }: { secret: Secret; onSet: () => void }) {
  const [setting, setSetting] = useState(false);
  return (
    <span class="needs-key" data-needs-key={secret.name} title={`Nothing is kept for ${secret.name}: what wants it will not start without it`}>
      <span class="needs-key-word">Needs a key</span>
      <code>{secret.name}</code>
      <button type="button" class="needs-key-set" onClick={() => setSetting(true)}>
        Set
      </button>
      {setting && <SetSecret name={secret.name} replaces={false} onClose={() => setSetting(false)} onSet={onSet} />}
    </span>
  );
}

/** What of `project` names a secret nobody has set, each with what names it, over its Environments page; nothing where all are set. */
export function ProjectNeedsKeys({ project }: { project: string }) {
  const { unset, read } = useUnset();
  const needs = unsetForProject(unset, project);
  if (needs.length === 0) return null;
  return (
    <div class="panel needs-keys" data-needs-keys>
      <div class="panel-head">
        <h2 class="grow">Needs a key</h2>
      </div>
      <ul class="needs-keys-list">
        {needs.map(({ secret, by }) => (
          <li key={secret.name}>
            <NeedsKey secret={secret} onSet={read} />
            <span class="faint">named by {by.join(', ')}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}
