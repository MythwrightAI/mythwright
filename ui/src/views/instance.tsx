// One process (kept by the daemon as an instance): what the blueprint it
// runs says of itself and what its runs decided (`behaving.tsx`), there
// being no text to draw, and in the drawer what it was given and holds,
// its labels (changed there, `processlabels.tsx`), the conductor that
// looks after it and what was decided of it where it failed.

import { namesOf } from '../envsheld.ts';
import { underSaid } from '../projectenvs.ts';
import { useEffect, useMemo, useState } from 'preact/hooks';
import { api, ApiError } from '../api.ts';
import type { Instance, InstanceDetail } from '../api.ts';
import { coalesce } from '../events.ts';
import { decidedSaid } from '../conductors.ts';
import { noteOf } from '../noted.ts';
import { labelsOf } from '../processrows.ts';
import { tell } from '../running.ts';
import { drawer, openTab } from '../store.ts';
import { Badge, Empty, Field, useEvents } from '../ui.tsx';
import { ago, hasContent, show } from '../util.ts';
import { BlueprintInstance } from './behaving.tsx';
import { ProcessLabels } from './processlabels.tsx';
import { Running, WithRunning } from './running.tsx';
import { useKept } from './returned.tsx';
import { goneBy } from '../drawerkept.ts';

export function InstanceView({ id }: { id: string }) {
  const [detail, setDetail] = useKept<InstanceDetail | null>('instance.detail', null);
  const [missing, setMissing] = useState('');
  const reload = useMemo(
    () =>
      coalesce(
        () =>
          void api
            .instance(id)
            .then((read) => {
              // What was read says what this id and its children's are, wherever else they are written.
              for (const one of [read.instance, ...read.children]) tell(one.id, { blueprint: one.blueprint, key: one.key, project: one.project, name: one.process_name || undefined });
              setDetail(read);
            })
            .catch((err) => {
              if (err instanceof ApiError && err.status === 404) tell(id, 'gone');
              setMissing(err instanceof Error ? err.message : String(err));
            }),
        80,
      ),
    [id],
  );
  useEffect(reload, [reload]);
  useEvents('instance.*', (event) => (event.source?.instance === id || event.data?.parent === id) && reload(), [id]);
  // Its runs are said on its page: read again as one begins or ends.
  useEvents(['run.started', 'run.finished'], (event) => event.source?.instance === id && reload(), [id], reload);

  if (missing) return <Empty title="This process cannot be shown">{missing}</Empty>;
  if (!detail) return <div class="empty">Reading the process</div>;
  const { instance, children } = detail;
  const about = () => {
    drawer.value = { title: titleOf(instance), body: () => <Details instance={instance} children={children} />, gone: goneBy(() => api.instance(instance.id)) };
  };

  // Which environment it runs under, said in its head where its project has any or it runs under one.
  const under = underSaid(instance.environment, namesOf(instance.project).length > 0);
  const head = (
    <>
      <span class="faint truncate">
        {instance.key}
        {children.length ? ` · ${children.length} ${children.length === 1 ? 'child' : 'children'}` : ''}
        {under ? ` · ${under}` : ''}
      </span>
      <button onClick={about}>Details</button>
    </>
  );
  return (
    <BlueprintInstance instance={instance} meta={detail.blueprint ?? null} runs={detail.runs}>
      {head}
    </BlueprintInstance>
  );
}

// Called for what it does (card 901), then the blueprint it runs and its id.
const titleOf = (instance: Instance) => `${instance.process_name ? `${instance.process_name} · ` : ''}${instance.blueprint} (${instance.id})`;

/** What is said of a process in the drawer: how it stands, the whole of what its row says, and what it was given and holds. */
function Details({ instance, children }: { instance: Instance; children: Instance[] }) {
  // Red only for a failure: what it went on past is a warning (`noted.ts`).
  const note = noteOf(instance);
  return (
    <>
      <div class="row">
        <Badge status={instance.status} />
        <span class="muted">updated {ago(instance.updated)}</span>
      </div>
      {note && <pre class={`code-box said-whole ${note.is === 'failure' ? 'error-text' : 'warn-text'}`}>{note.says}</pre>}
      {decidedSaid(instance) && (
        <Field label="Decided">
          <span data-decided>{decidedSaid(instance)}</span>
        </Field>
      )}
      <Field label="Labels">
        <ProcessLabels id={instance.id} labels={labelsOf(instance)} />
      </Field>
      <Field label="Key">
        <code>{instance.key}</code>
      </Field>
      {instance.project && (
        <Field label="Project">
          <span>{instance.project}</span>
        </Field>
      )}
      {underSaid(instance.environment, namesOf(instance.project).length > 0) && (
        <Field label="Environment">
          <span data-under>{underSaid(instance.environment, namesOf(instance.project).length > 0)}</span>
        </Field>
      )}
      {instance.supervisor && (
        <Field label="Looked after by">
          <span>
            <Running id={instance.supervisor} />
          </span>
        </Field>
      )}
      {instance.parent && (
        <Field label="Started by">
          <span>
            <Running id={instance.parent} />
          </span>
        </Field>
      )}
      {hasContent(instance.params) && (
        <Field label="Parameters">
          <pre class="code-box">
            <WithRunning text={show(instance.params)} />
          </pre>
        </Field>
      )}
      {hasContent(instance.state) && (
        <Field label="State">
          <pre class="code-box">
            <WithRunning text={show(instance.state)} />
          </pre>
        </Field>
      )}
      {instance.holds.length > 0 && (
        <Field label="Holds">
          <div class="stack" style="gap:4px">
            {instance.holds.map((hold) => (
              <code key={hold}>{hold}</code>
            ))}
          </div>
        </Field>
      )}
      {children.length > 0 && (
        <Field label="Children">
          <div class="stack" style="gap:4px">
            {children.map((child) => (
              <button key={child.id} style="justify-content:flex-start" onClick={() => openTab({ kind: 'instance', id: child.id })}>
                <Badge status={child.status} />
                <span class="truncate">
                  {child.blueprint} · {child.key}
                </span>
              </button>
            ))}
          </div>
        </Field>
      )}
    </>
  );
}

/** The drawer, opened from where a process is listed: its details, read and followed while it is open. */
export function showDetails(instance: Instance): void {
  drawer.value = { title: titleOf(instance), body: () => <ReadDetails key={instance.id} id={instance.id} />, gone: goneBy(() => api.instance(instance.id)), page: { tab: { kind: 'instance', id: instance.id } } };
}

function ReadDetails({ id }: { id: string }) {
  const [detail, setDetail] = useState<InstanceDetail | null>(null);
  const [missing, setMissing] = useState('');
  const reload = useMemo(
    () =>
      coalesce(
        () =>
          void api
            .instance(id)
            .then(setDetail)
            .catch((err) => setMissing(err instanceof Error ? err.message : String(err))),
        80,
      ),
    [id],
  );
  useEffect(reload, [reload]);
  useEvents('instance.*', (event) => (event.source?.instance === id || event.data?.parent === id) && reload(), [id]);
  if (missing) return <Empty title="This process cannot be shown">{missing}</Empty>;
  if (!detail) return <div class="empty">Reading the process</div>;
  return <Details instance={detail.instance} children={detail.children} />;
}
