// The agents of a channel at work, beside the line over where one writes
// that says which people are typing: counting those with a turn in hand and
// no others (the owner, card 770: "it should only count agents actively
// working on something"). With none at work nothing is there; with one or
// more, words, not a pill (the owner, card 876): "1 agent at work", "3 agents
// at work", underlined as the app's links are, with the quiet dot it had before
// on their left (the owner, 2026-12-07: the app's mark there taken back out),
// lit and breathing a few times as agents set to work (still where less
// movement is asked for). It follows the turns as they begin and end (`working`), and
// asks nothing. A channel with no agents has none.
//
// Pressed, it opens over the box a list of the agents of the channel doing
// something (the owner, 2026-12-01: at work, or with something waiting for
// them), those at work first: each one's name and what it runs on, how it
// stands (answering, at work on a card, which is pressed to open it), what
// it is doing as a bar of its steps where its program said some
// (`planbar.tsx`) or a thin one where it said none, and the ways on: Ask,
// which begins asking it in the box, Stop, which calls off what it is doing
// after asking (`turnstop.tsx`), and Details, which opens it in the Tools
// panel. Where none is at work it says so, over any with something waiting,
// with the way to everybody in the channel. An `@` typed in the
// box offers every agent and bot that can be asked.
//
// By the keyboard: Tab reaches the words, Enter opens the list at its first
// line, the arrows go from line to line, and Escape closes it, back on them.

import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { heldIn } from '../heldin.ts';
import { type Mentionable, under } from '../mentions.ts';
import { agents, projects, showCard, showMember, speaker, working } from '../store.ts';
import { waiting } from '../athand.ts';
import { projectOfCard, writesThere } from '../typing.ts';
import { agentState, classes } from '../util.ts';
import { Floating } from './offered.tsx';
import { PlanBar } from './planbar.tsx';
import { atWork } from './seen.tsx';
import { awayNow, reads, runsOn, Standing } from './who.tsx';
import { kindSign } from './signs.tsx';
import { offeredStop } from './turnstop.tsx';

// Not to take the caret out of the box, which a press on a button would.
const stay = (event: Event) => event.preventDefault();

/** What it says: how many of the channel's agents are at work. */
export function pillSaid(busy: number): string {
  return `${busy} agent${busy === 1 ? '' : 's'} at work`;
}

/** One agent of the channel doing something, as its line in the list says it. */
function Line({ one, onAsk, onClose }: { one: Mentionable; onAsk: () => void; onClose: () => void }) {
  const agent = one.kind === 'agent';
  // One the factory does not start reads what is said for itself: how it stands is not a turn's to say.
  const outside = agent ? reads(one.handle) : null;
  const turn = agent && !outside ? working.value[one.handle] : undefined;
  const held = turn ? heldIn(turn.thread) : null;
  const card = held?.card ?? null;
  const project = card ? projectOfCard(card, projects.value.map((each) => each.id)) : null;
  const state = agent && !outside ? agentState(!!turn, agents.value.find((slot) => slot.name === one.handle)) : null;
  const on = agent ? (outside ?? runsOn(one.handle)) : null;
  // At work: answering what was asked where it writes, or what it does with a card, pressed to open the card.
  const stands = turn ? (writesThere(turn) ? 'answering' : atWork(turn)) : '';
  const callOff = turn ? offeredStop(one.handle) : null;
  return (
    <div class={classes('agents-line', turn && 'busy')} role="group" aria-label={one.handle} data-handle={one.handle}>
      <div class="agents-line-head">
        {agent ? <Standing agent={one.handle} /> : <span class="asking-bot" aria-hidden="true">
            {kindSign('diamond', 7)}
          </span>}
        {/* What is said of it is under its name and whole, as where a name is offered as it is typed. */}
        <span class="asked-words">
          <strong class="asked-name">{one.handle}</strong>
          <span class="asked-under">{under(one, { state, on, away: agent && awayNow(one.handle), takes: speaker.value?.name === one.handle })}</span>
        </span>
      </div>
      {turn && (
        <div class="agents-line-stands">
          {card && project ? (
          <button
            type="button"
            class="ghost link agents-line-card"
            onMouseDown={stay}
            onClick={() => {
              onClose();
              showCard(card, project);
            }}
          >
            {stands}
          </button>
          ) : (
            <span>{stands}</span>
          )}
        </div>
      )}
      {turn && <PlanBar plan={turn.plan} doing={atWork(turn)} />}
      <div class="agents-line-do">
        <button type="button" class="ghost agents-ask" onMouseDown={stay} onClick={onAsk}>
          Ask
        </button>
        {/* What it is doing now, called off with the agent kept, asked first (card 715). */}
        {callOff && (
          <button type="button" class="ghost agents-stop" onMouseDown={stay} onClick={() => (onClose(), callOff())}>
            Stop
          </button>
        )}
        <button
          type="button"
          class="ghost agents-details"
          onMouseDown={stay}
          onClick={() => {
            onClose();
            showMember(`${one.kind}:${one.handle}`);
          }}
        >
          Details
        </button>
      </div>
    </div>
  );
}

export function AgentsPill({ those, onAsk }: { those: Mentionable[]; onAsk: (handle: string) => void }) {
  const [open, setOpen] = useState(false);
  const pill = useRef<HTMLButtonElement>(null);
  // The list is on the page's body (`offered.tsx`): a press in it is not one outside.
  const list = useRef<HTMLDivElement>(null);
  const close = (back: boolean) => {
    setOpen(false);
    if (back) pill.current?.focus();
  };
  // As the list is drawn, not a frame later: the effects that wait for the browser to paint ran after a key pressed at
  // once had gone to whatever held the keyboard before (a press does not take it, `stay`), so Escape did not close it.
  // The list is placed and shown by then (`Floating`'s own layout effect runs before this one).
  useLayoutEffect(() => {
    if (!open) return;
    // Opened, the keyboard is at its first line.
    list.current?.querySelector<HTMLElement>('.agents-ask, .agents-everyone')?.focus();
    const away = (event: Event) => {
      const inside = pill.current?.contains(event.target as Node) || list.current?.contains(event.target as Node);
      if (!inside) setOpen(false);
    };
    window.addEventListener('pointerdown', away);
    return () => window.removeEventListener('pointerdown', away);
  }, [open]);
  // The list is of those doing something: at work, or with something waiting for them (`athand.ts`). The rest are
  // the channel's members, read about where its members are.
  const busyNow = (one: Mentionable) => one.kind === 'agent' && one.handle in working.value;
  const doing = those.filter((one) => one.kind === 'agent' && (busyNow(one) || (waiting.value[one.handle]?.length ?? 0) > 0));
  doing.sort((one, other) => Number(busyNow(other)) - Number(busyNow(one)));
  const busy = those.filter(busyNow).length;
  const doingNow = doing.map((one) => one.handle).join(' ');
  // A line that had the keyboard goes when its agent's turn ends, and the sentence that none is at work when one
  // begins (its agent listed already, as one with something waiting): the keyboard, left on nothing, is given to the
  // list's first line again, where Escape and the arrows work.
  useLayoutEffect(() => {
    if (!open) return;
    const at = document.activeElement;
    if (at && at !== document.body) return;
    list.current?.querySelector<HTMLElement>('.agents-ask, .agents-everyone')?.focus();
  }, [open, doingNow, busy === 0]);
  // With none at work there is nothing to say (the list, opened while one was, stays until it is closed).
  if (!those.some((one) => one.kind === 'agent') || (busy === 0 && !open)) return null;
  const says = pillSaid(busy);
  // The arrows go from line to line, each at the same place in it; Escape closes, back on the pill.
  const keys = (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      return close(true);
    }
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
    event.preventDefault();
    const lines = [...(list.current?.querySelectorAll<HTMLElement>('.agents-line') ?? [])];
    const at = lines.findIndex((line) => line.contains(document.activeElement));
    const next = lines[Math.max(0, Math.min(lines.length - 1, at + (event.key === 'ArrowDown' ? 1 : -1)))];
    const same = document.activeElement?.classList.contains('agents-details') ? '.agents-details' : '.agents-ask';
    next?.querySelector<HTMLElement>(same)?.focus();
  };
  return (
    <span class="agents-pill-room">
      <button
        ref={pill}
        type="button"
        class={classes('agents-pill', busy > 0 && 'busy', open && 'on')}
        aria-label={says}
        title={says}
        aria-haspopup="dialog"
        aria-expanded={open}
        onMouseDown={stay}
        onClick={() => (open ? close(false) : setOpen(true))}
      >
        <span class="agents-pill-dot" aria-hidden="true" />
        <span class="agents-pill-words">{says}</span>
      </button>
      {open && (
        <Floating
          beside={() => {
            const box = pill.current?.getBoundingClientRect();
            return box ? { left: box.left, above: box.top - 4, below: box.bottom + 4, first: 'over' } : null;
          }}
          own={list}
          class="agents-list"
          role="dialog"
          label="Agents of this channel at work"
        >
          <div onKeyDown={keys}>
            {busy === 0 && (
              <p class="agents-none faint">
                None of them is at work.{' '}
                <button type="button" class="ghost link agents-everyone" onClick={() => (close(false), showMember(null))}>
                  Everyone in the channel
                </button>
              </p>
            )}
            {doing.map((one) => (
              <Line
                key={one.handle}
                one={one}
                onClose={() => close(false)}
                onAsk={() => {
                  close(false);
                  onAsk(one.handle);
                }}
              />
            ))}
          </div>
        </Floating>
      )}
    </span>
  );
}
