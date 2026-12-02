// The Load limit part of the Tools panel's list (`viewparts.tsx`): how many
// rows a page of the view shows, as Notion's load limit, or none. None is
// the usual: the rows are read a window at a time as they are scrolled, and
// never the whole table at once. A size has the table and each column of a
// board shown and read a page at a time (`paging.ts`). Chosen, it is a
// change to the view as any is: the reader's own until saved for everybody.

import { useState } from 'preact/hooks';
import { PAGE_SIZES, PAGES_MOST, pageSizeOf } from '../paging.ts';
import type { LayoutMenuProps } from './layouts.tsx';
import { signs } from './signs.tsx';

export function LoadPart({ layout }: { layout: LayoutMenuProps }) {
  const now = layout.pages ?? null;
  const own = now !== null && !PAGE_SIZES.includes(now);
  const [typed, setTyped] = useState(own ? String(now) : '');
  const [wrong, setWrong] = useState(false);
  const choose = (size: number | null) => size !== now && layout.onPages?.(size);
  const typedIn = () => {
    if (typed.trim() === '') return setWrong(false);
    const size = pageSizeOf(typed);
    setWrong(size === null);
    if (size !== null) choose(size);
  };
  const line = (size: number | null, label: string, first = false) => (
    <button key={size ?? 'none'} type="button" role="radio" aria-checked={now === size} class="ghost table-detail tools-choice" data-first={first && now === null ? '' : undefined} onClick={() => choose(size)}>
      <span class="table-detail-mark" aria-hidden="true">
        {size === null ? signs.cross() : signs.sheets()}
      </span>
      <span class="truncate">{label}</span>
      {now === size && (
        <span class="tools-chosen" aria-hidden="true">
          ✓
        </span>
      )}
    </button>
  );
  return (
    <div class="tools-part-lines">
      <div class="tools-choices" role="radiogroup" aria-label="Load limit">
        {line(null, 'None', true)}
        {PAGE_SIZES.map((size) => line(size, `${size} per page`))}
      </div>
      <label class="table-detail tools-load-own">
        <span class="table-detail-mark" aria-hidden="true">
          {signs.pencil()}
        </span>
        <span class="truncate">Another number</span>
        <input
          class="tools-load-number"
          inputMode="numeric"
          aria-label="Rows a page shows"
          aria-invalid={wrong}
          placeholder={own ? String(now) : `1 to ${PAGES_MOST}`}
          value={typed}
          onInput={(event) => setTyped(event.currentTarget.value)}
          onBlur={typedIn}
          onKeyDown={(event) => event.key === 'Enter' && typedIn()}
        />
        {own && (
          <span class="tools-chosen" aria-hidden="true">
            ✓
          </span>
        )}
      </label>
      {wrong && <p class="tools-said error-text">A page shows a whole number of rows from 1 to {PAGES_MOST}.</p>}
      <p class="faint tools-said">
        {now === null
          ? 'None: rows are read a window at a time as they are scrolled, never the whole table at once.'
          : `A page of ${now} rows at a time, with the way to the next and the one before; each column of a board is paged alike. Alt and Page Down or Page Up turn a page.`}
      </p>
    </div>
  );
}
