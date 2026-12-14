// A board's card types, listed in its Settings (the Settings tab of the Tools panel beside it) the way a code host
// lists a repository's issue types: a row for each, in the order the table keeps them, with its coloured mark, its
// name and what it is for, and a ⋯ at its end with Edit and Delete; and New type over them, which opens a small form
// (name, description, colour) where the list is. Edit opens the same form in the row's place. Delete moves the type
// to the Trash, as every delete does, where it can be given back.
//
// The types are the board's kinds (rows of the table beside it, `kinds`), so the code and the API say kind; what the
// panel shows says type. Over the list are the lines that offer what ships (`offers` in `kinds.ts`): a type this
// version adds, or one the board was given and took away, taken with one press, or not offered again.
//
// Its menu and its form are drawn in place, inside the panel, and never in the frame's one menu. What each type may be
// part of, the board's hierarchy of card types, is a field of the form and a line of its row (`cardtree.tsx`).

import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { useEvents } from '../ui.tsx';
import { KIND_COLOURS, kindOf, offers } from '../kinds.ts';
import { kindAdded, kindsDeclined, kindsOf, kindsTaken } from '../kindsapi.ts';
import type { Kinds } from '../kindsapi.ts';
import type { Row } from '../table.ts';
import { useMenuKeys } from './menukeys.ts';
import { HierarchyOffered, PartOfField, partOfSaid } from './cardtree.tsx';
import { parentsOfKind } from '../kindviews.ts';
import { signs } from './signs.tsx';

/**
 * A board's types and what it is offered of those that ship, read where it keeps them (`kept`) and read again as any
 * of them changes; with what takes what a change answered, at once.
 */
export function useKinds(project: string, kept: boolean): [Kinds | null, (next: Kinds) => void] {
  const [kinds, setKinds] = useState<Kinds | null>(null);
  const read = () => void (kept ? kindsOf(project).then(setKinds, () => setKinds(null)) : setKinds(null));
  useEffect(read, [project, kept]);
  useEvents(['record.created', 'record.updated', 'record.removed', 'record.restored'], (event) => kept && event.data?.project === project && event.data?.collection === 'kinds' && read(), [project, kept]);
  return [kinds, setKinds];
}

/** What a row of the types says of what it is for: nothing where it says nothing. */
export const describedAs = (row: Row): string => (typeof row.data.description === 'string' ? row.data.description.trim() : '');

/** A type's mark: a ring with a dot in it, in the type's colour, as a code host marks an issue type. */
export function TypeMark({ tag }: { tag: number }) {
  return (
    <span class={`type-mark tag-${tag}`} aria-hidden="true">
      <svg width="16" height="16" viewBox="0 0 16 16">
        <circle cx="8" cy="8" r="6.25" fill="none" stroke="currentColor" stroke-width="1.5" />
        <circle cx="8" cy="8" r="2" fill="currentColor" />
      </svg>
    </span>
  );
}

/** What the form asks of a type. */
interface Asked {
  title: string;
  description: string;
  colour: string;
  /** The types, by id, a card of it may be part of: none, anything. */
  parents: string[];
}

/** The form for a new type, or for one being changed (`row`). */
function TypeForm({ row, kinds, onDone, onCancel }: { row?: Row; kinds: Row[]; onDone: (asked: Asked) => Promise<boolean>; onCancel: () => void }) {
  const [title, setTitle] = useState(row ? kindOf(row).title : '');
  const [description, setDescription] = useState(row ? describedAs(row) : '');
  // One that says no colour of its own is drawn in the one its name comes to, which is what it is shown with here.
  const [colour, setColour] = useState(row ? (KIND_COLOURS[kindOf(row).tag] ?? 'grey') : 'grey');
  const [parents, setParents] = useState<string[]>(row ? parentsOfKind(row) : []);
  const [busy, setBusy] = useState(false);
  const shown = KIND_COLOURS.indexOf(colour as (typeof KIND_COLOURS)[number]);
  return (
    <form
      class="type-form"
      aria-label={row ? `Edit ${kindOf(row).title}` : 'New type'}
      onSubmit={async (event) => {
        event.preventDefault();
        if (!title.trim() || busy) return;
        setBusy(true);
        const done = await onDone({ title: title.trim(), description: description.trim(), colour, parents });
        if (!done) setBusy(false);
      }}
    >
      <label class="type-field">
        <span>Name</span>
        <span class="row type-named">
          <TypeMark tag={shown >= 0 ? shown : 0} />
          <input
            class="grow"
            aria-label="Name"
            placeholder="Epic, Spike…"
            value={title}
            maxLength={60}
            ref={(input) => {
              if (input && !input.dataset.focused) {
                input.dataset.focused = 'yes';
                input.focus();
              }
            }}
            onInput={(event) => setTitle(event.currentTarget.value)}
          />
        </span>
      </label>
      <label class="type-field">
        <span>
          Description <span class="faint">(optional)</span>
        </span>
        <input aria-label="Description" placeholder="What it is for" value={description} maxLength={280} onInput={(event) => setDescription(event.currentTarget.value)} />
      </label>
      <div class="type-field" role="radiogroup" aria-label="Colour">
        <span>Colour</span>
        <span class="type-colours">
          {KIND_COLOURS.map((one, tag) => (
            <button key={one} type="button" role="radio" class={`type-colour tag-${tag}`} aria-checked={one === colour} aria-label={one} title={one} onClick={() => setColour(one)} />
          ))}
        </span>
      </div>
      <PartOfField kinds={kinds} chosen={parents} onChange={setParents} />
      <div class="row type-form-acts">
        <span class="grow" />
        <button type="button" class="ghost" onClick={onCancel}>
          Cancel
        </button>
        <button type="submit" class="primary" disabled={!title.trim() || busy}>
          {row ? 'Save' : 'Create'}
        </button>
      </div>
    </form>
  );
}

/** The ⋯ at the end of a type's row, and its menu, drawn in place. */
function TypeMenu({ title, onEdit, onDelete }: { title: string; onEdit: () => void; onDelete: () => void }) {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const from = useRef<HTMLButtonElement>(null);
  const menu = useRef<HTMLDivElement>(null);
  useMenuKeys(menu, open, () => setOpen(false), from);
  useEffect(() => {
    if (!open) return;
    const away = (event: Event) => !box.current?.contains(event.target as Node) && setOpen(false);
    window.addEventListener('pointerdown', away);
    return () => window.removeEventListener('pointerdown', away);
  }, [open]);
  const chosen = (act: () => void) => () => {
    setOpen(false);
    act();
  };
  return (
    <div class="menu-anchor" ref={box}>
      <button ref={from} type="button" class="ghost icon type-more" aria-label={`More for ${title}`} aria-haspopup="menu" aria-expanded={open} onClick={() => setOpen(!open)}>
        {signs.dots()}
      </button>
      {open && (
        <div class="menu type-menu" role="menu" ref={menu}>
          <button type="button" role="menuitem" onClick={chosen(onEdit)}>
            Edit
          </button>
          <button type="button" role="menuitem" class="type-delete" title="Moved to the Trash, where it can be given back, and the cards that were of it are of it again" onClick={chosen(onDelete)}>
            Delete
          </button>
        </div>
      )}
    </div>
  );
}

/** The board's card types as its Settings lists them: `read` is what the board has read of them, `took` what it is told after a change. */
export function CardTypes({ project, read, took }: { project: string; read: Kinds | null; took: (next: Kinds) => void }) {
  // What is being written: a new type, or the type of that id.
  const [writing, setWriting] = useState<string | null>(null);
  const [error, setError] = useState('');
  const doing = async (asked: () => Promise<unknown>): Promise<boolean> => {
    setError('');
    try {
      await asked();
      took(await kindsOf(project));
      return true;
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      return false;
    }
  };
  const created = async ({ title, description, colour, parents }: Asked) => {
    const done = await doing(async () => {
      const made = await kindAdded(project, title, colour, description || undefined);
      // A name that ships is taken as it ships: what was asked over it is said after.
      const row = made.added[0];
      if (!row) return;
      const changed: Record<string, unknown> = {};
      if (description && describedAs(row) !== description) changed.description = description;
      if (row.data.colour !== colour) changed.colour = colour;
      if (parents.length > 0) changed.parents = parents;
      if (Object.keys(changed).length > 0) await api.setRecord(row.id, changed);
    });
    if (done) setWriting(null);
    return done;
  };
  const changed = async (row: Row, { title, description, colour, parents }: Asked) => {
    const done = await doing(() => api.setRecord(row.id, { title, description: description || null, colour, parents }));
    if (done) setWriting(null);
    return done;
  };
  const kinds = read?.kinds ?? null;
  return (
    <section class="card-types" aria-label="Card types">
      <div class="row card-types-head">
        <div class="grow">
          <div class="layout-heading" role="heading" aria-level={3}>
            Card types
          </div>
          <p class="faint card-types-says">What a card may be. A card has one type or none, chosen in its form.</p>
        </div>
        {writing !== 'new' && (
          <button type="button" class="type-new" onClick={() => setWriting('new')}>
            New type
          </button>
        )}
      </div>
      {offers(read?.offered).map((offer) => (
        <div key={offer.says} class="row type-offer" data-offer={offer.takes.join(' ')}>
          <span class="grow">{offer.says}</span>
          <button type="button" class="primary" onClick={() => void doing(() => kindsTaken(project, offer.takes))}>
            {offer.press}
          </button>
          <button type="button" class="ghost" title="It is not offered again; a type is still made with New type" onClick={() => void doing(() => kindsDeclined(project, offer.takes))}>
            No thanks
          </button>
        </div>
      ))}
      <HierarchyOffered project={project} read={read} doing={doing} />
      {writing === 'new' && <TypeForm kinds={kinds ?? []} onDone={created} onCancel={() => setWriting(null)} />}
      {kinds === null ? (
        <p class="faint">Reading the types</p>
      ) : (
        <ul class="type-list" aria-label="Types">
          {kinds.length === 0 && <li class="faint type-none">The board has no card types yet.</li>}
          {kinds.map((row) => {
            const kind = kindOf(row);
            const described = describedAs(row);
            const partOf = partOfSaid(row, kinds);
            return writing === row.id ? (
              <li key={row.id} data-type={row.id} class="type-writing">
                <TypeForm row={row} kinds={kinds} onDone={(asked) => changed(row, asked)} onCancel={() => setWriting(null)} />
              </li>
            ) : (
              <li key={row.id} data-type={row.id} class="type-row">
                <TypeMark tag={kind.tag} />
                <span class="type-said">
                  <strong class="type-name truncate">{kind.title}</strong>
                  {described && <span class="faint type-description">{described}</span>}
                  {partOf && <span class="faint type-part-of">{partOf}</span>}
                </span>
                <TypeMenu title={kind.title} onEdit={() => setWriting(row.id)} onDelete={() => void doing(() => api.removeRecord(row.id))} />
              </li>
            );
          })}
        </ul>
      )}
      {error && <p class="error-text">{error}</p>}
    </section>
  );
}
