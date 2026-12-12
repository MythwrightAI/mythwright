// The client's filter builder for conditions joined by and or by or, as Notion's is (card 1227): a line a rule, the
// first saying Where, the second how the rules are joined (And or Or, one choice for the group, its own select) and each
// after it that word; a rule's line is the rule's own boxes, drawn by whoever holds the filter (`leaf`), and a group's a
// box of the same lines, three deep at most (`filtergroups.ts`). `+ Add a filter rule` adds a rule, `+ Add a filter
// group` a group of one rule joined the other way. One builder for a view's filter group (`viewtune.tsx`,
// `viewparts.tsx`) and for what a table filled from telemetry keeps (`tabletelemetry.tsx`, `telemetrynew.tsx`); nothing
// is kept here but what is drawn.

import type { ComponentChildren } from 'preact';
import { grouped, isGroup, joinOf, MOST_DEPTH, partsOf } from '../filtergroups.ts';
import type { Clause, Join } from '../filtergroups.ts';
import { signs } from './signs.tsx';

interface GroupProps<L> {
  join: Join;
  parts: Clause<L>[];
  /** How deep this group stands: the outermost a builder draws is 1. */
  depth?: number;
  /** A rule's own boxes, and what changes it. */
  leaf: (leaf: L, change: (next: L) => void, at: string) => ComponentChildren;
  /** The rule a new line starts with. */
  fresh: () => L;
  onChange: (join: Join, parts: Clause<L>[]) => void;
  /** Where this group stands, for the names of its lines (`2.1`). */
  at?: string;
  disabled?: boolean;
  /** What it says while it has no line. */
  none?: string;
}

const JOINED: Record<Join, string> = { all: 'And', any: 'Or' };

/** A group's lines, its join, and the buttons that add a rule or a group. */
export function GroupEditor<L>({ join, parts, depth = 1, leaf, fresh, onChange, at = '', disabled = false, none = 'No filter rules yet.' }: GroupProps<L>) {
  const put = (nth: number, next: Clause<L>) => onChange(join, parts.map((one, k) => (k === nth ? next : one)));
  const other: Join = join === 'all' ? 'any' : 'all';
  return (
    <div class="filter-group" data-depth={depth} data-join={join} role="group" aria-label={depth === 1 ? 'Filter rules' : `Filter group ${at}`}>
      {parts.length === 0 && <p class="faint filter-group-none">{none}</p>}
      {parts.map((part, nth) => {
        const place = `${at}${nth + 1}`;
        return (
          <div key={`${place}.${isGroup(part) ? 'group' : 'rule'}`} class="filter-group-line" data-line={place}>
            <span class="filter-group-join">
              {nth === 0 ? (
                'Where'
              ) : nth === 1 ? (
                <select class="filter-group-joined" aria-label="How these rules are joined" disabled={disabled} value={join} onChange={(event) => onChange(event.currentTarget.value as Join, parts)}>
                  <option value="all">And</option>
                  <option value="any">Or</option>
                </select>
              ) : (
                JOINED[join]
              )}
            </span>
            <div class="filter-group-part">
              {isGroup(part) ? (
                <GroupEditor join={joinOf(part)} parts={partsOf(part)} depth={depth + 1} leaf={leaf} fresh={fresh} at={`${place}.`} disabled={disabled} onChange={(innerJoin, inner) => put(nth, grouped(innerJoin, inner))} />
              ) : (
                leaf(part, (next) => put(nth, next), place)
              )}
            </div>
            {!disabled && (
              <button
                type="button"
                class="ghost icon filter-group-out"
                aria-label={isGroup(part) ? `Remove filter group ${place}` : `Remove filter rule ${place}`}
                title={isGroup(part) ? 'Remove this group' : 'Remove this rule'}
                onClick={() => onChange(join, parts.filter((_, k) => k !== nth))}
              >
                {signs.cross()}
              </button>
            )}
          </div>
        );
      })}
      {!disabled && (
        <div class="filter-group-adds">
          <button type="button" class="ghost filter-group-add" onClick={() => onChange(join, [...parts, fresh()])}>
            {signs.plus()}
            Add a filter rule
          </button>
          {depth < MOST_DEPTH && (
            <button type="button" class="ghost filter-group-add-group" title={`A group of rules joined by ${JOINED[other].toLowerCase()}, inside this one`} onClick={() => onChange(join, [...parts, grouped(other, [fresh()])])}>
              {signs.plus()}
              Add a filter group
            </button>
          )}
        </div>
      )}
    </div>
  );
}
