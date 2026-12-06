// What a table read a window at a time is searched by: the magnifier and
// the box it opens, as every other way a view is laid out has it (a chart's,
// a board's: `FindBox` of `viewfind.tsx`, card 877), whose words the daemon
// looks for row by row and counts as it goes (`find` of `rowsread.ts`). What
// is typed is asked a moment after the last letter; taken away (Escape, the
// magnifier pressed again), at once. There is no box that goes to a row by
// its id or number any more (the owner, 2026-12-01).
//
// Ctrl and F where nothing is being typed into opens it, as it does a chart's.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { coalesce } from '../events.ts';
import { lookedSaid } from '../rowslive.ts';
import type { Reading } from '../rowsread.ts';
import { FindBox } from './viewfind.tsx';

/** How long after the last letter typed a search is asked. */
const TYPED = 250;

export function RowsFind(props: { find: string; onFind: (find: string) => void; reading: Reading; what: string }) {
  const { reading } = props;
  // What is typed, asked a moment later; each view has its own search, and its box is drawn again for each (`key`).
  const [typed, setTyped] = useState(props.find);
  // Asked a moment after the letters typed, with what is typed then.
  const latest = useRef({ typed, onFind: props.onFind });
  latest.current = { typed, onFind: props.onFind };
  const asked = useMemo(() => coalesce(() => latest.current.onFind(latest.current.typed.trim()), TYPED), []);
  // Cleared from outside (a row's drawer showing a row the search left out, card 976), the box is cleared with it.
  useEffect(() => {
    if (props.find === '' && latest.current.typed.trim() !== '') setTyped('');
  }, [props.find]);
  const looked = lookedSaid(reading.counted, props.find);
  return (
    <div class="rows-find">
      <FindBox
        typed={typed}
        what={props.what}
        label="Search this table"
        onTyped={(next) => {
          setTyped(next);
          latest.current.typed = next;
          // Nothing typed is every row again at once, as the box is put away.
          if (next === '') props.onFind('');
          else asked();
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
