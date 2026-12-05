// The Load limit part of the Tools panel's list (`viewparts.tsx`), which the
// control beside a pager drops down too (`pagesize.tsx`): how many rows a
// page of the view shows, as Notion's load limit, or Off. A size has the
// table and each column of a board shown and read a page at a time
// (`paging.ts`). Off, rows are read a window at a time as they are scrolled,
// and never the whole table at once. A table's view that says nothing of it
// is paged as its reader's own setting has it, which is the first line, by
// which a view that said a size says nothing again. Chosen, it is a change
// to the view as any is: the reader's own until saved for everybody.

import { useState } from 'preact/hooks';
import { appearance } from '../appearancekept.ts';
import { loadSaid, OFF, PAGE_SIZES, PAGES_MOST, pageSize, pageSizeOf } from '../paging.ts';
import type { PagedAs } from '../paging.ts';
import { signs } from './signs.tsx';

/** `said` is what the view says, as it is laid out (`as`); `onDone` is told once something was chosen. */
export function LoadPart({ said, as, onPages, onDone }: { said: number | null; as: PagedAs; onPages: (said: number | null) => void; onDone?: () => void }) {
  const usual = pageSize(null, as, appearance.value.rows);
  // A board's columns are not paged unless their view says so: for them saying nothing and Off are one thing, said as nothing.
  const off = as === 'board' ? null : OFF;
  const now = as === 'board' && said === OFF ? null : said;
  const own = now !== null && now !== OFF && !PAGE_SIZES.includes(now);
  const [typed, setTyped] = useState(own ? String(now) : '');
  const [wrong, setWrong] = useState(false);
  const choose = (next: number | null) => {
    if (next !== now) onPages(next);
    onDone?.();
  };
  /** A number typed is said as its box is left. */
  const typedIn = () => {
    const size = pageSizeOf(typed);
    setWrong(size === null && typed.trim() !== '');
    if (size !== null && size !== now) onPages(size);
  };
  const line = (value: number | null, label: string) => (
    <button key={value ?? 'unsaid'} type="button" role="radio" aria-checked={now === value} class="ghost table-detail tools-choice" data-first={now === value ? '' : undefined} onClick={() => choose(value)}>
      <span class="table-detail-mark" aria-hidden="true">
        {value === off ? signs.cross() : signs.sheets()}
      </span>
      <span class="truncate">{label}</span>
      {now === value && (
        <span class="tools-chosen" aria-hidden="true">
          ✓
        </span>
      )}
    </button>
  );
  const size = pageSize(now, as, appearance.value.rows);
  return (
    <div class="tools-part-lines">
      <div class="tools-choices" role="radiogroup" aria-label="Load limit">
        {as === 'table' && line(null, `Default: ${loadSaid(usual)}`)}
        {line(off, 'Off')}
        {PAGE_SIZES.map((one) => line(one, loadSaid(one)))}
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
          onKeyDown={(event) => {
            if (event.key !== 'Enter') return;
            // Leaving the box says it, once; the key is not also a press of what the keyboard then goes to.
            event.preventDefault();
            event.currentTarget.blur();
            if (pageSizeOf(typed) !== null) onDone?.();
            else event.currentTarget.focus();
          }}
        />
        {own && (
          <span class="tools-chosen" aria-hidden="true">
            ✓
          </span>
        )}
      </label>
      {wrong && <p class="tools-said error-text">A page shows a whole number of rows from 1 to {PAGES_MOST}.</p>}
      <p class="faint tools-said">
        {size === null
          ? `Off: ${as === 'board' ? 'each column shows its first cards, with Show more' : 'rows are read as they are scrolled, never the whole table at once'}.`
          : `${as === 'board' ? 'Each column shows' : 'Shows'} ${size} at a time. Alt and Page Down or Page Up turn a page.`}
        {as === 'table' && now === null && ' The default is yours, for every table whose view says nothing: Rows per page, in Settings under Appearance.'}
      </p>
    </div>
  );
}
