// Who is in a channel and adding to them, or inviting into it: the list
// the participants in the channel's head open, which ends in one line that
// adds somebody (Add a person, agent or bot, or what of those is offered),
// and the one dialog that line opens, Add or invite channel member.
//
// There are four kinds of member, picked as the dialog's first step (an
// agent's two ways each a line of its own), then filled in (`picklines.tsx`). An agent
// works from a slot, on a model, or is a program from outside that is
// invited (`addagent.tsx`). A person has an account on this installation,
// or is invited to make one. A bot is a blueprint taking part under a
// name of its own: it answers by itself, with no model behind it. A
// council is several agents asked one thing (`addcouncil.tsx`). Who is
// offered which, and what is said, is `memberadded.ts`; the daemon holds
// each, and what it refuses is said in its sentence with the dialog
// staying.

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Channel, Member } from '../api.ts';
import { isExternal, markOf } from '../external.ts';
import type { Listed } from '../given.ts';
import { covers } from '../holds.ts';
import { hashed, mayAdd } from '../kept.ts';
import { handleOf } from '../mentions.ts';
import { LINES, invitedSaid, inviting, kindOfLine, kindsOffered, lineCalled, linesOffered, nobodySaid, opensOn } from '../memberadded.ts';
import type { Kind, Line } from '../memberadded.ts';
import { waysOffered } from '../agentadded.ts';
import { settingsOf } from '../membersettings.ts';
import { agents, me, openTab, toast } from '../store.ts';
import { actorKind, classes, initials, isBot } from '../util.ts';
import { Modal } from '../ui.tsx';
import { AddAgent, InvitedInto } from './addagent.tsx';
import { AddCouncil } from './addcouncil.tsx';
import { FillHead, Kept, PickLines } from './picklines.tsx';
import type { InvitedHere } from './addagent.tsx';
import { Invitation, copy } from './external.tsx';
import { MemberSettings } from './membersettings.tsx';
import { addCalled, addedSaid } from '../invited.ts';
import { signs } from './signs.tsx';
import { runsOn } from './who.tsx';

/** What the dialog is called. */
const CALLED = 'Add or invite channel member';

/** Who is signed in, as what is offered goes by. */
function asker() {
  const who = me.value;
  return who ? { actor: who.actor, scopes: who.principal.scopes, owner: who.account?.role === 'owner' } : null;
}

/** The kinds the one signed in is offered beside `channel`: none, and there is no line that adds. */
function offeredHere(channel: Channel): Kind[] {
  const by = asker();
  return by ? kindsOffered(channel, by, me.value?.can_invite ?? false) : [];
}

/** How people, agents and bots are told apart in a few words. One the factory does not start runs on nothing it knows of. */
function kindOf(member: Member): string {
  const kind = actorKind(member.actor);
  if (kind === 'agent') {
    const name = member.actor.slice('agent:'.length);
    const slot = agents.value.find((one) => one.name === name);
    // Away while it has joined, follows nothing and is not at work: nothing answers what is said to it here until it
    // connects. Working while it asks the factory with no stream open (card 1490).
    const mark = isExternal(slot) && slot ? markOf(slot) : null;
    if (isExternal(slot)) return mark ? `agent (external) · ${mark}` : 'agent (external)';
    return ['agent', runsOn(name)].filter(Boolean).join(' · ');
  }
  if (isBot(kind) || kind === 'council') return kind;
  return member.actor === me.value?.actor ? 'human · you' : 'human';
}

/** Somebody among faces: who, their name, and under it in fewer words what they are. */
export interface FaceOf {
  actor: string;
  name: string;
  kind: string;
}

/** A face: the initials of a name, in the colour of what kind of somebody it is. */
export function Face({ actor, name }: { actor: string; name: string }) {
  return <span class={classes('avatar', 'face', actorKind(actor))}>{initials(name)}</span>;
}

/** People first: theirs are the faces, while there are any. */
export function peopleFirst<T extends { actor: string }>(all: readonly T[]): T[] {
  const order = { user: 0, agent: 1, conductor: 2, bot: 2, council: 3, system: 4 };
  return [...all].sort((a, b) => order[actorKind(a.actor)] - order[actorKind(b.actor)]);
}

/**
 * Who is somewhere: a few faces, one over the edge of the next, and how
 * many there are, `after` the number saying what they are. Pressing it
 * lists them all, over the page and moving nothing; `line`, where there
 * is one, ends the list, set apart under them (`children` is drawn beside,
 * as what that line opens). It is what a channel's head shows of who is
 * in it, and a card's Comments of who is here.
 *
 * With `pick`, each of them is pressed to open them (a card's members);
 * without, who is in it has nothing to press. The arrows, Home and End go
 * through what can be pressed in the list, and the keyboard passes by a
 * line that only says something, as a menu does. Opened from the
 * keyboard, the list has it at the first that can be pressed; Escape puts
 * the list away and gives it back to what opened it.
 */
export function FacesMenu({ people, after, label, line, pick, class: also, children }: { people: FaceOf[]; after: (count: number) => string; label: string; line?: { called: string; press: () => void } | null; pick?: (one: FaceOf) => void; class?: string; children?: ComponentChildren }) {
  const [open, setOpen] = useState<false | 'pointer' | 'keys'>(false);
  const box = useRef<HTMLDivElement>(null);
  const opener = useRef<HTMLButtonElement>(null);
  const lineAt = useRef<HTMLButtonElement>(null);
  // Listened to from the frame the list is drawn in, which the line is reached from at once; opened from the
  // keyboard, the list has it at its line as it is drawn.
  useLayoutEffect(() => {
    if (!open) return;
    const pressable = () => [...(box.current?.querySelectorAll<HTMLElement>('.menu [role="menuitem"]:not([aria-disabled="true"])') ?? [])];
    if (open === 'keys') (pressable()[0] ?? box.current?.querySelector<HTMLElement>('.menu'))?.focus();
    const away = (event: Event) => {
      if (event instanceof KeyboardEvent) {
        if (event.key === 'Escape') {
          const had = box.current?.contains(document.activeElement);
          setOpen(false);
          if (had) opener.current?.focus();
          return;
        }
        const all = pressable();
        if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key) && all.length > 0) {
          event.preventDefault();
          const at = all.indexOf(document.activeElement as HTMLElement);
          const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: all.length - 1 }[event.key] ?? 0;
          all[(to + all.length) % all.length]!.focus();
        }
        return;
      }
      if (!box.current?.contains(event.target as Node)) setOpen(false);
    };
    window.addEventListener('pointerdown', away);
    window.addEventListener('keydown', away);
    return () => {
      window.removeEventListener('pointerdown', away);
      window.removeEventListener('keydown', away);
    };
  }, [open]);
  const all = peopleFirst(people);
  return (
    <div class={classes('menu-anchor', also)} ref={box}>
      <button
        ref={opener}
        type="button"
        class="ghost participants"
        aria-haspopup="menu"
        aria-expanded={!!open}
        aria-label={`${all.length}${after(all.length)}`}
        onClick={(event) => setOpen(open ? false : event.detail === 0 ? 'keys' : 'pointer')}
      >
        <span class="faces" aria-hidden="true">
          {all.slice(0, 3).map((one) => (
            <span key={one.actor}>
              <Face actor={one.actor} name={one.name} />
            </span>
          ))}
        </span>
        <span>
          {all.length}
          {/* The words are left out where there is no room for them: the faces say what is counted. */}
          <span class="roomy">{after(all.length)}</span>
        </span>
      </button>
      {open && (
        <div class="menu people" role="menu" aria-label={label} tabIndex={-1}>
          {/* Who is in it scrolls where they are many, and the line that adds stays in view under them. */}
          <div class="people-list" role="none">
            {all.map((one) => (
              // The name, and under it in fewer words what they are: a long name wraps whole within the list, which
              // is never wider than the window and never scrolls sideways.
              pick ? (
                <button
                  key={one.actor}
                  type="button"
                  class="person person-pressed"
                  role="menuitem"
                  data-actor={one.actor}
                  title={`Open ${one.name}`}
                  onClick={() => {
                    setOpen(false);
                    pick(one);
                  }}
                >
                  <Face actor={one.actor} name={one.name} />
                  <span class="person-said">
                    <strong class="person-name">{one.name}</strong>
                    <span class="faint person-kind">{one.kind}</span>
                  </span>
                </button>
              ) : (
                <div key={one.actor} class="person" role="menuitem" aria-disabled="true" data-actor={one.actor}>
                  <Face actor={one.actor} name={one.name} />
                  <span class="person-said">
                    <strong class="person-name">{one.name}</strong>
                    <span class="faint person-kind">{one.kind}</span>
                  </span>
                </div>
              )
            ))}
          </div>
          {line && (
            <button
              ref={lineAt}
              type="button"
              class="people-add"
              role="menuitem"
              aria-haspopup="dialog"
              onClick={() => {
                setOpen(false);
                line.press();
              }}
            >
              <span class="people-add-mark" aria-hidden="true">
                {signs.plus()}
              </span>
              <span>{line.called}</span>
            </button>
          )}
        </div>
      )}
      {children}
    </div>
  );
}

/** Who is in the channel, in its head (`FacesMenu`), the list ending in the one line that adds somebody (`lineCalled`), for whoever may add anybody; nobody else has the line. */
export function Participants({ members, channel }: { members: Member[]; channel: Channel }) {
  const [adding, setAdding] = useState(false);
  const called = lineCalled(offeredHere(channel));
  return (
    <FacesMenu
      people={members.map((member) => ({ actor: member.actor, name: member.name, kind: kindOf(member) }))}
      after={(count) => (count === 1 ? ' participant' : ' participants')}
      label="Participants"
      line={called ? { called, press: () => setAdding(true) } : null}
    >
      {adding && <AddChannelMember channel={channel} onClose={() => setAdding(false)} />}
    </FacesMenu>
  );
}

/** The mark of each line of the first step. */
const MARKS: Record<Line, () => ComponentChildren> = { runs: signs.robot, outside: signs.globe, person: signs.person, bot: signs.bolt, council: signs.chat };

/**
 * The dialog, picked then filled (card 829): first what is to be added, a line each (an agent run here, one from
 * outside, a person, a bot, a council: those the asker may add, `linesOffered`), then the line's form, under its title,
 * with the way back keeping what was typed. With one line, or asked for a kind that is offered (`begins`: a channel
 * with no agent asks for one), its form is shown at once.
 */
export function AddChannelMember({ channel, onClose, begins }: { channel: Channel; onClose: () => void; begins?: Kind }) {
  const lines = linesOffered(offeredHere(channel), waysOffered(me.value?.principal.scopes ?? []));
  const [at, setAt] = useState<Line | null>(() => opensOn(lines, begins));
  const [seen, setSeen] = useState<Line[]>(() => (at ? [at] : []));
  const [was, setWas] = useState<Line | null>(null);
  const [invited, setInvited] = useState<InvitedHere | null>(null);
  if (invited) {
    return (
      <Invitation made={invited.invited} onClose={onClose}>
        <InvitedInto made={invited} channel={hashed(channel)} />
      </Invitation>
    );
  }
  const now = at && lines.includes(at) ? at : null;
  const pick = (line: Line) => {
    setSeen((had) => (had.includes(line) ? had : [...had, line]));
    setAt(line);
  };
  const pickable = lines.map((line, nth) => {
    const [, title, says] = LINES.find(([one]) => one === line)!;
    // A rule between an agent's ways and the rest.
    return { key: line, mark: MARKS[line](), title, says, apart: nth > 0 && kindOfLine(line) !== 'agent' && kindOfLine(lines[nth - 1]!) === 'agent' };
  });
  return (
    <Modal onClose={onClose} class={classes('add-member', now && 'filling')}>
      {now === null ? (
        <>
          <h2>{CALLED}</h2>
          <PickLines lines={pickable} label="What to add" onPick={pick} first={was} />
        </>
      ) : (
        <FillHead
          title={LINES.find(([one]) => one === now)![1]}
          onBack={
            lines.length > 1
              ? () => {
                  setWas(now);
                  setAt(null);
                }
              : undefined
          }
        />
      )}
      {channel.kept && <p class="muted add-member-kept">They will read everything said here so far.</p>}
      <Kept
        seen={seen.filter((line) => lines.includes(line))}
        at={now}
        form={(line) =>
          line === 'runs' || line === 'outside' ? (
            <AddAgent channel={channel.id} way={line} onClose={onClose} onInvited={setInvited} />
          ) : line === 'person' ? (
            <AddPerson channel={channel} onClose={onClose} focus />
          ) : line === 'bot' ? (
            <AddBot channel={channel} onClose={onClose} focus />
          ) : (
            <AddCouncil channel={channel} onClose={onClose} focus />
          )
        }
      />
    </Modal>
  );
}

/** The caret put in `ref` as a part is first drawn, where it is to begin there. */
function useBegins<T extends HTMLElement>(focus: boolean) {
  const ref = useRef<T>(null);
  useLayoutEffect(() => {
    if (focus) ref.current?.focus();
  }, []);
  return ref;
}

/**
 * Adds someone who has an account here, chosen among those who are not in
 * the channel, with what they may ask of the factory under them; and, for
 * whoever may invite, makes an invitation to register for somebody who
 * has none, shown this once.
 */
function AddPerson({ channel, onClose, focus }: { channel: Channel; onClose: () => void; focus: boolean }) {
  const [people, setPeople] = useState<Member[] | null>(null);
  // What each account holds is read by whoever manages the factory, and by nobody else.
  const [accounts, setAccounts] = useState<Listed[] | null>(null);
  const [picked, setPicked] = useState('');
  const [code, setCode] = useState('');
  const [wrong, setWrong] = useState('');
  const [busy, setBusy] = useState(false);
  const first = useBegins<HTMLInputElement>(focus);
  const by = asker();
  const mine = by?.scopes ?? [];
  useEffect(() => {
    api
      .people()
      .then(setPeople)
      .catch((err) => {
        setPeople([]);
        setWrong(err instanceof Error ? err.message : String(err));
      });
    if (covers(mine, 'admin')) void api.accounts().then((answer) => setAccounts(answer.accounts as Listed[]), () => setAccounts([]));
  }, []);
  const adds = by ? mayAdd(channel, by) : false;
  const here = new Set(channel.members.map((member) => member.actor));
  const others = (people ?? []).filter((person) => !here.has(person.actor));
  const nobody = people === null ? null : nobodySaid(people.length, others.length);
  const invites = inviting(me.value?.can_invite ?? false, mine);
  const chosen = others.find((person) => person.actor === picked) ?? others[0] ?? null;
  const account = chosen ? (accounts?.find((one) => `user:${one.id}` === chosen.actor) ?? null) : null;
  const sections = chosen ? settingsOf({ kind: 'person', name: chosen.name, account }, mine) : [];
  const add = async (event: Event) => {
    event.preventDefault();
    if (!chosen || busy) return;
    setBusy(true);
    setWrong('');
    try {
      const added = await api.addPerson(channel.id, chosen.actor);
      toast(addedSaid(chosen.name, hashed(channel), !!added.invitation));
      onClose();
    } catch (err) {
      setWrong(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };
  const makeInvitation = async () => {
    setWrong('');
    try {
      // Whoever registers with it is added to this channel, or asked to join it, as it says then (card 278).
      setCode((await api.invite(undefined, [channel.id])).code);
    } catch (err) {
      setWrong(err instanceof Error ? err.message : String(err));
    }
  };
  return (
    <form class="stack add-person" onSubmit={(event) => void add(event)}>
      {adds && (
        <>
          <p class="muted">Anyone with an account on this installation can be {channel.asks_first ? 'invited' : 'added'} to {hashed(channel)}.</p>
          {people === null ? (
            <p class="faint">Looking up who has an account here</p>
          ) : nobody ? (
            <p>{nobody}</p>
          ) : (
            <div class="add-people" role="radiogroup" aria-label="Who is added">
              {others.map((person, index) => (
                <label key={person.actor} class={`add-person-line${chosen?.actor === person.actor ? ' chosen' : ''}`} data-actor={person.actor}>
                  <input ref={index === 0 ? first : undefined} type="radio" name="add-person" value={person.actor} checked={chosen?.actor === person.actor} onChange={() => setPicked(person.actor)} />
                  <span class="truncate">{person.name}</span>
                </label>
              ))}
            </div>
          )}
          {chosen && <MemberSettings sections={sections} scopes={[]} onScopes={() => {}} onAccount={(changed) => setAccounts((accounts ?? []).map((one) => (one.id === changed.id ? changed : one)))} />}
        </>
      )}
      {invites !== 'nothing' && (
        <div class="stack add-person-invite">
          <strong>Someone who has no account yet</strong>
          {invites === 'invite' ? (
            code ? (
              <>
                <p>Their invitation, shown this once:</p>
                <div class="invite-shown">
                  <code class="code-box invite-code">{code}</code>
                  <button type="button" onClick={() => void copy(code, 'The invitation')}>
                    Copy
                  </button>
                </div>
                <p class="muted invited-person">{invitedSaid(hashed(channel), channel.asks_first)}</p>
              </>
            ) : (
              <>
                <p class="muted">They join this installation with an invitation: a code that works once. Make one and give it to them.</p>
                <div class="row">
                  <button type="button" onClick={() => void makeInvitation()}>
                    Make an invitation
                  </button>
                </div>
              </>
            )
          ) : (
            <>
              <p class="muted">The free plan is for one person. Inviting others needs the premium plan, which is chosen in System.</p>
              <div class="row">
                <button
                  type="button"
                  onClick={() => {
                    onClose();
                    openTab({ kind: 'settings' });
                  }}
                >
                  Open System
                </button>
              </div>
            </>
          )}
        </div>
      )}
      {wrong && (
        <p role="alert" class="error-text">
          {wrong}
        </p>
      )}
      <div class="row modal-foot">
        <button type="button" onClick={onClose}>
          {chosen && adds ? 'Cancel' : 'Done'}
        </button>
        {chosen && adds && (
          <button class="primary" type="submit" disabled={busy}>
            {addCalled(chosen.name, channel.asks_first)}
          </button>
        )}
      </div>
    </form>
  );
}

/** The blueprint that ships for a bot of the simplest kind. */
const BOT = 'std/bot';

/**
 * Adds a bot: applies the bot blueprint to this channel. A bot of another
 * kind is any blueprint that joins a channel and answers messages in it,
 * applied like any other.
 */
function AddBot({ channel, onClose, focus }: { channel: Channel; onClose: () => void; focus: boolean }) {
  const [name, setName] = useState('');
  const [run, setRun] = useState('echo "You said: $MESSAGE"');
  const [wrong, setWrong] = useState('');
  const [busy, setBusy] = useState(false);
  const input = useBegins<HTMLInputElement>(focus);
  const handle = handleOf(name);
  const taken = channel.members.some((member) => member.actor === `bot:${handle}` || member.actor === `agent:${handle}`);
  const submit = async (event: Event) => {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setWrong('');
    try {
      await api.apply({
        blueprint: BOT,
        // One instance for each bot in each channel; adding it again changes that one.
        key: `bot-${handle}-${channel.name}`,
        project: channel.project ?? undefined,
        params: { channel: channel.name, name: name.trim(), run },
      });
      toast(`${name.trim()} is joining ${hashed(channel)}. Write @${handle} to ask it.`);
      onClose();
    } catch (err) {
      setWrong(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };
  return (
    <form class="stack add-bot" onSubmit={(event) => void submit(event)}>
      <p class="muted">
        A bot is a blueprint taking part in the channel: it answers by itself, the same way every time, with no model behind it. This
        one (<code>{BOT}</code>) answers, when someone writes @name, with what a command prints.
      </p>
      <label>
        Name
        <input ref={input} required value={name} placeholder="uptime" onInput={(event) => setName(event.currentTarget.value)} />
        {handle && <span class="muted">{taken ? `There is already an @${handle} in this channel.` : `People will address it as @${handle}.`}</span>}
      </label>
      <label>
        Answers with what this command prints
        <textarea class="mono" rows={2} required value={run} onInput={(event) => setRun(event.currentTarget.value)} />
        <span class="muted">
          It runs on this device each time the bot is mentioned. The message reaches it as <code>$MESSAGE</code> and its author as{' '}
          <code>$AUTHOR</code>; what people write is never part of the command itself.
        </span>
      </label>
      <p class="muted">
        It runs as a process of the blueprint, listed under Activity; stopping that process takes the bot out of the channel. A
        blueprint of your own that joins a channel and answers in it is a bot too.
      </p>
      {wrong && (
        <p role="alert" class="error-text">
          {wrong}
        </p>
      )}
      <div class="row modal-foot">
        <button type="button" onClick={onClose}>
          Cancel
        </button>
        <button class="primary" type="submit" disabled={busy || !handle || taken}>
          Add bot
        </button>
      </div>
    </form>
  );
}
