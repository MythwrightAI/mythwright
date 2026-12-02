// What a table read a window at a time is searched by: a box that
// searches its rows for words, which the daemon looks for row by row and
// counts as it goes (`find` of `rowsread.ts`). There is no box that goes
// to a row by its id or number any more (the owner, 2026-12-01).
//
// Ctrl and F with the keyboard in the table puts the caret in the search.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { coalesce } from '../events.ts';
import { lookedSaid } from '../rowslive.ts';
import type { Reading } from '../rowsread.ts';
import type { Field, Row } from '../table.ts';

/** How long after the last letter typed a search is asked. */
const TYPED = 250;

export function RowsFind(props: { find: string; onFind: (find: string) => void; reading: Reading; fields: Field[]; onOpen: (row: Row) => void }) {
  const { reading } = props;
  // What is typed, asked a moment later; each view has its own search, and its box is drawn again for each (`key`).
  const [typed, setTyped] = useState(props.find);
  const box = useRef<HTMLInputElement>(null);
  // Asked a moment after the letters typed, with what is typed then.
  const latest = useRef({ typed, onFind: props.onFind });
  latest.current = { typed, onFind: props.onFind };
  const asked = useMemo(() => coalesce(() => latest.current.onFind(latest.current.typed.trim()), TYPED), []);
  // Ctrl and F with the keyboard in it.
  useEffect(() => {
    const heard = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.altKey) return;
      const key = event.key.toLowerCase();
      const page = box.current?.closest('.split');
      if (key === 'f' && !event.shiftKey && page?.contains(document.activeElement)) {
        event.preventDefault();
        box.current?.focus();
        box.current?.select();
      }
    };
    window.addEventListener('keydown', heard);
    return () => window.removeEventListener('keydown', heard);
  }, []);
  const looked = lookedSaid(reading.counted, props.find);
  return (
    <div class="rows-find">
      <input
        ref={box}
        type="search"
        class="rows-find-box"
        aria-label="Search this table"
        placeholder="Search"
        value={typed}
        onInput={(event) => {
          setTyped(event.currentTarget.value);
          latest.current.typed = event.currentTarget.value;
          asked();
        }}
        onKeyDown={(event) => {
          if (event.key === 'Escape' && typed) {
            event.stopPropagation();
            setTyped('');
            props.onFind('');
          }
        }}
      />
      {looked && (
        <span class="rows-find-said faint" data-looked="">
          {looked}
        </span>
      )}
    </div>
  );
}
