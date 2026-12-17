// The Agent requests: a tab of the Activity page, beside its Processes, Recent runs, Log and History (card 1245; moved
// from the Members page by card 1461, the owner: "what is agent requests doing in members?"). Every time an agent was
// asked, wherever from (a channel's message, a reply, a card, a page or a document, a council's seat, a blueprint's step),
// and every name of one that asked nobody, with why: the factory's own table of them (`@/agent-requests`, kept by the
// daemon's `requested` from the events that say what came of each ask, as they come), drawn as any table is
// (`RecordsView`), so it is filtered, sorted, gathered and looked at in views a person saves, newest first as it opens.
// Its rows are the factory's, so it offers no new row and no cell to change (`byhand.ts`); each is read only by whoever
// opens both where it was asked and its agent. Under it, how long the factory keeps them, changed in place by whoever may
// change the agents (`PUT /api/agents/requests/kept`).
//
// Each agent's Asked of it (`showAskedOf`, from its menu and from where it is read about) is the same table in the
// drawer, fixed to that agent (`Fixed`): its views and filters are all there, and none lets go of the agent.

import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { covers } from '../holds.ts';
import { attempt, collections, drawer, me } from '../store.ts';
import { refreshCollections } from '../tablesread.ts';
import { RecordsView } from './records.tsx';
import type { Fixed } from './records.tsx';

/** The factory's own place for tables, and its table of the asks of agents. */
export const FACTORY = '@';
export const AGENT_REQUESTS = 'agent-requests';

/** How long the rows are kept, as the daemon says it. */
interface Kept {
  days: number;
  most: number;
}

/** How many days the factory keeps its agent requests, and a box to change it for whoever may. */
function KeptFor() {
  const [kept, setKept] = useState<Kept | null>(null);
  const [days, setDays] = useState('');
  const may = covers(me.value?.principal.scopes ?? [], 'agents:write');
  useEffect(() => {
    void call<Kept>('GET', '/agents/requests/kept').then(
      (said) => {
        setKept(said);
        setDays(String(said.days));
      },
      () => setKept(null),
    );
  }, []);
  if (!kept) return null;
  const save = async () => {
    const said = await attempt(() => call<Kept>('PUT', '/agents/requests/kept', { days: Number(days) }));
    if (said) setKept(said);
  };
  return (
    <p class="agent-requests-kept">
      {may ? (
        <>
          <label>
            Kept for{' '}
            <input type="number" min={1} max={kept.most} value={days} aria-label="Days the agent requests are kept" onInput={(event) => setDays(event.currentTarget.value)} />{' '}
            days
          </label>
          <button type="button" disabled={days === String(kept.days) || !(Number(days) >= 1)} onClick={() => void save()}>
            Save
          </button>
        </>
      ) : (
        <span>Kept for {kept.days} days</span>
      )}
    </p>
  );
}

/** Every ask of an agent, as the factory's table of them; or, given one agent, those of that agent alone, in the drawer. */
export function AgentRequestsTab({ agent }: { agent?: string }) {
  // The factory's own tables are read as a project's are, the first time they are asked for.
  useEffect(() => void refreshCollections(FACTORY), []);
  const read = collections.value[FACTORY];
  const table = (read ?? []).find((one) => one.name === AGENT_REQUESTS);
  const fixed: Fixed | undefined = agent ? { field: 'agent', value: `agent:${agent}`, again: () => showAskedOf(agent), called: `Asked of ${agent}` } : undefined;
  return (
    <div class={agent ? 'agent-requests-page asked-of-it' : 'agent-requests-page'} data-agent={agent}>
      {table ? (
        <RecordsView key={agent ?? ''} project={FACTORY} name={AGENT_REQUESTS} trail={false} aside={agent !== undefined} fixed={fixed} />
      ) : (
        <p class="faint">{read ? 'The agent requests are read by whoever may read the agents.' : 'Reading the agent requests…'}</p>
      )}
      {!agent && <KeptFor />}
    </div>
  );
}

/** What was asked of the agent `slot`, in the drawer: the factory's Agent requests fixed to it (card 1461). */
export function showAskedOf(slot: string): void {
  drawer.value = { title: `${slot}: asked of it`, body: () => <AgentRequestsTab key={slot} agent={slot} /> };
}
