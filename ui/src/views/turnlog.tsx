// The log of an agent's turn on a card, in the drawer: every line its program printed as it worked, kept by the
// daemon as it was said (`GET /api/board/items/{id}/turns/{turn}/log`, `agents::doing`). Opened by pressing the
// stage the card is in on its Stages tab, with the way back to the card. Read once; then each line its program
// prints is followed as it comes (`agent.output`, which says its turn) and put under what was read, and the turn's
// end is said when it is heard (`agent.turn.finished`). Nothing is asked again.

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { LogLine } from '../api.ts';
import { drawer } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { LogBox } from './run.tsx';

/** Shows the log of the turn `turn` of `slot` on `card` in the drawer. */
export function openTurnLog(card: string, turn: string, slot: string): void {
  drawer.value = { title: `${slot} on ${card}`, body: () => <TurnLog key={turn} card={card} turn={turn} slot={slot} /> };
}

function TurnLog({ card, turn, slot }: { card: string; turn: string; slot: string }) {
  const [lines, setLines] = useState<LogLine[] | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [ended, setEnded] = useState<string | null>(null);
  // What was heard before the reading came back is put after what it holds.
  const early = useRef<LogLine[]>([]);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    void call<{ lines: LogLine[] }>('GET', `/board/items/${encodeURIComponent(card)}/turns/${encodeURIComponent(turn)}/log`).then(
      (read) => {
        const last = read.lines.at(-1)?.ts ?? 0;
        const after = early.current.filter((one) => one.ts > last);
        setLines([...read.lines, ...after.map((one, at) => ({ ...one, line: read.lines.length + at + 1 }))]);
      },
      (error: unknown) => setFailed(error instanceof Error ? error.message : String(error)),
    );
  }, [card, turn]);
  useEvents(
    ['agent.output', 'agent.turn.finished'],
    (event) => {
      if (event.data?.turn !== turn) return;
      if (event.topic === 'agent.turn.finished') {
        setEnded(event.data?.ok === true ? 'Its turn ended.' : `Its turn ended without an answer${event.data?.error ? `: ${event.data.error}` : '.'}`);
        return;
      }
      const text = String(event.data?.text ?? '');
      setLines((was) => {
        if (was === null) {
          early.current.push({ line: 0, ts: event.ts, stream: 'o', text });
          return was;
        }
        return [...was, { line: was.length + 1, ts: event.ts, stream: 'o', text }];
      });
    },
    [turn],
  );
  // Kept at its foot as lines come, as a terminal is.
  useLayoutEffect(() => {
    const at = box.current;
    if (at) at.scrollTop = at.scrollHeight;
  }, [lines?.length]);
  return (
    <div class="stack turn-log" aria-label={`What ${slot}'s program printed on ${card}`}>
      <p class="faint">What {slot}'s program printed as it worked on {card}, as it said it.</p>
      {failed && <p class="error">{failed}</p>}
      {!failed && lines === null && <p class="faint">Reading</p>}
      {lines && <LogBox lines={lines} boxRef={box} />}
      {ended && <p class="faint turn-log-ended">{ended}</p>}
    </div>
  );
}
