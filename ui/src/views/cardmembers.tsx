// A card's Members, in its Details under the card's fields (the owner, 2026-12-05: "move members to details"): everyone
// on the card (whom it is given to, whoever the fleet has given it to now, its reviewers and the seats of its review,
// whoever said something on it, the agents following it, whoever was brought onto it, and the factory's bot where it
// moved the card or gave it to somebody), each by name with their face and marked as which; Add member, which brings
// a person or an agent onto it by name; and for each, what they do on this card only, each setting over what the
// board or they themselves say, with what applies otherwise. Headed as a field of the form is, with how many there
// are. Pressing a name opens them, as a name pressed in the card's Comments does, and the way back returns to its
// Details, scrolled where it was. What is laid out is the daemon's (`cardmembers.ts`): read as the card opens and
// again as the card's history, its turns or who is on it change. It stands in the card's form but is not its fields:
// who may bring somebody onto a card is not who may change it, and Enter in it never saves the card.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { addable, choicesOf, chosenOf, kindSaid, marksSaid, roleCalled, spendSaid } from '../cardmembers.ts';
import type { Members, OnCard } from '../cardmembers.ts';
import { coalesce } from '../events.ts';
import { MORE, seeMore, shortened } from '../models.ts';
import { usePeople } from '../peopleknown.ts';
import { agents, attempt, me } from '../store.ts';
import { useEvents, useFocus } from '../ui.tsx';
import { isBot } from '../util.ts';
import { Face } from './participants.tsx';
import { readAbout } from './seen.tsx';

/** What says who is on a card has changed: its history, a change or move of it, or a turn of an agent on it. */
const CHANGES = ['collection.history', 'board.item.updated', 'board.item.moved', 'agent.turn.queued', 'agent.turn.started', 'agent.turn.finished'];

/** Whether an event is of `card`: a line of its history, a change of it, or a turn of a conversation about it. */
function ofCard(event: { data?: Record<string, unknown> }, card: string): boolean {
  const thread = event.data?.thread;
  return event.data?.record === card || event.data?.id === card || (typeof thread === 'string' && thread.split(':')[1] === card);
}

/** Who is on the card, read once and again as anything that changes it is said. */
function useMembers(card: string): [Members | null, (got: Members) => void] {
  const [members, setMembers] = useState<Members | null>(null);
  const asked = useRef(0);
  const read = useMemo(() => {
    const now = () => {
      const mine = (asked.current += 1);
      void call<Members>('GET', `/board/items/${encodeURIComponent(card)}/members`).then(
        (got) => mine === asked.current && setMembers(got),
        () => {},
      );
    };
    return { now, soon: coalesce(now, 150) };
  }, [card]);
  useEffect(() => read.now(), [read]);
  useEvents(CHANGES, (event) => ofCard(event, card) && read.soon(), [card, read], read.soon);
  // What a change answered is what is so now: shown at once, and any reading asked before it is let go.
  const took = (got: Members) => {
    asked.current += 1;
    setMembers(got);
  };
  return [members, took];
}

/** The card's Members, headed as a field is with how many there are: who is on it, Add member, and what each does there. */
export function CardMembersField({ card }: { card: string }) {
  const [members, took] = useMembers(card);
  const count = members?.members.length ?? 0;
  return (
    // Enter in what is typed here (whom to add, a limit) is answered here, and never the card's form saving the card.
    <section class="card-members-field" aria-label="Members" onKeyDown={(event) => event.key === 'Enter' && event.target instanceof HTMLInputElement && event.preventDefault()}>
      <h3 class="card-members-head">
        Members{count > 0 && <span class="faint tab-count"> ({count})</span>}
      </h3>
      {members ? <MembersList card={card} members={members} took={took} /> : <p class="faint card-members-none">Reading who is on {card}</p>}
    </section>
  );
}

function MembersList({ card, members, took }: { card: string; members: Members; took: (got: Members) => void }) {
  const [open, setOpen] = useState<string | null>(null);
  const change = async (body: Record<string, unknown>) => {
    const got = await attempt(() => call<Members>('POST', `/board/items/${encodeURIComponent(card)}/members`, body));
    if (got) took(got);
    return got;
  };
  return (
    <div class="card-members">
      {members.members.length === 0 && <p class="faint">Nobody is on this card yet.</p>}
      <ul class="card-members-list">
        {members.members.map((one) => (
          <li key={one.actor} class="card-member" data-actor={one.actor}>
            <div class="card-member-head">
              <Face actor={one.actor} name={one.name} />
              <span class="card-member-said">
                <button type="button" class="card-member-name" title={`Open ${one.name}`} onClick={() => readAbout(one.actor, one.name)}>
                  {one.name}
                </button>
                <span class="faint card-member-kind">{kindSaid(one, me.value?.actor ?? null)}</span>
              </span>
              <span class="grow" />
              {/* The factory's bot (or a project's conductor, that bot in the project) is here for what it did, and has no role or anything to set on the card. */}
              {!isBot(one.kind) && (
                <>
                  <span class="faint card-member-role" title="Role here">
                    {roleCalled((one.applies.role?.value as string | null) ?? null)}
                  </span>
                  <button type="button" class="ghost card-member-open" aria-expanded={open === one.actor} aria-label={`Settings of ${one.name} on this card`} onClick={() => setOpen(open === one.actor ? null : one.actor)}>
                    Settings
                  </button>
                </>
              )}
            </div>
            {open === one.actor && <Settings one={one} may={members.may_change} change={(set) => change({ who: one.actor, set })} remove={() => change({ who: one.actor, remove: true })} />}
          </li>
        ))}
      </ul>
      {members.may_change && <AddMember on={members.members} add={(who) => change({ who, set: {} })} />}
    </div>
  );
}

/** What somebody does on this card only, each over what applies otherwise. */
function Settings({ one, may, change, remove }: { one: OnCard; may: boolean; change: (set: Record<string, unknown>) => void; remove: () => void }) {
  const agent = one.kind === 'agent';
  // A long list of models shows its first lines and See more, as every model picker does (`shortened`).
  const [whole, setWhole] = useState(false);
  const pick = (setting: 'role' | 'follows' | 'may' | 'notify' | 'model', label: string) => {
    const chosen = chosenOf(setting, one);
    const { shown, more } = setting === 'model' ? shortened(choicesOf(setting, one), chosen, whole) : { shown: choicesOf(setting, one), more: false };
    return (
      <label class="card-member-setting" data-setting={setting}>
        <span class="faint">{label}</span>
        <select
          disabled={!may}
          value={chosen}
          onChange={(event) => {
            const select = event.currentTarget;
            if (select.value === MORE) seeMore(select, () => setWhole(true));
            else change({ [setting]: select.value || null });
          }}
        >
          {shown.map((choice) => (
            <option key={choice.value} value={choice.value}>
              {choice.label}
            </option>
          ))}
          {more && <option value={MORE}>See more</option>}
        </select>
      </label>
    );
  };
  const limit = (setting: 'turns' | 'cost', label: string) => {
    const now = one.own[setting];
    return (
      <label class="card-member-setting" data-setting={setting}>
        <span class="faint">{label}</span>
        <input
          type="number"
          min={setting === 'turns' ? 1 : 0.01}
          step={setting === 'turns' ? 1 : 0.01}
          disabled={!may}
          placeholder="No limit"
          value={now === null || now === undefined ? '' : String(now)}
          onInput={(event) => change({ [setting]: event.currentTarget.value === '' ? null : Number(event.currentTarget.value) })}
        />
      </label>
    );
  };
  const spend = spendSaid(one);
  return (
    <div class="card-member-settings" role="group" aria-label={`${one.name} on this card`}>
      {pick('role', 'Role here')}
      {agent && pick('follows', 'Follows the conversation')}
      {agent && pick('may', 'May change the card')}
      {agent && pick('model', 'Model for this card')}
      {agent && limit('turns', 'Most turns here')}
      {agent && limit('cost', 'Most cost here ($)')}
      {agent && spend && <p class="faint card-member-spent">{spend}</p>}
      {agent && one.applies.spend?.stopped && <p class="card-member-stopped">{one.applies.spend.stopped}</p>}
      {!agent && pick('notify', 'Notifications')}
      {may && one.marks.includes('member') && (
        <button type="button" class="ghost card-member-remove" onClick={remove}>
          Remove from card
        </button>
      )}
      {marksSaid(one.marks).length > 0 && <p class="faint card-member-why">On this card as: {marksSaid(one.marks).join(', ')}</p>}
    </div>
  );
}

/** Add member: a person or an agent, chosen by typing part of their name. */
function AddMember({ on, add }: { on: OnCard[]; add: (who: string) => Promise<Members | undefined> }) {
  const [adding, setAdding] = useState(false);
  if (!adding) {
    return (
      <button type="button" class="card-members-add" onClick={() => setAdding(true)}>
        + Add member
      </button>
    );
  }
  return <Adding on={on} add={add} done={() => setAdding(false)} />;
}

function Adding({ on, add, done }: { on: OnCard[]; add: (who: string) => Promise<Members | undefined>; done: () => void }) {
  const [typed, setTyped] = useState('');
  const people = usePeople();
  const box = useFocus<HTMLInputElement>();
  const offered = addable(typed, agents.value.map((slot) => slot.name), people, on).slice(0, 8);
  const chosen = async (who: string) => {
    if (await add(who)) done();
  };
  return (
    <div class="card-members-adding">
      <input
        ref={box}
        type="text"
        aria-label="Who to add"
        placeholder="A person or an agent, by name"
        value={typed}
        onInput={(event) => setTyped(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key === 'Escape') done();
          if (event.key === 'Enter' && offered[0]) void chosen(offered[0].who);
        }}
      />
      <ul class="card-members-offered" aria-label="Who can be added">
        {offered.map((one) => (
          <li key={one.who}>
            <button type="button" class="ghost card-members-offer" data-who={one.who} onClick={() => void chosen(one.who)}>
              <Face actor={one.kind === 'agent' ? `agent:${one.who}` : one.who} name={one.name} />
              <span>{one.name}</span>
              <span class="faint">{one.kind === 'agent' ? 'agent' : 'human'}</span>
            </button>
          </li>
        ))}
        {offered.length === 0 && <li class="faint">Nobody else to add by that name.</li>}
      </ul>
    </div>
  );
}
