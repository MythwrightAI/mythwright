// What a card holds, as a form asks it: what it is called, what it says, its labels, the column it stands in,
// whom it is assigned to, the day it is wanted by where its board keeps one, and what else its board keeps of
// a card. It is the one set of inputs for a card, drawn by the form of a card there is (`cardform.tsx`) and by
// the form of one that is being added (`newcard.tsx`): what is written is the form's to keep and to save, and
// is handed here and said back a change at a time. What the form calls each of the board's own fields, and what
// it says in one left empty, is `cardfields.ts`.

import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef } from 'preact/hooks';
import { assignedTo } from '../assigned.ts';
import { asShown, inFormOrder, placeholderOf, saysOf } from '../cardfields.ts';
import type { CardReview } from '../cardreview.ts';
import { releaseUnmade } from '../releasing.ts';
import { closingHidden } from '../closing.ts';
import { back } from '../drawerkept.ts';
import { givable } from '../givable.ts';
import { covers } from '../holds.ts';
import type { Filled } from '../newcard.ts';
import { usePeople } from '../peopleknown.ts';
import { placesFor } from '../phone.ts';
import { Select } from '../select.tsx';
import { workspaces } from '../spaces.ts';
import { agents, me } from '../store.ts';
import type { Field } from '../table.ts';
import { assignedWords } from './assignee.tsx';
import type { About } from './cardform.tsx';
import { attachingOf } from './picturein.tsx';
import { FieldInput } from './table.tsx';
import { WriteBox } from './writebox.tsx';
import { DayPick } from './daypick.tsx';

/**
 * A card's inputs. `stands` and `has` are where the card stands and who has it as its form opens (the board's
 * first column and nobody, for one being added): each is offered whatever the board now says, since a
 * form shows what is so. `kept` is what the card holds of a field its board keeps besides, where nothing was
 * given it here. All of it is shown and closed to whoever may not change a card (`changes`), and a field that
 * takes more than changing a card does is closed to whoever does not hold that. `review` is what the card's
 * review is under, said in each review field it leaves empty; `children` is drawn under whom it is assigned to
 * (who has a card just now, for one there is).
 */
export function CardInputs({
  project,
  about,
  changes,
  filled,
  onFill,
  stands,
  has,
  kept,
  withheld,
  self,
  review,
  focused,
  omit = [],
  children,
}: {
  project: string;
  about: About;
  changes: boolean;
  filled: Filled;
  onFill: (change: Partial<Filled>) => void;
  stands: string;
  has: string | null;
  kept?: (name: string) => unknown;
  /** How many cards of other boards each field names that whoever reads may not read (card 1119). */
  withheld?: Record<string, number>;
  /** The card itself, where it is one already: a field that names cards does not offer it. */
  self?: string;
  review?: CardReview | null;
  /** The title has the keyboard as the form opens: a card being added is first called something. */
  focused?: boolean;
  /** Fields of what else its board keeps that are drawn elsewhere, and not here. */
  omit?: string[];
  children?: ComponentChildren;
}) {
  // Whom it may be given to is said as a card says it wherever it is drawn (`assigned.ts`): never by an account's id.
  const people = usePeople();
  const whoIs = (assignee: string) => assignedWords(assignedTo(assignee, agents.value, me.value ? { actor: me.value.actor, name: me.value.account?.name ?? null } : null, people), false);
  const first = useRef<HTMLInputElement>(null);
  // Not where the drawer is given back to its tab: that is as it was left, scrolled where it was (`drawerkept.ts`).
  // And never by scrolling: the drawer is still sliding in, and what is outside the window is not brought into it.
  useLayoutEffect(() => {
    if (focused && !back.peek()) first.current?.focus({ preventScroll: true });
  }, []);

  return (
    <fieldset class="card-fields" disabled={!changes}>
      <label>
        Title
        <input ref={first} required value={filled.title} onInput={(event) => onFill({ title: event.currentTarget.value })} />
      </label>
      {/* Room for a card's description as it is usually written, a list of what is wanted, without dragging it taller
          first; written in as a document is, and kept as the Markdown it was (`writebox.tsx`). Pictures and files put in
          it are attached to the card, where there is a card yet. */}
      <WriteBox class="card-details" label="Details" lines={20} value={filled.body} picturing={self ? attachingOf(self) : undefined} onChange={(body) => onFill({ body })} />
      <div class="field-many">
        <span>Labels</span>
        {/* A label at a time, so that one may hold a comma. */}
        <Select label="Labels" chosen={filled.labels} options={about.labels} many makes onChange={(next) => onFill({ labels: next.map(String) })} />
      </div>
      <label>
        Column
        <select value={filled.status} onChange={(event) => onFill({ status: event.currentTarget.value })}>
          {placesFor(about.columns, stands).map((column) => (
            <option key={column} value={column}>
              {column}
            </option>
          ))}
        </select>
      </label>
      <label>
        Assigned to
        <select value={filled.assignee} onChange={(event) => onFill({ assignee: event.currentTarget.value })}>
          <option value="">nobody</option>
          {has && !agents.value.some((slot) => `agent:${slot.name}` === has) && <option value={has}>{whoIs(has)}</option>}
          {/* The agents of its project, of its workspace and of the factory: never those of another workspace's projects. */}
          {givable(agents.value, project, workspaces.value, has).map((slot) => (
            <option key={slot.name} value={`agent:${slot.name}`}>
              {whoIs(`agent:${slot.name}`)}
            </option>
          ))}
        </select>
      </label>
      {children}
      {about.dated && (
        <label>
          Due
          <DayPick value={filled.due} label="Due" onChange={(day) => onFill({ due: day ?? '' })} />
        </label>
      )}
      {/* What else this board keeps of a card, as its blueprint declared it: but what says how it is worked, where
          that has a tab of its own (`omit`, a card's Stages). */}
      <ExtraInputs project={project} about={about} changes={changes} filled={filled} onFill={onFill} kept={kept} withheld={withheld} self={self} review={review} fields={about.extras.filter((field) => !omit.includes(field.name))} />
    </fieldset>
  );
}

/**
 * Inputs of what else a card's board keeps of it (`fields`, of `about.extras`), each as its table draws it, in the
 * order a card's form holds them: what its form holds, and what its Stages tab holds of how it is worked. A field
 * that takes more than changing the card does is closed to whoever does not hold that.
 */
export function ExtraInputs({ project, about, changes, filled, onFill, kept, withheld, self, review, fields }: { project: string; about: About; changes: boolean; filled: Filled; onFill: (change: Partial<Filled>) => void; kept?: (name: string) => unknown; withheld?: Record<string, number>; self?: string; review?: Parameters<typeof placeholderOf>[1]; fields: Field[] }) {
  const held = me.value?.principal.scopes ?? [];
  const mayGive = (field: Field) => changes && [field.takes ?? []].flat().every((scope) => covers(held, scope));
  const valueOf = (field: Field) => (field.name in filled.more ? filled.more[field.name] : kept?.(field.name));
  // A board's Release is left out until somebody makes a release (`releasing.ts`); why it was closed, while the card
  // stands anywhere but the last column, and of a card being added, which is closed by moving it (`closing.ts`).
  const shown = inFormOrder(fields).filter((field) => !releaseUnmade(field, about.others[field.of[0] ?? '']?.rows, valueOf(field)) && !closingHidden(field, self ? filled.status : '', about.columns.at(-1)));
  return (
    <>
      {shown.map((field) => (
        <fieldset key={field.name} class="card-fields" disabled={!mayGive(field)}>
          <FieldInput
            key={field.name}
            project={project}
            field={asShown(field)}
            value={valueOf(field)}
            people={about.people}
            others={about.others}
            self={self}
            withheld={withheld?.[field.name]}
            placeholder={placeholderOf(field, review ?? null)}
            says={saysOf(field)}
            onChange={(next) => onFill({ more: { ...filled.more, [field.name]: next } })}
          />
        </fieldset>
      ))}
    </>
  );
}
