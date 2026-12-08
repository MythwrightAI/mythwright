// The client's own date picker (card 849), in place of the system's date
// field wherever a date is chosen: a table's cell, a record's and a card's
// form, a document's properties, a filter's exact date, an automation's
// value and a release's day. The day reads as it does anywhere else (`Dec
// 3, 2026`, with a calendar's mark before it); pressed, a calendar in the
// theme opens under it (`Popover`): a month as six weeks from Monday, the
// day chosen in grey and today ringed, arrows for the month and the year,
// a box a day is typed in (`dayRead`: `Dec 19`, `2026-12-19`, `tomorrow`),
// Today and Clear. The days go by keys as a menu's lines do: the arrows a
// day or a week, Page Up and Page Down a month (and a year with Shift), Home
// and End the week's ends, Enter chooses; Escape closes it with nothing
// changed. The days are in `days.ts`.

import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { dayRead, dayWritten, daysAfter, isDay, isMoment, monthGrid, monthsAfter, monthWritten, partsOf, todayAt, weekOf } from '../days.ts';
import { classes } from '../util.ts';
import { Popover } from './popover.tsx';
import { signs } from './signs.tsx';

const WEEK = ['Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa', 'Su'];
const WEEK_SAID = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];

export interface DayPickProps {
  /** The day chosen, as kept (`YYYY-MM-DD`), or nothing. */
  value: string | null | undefined;
  /** A day chosen, or nothing where it was cleared. */
  onChange: (day: string | null) => void;
  /** What the day is of, for whoever reads the page out: the field's name. */
  label: string;
  /** What it says where no day is chosen. */
  empty?: string;
  class?: string;
  /** Open as it is drawn (a cell being changed): closed with nothing chosen, `onClose` is told. */
  opened?: boolean;
  onClose?: () => void;
  /** Nothing may be chosen: drawn, and not pressed. */
  closed?: string | null;
}

export function DayPick({ value, onChange, label, empty = 'Empty', class: more, opened = false, onClose, closed = null }: DayPickProps) {
  const opener = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(opened);
  // A day with its time is chosen as its day, and keeps its time (card 1093).
  const day = isMoment(value) ? value.slice(0, 10) : isDay(value) ? value : null;
  const time = isMoment(value) ? value.slice(10) : '';
  const close = () => {
    setOpen(false);
    onClose?.();
  };
  const chosen = (next: string | null) => {
    setOpen(false);
    opener.current?.focus({ preventScroll: true });
    onChange(next && time ? next + time : next);
  };
  return (
    <>
      <button
        ref={opener}
        type="button"
        class={classes('ghost', 'day-pick', more, !day && 'is-empty', closed !== null && 'closed')}
        aria-label={`${label}: ${day ? dayWritten(value!) : empty}`}
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-disabled={closed !== null}
        title={closed ?? `Choose ${label}`}
        onClick={() => closed === null && setOpen(!open)}
      >
        {signs.calendar()}
        <span class="day-pick-said">{day ? dayWritten(value!) : typeof value === 'string' && value ? value : empty}</span>
      </button>
      {open && closed === null && (
        <Popover opener={opener} label={`Choose ${label}`} class="day-pop" width={268} first=".day-cell[tabindex='0']" onClose={close}>
          <Month day={day} onChoose={chosen} />
        </Popover>
      )}
    </>
  );
}

/** The calendar itself: the month shown, its days, the box a day is typed in, Today and Clear. */
function Month({ day, onChoose }: { day: string | null; onChoose: (day: string | null) => void }) {
  const today = todayAt(new Date());
  // The day the keyboard is on, which the month shown follows.
  const [at, setAt] = useState(day ?? today);
  const [typed, setTyped] = useState(day ? dayWritten(day) : '');
  const [wrong, setWrong] = useState(false);
  const grid = useRef<HTMLDivElement>(null);
  const { year, month } = partsOf(at);
  const days = monthGrid(year, month);
  // The keyboard goes with the day moved to, once the month it is in is drawn (a day of the month before stands in this
  // one's first week too, and is not the one to go to).
  const moved = useRef(false);
  useLayoutEffect(() => {
    if (!moved.current) return;
    moved.current = false;
    grid.current?.querySelector<HTMLElement>(`[data-day="${at}"]`)?.focus({ preventScroll: true });
  }, [at]);
  const go = (next: string) => {
    moved.current = true;
    setAt(next);
  };
  const key = (event: KeyboardEvent) => {
    const moves: Record<string, () => string> = {
      ArrowLeft: () => daysAfter(at, -1),
      ArrowRight: () => daysAfter(at, 1),
      ArrowUp: () => daysAfter(at, -7),
      ArrowDown: () => daysAfter(at, 7),
      PageUp: () => monthsAfter(at, event.shiftKey ? -12 : -1),
      PageDown: () => monthsAfter(at, event.shiftKey ? 12 : 1),
      Home: () => weekOf(at).first,
      End: () => weekOf(at).last,
    };
    const move = moves[event.key];
    if (move) {
      event.preventDefault();
      go(move());
    } else if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      onChoose(at);
    }
  };
  const read = () => {
    const said = typed.trim() === '' ? null : dayRead(typed, today);
    if (typed.trim() !== '' && said === null) return setWrong(true);
    onChoose(said);
  };
  return (
    <div class="day-month">
      <input
        type="text"
        class={classes('day-typed', wrong && 'wrong')}
        aria-label="Type a date"
        aria-invalid={wrong ? 'true' : undefined}
        placeholder={dayWritten(today)}
        value={typed}
        onInput={(event) => {
          setTyped(event.currentTarget.value);
          setWrong(false);
          const said = dayRead(event.currentTarget.value, today);
          if (said) setAt(said);
        }}
        onKeyDown={(event) => {
          if (event.key !== 'Enter') return;
          event.preventDefault();
          read();
        }}
      />
      <div class="day-head">
        <button type="button" class="ghost icon day-turn" aria-label="The year before" title="The year before (Shift and Page Up)" onClick={() => go(monthsAfter(at, -12))}>
          «
        </button>
        <button type="button" class="ghost icon day-turn" aria-label="The month before" title="The month before (Page Up)" onClick={() => go(monthsAfter(at, -1))}>
          ‹
        </button>
        <span class="day-month-said" aria-live="polite">
          {monthWritten(year, month)}
        </span>
        <button type="button" class="ghost icon day-turn" aria-label="The next month" title="The next month (Page Down)" onClick={() => go(monthsAfter(at, 1))}>
          ›
        </button>
        <button type="button" class="ghost icon day-turn" aria-label="The next year" title="The next year (Shift and Page Down)" onClick={() => go(monthsAfter(at, 12))}>
          »
        </button>
      </div>
      <div class="day-grid" role="grid" aria-label={monthWritten(year, month)} ref={grid} onKeyDown={key}>
        <div class="day-row" role="row">
          {WEEK.map((one, nth) => (
            <span key={one} class="day-weekday" role="columnheader" aria-label={WEEK_SAID[nth]}>
              {one}
            </span>
          ))}
        </div>
        {Array.from({ length: 6 }, (_, week) => (
          <div key={week} class="day-row" role="row">
            {days.slice(week * 7, week * 7 + 7).map((one) => (
              <button
                key={one.day}
                type="button"
                role="gridcell"
                class={classes('day-cell', !one.inMonth && 'other', one.day === today && 'today')}
                data-day={one.day}
                aria-selected={one.day === day}
                aria-current={one.day === today ? 'date' : undefined}
                aria-label={dayWritten(one.day)}
                tabIndex={one.day === at ? 0 : -1}
                onClick={() => onChoose(one.day)}
                onFocusIn={() => one.day !== at && setAt(one.day)}
              >
                {partsOf(one.day).date}
              </button>
            ))}
          </div>
        ))}
      </div>
      <div class="day-foot">
        <button type="button" class="ghost day-today" onClick={() => onChoose(today)}>
          Today
        </button>
        <span class="grow" />
        <button type="button" class="ghost day-clear" onClick={() => onChoose(null)}>
          Clear
        </button>
      </div>
    </div>
  );
}
