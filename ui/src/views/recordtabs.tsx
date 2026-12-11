// The one row of tabs at the top of a record's form, for a card and for a
// row of any table:
// Details, the form itself, with what takes the record away; Comments,
// what was said on it with the box something is said in; History, what
// happened to it; Attachments, with how many; and after those whatever
// tabs whoever draws it hands (a card's tables about cards,
// `cardtabs.tsx`), and right after Details those it hands to stand there
// (a card's Stages). A card's form and a row's form are this one drawing.
// Which tab shows is kept by the tab the form is drawn beside (`useKept`).

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { HistoryLine } from '../api.ts';
import { attempt } from '../store.ts';
import { COMMENTS as ASKED_COMMENTS, HISTORY as ASKED_HISTORY, tabAsked } from '../cardasked.ts';
import { tabCalled } from '../recordfiles.ts';
import { countSaid, countsOf } from '../tabcounts.ts';
import { HappenedPanel, SaidPanel } from './journey.tsx';
import { OfRecord, WordsOf } from './pathlink.tsx';
import { AttachedPanel, useAttached } from './recordfiles.tsx';
import type { Replying } from './replybox.tsx';
import { useKept } from './returned.tsx';
import { cutOf, reveal, sideways } from './sideways.ts';
import { SlideMark } from './slidemark.tsx';

/** Where a row of tabs is cut, as it is drawn now. */
const cutOfRow = (row: HTMLElement) => cutOf(row.scrollLeft, row.clientWidth, row.scrollWidth);

/** How wide the fade is where a row of tabs is cut (`cardtabs.css`). */
const FADE = 24;

/** The tab showing brought whole into sight, and clear of the fade where more of the row is past it. */
function inSight(row: HTMLElement | null): void {
  reveal(row);
  const chosen = row?.querySelector<HTMLElement>('[aria-selected="true"]');
  if (!row || !chosen) return;
  const [tab, frame] = [chosen.getBoundingClientRect(), row.getBoundingClientRect()];
  const more = row.scrollWidth - row.clientWidth - row.scrollLeft;
  if (tab.right > frame.right - FADE && more > 0) row.scrollLeft += Math.min(more, Math.ceil(tab.right - (frame.right - FADE)));
  else if (tab.left < frame.left + FADE && row.scrollLeft > 0) row.scrollLeft -= Math.min(row.scrollLeft, Math.ceil(frame.left + FADE - tab.left));
}

/** The tabs every record has, by what is kept of which shows: a tab handed in is kept by its own word, which none of these is. */
export const DETAILS = '';
export const COMMENTS = ASKED_COMMENTS;
export const HISTORY = ASKED_HISTORY;
export const ATTACHMENTS = '@attachments';

/** A tab more than a record always has: what is kept of it showing, what it is called, and what it draws. */
export interface MoreTab {
  which: string;
  label: string;
  /** A table's name, said on the tab for whoever looks for it. */
  table?: string;
  /** How many it holds, said after its name where the tabs are `counted`: nothing where it is not known. */
  count?: number | null;
  panel: () => ComponentChildren;
}

/**
 * A record's form (`children`) under the one row of its tabs. `lines` is
 * its history, `box` what something is said on it with, and `at` a comment
 * a line of somebody's inbox opened, by its place in the history: Comments
 * is shown at it, marked and brought into view, until another tab is
 * chosen. `kept` is what the tab showing is kept under; `of` what the row
 * of tabs is said to be of, for whoever hears it read out. `project` says
 * which project the words said on it are of, where whoever draws it knows;
 * otherwise it is read from the record's id. `empty` is what History says
 * where nothing has been kept of it. `head` stands at the top of Comments
 * (who is here, on a card). `reply` says where a reply to a comment is
 * written, and that one may be: Reply is offered under each thread.
 * `next` are tabs that stand right after Details (a card's Stages),
 * `more` those after the rest. `counted` tabs say how many each holds
 * after its name (`Comments (5)`), as what it shows comes to
 * (`tabcounts.ts`); the count is seen and not part of the tab's name, so
 * a tab is called the same whatever it holds.
 */
export function RecordTabs({ record, kept, of, lines, box, head, at, acts, may = false, reply = null, project, empty, next = [], more: after = [], counted = false, class: also, children }: { record: string; kept: string; of: string; lines: HistoryLine[] | null; box?: ComponentChildren; head?: ComponentChildren; at?: number | null; acts?: ComponentChildren; may?: boolean; reply?: Replying | null; project?: string; empty?: string; next?: MoreTab[]; more?: MoreTab[]; counted?: boolean; class?: string; children: ComponentChildren }) {
  const more = [...next, ...after];
  const [shown, show] = useKept<string>(kept, DETAILS);
  // The comment asked for is shown until another tab is chosen.
  const [held, setHeld] = useState<number | null>(at ?? null);
  useEffect(() => setHeld(at ?? null), [at]);
  // A line of its History asked for (from a stage of a card's path): marked and in view until another is.
  const [marked, setMarked] = useState<number | null>(null);
  const [attached, readAttached] = useAttached(record);
  const chosen = shown === COMMENTS || shown === HISTORY || shown === ATTACHMENTS || more.some((one) => one.which === shown) ? shown : DETAILS;
  const current = held ? COMMENTS : chosen;
  const drawnIn = useRef<HTMLDivElement>(null);
  // A tab asked for from elsewhere in the form: Comments from Details, with the box given the keyboard once it is
  // drawn, where what it waits on is answered; a tab handed in from a question in Comments.
  // Taken as it is asked when this is run: one asked again since the form was drawn is the one taken, and not put away unseen.
  const asked = tabAsked.value?.card === record ? tabAsked.value.tab : null;
  useEffect(() => {
    const now = tabAsked.peek();
    if (now?.card !== record) return;
    const { tab: asked, seq } = now;
    tabAsked.value = null;
    // A comment asked for by its line is shown as one a line of somebody's inbox opened is.
    setHeld(asked === COMMENTS && seq != null ? seq : null);
    setMarked(asked === HISTORY && seq != null ? seq : null);
    show(asked);
    if (asked === COMMENTS) requestAnimationFrame(() => drawnIn.current?.querySelector<HTMLTextAreaElement>('.card-say textarea')?.focus());
  }, [asked]);
  // Called by what they are and nothing more: a count that came with the reading would make the same tab two names.
  // Where the tabs are counted, the count is seen beside the name and is no part of it.
  const counts = useMemo(() => countsOf(lines), [lines]);
  // Where the tabs do not fit, the row scrolls sideways, faded where it is cut, and the one showing is kept whole in
  // sight: as it is chosen, as the row or a tab changes width (a count coming, the drawer dragged), at once.
  const row = useRef<HTMLDivElement>(null);
  const [cut, setCut] = useState('');
  useLayoutEffect(() => {
    inSight(row.current);
    if (row.current) setCut(cutOfRow(row.current));
  }, [current, counts.comments, counts.history]);
  useEffect(() => {
    const at = row.current;
    if (!at || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(() => {
      inSight(at);
      setCut(cutOfRow(at));
    });
    observer.observe(at);
    for (const tab of at.children) observer.observe(tab);
    return () => observer.disconnect();
  }, [next.length, after.length]);
  const tab = (which: string, label: string, table?: string, count?: number | null) => (
    <button
      key={which || 'details'}
      type="button"
      role="tab"
      class="view-tab record-tab"
      data-table={table}
      data-tab={which || 'details'}
      data-name={label}
      data-count={counted ? countSaid(count) || undefined : undefined}
      aria-selected={current === which}
      onClick={() => {
        setHeld(null);
        setMarked(null);
        show(which);
      }}
    >
      {counted ? (
        // One with its count, so the count stays on the name's line, whatever the tab lays its words out as.
        <span class="tab-named">
          {label}
          {countSaid(count) && (
            <span class="tab-count" aria-hidden="true">
              {countSaid(count)}
            </span>
          )}
        </span>
      ) : (
        label
      )}
    </button>
  );
  const said = (panel: ComponentChildren) => (project ? <WordsOf.Provider value={project}>{panel}</WordsOf.Provider> : <OfRecord record={record}>{panel}</OfRecord>);
  const other = more.find((one) => one.which === current);
  return (
    <div class={also ? `record-tabs ${also}` : 'record-tabs'} ref={drawnIn}>
      <div class="view-tabs tabs-ruled">
        <div role="tablist" aria-label={of} class="view-tabs-list" ref={row} data-cut={cut} onWheel={sideways} onScroll={(event) => setCut(cutOfRow(event.currentTarget))}>
          {tab(DETAILS, 'Details')}
          {next.map((one) => tab(one.which, one.label, one.table, one.count))}
          {tab(COMMENTS, 'Comments', undefined, counts.comments)}
          {tab(HISTORY, 'History', undefined, counts.history)}
          {tab(ATTACHMENTS, tabCalled(attached?.length ?? null))}
          {after.map((one) => tab(one.which, one.label, one.table, one.count))}
          <SlideMark />
        </div>
        {acts && <div class="record-tabs-acts">{acts}</div>}
      </div>
      {/* The form stays on the page while another tab shows, so that nothing typed in it is lost. */}
      <div hidden={current !== DETAILS} role="tabpanel" aria-label="Details">
        {children}
      </div>
      {current === COMMENTS && (
        <div class="journey talked">
          {head}
          {said(<SaidPanel record={record} lines={lines} box={box} at={held} reply={reply} asking={{ thread: `card:${record}`, again: (words) => attempt(() => api.say(record, words)) }} />)}
        </div>
      )}
      {current === HISTORY && (
        <div class="journey talked">
          <HappenedPanel lines={lines} empty={empty} at={marked} />
        </div>
      )}
      {current === ATTACHMENTS && <AttachedPanel record={record} list={attached} may={may} read={readAttached} />}
      {other?.panel()}
    </div>
  );
}
