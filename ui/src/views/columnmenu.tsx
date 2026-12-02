// The one button at the head of every column of a board, and the one menu
// it opens: the column's **Rules** (what the factory's bot does with its
// cards, each rule a sentence beside the bot's face, as the daemon says
// it, `rules.ts`; what a rule that moves cards into it says; pausing a
// rule, and adding one), then **Filter** (this column's cards alone, by
// label, kind, assignee, what they are part of, and words in them) and
// **Sort** (as placed, newest, priority, due), both kept with the board's
// view (`lanes.ts`). The button is marked while a rule of the column is
// paused or the column is held to some of its cards, and the head then
// says how many of how many are shown, with a press to show them all.
// It opens on a press, the keyboard's menu key or Shift and F10 on the
// column's head, and a long press under a finger, as a view's tab does.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';
import { api } from '../api.ts';
import { coalesce } from '../events.ts';
import { a, setUpOf, staged } from '../columnset.ts';
import type { SetTable } from '../columnset.ts';
import { cleared, filterable, filtering, SORTS, toggled } from '../lanes.ts';
import type { Sort } from '../lanes.ts';
import { NO_RULES, REREAD, buttonSays, changeSays, marked, pauseSays, rereads, ruleUnder, titled } from '../rules.ts';
import type { BoardRules, ColumnSaid } from '../rules.ts';
import type { Sat } from '../sits.ts';
import { attempt, me } from '../store.ts';
import { covers } from '../holds.ts';
import type { Field, Lane, Named, Row } from '../table.ts';
import { Modal, useEvents, useFocus } from '../ui.tsx';
import { LONG_PRESS, opensMenu } from '../viewmenu.ts';
import { askRow } from './columnset.tsx';
import { calledIn } from './layouts.tsx';
import { Face } from './participants.tsx';
import { openRow } from './records.tsx';
import { amend, offer, offeredBy, putAway } from './rowmenu.tsx';
import type { Offered, Said } from './rowmenu.tsx';
import { signs } from './signs.tsx';

/**
 * The rules of `project`'s board: read once there is a board, and again
 * after what changes what they say (a card moved or given, an agent's
 * turn, a row of the fleet's tables), a few at a time.
 */
export function useRules(project: string, there: boolean): BoardRules {
  const [now, setNow] = useState<BoardRules>(NO_RULES);
  const read = useMemo(() => {
    let left = false;
    const again = coalesce(() => {
      if (!there) return;
      void api
        .boardRules(project)
        .then((read) => !left && setNow(read))
        .catch(() => undefined);
    }, 100);
    return { again, leave: () => (left = true) };
  }, [project, there]);
  useEffect(() => {
    read.again();
    return read.leave;
  }, [read]);
  useEvents(REREAD, (event) => rereads(event, project) && read.again(), [project], read.again);
  return now;
}

/** What the menu of a column is opened with. */
export interface ColumnMenuProps {
  project: string;
  column: string;
  /** The tables beside the board, with their rows. */
  sat: Sat[];
  /** What the daemon says of the column's rules, and the bot's name. */
  said: ColumnSaid | undefined;
  bot: string;
  /** What the column shows of its cards, and how many it shows of how many; and the order the whole view shows cards in, which a column that says none of its own follows. */
  lane: Lane;
  sort?: Sort;
  shown: number;
  total: number;
  /** The board's fields, its cards in this column as rows, and what the fields name. */
  fields: Field[];
  rows: Row[];
  named?: Named;
  /** Changes what the column shows; nothing where the view is not the reader's to change. */
  onLane?: (lane: Lane) => void;
}

/** The latest lane of each column, by project and column: what a switch of an open menu reads as it is pressed again. */
const latest = new Map<string, Lane>();

/** A line that only says something, beside the bot's face. */
function botSays(bot: string, words: string, under?: string): Said {
  return {
    said: (
      <span class="rule-said">
        <Face actor={`bot:${bot}`} name={bot} />
        <span class="rule-words">
          <span>{words}</span>
          {under && <span class="faint rule-under">{under}</span>}
        </span>
      </span>
    ),
  };
}

const heading = (words: string, apart: boolean): Said => ({ said: <span class="menu-heading">{words}</span>, apart });

/** The menu's lines, as things stand when it is opened. */
function lines(props: ColumnMenuProps, words: (lane: Lane) => void): (Offered | Said)[] {
  const { project, column, sat, said, bot, fields, rows, named, onLane } = props;
  const key = `${project}/${column}`;
  const lane = () => latest.get(key) ?? props.lane;
  const set = (next: Lane) => {
    latest.set(key, next);
    onLane?.(next);
  };
  const held = me.value?.principal.scopes ?? [];
  const stages = (sat as Sat<SetTable>[]).find(({ table }) => staged(table));
  const writesRules = stages !== undefined && covers(held, 'records:write') && (!stages.table.takes || covers(held, stages.table.takes));
  const out: (Offered | Said)[] = [heading('Rules', false)];
  for (const rule of said?.rules ?? []) {
    out.push(botSays(bot, rule.says, ruleUnder(rule) || undefined));
    const row = stages?.rows?.find((one) => one.id === rule.row);
    if (writesRules && rule.takes) {
      out.push({
        label: pauseSays(rule, column),
        mark: rule.paused ? signs.play() : signs.pause(),
        act: () => void attempt(() => api.setRecord(rule.row, { paused: !rule.paused })),
      });
    }
    if (row && stages) out.push({ label: changeSays(rule), mark: signs.pencil(), act: () => openRow(project, stages.table.name, row) });
  }
  for (const words of said?.brings ?? []) out.push(botSays(bot, words));
  if ((said?.rules.length ?? 0) === 0 && (said?.brings.length ?? 0) === 0) out.push({ said: <span class="faint">{bot || 'The bot'} does nothing with the cards here by itself.</span> });
  if (writesRules && stages?.table.about) {
    const about = stages.table.about;
    out.push({ label: `Add a rule for ${titled(column)}…`, mark: signs.plus(), act: () => askRow({ project, table: stages.table.name, one: 'rule', about, column }) });
  }
  // What else sits beside the board about this column (what is pressed on its cards), under its heading.
  // What else sits beside the board about this column (what is pressed on its cards, a project's own), each table under
  // its heading with a line to add one of it for the column, for whoever may, as a column's mark offered them.
  const set_up = setUpOf(sat.filter(({ table }) => !staged(table)) as Sat<SetTable>[], column, held);
  set_up.groups.forEach((group) => {
    out.push(heading(group.heading, true));
    for (const one of group.rows) out.push({ label: one.called, under: one.says || undefined, act: () => openRow(project, one.table, one.row) });
    const name = group.rows[0]?.table;
    const add = set_up.adds.find((one) => one.table === name);
    const about = sat.find(({ table }) => table.name === name)?.table.about;
    if (add && about) out.push({ label: `Add ${a(add.one)} for ${column}…`, mark: signs.plus(), act: () => askRow({ project, table: add.table, one: add.one, about, column }) });
  });
  if (onLane) {
    out.push(heading('Filter', true));
    for (const { field, label, things } of filterable(fields, rows, lane())) {
      const on = lane().only?.[field.name] ?? [];
      out.push({
        label,
        hint: on.length > 0 ? `${on.length} on` : undefined,
        sub: things.map(
          (thing): Offered => ({
            label: field.kind === 'actor' ? thing.replace(/^agent:/, '') : calledIn(thing, field, named),
            on: () => (lane().only?.[field.name] ?? []).includes(thing),
            act: () => set(toggled(lane(), field.name, thing, !(lane().only?.[field.name] ?? []).includes(thing))),
          }),
        ),
        act: () => undefined,
      });
    }
    out.push({ label: lane().text ? `Words: ${lane().text}` : 'Words…', act: () => words(lane()) });
    if (filtering(lane())) out.push({ label: 'Clear the filter', mark: signs.cross(), act: () => set(cleared(lane())) });
    out.push(heading('Sort', true));
    for (const { sort, label } of SORTS) out.push({ label, chosen: (lane().sort ?? props.sort ?? 'placed') === sort, act: () => set({ ...lane(), sort }) });
  }
  return out;
}

/** The button, the menu it opens, and the column's count with what it is held to. */
export function ColumnMenu(props: ColumnMenuProps) {
  const { project, column, said, lane, shown, total, onLane } = props;
  latest.set(`${project}/${column}`, lane);
  const [asking, setAsking] = useState<Lane | null>(null);
  const [resting, setResting] = useState<ReturnType<typeof setTimeout> | null>(null);
  const open = (from: HTMLElement, at?: { x: number; y: number }) => {
    if (offeredBy(from)) return putAway();
    const box = from.getBoundingClientRect();
    offer(at ?? { x: box.left, y: box.bottom + 2 }, lines(props, setAsking), { from, label: `${titled(column)}: rules, filter and sort`, wide: 320, fit: true });
  };
  const rested = () => {
    if (resting) clearTimeout(resting);
    setResting(null);
  };
  // Opened before the board's rules were read (a factory answering late), it says them as they come.
  const button = useRef<HTMLButtonElement>(null);
  const ruled = JSON.stringify([said ?? null, props.bot]);
  useEffect(() => {
    if (offeredBy(button.current)) amend(button.current, lines(props, setAsking));
  }, [ruled]);
  // Something beside the board holds the column's cards until it is pressed: a dot on the button, as on a column's mark.
  const holds = setUpOf((props.sat as Sat<SetTable>[]).filter(({ table }) => !staged(table)), column, []).holds;
  const says = buttonSays(column, said, lane, shown, total, holds);
  return (
    <>
      <button
        ref={button}
        type="button"
        class="ghost icon column-menu"
        data-column={column}
        aria-haspopup="menu"
        aria-label={says}
        title={says}
        onClick={(event) => {
          event.stopPropagation();
          open(event.currentTarget);
        }}
        onKeyDown={(event) => {
          if (!opensMenu(event)) return;
          event.preventDefault();
          open(event.currentTarget);
        }}
        onContextMenu={(event) => {
          event.preventDefault();
          open(event.currentTarget, { x: event.clientX, y: event.clientY });
        }}
        onPointerDown={(event) => {
          if (event.pointerType !== 'touch') return;
          const from = event.currentTarget;
          setResting(setTimeout(() => (setResting(null), open(from)), LONG_PRESS));
        }}
        onPointerUp={rested}
        onPointerCancel={rested}
      >
        {signs.setUp()}
        {marked(said, lane, holds) && <span class="column-set-dot" aria-hidden="true" />}
      </button>
      {asking && onLane && <Words lane={asking} column={column} onClose={() => setAsking(null)} onWords={(text) => onLane({ ...asking, text })} />}
    </>
  );
}

/**
 * How many cards a column shows, and of how many where it is held to some or words typed in the board's search narrow it
 * (`sought`), with a press to show them all where it is held to some.
 */
export function ColumnCount({ lane, sought = false, shown, total, onClear }: { lane: Lane; sought?: boolean; shown: number; total: number; onClear?: () => void }): ComponentChildren {
  if (!filtering(lane) && !sought) return <span class="faint column-count">{total}</span>;
  return (
    <span class="faint column-count column-held" role="status">
      {shown} of {total}
      {onClear && (
        <button type="button" class="ghost icon column-unheld" aria-label="Show every card of this column" title="Show every card of this column" onClick={onClear}>
          {signs.cross()}
        </button>
      )}
    </span>
  );
}

/** The words a column's cards are held to, asked in a small form. */
function Words({ lane, column, onClose, onWords }: { lane: Lane; column: string; onClose: () => void; onWords: (text: string) => void }) {
  const [text, setText] = useState(lane.text ?? '');
  const input = useFocus<HTMLInputElement>();
  return (
    <Modal onClose={onClose}>
      <h2>Show cards of {titled(column)} with these words</h2>
      <form
        class="stack"
        onSubmit={(event) => {
          event.preventDefault();
          onWords(text);
          onClose();
        }}
      >
        <label>
          Words in a card's title or details
          <input ref={input} value={text} onInput={(event) => setText(event.currentTarget.value)} />
        </label>
        <div class="row" style="justify-content:flex-end">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button class="primary" type="submit">
            Show
          </button>
        </div>
      </form>
    </Modal>
  );
}
