// The automations the factory's bot does, where it is read about (the Members
// page's Bots tab, its page beside a channel and under Channel members): each
// as its sentence, the project and the table it is on, whether it is on, and
// when it last acted and on what. Pressed, it opens in that table's
// Automations panel (`automations.tsx`). Only those on tables whoever reads
// may read, as the daemon hands them: with none, nothing is drawn, not its
// heading.

import { useEffect, useState } from 'preact/hooks';
import { assignedTo } from '../assigned.ts';
import { automationsEverywhere, lastSaid, making, sentence } from '../automations.ts';
import type { Automation } from '../automations.ts';
import { coalesce } from '../events.ts';
import { usePeople } from '../peopleknown.ts';
import { agents, channels, me, openTab } from '../store.ts';
import { tabKey } from '../tab.ts';
import type { Tab } from '../tab.ts';
import { askTools } from '../tabletools.ts';
import { useEvents } from '../ui.tsx';
import { ago, classes } from '../util.ts';

/** Opens the Automations panel of the table one is on. */
function openOn(one: Automation): void {
  const tab: Tab = one.table === 'board' ? { kind: 'board', project: one.project } : { kind: 'table', project: one.project, name: one.table };
  askTools(tabKey(tab), 'automations');
  openTab(tab);
}

export function BotAutomations() {
  const [all, setAll] = useState<Automation[]>([]);
  const [read] = useState(() => coalesce(() => void automationsEverywhere().then((found) => setAll(found.automations), () => setAll([])), 300));
  useEffect(() => read(), []);
  useEvents(
    ['record.created', 'record.updated', 'record.removed', 'automation.acted', 'automation.held'],
    (event) => (event.topic.startsWith('automation.') || event.data?.collection === 'automations') && read(),
    [],
    read,
  );
  const people = usePeople();
  if (all.length === 0) return null;
  const mine = me.value ? { actor: me.value.actor, name: me.value.account?.name ?? null } : null;
  const now = Date.now();
  const says = (one: Automation): string => {
    const made = making(one);
    if (!made) return one.title;
    return sentence(made, {
      fields: one.fields ?? [],
      say: (_, thing) => (/^(user|agent|bot):/.test(thing) ? assignedTo(thing, agents.value, mine, people).name : thing),
      who: (actor) => (actor === mine?.actor ? 'you' : assignedTo(actor, agents.value, mine, people).name),
      channel: (name) => channels.value.find((channel) => channel.id === name || channel.name === name)?.title ?? name,
      what: one.table === 'board' ? 'card' : 'row',
    });
  };
  return (
    <div class="bot-automations" data-automations={all.length}>
      <h3>Its automations</h3>
      {all.map((one) => (
        <button key={one.id} type="button" class={classes('ghost bot-automation', !one.on && 'automation-off')} data-automation={one.id} onClick={() => openOn(one)}>
          <span class="bot-automation-where faint">
            {one.project_called ?? one.project} · {one.table_called}
            {one.on ? '' : ' · Off'}
          </span>
          <span class="automation-says">{says(one)}</span>
          {lastSaid(one, (at) => ago(at, now)).map((line) => (
            <span key={line.words} class={classes('automation-last', line.grave ? 'automation-grave' : 'faint')}>
              {line.words}
            </span>
          ))}
        </button>
      ))}
    </div>
  );
}
