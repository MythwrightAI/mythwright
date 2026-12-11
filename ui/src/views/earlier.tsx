// The earlier text of a record's long fields at a line of its history, in the drawer, as a wiki page's revisions are
// shown: for each field the change kept, what changed (a text of more than one line as a code review draws a change,
// line by line, and counted in lines; one of one line with its words marked inline, counted in words), and the text
// before and after it whole, a press apart. Opened by Earlier text on the line (`journey.tsx`),
// with the way back to where it was pressed. Read once: a line of history is never changed, and what the field says
// after is what the next change kept, or what it says now.

import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { across, fieldCalled } from '../earlier.ts';
import type { Earlier } from '../earlier.ts';
import { drawer } from '../store.ts';
import { Pills } from '../ui.tsx';
import { linesDiff, linesSaid } from '../linediff.ts';
import { counted, diff } from '../worddiff.ts';
import type { Piece } from '../worddiff.ts';
import { Pieces, byLines, LineDiff } from './linediff.tsx';

/**
 * Shows what `record`'s fields said before and after the change at the line `seq` of its history, said `said` by `who`
 * `when`; with `from`, before the line `from` and after the line `seq`: what a sitting of saves changed (card 853).
 */
export function openEarlier(record: string, seq: number, said: string, from?: number): void {
  drawer.value = { title: `Earlier text of ${record}`, body: () => <EarlierText key={`${record}:${from ?? seq}:${seq}`} record={record} seq={seq} from={from} said={said} /> };
}

function EarlierText({ record, seq, from, said }: { record: string; seq: number; from?: number; said: string }) {
  const [fields, setFields] = useState<Earlier[] | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  useEffect(() => {
    const read = (at: number) => call<{ fields: Earlier[] }>('GET', `/records/${encodeURIComponent(record)}/earlier/${at}`).then((one) => one.fields);
    void (from === undefined || from === seq ? read(seq) : Promise.all([read(from), read(seq)]).then(([first, last]) => across(first, last))).then(
      (now) => setFields(now),
      (error: unknown) => setFailed(error instanceof Error ? error.message : String(error)),
    );
  }, [record, seq, from]);
  return (
    <div class="stack earlier-text" aria-label={`What ${record} said before and after a change`}>
      <p class="faint earlier-line">{said}</p>
      {failed && <p class="error">{failed}</p>}
      {!failed && fields === null && <p class="faint">Reading</p>}
      {fields?.length === 0 && <p class="faint">Nothing was kept of what it said before.</p>}
      {fields?.map((one) => <Field key={one.field} one={one} />)}
    </div>
  );
}

/** How many words a change of one line put in and took out. */
function wordsSaid(pieces: Piece[]): string {
  const { added, removed } = counted(pieces);
  return `+${added} −${removed} words`;
}

function Field({ one }: { one: Earlier }) {
  const [showing, setShowing] = useState('changed');
  const lines = byLines(one.was, one.now);
  const pieces = lines ? null : diff(one.was, one.now);
  const said = pieces ? wordsSaid(pieces) : linesSaid(linesDiff(one.was, one.now));
  return (
    <section class="earlier-field" data-field={one.field} aria-label={fieldCalled(one.field)}>
      <div class="row earlier-head">
        <h3 class="grow">
          {fieldCalled(one.field)} <span class="faint earlier-counted">{said}</span>
        </h3>
        <Pills
          value={showing}
          options={[
            ['changed', 'What changed'],
            ['was', 'Before'],
            ['now', 'After'],
          ]}
          onChange={setShowing}
        />
      </div>
      {showing === 'changed' &&
        (pieces ? (
          <>
            <p class="faint topic-history-legend" aria-hidden="true">
              <ins class="topic-diff-added">Added</ins> <del class="topic-diff-removed">Removed</del>
            </p>
            <Pieces pieces={pieces} />
          </>
        ) : (
          <LineDiff older={one.was} newer={one.now} label={`What changed in ${fieldCalled(one.field)}`} />
        ))}
      {showing !== 'changed' && <div class="topic-diff earlier-whole">{(showing === 'was' ? one.was : one.now) || <span class="faint">Nothing</span>}</div>}
    </section>
  );
}
