// Settings › Grants (decision 0029): the leave a person gives an agent to post words in one channel, addressed to one
// member there, for them. Listed as the daemon hands them out (those one gave and those given to one; every one for
// whoever manages the factory), each settled where it was read, and withdrawn here by its giver or whoever manages
// the factory. A grant is given here too, by a person signed in themselves: the daemon refuses anybody else.

import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { attempt, openTab, toast } from '../store.ts';
import { Badge, Field, useEvents } from '../ui.tsx';
import { ago } from '../util.ts';
import { Cardable } from './cardable.tsx';

/** One grant, as `/api/grants` hands it out. */
export interface Grant {
  id: string;
  giver: string;
  giver_name: string;
  agent: string;
  channel: string;
  channel_name: string;
  naming: string;
  why: string;
  given: number;
  until: number | null;
  uses: number | null;
  used: number;
  withdrawn: number | null;
  ended: number | null;
  ended_why: string | null;
  /** A card or a record, a field of it and the value that ends the grant once reached. */
  ends_when?: { record: string; field: string; value: unknown } | null;
}

/** One use of a grant, or one refused under it, as `/api/grants/{id}` lists them. */
export interface Use {
  id: string;
  at: number;
  status: string;
  message: string | null;
  why: string | null;
}

/** How a grant stands, in a few words, and the badge it is drawn with. */
export function standing(grant: Grant): { says: string; status: string } {
  if (grant.withdrawn) return { says: 'withdrawn', status: 'stopped' };
  if (grant.ended) return { says: `ended: ${grant.ended_why ?? ''}`, status: 'stopped' };
  if (grant.until === null) return { says: 'until withdrawn', status: 'active' };
  return { says: `until ${new Date(grant.until).toLocaleDateString()}`, status: 'active' };
}

export function GrantsPanel() {
  const [grants, setGrants] = useState<Grant[]>([]);
  // The grant whose page is open under the list: what it is, and each use with the message it made.
  const [open, setOpen] = useState<string | null>(null);
  const reload = () => void call<{ grants: Grant[] }>('GET', '/grants').then((said) => setGrants(said.grants), () => {});
  useEffect(reload, []);
  useEvents(['grant.*'], reload, []);
  const withdraw = async (grant: Grant) => {
    if (await attempt(() => call('POST', `/grants/${encodeURIComponent(grant.id)}/withdraw`, {}))) {
      toast(`${grant.agent} may no longer say things for ${grant.giver_name} in #${grant.channel_name}.`);
      reload();
    }
  };
  const live = grants.filter((grant) => !grant.withdrawn && !grant.ended);
  return (
    <div class="panel grants-panel">
      <div class="panel-head">
        <h2>Grants</h2>
        <span class="muted grow">an agent's leave to say something for a person, in one channel, to one member there</span>
      </div>
      <Give onGiven={reload} />
      {grants.length === 0 ? (
        <p class="faint grants-none" style="padding:8px 14px">
          No grants. A message an agent posts under one is shown as yours, through the agent.
        </p>
      ) : (
        <Cardable at={640}>
          <table>
            <thead>
              <tr>
                <th>Agent</th>
                <th>Says to</th>
                <th>In</th>
                <th>For</th>
                <th>Uses</th>
                <th>Given</th>
                <th />
                <th />
              </tr>
            </thead>
            <tbody>
              {grants.map((grant) => {
                const stands = standing(grant);
                return (
                  <tr key={grant.id} data-grant={grant.id} title={grant.why || undefined}>
                    <td>
                      <button class="link grant-open" aria-expanded={open === grant.id} onClick={() => setOpen(open === grant.id ? null : grant.id)}>
                        {grant.agent}
                      </button>
                    </td>
                    <td>@{grant.naming}</td>
                    <td>#{grant.channel_name}</td>
                    <td>{grant.giver_name}</td>
                    <td class="muted">{grant.uses === null ? grant.used : `${grant.used} of ${grant.uses}`}</td>
                    <td class="muted">{ago(grant.given)}</td>
                    <td>
                      <Badge status={stands.status}>{stands.says}</Badge>
                    </td>
                    <td>
                      {live.includes(grant) && (
                        <button class="small" onClick={() => void withdraw(grant)}>
                          Withdraw
                        </button>
                      )}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </Cardable>
      )}
      {open && <GrantPage id={open} onClose={() => setOpen(null)} />}
    </div>
  );
}

/** A grant's page: what it lets its agent say, for whom, how it stands, and each use with the message it made. */
function GrantPage({ id, onClose }: { id: string; onClose: () => void }) {
  const [read, setRead] = useState<{ grant: Grant; uses: Use[] } | null>(null);
  const reload = () => void call<{ grant: Grant; uses: Use[] }>('GET', `/grants/${encodeURIComponent(id)}`).then(setRead, () => {});
  useEffect(reload, [id]);
  useEvents(['grant.*'], reload, [id]);
  if (!read) return null;
  const { grant, uses } = read;
  const stands = standing(grant);
  return (
    <section class="grant-page" data-grant-page={grant.id} style="padding:10px 14px">
      <div class="panel-head" style="padding:0 0 8px">
        <h3 class="grow">
          {grant.agent} says things to @{grant.naming} in #{grant.channel_name}, for {grant.giver_name}
        </h3>
        <Badge status={stands.status}>{stands.says}</Badge>
        <button class="small" onClick={onClose}>
          Close
        </button>
      </div>
      {grant.why && <p class="muted grant-why">{grant.why}</p>}
      {grant.ends_when && (
        <p class="faint grant-ends">
          Ends once {grant.ends_when.record} holds {String(grant.ends_when.value)} in {grant.ends_when.field}.
        </p>
      )}
      <p class="faint">
        {grant.uses === null ? `${grant.used} used` : `${grant.used} of ${grant.uses} used`} · given {ago(grant.given)}
      </p>
      {uses.length === 0 ? (
        <p class="faint grant-unused">Nothing has been said under it yet.</p>
      ) : (
        <table class="grant-uses">
          <thead>
            <tr>
              <th>When</th>
              <th>What</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {uses.map((use) => (
              <tr key={use.id} data-use={use.status}>
                <td class="muted">{ago(use.at)}</td>
                <td>{use.status === 'made' ? 'said' : use.status}{use.why ? `: ${use.why}` : ''}</td>
                <td>
                  {use.message && (
                    <button class="small" onClick={() => openTab({ kind: 'channel', id: grant.channel }, { message: use.message ?? undefined })}>
                      Open the message
                    </button>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}

/** Giving a grant: the agent, the channel, the member it addresses, and how long. */
function Give({ onGiven }: { onGiven: () => void }) {
  const [agent, setAgent] = useState('');
  const [channel, setChannel] = useState('');
  const [to, setTo] = useState('');
  const [days, setDays] = useState('7');
  const [forever, setForever] = useState(false);
  const [why, setWhy] = useState('');
  const [uses, setUses] = useState('');
  // A card or a record, its field and a value, written as the command line takes it: `shop-12:status=done`.
  const [ends, setEnds] = useState('');
  const give = async (event: Event) => {
    event.preventDefault();
    const [record = '', rest = ''] = ends.trim().split(/:(.*)/s);
    const [field = '', value = ''] = rest.split(/=(.*)/s);
    const asked = {
      agent: agent.trim(),
      channel: channel.trim().replace(/^#/, ''),
      to: to.trim(),
      why: why.trim(),
      ...(forever ? { forever: true } : { days: Number(days) || 7 }),
      ...(Number(uses) > 0 ? { uses: Number(uses) } : {}),
      ...(ends.trim() ? { ends_when: { record, field, value } } : {}),
    };
    const given = await attempt(() => call<Grant>('POST', '/grants', asked));
    if (!given) return;
    toast(`${given.agent} may now say things to @${given.naming} in #${given.channel_name} for you.`);
    setAgent('');
    setTo('');
    setWhy('');
    setUses('');
    setEnds('');
    onGiven();
  };
  return (
    <form class="grants-give" onSubmit={(event) => void give(event)} style="display:flex;flex-wrap:wrap;gap:8px;padding:10px 14px;align-items:flex-end">
      <Field label="Agent">
        <input name="agent" aria-label="Agent" value={agent} onInput={(event) => setAgent(event.currentTarget.value)} placeholder="helper" />
      </Field>
      <Field label="Channel">
        <input name="channel" aria-label="Channel" value={channel} onInput={(event) => setChannel(event.currentTarget.value)} placeholder="#general" />
      </Field>
      <Field label="Says to">
        <input name="to" aria-label="Says to" value={to} onInput={(event) => setTo(event.currentTarget.value)} placeholder="@design" />
      </Field>
      <Field label="Days">
        <input name="days" aria-label="Days" type="number" min="1" value={days} disabled={forever} onInput={(event) => setDays(event.currentTarget.value)} style="width:6em" />
      </Field>
      <label class="grants-forever" style="display:flex;gap:4px;align-items:center">
        <input type="checkbox" checked={forever} onChange={(event) => setForever(event.currentTarget.checked)} />
        No end
      </label>
      <Field label="Uses">
        <input name="uses" aria-label="Uses" type="number" min="1" value={uses} placeholder="any" onInput={(event) => setUses(event.currentTarget.value)} style="width:6em" />
      </Field>
      <Field label="Ends when">
        <input name="ends" aria-label="Ends when" value={ends} placeholder="shop-12:status=done" onInput={(event) => setEnds(event.currentTarget.value)} />
      </Field>
      <Field label="Why">
        <input name="why" aria-label="Why" value={why} onInput={(event) => setWhy(event.currentTarget.value)} placeholder="ask the council for me" />
      </Field>
      <button type="submit" disabled={!agent.trim() || !channel.trim() || !to.trim()}>
        Give
      </button>
    </form>
  );
}
