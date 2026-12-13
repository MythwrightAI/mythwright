// Settings › Credentials, of the workspace the side panel is of (card 1058, decision 0019): what agents and scripts sign
// in with, listed by the daemon as the workspace asked of has them (an agent by its project, a key for scripts by the
// workspace it was made in, one from before by the project its scopes name) and, under a small Factory heading, what is
// of no project, which every workspace lists. A key made here is made in this workspace. Nothing is held back in the
// client: the route answers this workspace's alone.

import { toClipboard } from '../clipboard.ts';
import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { Credential } from '../api.ts';
import { spaceAsked } from '../spaced.ts';
import { attempt, meta, toast } from '../store.ts';
import { holdToken } from '../trysent.ts';
import { Badge, Field, useEvents } from '../ui.tsx';
import { ago } from '../util.ts';
import { Cardable } from './cardable.tsx';
import { KeyActs } from './keyrevoked.tsx';

/** A credential as a workspace's list says it: whether it is the factory's. */
type Listed = Credential & { factory?: boolean };

const asked = (space: string | null) => `/credentials${space ? `?workspace=${encodeURIComponent(space)}` : ''}`;

export function CredentialsPanel() {
  const space = spaceAsked();
  const [keys, setKeys] = useState<Listed[]>([]);
  // The workspace the daemon answered of, said on the panel: none where it answered every one's.
  const [of, setOf] = useState('');
  const [issued, setIssued] = useState('');
  // What the key just made holds, as the daemon said.
  const [held, setHeld] = useState<string[]>([]);
  const reload = () =>
    void call<{ credentials: Listed[]; workspace?: string }>('GET', asked(space)).then(
      (said) => (setKeys(said.credentials), setOf(said.workspace ?? '')),
      () => {},
    );
  useEffect(reload, [space]);
  useEvents(['identity.key.made', 'identity.key.revoked', 'agent.slot.*'], reload, [space]);
  const make = async () => {
    const answer = await attempt(() => call<{ token: string; id: string; name: string; scopes: string[] }>('POST', '/credentials', { name: 'script', ...(space ? { workspace: space } : {}) }));
    if (!answer) return;
    setIssued(answer.token);
    setHeld(answer.scopes ?? []);
    // The page holds it until it is closed, so that Try can send as it (`trysent.ts`); it is never kept.
    holdToken({ id: answer.id, name: answer.name, scopes: answer.scopes ?? [] }, answer.token);
    reload();
  };
  const live = keys.filter((key) => !key.revoked);
  const ours = live.filter((key) => !key.factory);
  const factory = live.filter((key) => key.factory);
  return (
    <div class="panel credentials-panel" data-workspace={of}>
      <div class="panel-head">
        <h2>Credentials</h2>
        <span class="muted grow">what agents and scripts sign in with</span>
        <button onClick={() => void make()}>Make a key for scripts</button>
      </div>
      {issued && (
        <div style="padding:10px 14px 0">
          <Field label="Copy this now: it is shown once and only its hash is kept">
            <code class="code-box" onClick={() => void toClipboard(issued).then(() => toast('Copied.'), () => toast('It could not be copied here: select it and copy it.', true))}>
              {issued}
            </code>
          </Field>
          {/* A key made here names no scopes, so it holds its maker's. */}
          <p class="faint" style="margin:6px 0 0;font-size:calc(12px * var(--size))">
            It can do what you can{held.length > 0 ? ` (${held.join(', ')})` : ''}. For one that can do less, name what it needs:{' '}
            <code>{meta.value?.cli} key ci --scope board:read</code>
          </p>
        </div>
      )}
      <Lines keys={ours} reload={reload} />
      {factory.length > 0 && (
        <>
          <h3 class="settings-factory faint" title="Of no project: listed in every workspace">
            Factory
          </h3>
          <Lines keys={factory} reload={reload} />
        </>
      )}
      {keys.some((key) => key.revoked) && (
        <p class="faint" style="padding:8px 14px">
          {keys.filter((key) => key.revoked).length} earlier credentials have been revoked and no longer work.
        </p>
      )}
    </div>
  );
}

function Lines({ keys, reload }: { keys: Listed[]; reload: () => void }) {
  return (
    <Cardable at={640}>
      <table>
        <thead>
          <tr>
            <th>Kind</th>
            <th>Speaks for</th>
            <th>Name</th>
            <th>Made</th>
            <th />
            <th />
          </tr>
        </thead>
        <tbody>
          {keys.map((key) => (
            <tr key={key.id} data-credential={key.name}>
              <td>{key.kind}</td>
              <td>
                <code>{key.subject}</code>
              </td>
              <td>{key.name}</td>
              <td class="muted">{ago(key.created)}</td>
              <td>
                <Badge status="active">in use</Badge>
              </td>
              <td class="key-line-acts">{key.kind === 'key' && <KeyActs credential={key} onChanged={reload} />}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </Cardable>
  );
}
