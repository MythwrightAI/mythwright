// The Agent requests: the third tab of the Members page, beside the agents (card 1245). Every time an agent was asked,
// wherever from (a channel's message, a reply, a card, a page or a document, a council's seat, a blueprint's step),
// and every name of one that asked nobody, with why: the factory's own table of them (`@/agent-requests`, kept by the
// daemon's `requested` from the events that say what came of each ask, as they come), drawn as any table is
// (`RecordsView`), so it is filtered, sorted, gathered and looked at in views a person saves. Its rows are the
// factory's, so it offers no new row and no cell to change (`byhand.ts`); each is read only by whoever opens both where
// it was asked and its agent. Under it, how long the factory keeps them, changed in place by whoever may change the
// agents (`PUT /api/agents/requests/kept`).

import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { covers } from '../holds.ts';
import { attempt, collections, me } from '../store.ts';
import { refreshCollections } from '../tablesread.ts';
import { RecordsView } from './records.tsx';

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

/** Every ask of an agent, as the factory's table of them. */
export function AgentRequestsTab() {
  // The factory's own tables are read as a project's are, the first time they are asked for.
  useEffect(() => void refreshCollections(FACTORY), []);
  const read = collections.value[FACTORY];
  const table = (read ?? []).find((one) => one.name === AGENT_REQUESTS);
  return (
    <div class="view-body agent-requests-page">
      {table ? (
        <RecordsView project={FACTORY} name={AGENT_REQUESTS} trail={false} />
      ) : (
        <p class="faint">{read ? 'The agent requests are read by whoever may read the agents.' : 'Reading the agent requests…'}</p>
      )}
      <KeptFor />
    </div>
  );
}
