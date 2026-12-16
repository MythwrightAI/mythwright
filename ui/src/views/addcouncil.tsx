// Adding a council to a channel: the fourth kind the Add or invite channel
// member dialog offers. A council is several agents asked one thing,
// `@name <what to look at>`, and the one member of it in the channel: each
// seat answers its ballot in the council's room (`#shop-review-room`,
// `std/council` 6), and what they came to is said in the thread under the
// message. It is `std/council` applied to the channel; what is asked and
// said is `council.ts`. A council read about in the Tools panel says its
// settings in plain words, where its seats answer, and which of them are
// in the channel from before, each with Remove (`CouncilSeen`).

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api, call } from '../api.ts';
import type { Channel, Member } from '../api.ts';
import type { Bots } from '../bots.ts';
import { amongChecked, apartOf, appliedOf, lacks, pastSeats, PICKS, rolesOf, roomOf, seatableOf, seatSaid, seatsIn, seatsOf, settingsSaid, tablesOf, tablesOffered, WITHIN, withRole } from '../council.ts';
import type { CouncilForm, CouncilRoom, CouncilSettings, CouncilTables } from '../council.ts';
import { hashed } from '../kept.ts';
import { handleOf } from '../mentions.ts';
import { namesOf } from '../envsheld.ts';
import { applyClosed } from '../projectenvs.ts';
import { agents, channels, openTab, toast } from '../store.ts';
import { AddAgent } from './addagent.tsx';
import { RemoveAgent } from './keptdoor.tsx';
import { tableTab } from './relation.tsx';
import { showView } from '../viewshown.ts';
import { collections, refreshCollections } from '../tablesread.ts';
import { runsOn } from './who.tsx';

/** The agents a council of `channel` may seat: any that can work there, those in it first. */
function seatable(channel: Channel): string[] {
  const all = seatableOf(agents.value, channel.project);
  const inIt = new Set(channel.members.map((one) => one.actor));
  return [...all.filter((name) => inIt.has(`agent:${name}`)), ...all.filter((name) => !inIt.has(`agent:${name}`))];
}

export function AddCouncil({ channel, onClose, focus }: { channel: Channel; onClose: () => void; focus: boolean }) {
  const [form, setForm] = useState<CouncilForm>({ name: 'review', agents: [], mode: 'independent', outcome: 'verdict', blind: '' });
  const [wrong, setWrong] = useState('');
  const [busy, setBusy] = useState(false);
  // A new agent made from a template here, the council's form kept as it is until it is back (card 1076).
  const [making, setMaking] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  useLayoutEffect(() => {
    if (focus) input.current?.focus();
  }, []);
  const handle = handleOf(form.name);
  const taken = channel.members.some((one) => one.actor.endsWith(`:${handle}`) && !one.actor.startsWith('user:'));
  // A project's only environment is the daemon's to take; with several, one is chosen here.
  const names = namesOf(channel.project);
  const environments = names.length > 1 ? names : null;
  const [under, setUnder] = useState('');
  const lacking = lacks(form, handle, taken) ?? applyClosed(environments, under);
  const set = (more: Partial<CouncilForm>) => setForm({ ...form, ...more });
  const choices = seatable(channel);
  const roles = rolesOf(agents.value, choices);
  const submit = async (event: Event) => {
    event.preventDefault();
    if (busy || lacking) return;
    setBusy(true);
    setWrong('');
    try {
      await api.apply(appliedOf(form, channel, handle, environments ? under : undefined));
      toast(`${form.name.trim()} is joining ${hashed(channel)}. Write @${handle} and what to look at to ask it.`);
      onClose();
    } catch (err) {
      setWrong(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };
  if (making) {
    return (
      <div class="stack add-council-agent">
        <p class="muted">A new agent, to sit on the council once it is made. It is put in no channel.</p>
        <AddAgent onClose={() => setMaking(false)} />
      </div>
    );
  }
  return (
    <form class="stack add-council" onSubmit={(event) => void submit(event)}>
      <p class="muted">
        A council is several agents asked the same thing, and one member of this channel. Write @name and what to look at (a branch, a commit, a
        file): each seat answers a ballot of its own in the council’s room, and the council says what they came to in the thread under your
        message and tells you in your inbox.
      </p>
      <label>
        Name
        <input ref={input} required value={form.name} onInput={(event) => set({ name: event.currentTarget.value })} />
        {handle && <span class="muted">{taken ? `There is already an @${handle} in this channel.` : `People will ask it as @${handle}.`}</span>}
      </label>
      {environments && (
        <label>
          Environment
          <select required value={under} onChange={(event) => setUnder(event.currentTarget.value)}>
            <option value="" disabled>
              Choose an environment
            </option>
            {environments.map((name) => (
              <option key={name} value={name}>
                {name}
              </option>
            ))}
          </select>
        </label>
      )}
      <fieldset class="council-seats">
        <legend>Who sits on it</legend>
        {choices.length === 0 && <p class="faint">No agent can work here yet.</p>}
        {choices.map((name) => (
          <label key={name} class="row">
            <input
              type="checkbox"
              checked={form.agents.includes(name)}
              onChange={(event) => set({ agents: event.currentTarget.checked ? [...form.agents, name] : form.agents.filter((one) => one !== name) })}
            />
            <span>{name}</span>
            <span class="faint">{runsOn(name)}</span>
          </label>
        ))}
        <button type="button" class="ghost link council-new-agent" onClick={() => setMaking(true)}>
          New agent from a template…
        </button>
      </fieldset>
      <fieldset class="council-drawn">
        <legend>Seats drawn each session</legend>
        <p class="faint">A seat may be any agent of a role, or one of several agents, drawn as each session begins and never the same agent twice.</p>
        {(form.drawn ?? []).map((seat, at) => (
          <div key={`${seat}-${at}`} class="row council-drawn-seat">
            <span class="grow">{seatSaid(seat)}</span>
            <button type="button" class="ghost" aria-label={`Remove the seat ${seatSaid(seat)}`} onClick={() => set({ drawn: (form.drawn ?? []).filter((_, nth) => nth !== at) })}>
              Remove
            </button>
          </div>
        ))}
        <div class="row council-drawn-add">
          <label class="grow">
            Any agent of a role
            <select
              value=""
              disabled={roles.length === 0}
              onChange={(event) => {
                setForm(withRole(form, event.currentTarget.value));
                event.currentTarget.value = '';
              }}
            >
              <option value="">{roles.length === 0 ? 'No agent here has a role' : 'Add a seat of the role…'}</option>
              {roles.map((role) => (
                <option key={role} value={role}>
                  Any {role}
                </option>
              ))}
            </select>
          </label>
          <button type="button" class="ghost council-among" disabled={form.agents.length < 2} title="The agents checked above become one seat, one of them drawn each session" onClick={() => setForm(amongChecked(form))}>
            One of those checked
          </button>
        </div>
        {(form.drawn ?? []).length > 0 && (
          <label>
            How a drawn seat is chosen
            <select value={form.pick ?? 'random'} onChange={(event) => set({ pick: event.currentTarget.value })}>
              {PICKS.map(([pick, said]) => (
                <option key={pick} value={pick}>
                  {said}
                </option>
              ))}
            </select>
          </label>
        )}
      </fieldset>
      <label>
        How they answer
        <select value={form.mode} onChange={(event) => set({ mode: event.currentTarget.value as CouncilForm['mode'] })}>
          <option value="independent">Each on their own</option>
          <option value="discuss">After talking it over</option>
          <option value="asked">Asked first whether to talk it over</option>
        </select>
      </label>
      <label>
        Where each answers
        <select value={form.blind ?? ''} onChange={(event) => set({ blind: event.currentTarget.value as CouncilForm['blind'] })}>
          <option value="">Apart where their walls allow it, else in its room</option>
          <option value="yes">Apart: each in a channel of its own (blind)</option>
          <option value="no">Together in its room, where anybody may read (open)</option>
        </select>
      </label>
      <label>
        Who reports
        <select value={form.captain ?? ''} onChange={(event) => set({ captain: event.currentTarget.value })}>
          <option value="">The council: its count</option>
          {choices.map((name) => (
            <option key={name} value={name}>
              A captain, {name}: words the report under the count, and does not vote
            </option>
          ))}
        </select>
      </label>
      <label>
        What it comes to
        <select value={form.outcome} onChange={(event) => set({ outcome: event.currentTarget.value as CouncilForm['outcome'] })}>
          <option value="verdict">A verdict: approved or not</option>
          <option value="score">A score from 0 to 10</option>
          <option value="summary">A summary of what each said</option>
        </select>
      </label>
      {/* How many must approve, and how long a seat has, asked here in words as the rest is (card 1566), and not left to
          the council's settings under their names: each says what it is if nothing is chosen. */}
      {form.outcome === 'verdict' && (
        <div class="row council-approve">
          <label class="grow">
            How many must approve
            <select
              value={form.approve ?? 'half'}
              onChange={(event) => {
                const approve = event.currentTarget.value as CouncilForm['approve'];
                set({ approve, needed: approve === 'some' ? (form.needed ?? Math.max(1, seatsOf(form))) : form.needed });
              }}
            >
              <option value="half">More than half (usual)</option>
              <option value="all">All of them</option>
              <option value="some">A number of them</option>
            </select>
          </label>
          {form.approve === 'some' && (
            <label class="council-needed">
              How many
              <input
                type="number"
                min={1}
                max={Math.max(1, seatsOf(form))}
                step={1}
                value={form.needed ?? ''}
                onInput={(event) => set({ needed: event.currentTarget.value === '' ? undefined : Number(event.currentTarget.value) })}
              />
            </label>
          )}
        </div>
      )}
      <label>
        How long each has to answer
        <select value={form.within ?? ''} onChange={(event) => set({ within: event.currentTarget.value })}>
          {WITHIN.map(([within, said]) => (
            <option key={within} value={within}>
              {said}
            </option>
          ))}
        </select>
        <span class="faint">An agent’s seat that has not answered by then is counted as not answering.</span>
      </label>
      {wrong && (
        <p role="alert" class="error-text">
          {wrong}
        </p>
      )}
      <div class="row modal-foot">
        {lacking && <span class="faint">{lacking}</span>}
        <span class="grow" />
        <button type="button" onClick={onClose}>
          Cancel
        </button>
        <button class="primary" type="submit" disabled={busy || lacking !== null}>
          Add council
        </button>
      </div>
    </form>
  );
}

/**
 * A council, read about where the channel's members are: what it is, how
 * it is asked, and what it is set to in plain words, read once as it is
 * opened (`GET /bots`, which says its settings to whoever reads what is
 * applied). Its settings are changed as any blueprint's, under Running here.
 */
export function CouncilSeen({ member, channel }: { member: Member; channel?: Channel }) {
  const handle = member.actor.slice('council:'.length);
  const [settings, setSettings] = useState<CouncilSettings | null>(null);
  const [tables, setTables] = useState<CouncilTables | null>(null);
  const [room, setRoom] = useState<CouncilRoom | null>(null);
  const [apart, setApart] = useState<{ blind: boolean; because?: string } | null>(null);
  const id = channel?.id;
  useEffect(() => {
    void call<Bots>('GET', '/bots')
      .then((all) => {
        const found = all.bots.find((one) => one.actor === member.actor && (!id || one.channel === id)) ?? all.bots.find((one) => one.actor === member.actor);
        setSettings(found?.settings ?? null);
        setTables(tablesOf(found));
        setRoom(roomOf(found));
        setApart(apartOf(found));
      })
      .catch(() => setSettings(null));
  }, [member.actor, id]);
  // Seats brought into the channel before the council had a room: each stays until a person takes it out.
  const before = channel && room ? seatsIn(channel.members, settings?.seats) : [];
  const roomChannel = room ? channels.value.find((one) => one.id === room.id) : undefined;
  return (
    <div class="context-about council-seen">
      <div class="row">
        <strong class="context-card-title">{member.name}</strong>
        <span class="grow" />
        <span class="faint">council</span>
      </div>
      <p class="muted">
        {room
          ? 'Several seats asked the same thing. Each answers a ballot of its own in its room, and the council says what they came to in the thread under the message that asked.'
          : 'Several seats asked the same thing. Each answers in the thread under the message that asked, and the council says there what they came to.'}
      </p>
      {apart && (
        <p class="faint council-apart">
          {apart.blind
            ? 'Blind: each agent answers in a channel of its own, kept to it and whoever added the council, and reads no other seat’s answer.'
            : `Open, though it could be blind: ${apart.because}.`}
        </p>
      )}
      {room && !apart?.blind && (
        <p class="row council-room">
          <span class="faint">Its seats answer in</span>
          <button type="button" class="ghost link council-room-open" onClick={() => openTab({ kind: 'channel', id: room.id })}>
            #{room.name}
          </button>
        </p>
      )}
      <p class="faint">
        Write @{handle} and what to look at (a branch, a commit, a file) to ask it. Its settings are changed under Running here, and stopping it
        takes it out.
      </p>
      {settings && (
        <ul class="council-settings">
          {settingsSaid(settings).map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      )}
      {settings && channel && <SeatsSeePast seats={settings.seats ?? []} channel={channel} />}
      {tables && <CouncilTablesOpen tables={tables} />}
      {channel && before.length > 0 && (
        <div class="council-before">
          <p class="faint">In this channel from before, when its seats answered here; each answers in {roomChannel ? hashed(roomChannel) : `#${room?.name}`} now.</p>
          <ul>
            {before.map((slot) => (
              <li key={slot} class="row">
                <span class="grow">{slot}</span>
                <RemoveAgent channel={channel} slot={slot} />
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}

/**
 * A council's sessions and its seats' answers, each a table opened as its tab at the council's view where it has one:
 * a row a session, a row a seat's ballot. Each only to whoever its project's tables are listed to (`tablesOffered`).
 */
export function CouncilTablesOpen({ tables }: { tables: CouncilTables }) {
  const open = (table: string) => {
    if (tables.view) showView(tables.project, table, tables.view);
    openTab(tableTab(tables.project, table));
  };
  const listed = collections.value[tables.project];
  // Read once where this page has not read the project's tables yet: which it lists says which the reader may open.
  useEffect(() => {
    if (!listed) void refreshCollections(tables.project);
  }, [tables.project, listed === undefined]);
  const offered = tablesOffered(tables, listed);
  if (offered.length === 0) return null;
  const titles = {
    sessions: 'A row each time it was asked: what, by whom, about what, which round, what it came to',
    seats: 'A row each seat was handed: what it was asked, its word, its reason, its word the round before',
  };
  return (
    <p class="row council-tables">
      <span class="faint council-tables-said">Kept as tables</span>
      {offered.map((one) => (
        <button key={one.kind} type="button" class={`ghost council-${one.kind}`} title={titles[one.kind]} onClick={() => open(one.name)}>
          {one.said}
        </button>
      ))}
    </p>
  );
}

/**
 * Per seat of a council, what lets the agent in it see past its seat: reading the asking channel, holding
 * `private:councils`, having no wall (card 1334). Worked out from the agents as the page has them, which follow their
 * events; each seat says so where nothing does.
 */
function SeatsSeePast({ seats, channel }: { seats: string[]; channel: Channel }) {
  const said = pastSeats(seats, agents.value, channel);
  if (said.length === 0) return null;
  return (
    <div class="council-past">
      <p class="faint">What lets each seat see past its seat</p>
      <ul>
        {said.map((one, at) => (
          <li key={`${one.seat}-${at}`} class="council-past-seat">
            <span class="council-past-who">{one.seat}</span>
            {one.agents.length === 0 ? (
              <span class="faint">: no agent here sits in it</span>
            ) : (
              <ul>
                {one.agents.map((agent) => (
                  <li key={agent.name} data-agent={agent.name}>
                    {agent.name}: {agent.sees.length === 0 ? 'nothing of these' : agent.sees.join('; ')}
                  </li>
                ))}
              </ul>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}
