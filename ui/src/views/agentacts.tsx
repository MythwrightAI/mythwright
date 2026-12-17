// What can be done with an agent, as the lines of a menu: its line's menu
// on the Agents tab (`agentlist.tsx`) and an agent's menu in the side
// panel's Members (`direct.tsx`) are made by this one function,
// so that the two never part. Each line is there only for whoever the
// daemon would let do it, its setup, its history and what was asked of it for whoever reads.
//
// What five of its lines ask before anything is done (moving it to another
// project, saving it as a template, removing it for good, stopping one something waits for, stopping its turn) is
// drawn once in the frame (`AgentAsked`), whichever menu it was asked from.

import { signal } from '@preact/signals';
import { api } from '../api.ts';
import type { Slot } from '../api.ts';
import { mayMove } from '../agentmoved.ts';
import { asksFirst } from '../agentstop.ts';
import { isExternal } from '../external.ts';
import { waiting } from '../athand.ts';
import { attempt, me, refreshAgents } from '../store.ts';
import { mayTakeAway } from '../takenaway.ts';
import { showSetup } from './agentedit.tsx';
import { showHistory } from './agenthistory.tsx';
import { showAskedOf } from './agentrequests.tsx';
import { MoveAgent } from './agentmoved.tsx';
import { StopAgent } from './agentstop.tsx';
import type { Offered } from './rowmenu.tsx';
import { signs } from './signs.tsx';
import { TakeAway } from './takenaway.tsx';
import { offeredStop, TurnStopAsked } from './turnstop.tsx';
import { SaveTemplate } from './templatesave.tsx';

/** The agent somebody asked to have taken away, until they say yes or no. */
const taking = signal<string | null>(null);
/** The agent somebody is moving to another project, until they say where or leave it. */
const moving = signal<Slot | null>(null);
/** The agent somebody is saving as a template, until they name it or leave it. */
const saving = signal<Slot | null>(null);
/** The agent somebody is stopping with something waiting for it, until they say what becomes of that. */
const stopping = signal<{ slot: Slot; waits: number } | null>(null);

/** What can be done with `slot` by whoever reads this, in the order its menu offers it. */
export function agentActs(slot: Slot): Offered[] {
  const who = me.value;
  if (!who) return [];
  const scopes = who.principal.scopes;
  const admin = scopes.includes('*') || scopes.includes('admin');
  // Its setup and its history are for whoever reads, so every menu has those first: what is not the reader's to
  // change is closed in the setup, saying why.
  const items: Offered[] = [
    { label: 'Edit…', mark: signs.pencil(), act: () => showSetup(slot.name) },
    { label: 'History', mark: signs.clock(), act: () => showHistory(slot.name) },
    // Every ask of it, wherever from, as the factory's Agent requests fixed to it (card 1461).
    { label: 'Asked of it', mark: signs.sheets(), act: () => showAskedOf(slot.name) },
  ];
  // Where something waits for it, what becomes of that is asked first: what waits is asked of the daemon as Stop is pressed,
  // since a page may not have heard the latest of it yet.
  const stop = async () => {
    const turns = await api.turns(slot.name).catch(() => []);
    const waits = Math.max(turns.filter((turn) => turn.status === 'queued').length, (waiting.value[slot.name] ?? []).length);
    if (asksFirst(waits)) stopping.value = { slot, waits };
    else void attempt(() => api.stopAgent(slot.name)).then(() => refreshAgents());
  };
  // What it is doing now, called off and the agent kept (card 715), by whoever the daemon lets.
  const callOff = offeredStop(slot.name);
  if (callOff) items.push({ label: 'Stop turn…', mark: signs.stop(), act: callOff });
  if (slot.active && admin) items.push({ label: 'Stop', mark: signs.stop(), act: () => void stop() });
  // One a fleet counts has its fleet's project, and is moved in its row.
  if (mayMove(slot, scopes)) items.push({ label: 'Move to project…', mark: signs.move(), act: () => (moving.value = slot) });
  // Where new agents start (card 870): its settings saved as a template, by the owner and whoever manages the factory.
  if (!isExternal(slot) && admin)
    items.push({ label: 'Save as template…', mark: signs.copy(), act: () => (saving.value = slot) });
  // Removing one is for good, and is asked about first: set apart from what is done every day.
  if (mayTakeAway(who.principal)) items.push({ label: 'Remove…', mark: signs.bin(), apart: true, look: 'grave', act: () => (taking.value = slot.name) });
  return items;
}

/** What is asked before an agent is moved or removed, drawn once in the frame. */
export function AgentAsked() {
  return (
    <>
      {taking.value && <TakeAway name={taking.value} onClose={() => (taking.value = null)} />}
      {moving.value && <MoveAgent slot={moving.value} onClose={() => (moving.value = null)} />}
      {saving.value && <SaveTemplate slot={saving.value} onClose={() => (saving.value = null)} />}
      <TurnStopAsked />
      {stopping.value && <StopAgent slot={stopping.value.slot} waits={stopping.value.waits} onClose={() => (stopping.value = null)} />}
    </>
  );
}
