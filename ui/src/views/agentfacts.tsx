// An agent's details as the Tools panel beside a channel reads them (Runs
// on, Approval mode, Sees, Works on, The web, Made from, Added), each changed where it is
// shown by whoever may change it (`changeable` in `agentchanged.ts`): its
// line is pressed, what it is to be is chosen in its place, and the change
// asks once, in a dialog that says what it does (`runsOnSaid` and the rest),
// before anything is sent. To anyone else they are words.
//
// What is sent is what the drawer's setup sends (`agentedit.tsx`): an agent
// added by hand is applied again with all of its setup as it stands and the
// one thing changed (`POST /api/agents`), and its project is moved alone
// (`PATCH /api/agents/<name>`). The daemon holds every rule, and what it
// refuses is its sentence, said in the dialog.

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api, call } from '../api.ts';
import type { Fields, GraphParam, Model, Slot } from '../api.ts';
import { changeable, maySaid, runsOnSaid, wallSaid, webSaid, worksInCalled, worksInSaid, worksOnSaid } from '../agentchanged.ts';
import type { Fact, RunsOn } from '../agentchanged.ts';
import { bodyOf, closedOf, OWN_PARAMS, setupOf, writtenOf } from '../agentedit.ts';
import type { Written } from '../agentedit.ts';
import { movedSaid } from '../agentmoved.ts';
import { answered, startOf, written as writtenAs } from '../applyasked.ts';
import { isExternal } from '../external.ts';
import { activatesSaid } from '../activated.ts';
import { agents, collections, me, permissionModes, projectName, providers, refreshAgents, toast } from '../store.ts';
import { Modal } from '../ui.tsx';
import { when } from '../util.ts';
import type { MadeFrom } from '../templates.ts';
import { ModelPicker, modeAbout, modeOf, modesOf } from './addagent.tsx';
import { AboutMark } from './aboutmark.tsx';
import { offeredProjects, showSetup } from './agentedit.tsx';
import type { Listed } from './agentedit.tsx';
import { said as modelSaidOf, Sees } from './who.tsx';
import { modelOrDefault } from '../modelsaid.ts';

/** What a line is to be, as it is chosen in its place. */
interface Draft {
  adapter: string;
  model: string;
  mode: string;
  wall: boolean;
  web: boolean;
  project: string;
  /** Where it works being of no project. */
  works: string;
}

const draftOf = (slot: Listed): Draft => ({
  adapter: slot.adapter,
  model: slot.model ?? '',
  mode: slot.permission_mode,
  wall: slot.wall ?? true,
  web: slot.web ?? false,
  project: slot.project ?? '',
  works: slot.works ?? 'own',
});

/** What each line is called where a change of it is asked about, of the agent called `name` (`it`, to be pressed). */
const called = (fact: Fact, name: string) =>
  ({ runs: `what ${name} runs on`, may: `what ${name} may do`, sees: `what ${name} sees`, works: `where ${name} works`, web: `whether ${name} uses the web` })[fact];

/** What a fork of its text takes beside what is said here, read from the instance it is applied as; `null` until read, `'unread'` where it could not be. */
function useMore(slot: Listed): { params: GraphParam[]; known: Fields } | null | 'unread' {
  const [more, setMore] = useState<{ params: GraphParam[]; known: Fields } | null | 'unread'>(null);
  useEffect(() => {
    if (!slot.instance) return setMore({ params: [], known: {} });
    let left = false;
    setMore(null);
    api
      .instance(slot.instance)
      .then((detail) => !left && setMore({ params: (detail.graph?.params ?? []).filter((param) => !OWN_PARAMS.includes(param.name)), known: detail.instance.params }))
      .catch(() => !left && setMore('unread'));
    return () => {
      left = true;
    };
  }, [slot.instance]);
  return more;
}

/** The models a program lists, by their ids, to say a chosen one by its name. */
function useListed(adapter: string): Model[] {
  const [models, setModels] = useState<Model[]>([]);
  useEffect(() => {
    const provider = providers.value.find((one) => one.name === adapter);
    setModels([]);
    if (!provider || provider.models === 'none' || !provider.available) return;
    let left = false;
    api.models(adapter, false).then((listed) => !left && setModels(listed), () => undefined);
    return () => {
      left = true;
    };
  }, [adapter]);
  return models;
}

const titleOf = (adapter: string) => providers.value.find((one) => one.name === adapter)?.title ?? adapter;
const builtin = (adapter: string) => providers.value.find((one) => one.name === adapter)?.kind === 'builtin';

/** An agent's details, each changed in its place by whoever may. */
export function AgentFacts({ slot: kept }: { slot: Slot }) {
  const slot = kept as Listed;
  const principal = me.value?.principal;
  const tables = (collections.value[slot.project ?? ''] ?? []).map((one) => one.name);
  const setup = setupOf(slot, tables, isExternal(slot));
  const closed = principal ? closedOf(slot, setup, { kind: principal.kind, id: principal.id, scopes: principal.scopes }) : null;
  const open = closed && principal ? changeable(slot, setup, closed, principal.scopes) : new Set<Fact>();
  const [editing, setEditing] = useState<Fact | null>(null);
  const [draft, setDraft] = useState<Draft>(() => draftOf(slot));
  const [asking, setAsking] = useState(false);
  const more = useMore(slot);
  const listed = useListed(draft.adapter);
  const provider = providers.value.find((one) => one.name === slot.adapter);
  const model = modelSaidOf(slot);
  const may = permissionModes.value.find((mode) => mode.name === slot.permission_mode);
  // Its mode as its program calls it (card 918), where its program says its own.
  const held = modesOf(slot.adapter).find((mode) => mode.name === slot.permission_mode);
  const own = provider?.kind === 'builtin';

  const edit = (fact: Fact) => {
    setDraft(draftOf(slot));
    setEditing(fact);
  };
  const done = () => {
    setEditing(null);
    setAsking(false);
  };
  // A line whoever reads it may change is pressed to change it; to anyone else it is words.
  const line = (fact: Fact, words: ComponentChildren) =>
    open.has(fact) ? (
      <button type="button" class="ghost fact-line" data-fact={fact} aria-label={`Change ${called(fact, 'it')}`} title="Change it" onClick={() => edit(fact)}>
        {words}
      </button>
    ) : (
      words
    );
  const changed = editing !== null && differs(editing, draft, slot);

  return (
    <>
      <dl class="context-facts agent-facts">
        <dt>Runs on</dt>
        <dd>
          {editing === 'runs' ? (
            <Editing fact="runs" changed={changed} asking={asking} onAsk={() => setAsking(true)} onCancel={done}>
              <label>
                Its program
                <select value={draft.adapter} onChange={(event) => setDraft({ ...draft, adapter: event.currentTarget.value, model: modelOn(event.currentTarget.value, slot) })}>
                  {providers.value.map((option) => (
                    <option key={option.name} value={option.name}>
                      {option.title}
                      {option.available ? '' : ' (its program is not installed here)'}
                    </option>
                  ))}
                </select>
              </label>
              {(() => {
                const chosen = providers.value.find((one) => one.name === draft.adapter);
                return chosen && chosen.kind !== 'builtin' ? <ModelPicker key={chosen.name} provider={chosen} value={draft.model} onChange={(next) => setDraft((now) => ({ ...now, model: next }))} fresh={draft.adapter !== slot.adapter} /> : null;
              })()}
            </Editing>
          ) : (
            line(
              'runs',
              <>
                {provider?.title ?? slot.adapter}
                {(model || !own) && <span class="muted"> · {modelOrDefault(model)}</span>}
              </>,
            )
          )}
        </dd>
        <dt>
          Approval mode, set by {provider?.title ?? slot.adapter}
          <AboutMark about={modeAbout(provider?.title ?? slot.adapter)} />
        </dt>
        <dd>
          {editing === 'may' ? (
            <Editing fact="may" changed={changed} asking={asking} onAsk={() => setAsking(true)} onCancel={done}>
              <select aria-label={`Approval mode, set by ${provider?.title ?? slot.adapter}`} value={draft.mode} onChange={(event) => setDraft({ ...draft, mode: event.currentTarget.value })}>
                {modesOf(slot.adapter).map((one) => (
                  <option key={one.name} value={one.name} disabled={one.name === 'full' && !!closed?.full && slot.permission_mode !== 'full'} title={one.name === 'full' ? (closed?.full ?? undefined) : undefined}>
                    {one.called}: {one.means}
                  </option>
                ))}
              </select>
            </Editing>
          ) : (
            line(
              'may',
              <>
                {held?.called ?? slot.permission_mode}
                {(held ?? may) && <span class="muted">: {(held ?? may)!.means}</span>}
              </>,
            )
          )}
        </dd>
        {editing === 'sees' ? (
          <>
            <dt>Sees</dt>
            <dd>
              <Editing fact="sees" changed={changed} asking={asking} onAsk={() => setAsking(true)} onCancel={done}>
                <select aria-label="What its program sees of this device" value={draft.wall ? 'wall' : 'none'} onChange={(event) => setDraft({ ...draft, wall: event.currentTarget.value === 'wall' })}>
                  <option value="wall">Behind a wall: its work and a home of its own</option>
                  <option value="none" disabled={!!closed?.device && slot.wall !== false} title={closed?.device ?? undefined}>
                    No wall: this device, as whoever runs the daemon
                  </option>
                </select>
              </Editing>
            </dd>
          </>
        ) : (
          <Sees slot={slot} builtin={own} pressed={open.has('sees') ? () => edit('sees') : undefined} />
        )}
        {(slot.project || open.has('works') || (slot.works && !isExternal(slot))) && (
          <>
            <dt>Works on</dt>
            <dd>
              {editing === 'works' ? (
                <Editing fact="works" changed={changed} asking={asking} onAsk={() => setAsking(true)} onCancel={done}>
                  <select aria-label="The project it works in" value={draft.project} onChange={(event) => setDraft({ ...draft, project: event.currentTarget.value })}>
                    <option value="">No project</option>
                    {offeredProjects(slot.project).map((one) => (
                      <option key={one.id} value={one.id}>
                        {one.name}
                      </option>
                    ))}
                  </select>
                  {draft.project === '' && !isExternal(slot) && (
                    <select aria-label="Where it works, being of no project" value={draft.works} onChange={(event) => setDraft({ ...draft, works: event.currentTarget.value })}>
                      <option value="asked">where it is asked: the project of what each piece of work is about</option>
                      <option value="own">its own folder, whatever it is asked about</option>
                    </select>
                  )}
                </Editing>
              ) : (
                line('works', slot.project ? projectName(slot.project) : <span class="muted">no project{slot.works && !isExternal(slot) ? ` · ${worksInCalled(slot.works)}` : ''}</span>)
              )}
            </dd>
          </>
        )}
        {slot.web !== undefined && !own && (
          <>
            <dt>The web</dt>
            <dd>
              {editing === 'web' ? (
                <Editing fact="web" changed={changed} asking={asking} onAsk={() => setAsking(true)} onCancel={done}>
                  <select aria-label="Whether it may use the web unasked" value={draft.web ? 'yes' : 'no'} onChange={(event) => setDraft({ ...draft, web: event.currentTarget.value === 'yes' })}>
                    <option value="yes" disabled={!!closed?.device && !slot.web} title={closed?.device ?? undefined}>
                      may use it: its program searches and fetches unasked
                    </option>
                    <option value="no">no: its program is not let search or fetch</option>
                  </select>
                </Editing>
              ) : (
                line(
                  'web',
                  <>
                    {slot.web ? 'may use it' : 'no'}
                    <span class="muted">: {slot.web ? 'its program searches and fetches unasked' : 'its program is not let search or fetch'}</span>
                  </>,
                )
              )}
            </dd>
          </>
        )}
        {slot.activates && (
          <>
            <dt>Activates</dt>
            <dd class="agent-activates">{activatesSaid(slot.activates)}</dd>
          </>
        )}
        {(slot as Slot & MadeFrom).template && (
          <>
            <dt>Made from</dt>
            <dd class="agent-made-from">{(slot as Slot & MadeFrom).template}</dd>
          </>
        )}
        <dt>Added</dt>
        <dd class="muted">{when(slot.created)}</dd>
      </dl>
      {setup.kind === 'row' && closed && !closed.all && (
        <p class="faint agent-facts-row">
          Its settings are its fleet row’s ({setup.record} of {setup.table}), changed in{' '}
          <button type="button" class="ghost fact-to-setup" onClick={() => showSetup(slot.name)}>
            its setup
          </button>
          .
        </p>
      )}
      {asking && editing && <Asked slot={slot} fact={editing} draft={draft} more={more} listed={listed} onClose={() => setAsking(false)} onDone={done} />}
    </>
  );
}

/** The model to start from on `adapter`: the agent's own on its own program, put back as it was; none yet on another. */
const modelOn = (adapter: string, slot: Listed) => (adapter === slot.adapter ? (slot.model ?? '') : '');

/** Whether what is chosen for `fact` is other than what the agent has. */
function differs(fact: Fact, draft: Draft, slot: Listed): boolean {
  const now = draftOf(slot);
  if (fact === 'runs') return draft.adapter !== now.adapter || draft.model !== now.model;
  if (fact === 'may') return draft.mode !== now.mode;
  if (fact === 'sees') return draft.wall !== now.wall;
  if (fact === 'web') return draft.web !== now.web;
  return draft.project !== now.project || (draft.project === '' && draft.works !== now.works);
}

/**
 * A line being changed in its place: what it is to be, and Change… to be
 * asked about it, or Cancel. Escape cancels it where the keyboard is in it,
 * or is nowhere, as it is just after the question it asked is put away.
 */
function Editing({ fact, changed, asking, onAsk, onCancel, children }: { fact: Fact; changed: boolean; asking: boolean; onAsk: () => void; onCancel: () => void; children: ComponentChildren }) {
  const form = useRef<HTMLFormElement>(null);
  // Listened for as it is drawn, not after it is painted: Escape pressed again at once, as the question goes, is heard.
  useLayoutEffect(() => {
    if (asking) return;
    const onKey = (event: KeyboardEvent) => {
      const at = document.activeElement;
      if (event.key !== 'Escape' || event.defaultPrevented || !(at === null || at === document.body || form.current?.contains(at))) return;
      event.preventDefault();
      event.stopPropagation();
      onCancel();
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [asking, onCancel]);
  return (
    <form
      ref={form}
      class="stack fact-edit"
      data-fact={fact}
      onSubmit={(event) => {
        event.preventDefault();
        if (changed) onAsk();
      }}
    >
      {children}
      <div class="row fact-edit-foot">
        <button type="button" onClick={onCancel}>
          Cancel
        </button>
        <button type="submit" class="primary" disabled={!changed} title={changed ? undefined : 'Nothing is changed yet.'}>
          Change…
        </button>
      </div>
    </form>
  );
}

/** What a model is called by the list its program gave, else as it was typed; nothing where none is named. */
const calledBy = (listed: Model[], id: string) => (id ? listed.find((one) => one.id === id)?.label || id : null);

/** The one question a change asks: what it does, as the daemon does it; answered, it is sent, and what the daemon refuses is said here. */
function Asked(props: { slot: Listed; fact: Fact; draft: Draft; more: ReturnType<typeof useMore>; listed: Model[]; onClose: () => void; onDone: () => void }) {
  const { slot, fact, draft, more, listed } = props;
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const full = slot.permission_mode === 'full';
  const said = (() => {
    if (fact === 'runs') {
      const from: RunsOn = { program: titleOf(slot.adapter), model: modelSaidOf(slot) };
      const to: RunsOn = { program: titleOf(draft.adapter), model: builtin(draft.adapter) ? null : calledBy(listed, draft.model) };
      const mode = modeOf(draft.adapter, slot.permission_mode);
      const means = permissionModes.value.find((one) => one.name === mode)?.means ?? '';
      return runsOnSaid(slot.name, from, to, { from: slot.permission_mode, to: mode, means }, builtin(draft.adapter));
    }
    if (fact === 'may') return maySaid(draft.mode, permissionModes.value.find((one) => one.name === draft.mode)?.means ?? '', slot.wall !== false);
    if (fact === 'sees') return wallSaid(draft.wall, full, wallsHeld());
    if (fact === 'web') return webSaid(draft.web, full);
    const moved = (slot.project ?? '') !== draft.project;
    const where = moved ? worksOnSaid(slot.project ? projectName(slot.project) : null, draft.project ? projectName(draft.project) : null, slot.active) : [];
    return draft.project === '' && draft.works !== (slot.works ?? 'own') ? [...where, worksInSaid(draft.works)] : where;
  })();
  // Applied again, one that is stopped is brought in (`stoppedSaid`, as its setup says); a move leaves it stopped.
  if (!slot.active && fact !== 'works') said.push('It is stopped: changed here, it is brought in again.');
  const loaded = more !== null && more !== 'unread' ? more : null;
  // A move sends its project alone; anything else, all of its setup, which waits for what its text takes beside.
  const ready = fact === 'works' || loaded !== null;
  const send = async () => {
    if (busy || !ready) return;
    setBusy(true);
    setError('');
    try {
      if (fact === 'works') {
        if ((slot.project ?? '') !== draft.project) {
          await call<Slot>('PATCH', `/agents/${encodeURIComponent(slot.name)}`, { project: draft.project || null });
          toast(movedSaid(slot.name, draft.project ? projectName(draft.project) : null));
        }
        // Where one of no project works is its setup's, said alone: the rest of it stays as it is.
        if (draft.project === '' && draft.works !== (slot.works ?? 'own')) {
          await call<Slot>('POST', '/agents', { name: slot.name, works: draft.works });
          toast(`${slot.name} ${worksInCalled(draft.works)} from its next piece of work.`);
        }
      } else if (loaded) {
        const knownMore = Object.fromEntries(loaded.params.map((param) => [param.name, writtenAs(startOf(param, loaded.known))]));
        const start = writtenOf(slot, knownMore);
        const next: Written = { ...start, adapter: draft.adapter, model: draft.model, permission: modeOf(draft.adapter, draft.mode), wall: draft.wall, web: draft.web };
        if (fact === 'runs' && draft.adapter !== slot.adapter) next.permission = modeOf(draft.adapter, slot.permission_mode);
        const told = answered(loaded.params, next.more);
        if ('wrong' in told) throw new Error(told.wrong);
        const answer = await call<Slot & { said?: string }>('POST', '/agents', bodyOf(slot.name, next, told.values));
        toast(answer.said ?? `${slot.name} is changed from its next turn.`);
      }
      await refreshAgents();
      props.onDone();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };
  return (
    <Modal onClose={props.onClose}>
      <div class="stack fact-asked" data-fact={fact}>
        <h2>Change {called(fact, slot.name)}?</h2>
        {said.map((one) => (
          <p key={one} class="fact-asked-said">
            {one}
          </p>
        ))}
        {more === 'unread' && fact !== 'works' && <p class="error-text">Its setup could not be read, so nothing of it is changed here: change it in its setup.</p>}
        {error && <p class="error-text">{error}</p>}
        <div class="row modal-foot">
          <button type="button" onClick={props.onClose}>
            Cancel
          </button>
          <button type="button" class="primary" disabled={busy || !ready} onClick={() => void send()}>
            Change it
          </button>
        </div>
      </div>
    </Modal>
  );
}

/** Whether this factory holds walls, as what it says an agent with a wall sees tells; nothing where none has one. */
function wallsHeld(): boolean | null {
  const walled = agents.value.find((one) => one.wall !== false && one.sees);
  return walled?.sees ? walled.sees.walled : null;
}
