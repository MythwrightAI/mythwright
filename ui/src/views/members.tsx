// Members: everybody in the factory, a page of its own under Factory in
// the Resources panel, opened by the Members line's name (its arrow
// unfolds the same people, agents and bots under it, `direct.tsx`). Four
// tabs in its head, the people, the agents, what the agents were asked and the bots, as the members
// of a workspace are set out in the settings of tools for working together.
//
// People is who has an account here, as the Members line lists them
// (`everybody`): whoever reads this first, said `you`, then everybody
// else by name. Each line has what its line in the panel offers, by the
// one function (`offeredFor`): who they are, a message, and for whoever
// manages the factory what they hold; a message is also a button of its
// own at the line's end. Whoever manages the factory is offered inviting
// somebody as Settings' People offers it, one and the same
// (`invite.tsx`). The daemon says nothing more of a person to whoever
// reads channels (`GET /people` is who and what they are called), so
// nothing more is said here. To whoever manages the factory each line
// also says what that person opens, and Access opens it to be changed in
// place, with a panel of who opens each project under the list
// (decision 0012, `membersaccess.tsx`).
//
// Agents is what was the Agents page, moved (`agents.tsx`): its choice of
// whose agents are shown stands in the page's head while the tab shows.
//
// Agent requests is every ask of an agent, in flight and done, as the factory's table of them (`agentrequests.tsx`,
// card 1245).
//
// Bots is the factory's own bot and every bot of a channel (`bots.tsx`).
//
// Which tab shows is kept by the page's tab (`useKept`), so the tab shown
// again is as it was left, and is said to the address bar
// (`membersshown.ts`); an address, or a press elsewhere that asks for the
// agents, brings the page to the tab it asks for.

import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Listed } from '../given.ts';
import type { Membered } from '../membered.ts';
import type { MemberLine } from '../direct.ts';
import { lineTitle } from '../direct.ts';
import { MEMBERS_CALLED, MEMBERS_TABS, type MembersTab, membersAsked, membersTabOf, sayMembersShowing } from '../membersshown.ts';
import { me, tabs } from '../store.ts';
import { Empty } from '../ui.tsx';
import { AgentRequestsTab } from './agentrequests.tsx';
import { AgentsNarrow, AgentsTab } from './agents.tsx';
import { BotsTab } from './bots.tsx';
import { everybody, offeredFor, readPeople, waitingWith } from './direct.tsx';
import { More } from './grouped.tsx';
import { useInviting } from './invite.tsx';
import { AccessLine, AccessPanel, PersonAccess, useMembered } from './membersaccess.tsx';
import { useKept } from './returned.tsx';
import { reveal, sideways } from './sideways.ts';
import { Face } from './signs.tsx';
import { GroupsLine } from './heldby.tsx';
import { SlideMark } from './slidemark.tsx';
import { DrawerGear, useDrawerGoesWith } from './pagetop.tsx';
import { MEMBERS_DRAWER, MEMBERS_GEAR, membersDrawerOpen, openMembersDrawer } from './membersdrawer.tsx';

/** `at` is the tab it was kept at, where that was said: one kept from when the agents were a page of their own. */
export function MembersView({ at }: { at?: string }) {
  const [tab, setTab] = useKept<MembersTab>('members.tab', () => membersAsked.peek()?.at ?? membersTabOf(at));
  const row = useRef<HTMLDivElement>(null);
  // A tab somebody asked for (an address, an agent's name pressed elsewhere): taken once, here or as the page is next drawn.
  // Taken as it is asked when this is run: one asked again since the page was drawn is the one taken, and not put away unseen.
  const asking = membersAsked.value;
  useEffect(() => {
    const asked = membersAsked.peek();
    if (!asked) return;
    setTab(asked.at);
    membersAsked.value = null;
  }, [asking]);
  // Where it was kept at a tab, that is now the page's to keep: the tab is kept as any other is from here on.
  useEffect(() => {
    if (at !== undefined) tabs.value = tabs.value.map((one) => (one.kind === 'members' ? { kind: 'members' } : one));
  }, [at]);
  useEffect(() => sayMembersShowing(tab), [tab]);
  useEffect(() => reveal(row.current), [tab]);
  useDrawerGoesWith(MEMBERS_DRAWER);
  return (
    <div class="members-page">
      <div class="view-head">
        <h1>Members</h1>
        {/* Whose agents are shown, on the title's line at its right while the agents show; the tabs under it (card 1101). */}
        <span class="grow" />
        {tab === 'agents' && <AgentsNarrow />}
        {/* The page's drawer: its Settings, whose Team section says how many agents of each kind each project's team asks for (card 1460). */}
        <DrawerGear open={membersDrawerOpen()} label={MEMBERS_GEAR} onPress={() => openMembersDrawer(true)} />
        <div class="view-tabs super-tabs members-tabs">
          <div class="view-tabs-list" role="tablist" aria-label="Members" ref={row} onWheel={sideways}>
            {MEMBERS_TABS.map((one) => (
              <button key={one} type="button" role="tab" class="view-tab members-tab" data-members-tab={one} aria-selected={one === tab} aria-controls={`members-panel-${one}`} onClick={() => setTab(one)}>
                {MEMBERS_CALLED[one]}
              </button>
            ))}
            <SlideMark />
          </div>
        </div>
      </div>
      <div role="tabpanel" id={`members-panel-${tab}`} aria-label={MEMBERS_CALLED[tab]} class="members-panel" data-members-tab={tab}>
        {tab === 'people' ? <PeopleTab /> : tab === 'agents' ? <AgentsTab /> : tab === 'requests' ? <AgentRequestsTab /> : <BotsTab />}
      </div>
    </div>
  );
}

/** Who has an account here, each with what can be done with them, and inviting somebody for whoever may. */
function PeopleTab() {
  const scopes = me.value!.principal.scopes;
  const manages = scopes.includes('*') || scopes.includes('admin');
  const inviting = useInviting();
  // Read anew as the tab is shown, as the Members line is as it is unfolded, so that whoever registered since is listed.
  useEffect(() => void readPeople(), []);
  const kept = useMembered(manages);
  // Who of them is an admin, and opens everything: what each holds is the factory's manager's to read.
  const [accounts, setAccounts] = useState<Listed[]>([]);
  useEffect(() => {
    if (manages) void api.accounts().then((answer) => setAccounts(answer.accounts)).catch(() => {});
  }, [manages]);
  const admins = new Set(accounts.filter((one) => one.role === 'owner' || (one.holds ?? []).some((scope) => scope === '*' || scope === 'admin')).map((one) => `user:${one.id}`));
  const people = everybody.value.filter((line) => line.kind !== 'agent');
  return (
    <div class="view-body stack people-page" style="gap:20px">
      <div class="panel people-listed">
        <div class="panel-head">
          <h2 class="grow">People</h2>
          <span class="muted">Everybody with an account here. The agents are under Agents, the bots under Bots.</span>
          {manages && inviting.button}
        </div>
        {manages && inviting.under}
        {people.length === 0 ? (
          <Empty title="Reading who is here" />
        ) : (
          <ul>
            {people.map((line) => (
              <PersonLine key={line.actor} line={line} kept={kept} admin={admins.has(line.actor)} />
            ))}
          </ul>
        )}
      </div>
      {kept && <AccessPanel kept={kept} />}
    </div>
  );
}

/** One person: who they are, how many wait in the direct message with them, a message, and their menu; to whoever manages the factory, what they open. */
function PersonLine({ line, kept, admin }: { line: MemberLine; kept: Membered | null; admin: boolean }) {
  const [open, setOpen] = useState(false);
  const items = offeredFor(line);
  const message = items.find((one) => one.label.startsWith('Message'));
  const count = line.kind === 'you' ? 0 : waitingWith(line.actor);
  return (
    <li class="person-line" data-actor={line.actor} title={lineTitle(line)}>
      <Face name={line.name} />
      <strong class="person-name truncate">{line.name}</strong>
      {line.said && <span class="faint person-said">{line.said}</span>}
      <GroupsLine actor={line.actor} />
      {count ? (
        <span class="person-waiting" title={`${count} unread in the direct message with ${line.name}`}>
          {count}
        </span>
      ) : null}
      {kept && <AccessLine kept={kept} member={line.actor} admin={admin} />}
      <span class="person-acts">
        {kept && (
          <button type="button" class="person-access-open" aria-expanded={open} aria-label={`What ${line.name} opens`} onClick={() => setOpen(!open)}>
            Access
          </button>
        )}
        {message && (
          <button type="button" class="person-message" aria-label={`Message ${line.name}`} onClick={() => message.act?.()}>
            Message
          </button>
        )}
        <More label={`More that can be done with ${line.name}`} items={() => offeredFor(line)} />
      </span>
      {kept && open && <PersonAccess kept={kept} member={line.actor} name={line.name} admin={admin} />}
    </li>
  );
}
