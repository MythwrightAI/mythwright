// Create extension (card 1123): what the Extensions panel's + and the menu of Extensions under Factory open. Two
// ways: From a file, the panel's install of a package from its extension.yaml as it always was (which takes admin);
// and With an agent, a channel opened, named for the extension to be, with whoever asks, an agent of the factory
// that is running and the factory's conductor, who says there how an extension is made, with a link to the guide,
// and tells the agent what the channel is for (`POST /api/packages/create`, `channelled/src/extending.rs`).

import { signal } from '@preact/signals';
import { useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { Channel } from '../api.ts';
import { mayUpdate } from '../came.ts';
import { held } from '../chosen.ts';
import { covers } from '../holds.ts';
import { agents, attempt, me, openTab, toast } from '../store.ts';
import { Modal, useFocus } from '../ui.tsx';

const asking = signal(false);

/** Opens Create extension. */
export function askCreate(): void {
  asking.value = true;
}

/** Whether whoever is signed in may do either: install (`admin`), or open a channel with an agent in it. */
export function mayCreate(scopes: readonly string[] | undefined): boolean {
  const held = [...(scopes ?? [])];
  return mayUpdate(held) || (covers(held, 'channels:write') && covers(held, 'agents:write'));
}

/** Drawn once in the frame: the dialog, while it is asked for. */
export function CreateAsked({ install }: { install: (source: string) => Promise<void> }) {
  if (!asking.value) return null;
  return <CreateExtension install={install} onClose={() => (asking.value = false)} />;
}

function CreateExtension({ install, onClose }: { install: (source: string) => Promise<void>; onClose: () => void }) {
  const scopes = me.value?.principal.scopes;
  const admin = mayUpdate(scopes);
  const [way, setWay] = useState<'agent' | null>(null);
  const file = useRef<HTMLInputElement>(null);
  const fromFile = async (event: Event) => {
    const input = event.currentTarget as HTMLInputElement;
    const chosen = input.files?.[0];
    input.value = '';
    if (!chosen) return;
    onClose();
    await install(await chosen.text());
  };
  return (
    <Modal onClose={onClose} label="Create extension" class="ext-create">
      <h2>Create extension</h2>
      {way === null ? (
        <div class="ext-ways" role="list">
          <input ref={file} type="file" accept=".yaml,.yml" hidden onChange={(event) => void fromFile(event)} />
          <button
            class="ext-way"
            data-way="file"
            disabled={!admin}
            title={admin ? undefined : 'Installing a package takes admin, since it decides what the factory runs'}
            onClick={() => file.current?.click()}
          >
            <strong>From a file</strong>
            <span class="faint">Install a package you have, from its extension.yaml.{admin ? '' : ' Installing takes admin.'}</span>
          </button>
          <button class="ext-way" data-way="agent" onClick={() => setWay('agent')}>
            <strong>With an agent</strong>
            <span class="faint">Open a channel with an agent of this factory, which makes one with you; the conductor says how.</span>
          </button>
        </div>
      ) : (
        <WithAgent onClose={onClose} />
      )}
    </Modal>
  );
}

/** The extension to be, and the agent to make it with: one of the factory's that is running. */
function WithAgent({ onClose }: { onClose: () => void }) {
  const running = agents.value.filter((slot) => slot.active);
  const [name, setName] = useState('');
  const [agent, setAgent] = useState(running[0]?.name ?? '');
  const [busy, setBusy] = useState(false);
  const input = useFocus<HTMLInputElement>();
  // In the workspace the side panel is of, where it is of one; else the daemon puts it in the usual one.
  const workspace = held.value.kind === 'space' ? held.value.id : undefined;
  const submit = async (event: Event) => {
    event.preventDefault();
    if (busy || !name.trim() || !agent) return;
    setBusy(true);
    const channel = await attempt(() => call<Channel>('POST', '/packages/create', { name, agent, workspace }));
    setBusy(false);
    if (!channel) return;
    onClose();
    toast(`#${channel.name} is open, with ${agent} and the conductor.`);
    openTab({ kind: 'channel', id: channel.id });
  };
  if (running.length === 0)
    return (
      <div class="stack">
        <p class="faint">No agent of this factory is running to make it with. Add one under Members, or install a package from a file.</p>
        <div class="row" style="justify-content:flex-end">
          <button onClick={onClose}>Close</button>
        </div>
      </div>
    );
  return (
    <form class="stack ext-with" onSubmit={submit}>
      <label>
        Extension name
        <input ref={input} required value={name} placeholder="tracker" onInput={(event) => setName(event.currentTarget.value)} />
      </label>
      <label>
        Agent
        <select value={agent} onChange={(event) => setAgent(event.currentTarget.value)}>
          {running.map((slot) => (
            <option key={slot.name} value={slot.name}>
              {slot.name}
            </option>
          ))}
        </select>
      </label>
      <p class="faint" style="margin:0">A channel opens with you, {agent || 'the agent'} and the conductor, who says how an extension is made.</p>
      <div class="row" style="justify-content:flex-end">
        <button type="button" onClick={onClose}>
          Cancel
        </button>
        <button class="primary" type="submit" disabled={busy}>
          Open channel
        </button>
      </div>
    </form>
  );
}
