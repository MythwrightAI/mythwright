// What an agent was last asked, where it is read about: for each time,
// how it stands and where it was asked, the words that asked it, and
// then what became of it. The one it is at says since when and the last
// thing its program printed; one that waits says what it waits behind;
// one that ended, what it answered or why it failed. The whole of each,
// with its figures, is the history in the drawer.

import type { Turn } from '../api.ts';
import { whereAsked } from '../agenthistory.ts';
import type { Work } from '../athand.ts';
import { calledOf } from '../kept.ts';
import { channels } from '../store.ts';
import { classes, clock, duration } from '../util.ts';
import { showHistory } from './agenthistory.tsx';

/** How many times it was asked are listed here; the history has the rest. */
const SHOWN = 8;

const STANDS: Record<string, string> = { queued: 'waiting', running: 'at work', answered: 'at work', done: 'done', failed: 'failed' };

export function LastAsked({ slot, turns, work, doing }: { slot: string; turns: Turn[] | null; work: Work | undefined; doing: string | null }) {
  if (turns === null) return <p class="faint">Reading</p>;
  if (turns.length === 0) return <p class="faint">It has not been asked anything yet.</p>;
  const channelName = (id: string) => {
    const found = channels.value.find((one) => one.id === id);
    return found ? calledOf(found) : null;
  };
  // Those that wait, in the order they are taken: the list is newest first.
  const queue = turns.filter((one) => one.status === 'queued').sort((one, other) => one.created - other.created);
  const busy = turns.find((one) => one.status === 'running' || one.status === 'answered');
  const waits = (turn: Turn): string => {
    const ahead = queue.findIndex((one) => one.id === turn.id) + (busy ? 1 : 0);
    if (ahead === 0) return 'It is taken next.';
    if (ahead === 1 && busy?.started) return `It is taken after the turn begun at ${clock(busy.started)}.`;
    return ahead === 1 ? 'It is taken after the one it is at.' : `It is taken after ${ahead} more of its turns.`;
  };
  return (
    <>
      {turns.slice(0, SHOWN).map((one) => {
        const at = one.status === 'running' || one.status === 'answered';
        const ended = one.finished && one.started ? duration(one.finished - one.started) : null;
        return (
          <div key={one.id} class="context-turn" data-status={one.status}>
            <div class="row">
              <span class={classes('badge', one.status === 'done' ? 'ok' : one.status)}>{STANDS[one.status] ?? one.status}</span>
              <span class="context-turn-where truncate">{whereAsked(one, channelName)}</span>
              <span class="grow" />
              <span class="faint" title={ended ? `It took ${ended}` : undefined}>
                {clock(one.created)}
                {ended ? ` · ${ended}` : ''}
              </span>
            </div>
            {one.asked?.trim() && <div class="context-turn-asked">{one.asked.trim()}</div>}
            {at && (
              <div class="context-turn-now">
                {one.started ? `At it since ${clock(one.started)}` : 'At it'}
                {work && (work.turn === undefined || work.turn === one.id) && doing ? <span class="muted">. Last it printed: {doing}</span> : null}
              </div>
            )}
            {one.status === 'queued' && <div class="faint context-turn-words">{waits(one)}</div>}
            {!at && one.status !== 'queued' && <div class="context-turn-words">{one.error ?? (one.reply.trim() || 'It said nothing.')}</div>}
          </div>
        );
      })}
      <button type="button" class="ghost link context-turns-all" onClick={() => showHistory(slot)}>
        {turns.length > SHOWN ? `All ${turns.length} in its history` : 'Its history, with what each took'}
      </button>
    </>
  );
}
