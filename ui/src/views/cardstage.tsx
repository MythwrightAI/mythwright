// What a stage of a card's path opens, under the drawing in its Stages tab (in place under the stage on a phone):
// of a stay, when it came and left and how long it was there, how it came and who brought it with the note given,
// who held it, how it left with the whole of what that was said with, its round (opening that round of what it cost),
// what is being done there now,
// the agents' turns taken there with what each cost (each opening its log) and what they came to, and what was said and what happened while it was there, each opening where it is in Comments or
// History; of a step it is expected to take, what is to happen there, on what, whose it is and the rule that says
// so. Worded by `cardstage.ts` from the path and the card's history the drawer holds; nothing more is asked.

import { useLayoutEffect, useRef } from 'preact/hooks';
import { api } from '../api.ts';
import type { HistoryLine } from '../api.ts';
import { commentIn, historyIn } from '../cardasked.ts';
import { spentSaid, turnSaid } from '../cardcost.ts';
import type { Doing } from '../cardnow.ts';
import { called } from '../cardpath.ts';
import type { CardPath, Stay, Step } from '../cardpath.ts';
import { againSaid, cameTo, spentOf, stayTimes, stepSaid, stretchOf, wentFrom } from '../cardstage.ts';
import { comments, saidNow } from '../journey.ts';
import { drawer, speaker } from '../store.ts';
import { Prose } from '../ui.tsx';
import { duration, when } from '../util.ts';
import { openRow } from './records.tsx';
import { openTurnLog } from './turnlog.tsx';

/** How many of what was said and what happened in a stretch are shown before the rest is a press away in their tabs. */
const SHOWN = 8;

/** A time as a stage says it, or a dash where its history does not say. */
const at = (ms: number | null) => (ms === null ? '–' : when(ms));

/** A line of what was said or what happened there, opening where it is. */
function LineThere({ card, line, words, comment }: { card: string; line: HistoryLine; words: string; comment: boolean }) {
  return (
    <li class="stage-line" data-seq={line.seq}>
      <span class="faint stage-line-when">{when(line.ts)}</span>
      <span class="stage-line-words">{words}</span>
      <button type="button" class="ghost link stage-line-open" onClick={() => (comment ? commentIn(card, line.seq) : historyIn(card, line.seq))}>
        {comment ? 'See it in Comments' : 'See it in History'}
      </button>
    </li>
  );
}

/** Of a stay, what happened there. */
function StayOpened({ path, index, lines, now, doing, rounds, onRound }: { path: CardPath; index: number; lines: HistoryLine[] | null; now: number; doing: Doing | null; rounds: number[]; onRound: (round: number) => void }) {
  const stay: Stay = path.past[index]!;
  const card = path.card;
  const times = stayTimes(stay, now);
  const came = cameTo(stay);
  const went = wentFrom(stay);
  const turns = stay.turns ?? [];
  const stretch = lines ? stretchOf(path.past, index, lines) : null;
  const bot = speaker.value?.name ?? null;
  // The line it left by: something said opens in Comments (a question), anything else in History.
  const decided = stay.decided > 0 ? lines?.find((line) => line.seq === stay.decided) : undefined;
  const decidedSaid = decided ? comments([decided]).length > 0 : false;
  const again = againSaid(path.past, index);
  const said = stretch?.said ?? [];
  const happened = stretch?.happened ?? [];
  return (
    <>
      <h4 class="stage-detail-head">
        {called(stay.column)}
        <span class="faint stage-detail-sub">{[stay.now ? 'where it is now' : '', again].filter(Boolean).join(' · ')}</span>
      </h4>
      <dl class="stage-facts">
        <dt>Came</dt>
        <dd>{at(times.entered)}</dd>
        <dt>Left</dt>
        <dd>{stay.now ? 'still here' : at(times.left)}</dd>
        <dt>For</dt>
        <dd>{times.ms === null ? '–' : `${duration(times.ms)}${times.sofar ? ' so far' : ''}`}</dd>
        <dt>How</dt>
        <dd>
          {came.said}
          {came.note && (
            <div class="stage-words">
              <Prose text={came.note} />
            </div>
          )}
        </dd>
        {stay.who.length > 0 && (
          <>
            <dt>Held by</dt>
            <dd>{stay.who.join(', ')}</dd>
          </>
        )}
        <dt>{stay.now ? 'Now' : 'Went'}</dt>
        <dd>
          <span class={`stage-went went-${stay.went || 'here'}`}>{went.said}</span>
          {decided && (
            <button type="button" class="ghost link stage-line-open" onClick={() => (decidedSaid ? commentIn(card, decided.seq) : historyIn(card, decided.seq))}>
              {decidedSaid ? 'See it in Comments' : 'See it in History'}
            </button>
          )}
          {went.words && (
            <div class="stage-words stage-reason">
              <Prose text={went.words} />
            </div>
          )}
        </dd>
        {went.round > 0 && (
          <>
            <dt>Round</dt>
            <dd>
              {went.round}
              {rounds.includes(went.round) && (
                <button type="button" class="ghost link stage-line-open" onClick={() => onRound(went.round)}>
                  Round {went.round} of what it cost
                </button>
              )}
            </dd>
          </>
        )}
      </dl>
      {stay.now && doing && (doing.sub || doing.said) && (
        <p class={doing.live ? 'stage-doing live' : 'stage-doing'}>
          {[doing.sub, doing.said].filter(Boolean).join(': ')}
          {doing.opens && (
            <button type="button" class="ghost link stage-line-open" onClick={() => openTurnLog(card, doing.opens!.turn, doing.opens!.slot)}>
              Its log
            </button>
          )}
        </p>
      )}
      {turns.length > 0 && (
        <section class="stage-part" aria-label="Turns taken here">
          <h5>
            Turns here <span class="faint">{spentSaid(spentOf(turns))}</span>
          </h5>
          <ul class="stage-turns">
            {turns.map((turn) => (
              <li key={turn.id} class="stage-turn" data-turn={turn.id}>
                <span class="stage-line-words">{turnSaid(turn)}</span>
                <button type="button" class="ghost link stage-line-open" onClick={() => openTurnLog(card, turn.id, turn.agent)}>
                  Its log
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}
      {said.length > 0 && (
        <section class="stage-part" aria-label="Said here">
          <h5>Said here</h5>
          <ul class="stage-lines">
            {said.slice(-SHOWN).map(({ line, said: spoken }) => (
              <LineThere key={line.seq} card={card} line={line} words={`${spoken.who}: ${spoken.words}`} comment />
            ))}
          </ul>
          {said.length > SHOWN && <p class="faint stage-more">{`and ${said.length - SHOWN} said before them, in Comments`}</p>}
        </section>
      )}
      {happened.length > 0 && (
        <section class="stage-part" aria-label="What happened here">
          <h5>Happened here</h5>
          <ul class="stage-lines">
            {happened.slice(0, SHOWN).map((line) => (
              <LineThere key={line.seq} card={card} line={line} words={saidNow(line, bot)} comment={false} />
            ))}
          </ul>
          {happened.length > SHOWN && <p class="faint stage-more">{`and ${happened.length - SHOWN} more after them, in History`}</p>}
        </section>
      )}
    </>
  );
}

/** Of a step it is expected to take, what is to happen there and the rule that says so. */
function StepOpened({ path, step }: { path: CardPath; step: Step }) {
  const said = stepSaid(step);
  const openRule = () => {
    const was = drawer.value;
    void api.record(step.rule).then(
      (row) => openRow(path.project, 'stages', row, was ? () => (drawer.value = was) : undefined),
      () => undefined,
    );
  };
  return (
    <>
      <h4 class="stage-detail-head">
        {said.title}
        <span class="faint stage-detail-sub">expected</span>
      </h4>
      <dl class="stage-facts">
        <dt>What</dt>
        <dd>{said.says}</dd>
        {said.when && (
          <>
            <dt>When</dt>
            <dd>{said.when}</dd>
          </>
        )}
        {said.who && (
          <>
            <dt>Whose</dt>
            <dd>{said.who}</dd>
          </>
        )}
        {said.also.length > 0 && (
          <>
            <dt>Also</dt>
            <dd>
              {said.also.map((one) => (
                <div key={one}>{one}</div>
              ))}
            </dd>
          </>
        )}
      </dl>
      {step.rule && (
        <button type="button" class="ghost link stage-round" onClick={openRule}>
          Its rule
        </button>
      )}
    </>
  );
}

/**
 * What the stage of `chosen` (a node's key: `stay-<n>` or a step's id) opens, as the tab panel of the stages' list
 * (`id`). `onHeight` is told how tall it is drawn, for the room it is given in place on a narrow width; `place` is
 * where that is, where it is drawn in place. Closed by its ×, which gives the keyboard back to its stage (`onClose`).
 */
export function StageDetail({ id, path, chosen, lines, now, doing, rounds, onRound, onClose, place, onHeight }: { id: string; path: CardPath; chosen: string; lines: HistoryLine[] | null; now: number; doing: Doing | null; rounds: number[]; onRound: (round: number) => void; onClose: () => void; place: { x: number; y: number; w: number } | null; onHeight: (height: number) => void }) {
  const box = useRef<HTMLElement>(null);
  useLayoutEffect(() => {
    const at = box.current;
    if (!at) return;
    const measure = () => onHeight(at.getBoundingClientRect().height);
    measure();
    if (typeof ResizeObserver === 'undefined') return;
    const seen = new ResizeObserver(measure);
    seen.observe(at);
    return () => seen.disconnect();
  }, [chosen]);
  const index = chosen.startsWith('stay-') ? Number(chosen.slice(5)) : -1;
  const step = index < 0 ? path.expected.find((one) => one.id === chosen) : undefined;
  const title = index >= 0 ? called(path.past[index]?.column ?? '') : step ? stepSaid(step).title : '';
  return (
    <section
      ref={box}
      id={id}
      class={place ? 'stage-detail in-place' : 'stage-detail'}
      data-node={chosen}
      role="tabpanel"
      aria-label={`What happened in ${title}`}
      style={place ? { top: `${place.y}px`, left: `${place.x}px`, width: `${place.w}px` } : undefined}
    >
      {index >= 0 && path.past[index] ? (
        <StayOpened path={path} index={index} lines={lines} now={now} doing={path.past[index]!.now ? doing : null} rounds={rounds} onRound={onRound} />
      ) : step ? (
        <StepOpened path={path} step={step} />
      ) : null}
      <button type="button" class="ghost icon stage-detail-close" aria-label="Close" title="Close (Esc)" onClick={onClose}>
        ✕
      </button>
    </section>
  );
}
