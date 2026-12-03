// The earlier text of a record's long fields at a line of its history, in the drawer, as a wiki page's revisions are
// shown: for each field the change kept, what changed (what was taken out and put in, marked, and how many words
// each), and the text before and after it whole, a press apart. Opened by Earlier text on the line (`journey.tsx`),
// with the way back to where it was pressed. Read once: a line of history is never changed, and what the field says
// after is what the next change kept, or what it says now.

import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { across, fieldCalled } from '../earlier.ts';
import type { Earlier } from '../earlier.ts';
import { drawer } from '../store.ts';
import { Pills } from '../ui.tsx';
import { counted, diff } from '../worddiff.ts';
import { Pieces } from './topichistory.tsx';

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

function Field({ one }: { one: Earlier }) {
  const [showing, setShowing] = useState('changed');
  const pieces = diff(one.was, one.now);
  const { added, removed } = counted(pieces);
  return (
    <section class="earlier-field" data-field={one.field} aria-label={fieldCalled(one.field)}>
      <div class="row earlier-head">
        <h3 class="grow">
          {fieldCalled(one.field)} <span class="faint earlier-counted">{`+${added} −${removed} words`}</span>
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
      {showing === 'changed' && (
        <>
          <p class="faint topic-history-legend" aria-hidden="true">
            <ins class="topic-diff-added">Added</ins> <del class="topic-diff-removed">Removed</del>
          </p>
          <Pieces pieces={pieces} />
        </>
      )}
      {showing !== 'changed' && <div class="topic-diff earlier-whole">{(showing === 'was' ? one.was : one.now) || <span class="faint">Nothing</span>}</div>}
    </section>
  );
}
