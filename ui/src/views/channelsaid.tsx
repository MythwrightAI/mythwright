// What a channel's list of messages says where it has none to show: that
// they are being read, that they could not be, with the way to read them
// again, or that nothing has been said there yet.
//
// A list with nothing in it is never left blank under the channel's head
// (card 1136: the owner switched the workspace, opened a channel and was
// shown its head, its Docs and its composer over nothing, which looked
// like the channel had lost what was said in it). Being read is said
// quietly, and only once the reading has taken long enough to be seen;
// one that failed says what the daemon said, and Try again reads it again.

import { useEffect, useState } from 'preact/hooks';
import type { Message } from '../api.ts';
import { mayChange } from '../holds.ts';
import { reading } from '../said.ts';
import { attempt, loadMessages, me } from '../store.ts';
import { Empty } from '../ui.tsx';

/** How long a channel is read before it says so: a reading quicker than this says nothing and draws nothing that goes. */
const SAID_AFTER = 300;

export function ChannelSaid({ id, list, agentsHere, onAdd }: { id: string; list: Message[] | undefined; agentsHere: { name: string }[]; onAdd: () => void }) {
  const failed = reading.value[id]?.failed;
  const [late, setLate] = useState(false);
  useEffect(() => {
    if (list || failed) return;
    setLate(false);
    const timer = setTimeout(() => setLate(true), SAID_AFTER);
    return () => clearTimeout(timer);
  }, [id, !list, failed]);
  if (failed !== undefined && !list)
    return (
      <Empty title="What was said here could not be read">
        <span>{failed}</span>
        <button class="primary" onClick={() => void attempt(() => loadMessages(id))}>
          Try again
        </button>
      </Empty>
    );
  if (!list) return late ? <Empty title="Reading what was said here…" /> : null;
  if (list.length > 0) return null;
  return (
    <Empty title="Nothing has been said here yet">
      <span>{agentsHere.length === 0 ? 'Add an agent, then ask it for something, for example to set up a new project.' : `Say what you need. ${agentsHere[0]!.name} is listening.`}</span>
      {agentsHere.length === 0 && mayChange(me.value?.principal.scopes ?? [], false) && (
        <button class="primary" onClick={onAdd}>
          Add an agent
        </button>
      )}
    </Empty>
  );
}
