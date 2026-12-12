// A row opened in place under the row it names (card 1185; the owner, of a product whose listings, Etsy and Shopify,
// were each a name alone, wanting Product › Etsy › its title, description and tags without leaving the table): its
// properties as its drawer draws them (`DocProps`, `PropLines`), read only, a long text folded with Show all. A value
// pressed, or Enter on it, or Edit, opens the row's details over what is open, at that field, where it is changed as
// any row's (the owner, card 1186: edited only in the details panel). Which fields, in what order, is what a view of its table shows (`linkedopen.ts`): the table's
// first, as the reader has it, or the one the section's menu was set to. What is open, and the view a section shows,
// are the reader's, kept in the browser as the bands they fold are.

import { signal } from '@preact/signals';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { Collection } from '../api.ts';
import { closedWhy } from '../byhand.ts';
import { fieldsOf, openRead, openToggled, OPEN_KEPT, viewKept, viewOf, viewsOf } from '../linkedopen.ts';
import { rowWords } from '../sits.ts';
import { projectName } from '../store.ts';
import { knownBy, titled } from '../table.ts';
import type { Row } from '../table.ts';
import { askField, DocProps } from './docprops.tsx';
import { Dropdown } from './dropdown.tsx';
import { openRow } from './records.tsx';

function kept(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}
function keep(key: string, value: string | null): void {
  try {
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, value);
  } catch {
    /* not remembered */
  }
}

/** What the reader has open in place, by `openKey`: read once from the browser, kept there at each change. */
const opened = signal<string[]>(openRead(kept(OPEN_KEPT)));

/** Whether the row kept as `key` is open in place. */
export function isOpenHere(key: string): boolean {
  return opened.value.includes(key);
}

/** Opens the row kept as `key` in place, or closes it where it was open. */
export function toggleHere(key: string): void {
  opened.value = openToggled(opened.peek(), key);
  keep(OPEN_KEPT, JSON.stringify(opened.peek()));
}

/** The view each section was set to, by `viewKept`, as this browser keeps it. */
const chosen = signal<Record<string, string | null>>({});

/** The view a section of the rows of `table` naming by `by` shows them by, chosen by the reader; nothing where none was. */
export function chosenView(project: string, table: string, by: string): string | null {
  const key = viewKept(project, table, by);
  return key in chosen.value ? (chosen.value[key] ?? null) : kept(key);
}

function choose(project: string, table: string, by: string, name: string | null): void {
  const key = viewKept(project, table, by);
  chosen.value = { ...chosen.peek(), [key]: name };
  keep(key, name);
}

/**
 * One row of `table` opened in place under the row it names by `by`: its properties, changed there. Escape with the
 * caret among them closes it (`onClose`, card 1186), where an editor open in one of them has not taken the key.
 */
export function OpenedHere({ project, table, row, by, named = false, onClose }: { project: string; table: Collection; row: Row; by: string; named?: boolean; onClose?: (at: HTMLElement) => void }) {
  const view = viewOf(table, chosenView(project, table.name, by));
  const fields = fieldsOf(table, view, by);
  const drawn = useRef<HTMLElement>(null);
  // Under a line of a table it is as wide as the table shows, not as the table is: a table wider than its room is
  // scrolled sideways, and what is open stays at its left in sight (`--room`, the width of what scrolls it).
  useLayoutEffect(() => {
    const at = drawn.current;
    const room = at?.closest('.grid-scroll');
    if (!at || !room) return;
    const measure = () => at.style.setProperty('--room', `${room.clientWidth}px`);
    measure();
    if (typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(measure);
    observer.observe(room);
    return () => observer.disconnect();
  }, []);
  const words = knownBy(row, table.fields) || row.id;
  // Its details, over what is open, at the field pressed where one was: it is changed there as any row is.
  const edit = (field: string | null) => {
    if (field) askField(row.id, field);
    openRow(project, table.name, row);
  };
  return (
    <section
      ref={drawn}
      class="within-props doc-peek-props row-props topic-details"
      aria-label={`${words}, opened here`}
      data-row={row.id}
      onKeyDown={(event) => {
        // A property's editor stops its own Escape, to leave it as it was: one that reaches here is the panel's, but for
        // while a row's details are open over it (Edit), whose Escape it is, as they are on top.
        if (event.key !== 'Escape' || !onClose || event.defaultPrevented || document.querySelector('.drawer[data-rest]')) return;
        event.preventDefault();
        event.stopPropagation();
        onClose(event.currentTarget);
      }}
    >
      {/* Where it is not under its own line (among a row's properties), it says which it is. */}
      {named && <div class="within-props-name">{words}</div>}
      <dl class="topic-details-list">
        <DocProps
          project={project}
          library={table}
          record={row.id}
          dirty={false}
          row="row"
          of={{
            fields,
            groups: table.groups,
            seed: row,
            // Where only what keeps the table writes its rows, each is read as words, as in its drawer (`byhand.ts`).
            kept: closedWhy(table),
            what: rowWords(table, [project, projectName(project)]).one,
            still: true,
            fold: true,
            empties: true,
            // Read here, changed in its details (the owner, card 1186): a value pressed opens them at it.
            opens: (field) => edit(field.name),
          }}
        />
      </dl>
      <div class="within-props-foot">
        <button type="button" class="ghost link within-edit" title={`Edit ${words} in its details`} onClick={() => edit(null)}>
          Edit
        </button>
      </div>
    </section>
  );
}

/** The menu of a section of the rows of `table` that name a row by `by`: which of its views its rows opened here show. */
export function SectionView({ project, table, by }: { project: string; table: Collection; by: string }) {
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const all = viewsOf(table);
  const now = viewOf(table, chosenView(project, table.name, by));
  const close = () => setOpen(false);
  const label = `Fields of ${table.name} shown`;
  return (
    <>
      <button ref={button} type="button" class="ghost within-view" aria-haspopup="menu" aria-expanded={open} aria-label={label} title={`The fields of ${table.name} opened here are those its view ${titled(now.name)} shows`} onClick={() => setOpen(!open)}>
        {titled(now.name)}
        <span aria-hidden="true">▾</span>
      </button>
      {open && button.current && (
        <Dropdown opener={button.current} label={label} width={260} onClose={close}>
          <div role="menu" aria-label={label}>
            <p class="within-view-said faint">Opened here, a row shows what this view of {table.name} shows</p>
            {all.map((one, at) => (
              <button
                key={one.name}
                type="button"
                class="headmenu-line"
                role="menuitemradio"
                aria-checked={one.name === now.name}
                onClick={() => {
                  // The first is what shows where nothing was chosen: chosen, nothing is kept, and it follows the table's first.
                  choose(project, table.name, by, at === 0 ? null : one.name);
                  close();
                  button.current?.focus();
                }}
              >
                <span class="headmenu-tick">
                  {one.name === now.name && (
                    <svg width="14" height="14" viewBox="0 0 16 16" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
                      <path d="m3.5 8.5 3 3 6-7" />
                    </svg>
                  )}
                </span>
                <span class="grow">{titled(one.name)}</span>
                {at === 0 && <span class="faint">first</span>}
              </button>
            ))}
          </div>
        </Dropdown>
      )}
    </>
  );
}
