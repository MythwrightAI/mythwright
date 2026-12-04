// A conductor's page, as a member is read about (`seen.tsx`'s
// `readAbout`, from the Bots tab's Conductors and from a conductor's row
// in Activity's Processes): its name and the channels it speaks in; its
// process and Apply again (for whoever may run blueprints); what it looks
// after, each with how it stands and what was decided of it; what of its
// project nothing looks after; what failed and is not decided yet
// (normally nothing); what failed on its first run and what failed before
// it was looked after, each with the command that applies it again as
// whoever runs it; and what it did lately (the factory's bot's history,
// held to its project, `doneBy`).
//
// Read once (`GET /api/conductors/{project}`) and again, once for many,
// as the stream says something of a process (taken up, told, let be,
// taken over, started, ended, labelled), never on a timer.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { actorNamed } from '../actornamed.ts';
import { againCommand, conductorActor, decidedSaid, doneBy, FACTORY, unversioned } from '../conductors.ts';
import type { ConductorRead, Looked } from '../conductors.ts';
import { coalesce } from '../events.ts';
import { covers } from '../holds.ts';
import { hashed } from '../kept.ts';
import { attempt, channels, drawer, me, openTab, projectName, toast } from '../store.ts';
import { Badge, useEvents } from '../ui.tsx';
import { ago } from '../util.ts';
import { BotDone } from './botdone.tsx';
import { copy } from './pagehead.tsx';

/** What is heard that may change what a conductor looks after or what of its project failed. */
const HEARD = ['process.*', 'instance.started', 'instance.finished', 'instance.updated', 'instance.labelled'];

/** Opens the page of the conductor of `place` in the drawer, wherever it is asked for (a channel's Tools panel reads it there too). */
export function showConductor(place: string, name: string): void {
  drawer.value = { title: name, body: () => <ConductorSeen key={place} place={place} name={name} /> };
}

/** The page of the conductor of `place`: a project's id, or `@` for the factory's. */
export function ConductorSeen({ place, name }: { place: string; name: string }) {
  const [read, setRead] = useState<ConductorRead | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const reload = useMemo(
    () =>
      coalesce(
        () =>
          void api.conductor(place).then(
            (got) => (setRead(got), setFailed(null)),
            (err: unknown) => setFailed(err instanceof Error ? err.message : String(err)),
          ),
        200,
      ),
    [place],
  );
  useEffect(reload, [reload]);
  // Of its project, or of none for the factory's; what says no project may still be of it (a project's conductor is looked after by the factory's).
  useEvents(HEARD, (event) => {
    const of = event.data?.project;
    if (of === undefined || of === null || of === place || place === FACTORY || event.data?.conductor === read?.process?.id) reload();
  }, [reload, place, read?.process?.id], reload);
  const actor = conductorActor(place);
  const called = actorNamed(actor) ?? name;
  const factory = place === FACTORY;
  const speaks = factory ? [] : channels.value.filter((one) => !one.archived && one.project === place && one.members.some((member) => member.actor === actor));
  const runs = covers(me.value?.principal.scopes ?? [], 'blueprints:run');
  const again = async () => {
    const done = await attempt(() => api.applyConductor(place));
    if (done) toast(done.created ? `${called} was applied again: it runs as ${done.process}.` : `${called} was applied again, as it is.`);
    reload();
  };
  const all = read ? [...read.looks_after, ...read.unlooked, ...read.undecided, ...read.failed_first, ...read.failed_before] : [];
  return (
    <div class="context-about conductor-page" data-place={place}>
      <div class="row">
        <strong class="context-card-title">{called}</strong>
        <span class="grow" />
        <span class="faint">conductor</span>
      </div>
      <p class="muted">
        {factory
          ? "The factory's conductor: it looks after each resource group's conductor and what was applied for no resource group, and tells of what of those fails."
          : `${projectName(place)}'s conductor: it looks after what runs for the resource group, and tells of what of it fails in its channel and to whoever applied it.`}
      </p>
      {speaks.length > 0 && (
        <p class="conductor-channels">
          <span class="muted">Speaks in </span>
          {speaks.map((one) => (
            <button key={one.id} type="button" class="link" onClick={() => openTab({ kind: 'channel', id: one.id })}>
              {hashed(one)}
            </button>
          ))}
        </p>
      )}
      {failed && <p class="error-text conductor-failed">{failed}</p>}
      {!read && !failed && <p class="faint">Reading</p>}
      {read && (
        <>
          <div class="row conductor-process">
            {read.process ? (
              <>
                <Badge status={read.process.status} />
                <button type="button" class="link" onClick={() => openTab({ kind: 'instance', id: read.process!.id })}>
                  <code>{read.process.id}</code>
                </button>
                <span class="faint">updated {ago(read.process.updated)}</span>
              </>
            ) : (
              <span class="muted">Nothing runs it now.</span>
            )}
            <span class="grow" />
            {runs && (
              <button type="button" class="conductor-again" onClick={() => void again()}>
                Apply again
              </button>
            )}
          </div>
          <Listed head="What it looks after" kind="looks-after" ones={read.looks_after} all={all} none="Nothing yet." />
          {read.unlooked.length > 0 && <Listed head="What nothing looks after" kind="unlooked" ones={read.unlooked} all={all} none="" />}
          <Listed head="Undecided" kind="undecided" ones={read.undecided} all={all} none="Nothing waits to be decided." said="failed; not decided yet" />
          <Listed head="Failed on its first run" kind="failed-first" ones={read.failed_first} all={all} none="Nothing." said="failed on its first run" again />
          <Listed head="Failed before it was looked after" kind="failed-before" ones={read.failed_before} all={all} none="Nothing." said="failed before it was looked after" again />
        </>
      )}
      <h3>What it did lately</h3>
      <BotDone only={(lines) => doneBy(lines, place, (id) => channelProject(id))} />
    </div>
  );
}

/** The project of a channel the reader knows: none where it is no project's, `undefined` where it is not known. */
function channelProject(id: string): string | null | undefined {
  const channel = channels.value.find((one) => one.id === id);
  return channel ? channel.project : undefined;
}

/** A list of processes under a head: each with how it stands and what was decided, pressed to open it; and, of what failed, how it is applied again. */
function Listed({ head, kind, ones, all, none, said, again }: { head: string; kind: string; ones: Looked[]; all: Looked[]; none: string; said?: string; again?: boolean }) {
  return (
    <section class="conductor-list" data-list={kind} aria-label={head}>
      <h3>
        {head} <span class="faint">{ones.length > 0 ? ones.length : ''}</span>
      </h3>
      {ones.length === 0 ? (
        none && <p class="faint">{none}</p>
      ) : (
        <ul>
          {ones.map((one) => {
            // What the list is says what was decided of each in it; what it looks after says its own, where it failed.
            const decided = said ?? decidedSaid({ ...one, parent: null }, all) ?? '';
            return (
              <li key={one.id} class="conductor-line" data-process={one.id}>
                <button type="button" class="context-row conductor-open" title={`Open ${one.id}`} onClick={() => openTab({ kind: 'instance', id: one.id })}>
                  <Badge status={one.status} />
                  <strong class="truncate">{unversioned(one.blueprint)}</strong>
                  {one.key && one.key !== unversioned(one.blueprint) && <span class="faint truncate">{one.key}</span>}
                  {decided && <span class="muted conductor-decided">{decided}</span>}
                  <span class="faint conductor-when">{ago(one.updated)}</span>
                </button>
                {again && (
                  <button type="button" class="ghost conductor-command" title="Copy the command that applies it again, as you" onClick={() => void copy(againCommand(one.id), 'The command is copied: run it in a terminal to apply it again, as you.')}>
                    <code>{againCommand(one.id)}</code>
                  </button>
                )}
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
