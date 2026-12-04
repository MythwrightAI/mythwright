// Settings → Notifications: each kind of notice that can ring the bell,
// in two lists, what rings unless one says otherwise (the factory's own
// news, a failed deployment, a message that names you) and what rings only
// once chosen (the work's news: card moves, merges, what one follows, off
// as it ships since card 760), and
// whether it rings for whoever is signed in, everywhere or in one project,
// and, for whoever manages that project, whether it rings for everybody of
// it. A person's own word stands over the project's, and the project's over
// the kind's. Read once, and again as what is said of a kind or a choice
// comes (`inbox.kind`, `inbox.chosen`): nothing is looked for on a timer.

import { useEffect, useState } from 'preact/hooks';
import type { RefObject } from 'preact';
import { covers } from '../holds.ts';
import { choiceSaid, kindsListed, noticesApi } from '../noticed.ts';
import type { Kind } from '../noticed.ts';
import { attempt, me, projects } from '../store.ts';
import { useEvents } from '../ui.tsx';

/** One kind: what it is called, where it is said from, and its switches. */
function KindLine({ kind, project, manages, changed }: { kind: Kind; project: string; manages: boolean; changed: () => void }) {
  const choose = (told: boolean | null, whole = false) => void attempt(() => noticesApi.choose(kind.kind, told, project || undefined, whole)).then(changed);
  const whole = kind.project ?? kind.told;
  return (
    <li class="notice-kind" data-kind={kind.kind}>
      <span class="notice-kind-said grow">
        <span class="notice-kind-label">{kind.label}</span>
        <span class="faint notice-kind-from truncate">{kind.topic ? `from ${kind.topic}` : 'the inbox’s own lines'}</span>
      </span>
      <label class="notice-kind-switch" title={choiceSaid(kind)}>
        <input type="checkbox" aria-label={`${kind.label}: rings for you`} checked={kind.told_now} onChange={(event) => choose(event.currentTarget.checked)} />
        <span class="faint">{kind.mine !== null ? 'Yours' : 'Usual'}</span>
      </label>
      {kind.mine !== null && (
        <button type="button" class="ghost notice-kind-usual" onClick={() => choose(null)}>
          As usual
        </button>
      )}
      {project && manages && (
        <label class="notice-kind-switch">
          <input type="checkbox" aria-label={`${kind.label}: rings for everybody of the resource group`} checked={whole} onChange={(event) => choose(event.currentTarget.checked, true)} />
          <span class="faint">Everybody</span>
        </label>
      )}
    </li>
  );
}

export function NoticesPanel({ at }: { at?: RefObject<HTMLDivElement | null> }) {
  const scopes = me.value?.principal.scopes ?? [];
  const [project, setProject] = useState('');
  const [kinds, setKinds] = useState<Kind[] | null>(null);
  const read = () => void noticesApi.kinds(project || undefined).then((read) => setKinds(kindsListed(read.kinds)), () => undefined);
  useEffect(read, [project]);
  useEvents(['inbox.kind', 'inbox.chosen'], read, [project], read);
  if (!covers(scopes, 'inbox:read')) return null;
  const manages = covers(scopes, 'projects:write');
  return (
    <div class="panel notices-panel" ref={at}>
      <div class="panel-head">
        <h2>Notifications</h2>
        <span class="muted grow">what rings your bell; what waits on you is in your inbox whatever this says</span>
      </div>
      <div class="stack" style="gap:8px;padding:12px 16px">
        <label class="row notices-where">
          <span class="faint">In</span>
          <select aria-label="Where these choices hold" value={project} onChange={(event) => setProject(event.currentTarget.value)}>
            <option value="">Every resource group</option>
            {projects.value.map((one) => (
              <option key={one.id} value={one.id}>
                {one.name}
              </option>
            ))}
          </select>
        </label>
        {kinds === null ? (
          <span class="faint">Reading it</span>
        ) : (
          <>
            <h3 class="notice-kinds-head">Rings unless you turn it off</h3>
            <ul class="notice-kinds notice-kinds-on">
              {kinds
                .filter((kind) => kind.told)
                .map((kind) => (
                  <KindLine key={kind.kind} kind={kind} project={project} manages={manages} changed={read} />
                ))}
            </ul>
            <h3 class="notice-kinds-head">Choose what else rings</h3>
            <span class="faint notice-kinds-else">Card moves, merges, pages you follow: each is off until you turn it on.</span>
            <ul class="notice-kinds notice-kinds-off">
              {kinds
                .filter((kind) => !kind.told)
                .map((kind) => (
                  <KindLine key={kind.kind} kind={kind} project={project} manages={manages} changed={read} />
                ))}
            </ul>
          </>
        )}
        <span class="faint">You are never told what you did yourself, nor of what you may not read. Everybody: for everybody of the resource group, where they did not choose themselves.</span>
      </div>
    </div>
  );
}
