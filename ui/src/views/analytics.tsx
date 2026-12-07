// A table's Analytics, a page of its own (a tab), as Notion has a page's:
// who looked at it and its records, per day and by viewer; who did what,
// counted; of a board, how long each card took (`cardtimes.tsx`); and everything that happened to its records, newest first, read
// a window at a time and held to who, what kind of change, which record
// and the span. Opened from a board's head (Analytics, beside Follow) and
// from a table's or a library's gear.
//
// Read once, and again as the daemon says a line of the table's history
// was written or somebody looked (`collection.history`,
// `collection.viewed`), never on a timer. What is worked out of what was
// read is `analytics.ts`, with its cases. Counted and never scored: who did
// what is one table laid out by the one table view, as card times are, in
// the order answered (who did anything last first) until it is sorted.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { everyDay, faceOf, isOurs, joined, offsetHere, readFeed, readSummary, sinceOf, SPANS, whoOf } from '../analytics.ts';
import type { Counted, Day, Feed, FeedLine, Held, Summary } from '../analytics.ts';
import { WHO_DID_LIST, didFields, didRows } from '../cardrows.ts';
import { KEPT_HERE, listTable } from '../listviews.ts';
import { coalesce } from '../events.ts';
import { collections, projects } from '../store.ts';
import { Empty, Pills, useEvents } from '../ui.tsx';
import { ago, classes, when } from '../util.ts';
import { BoardTimes } from './cardtimes.tsx';
import { Laid, ViewsHead, useViews } from './laid.tsx';
import { Face } from './participants.tsx';
import { openRow } from './records.tsx';
import { headWord } from './thingwas.tsx';
import { openToldCard } from './toldcard.tsx';
import { useKept } from './returned.tsx';
import { reveal, sideways } from './sideways.ts';
import { SlideMark } from './slidemark.tsx';
import { folded, sittingSaid } from '../sittings.ts';
import type { Folded } from '../sittings.ts';
import { SittingSaves } from './sitting.tsx';
import { Cardable } from './cardable.tsx';

/** What a table is called on its Analytics: the project's name, then the table's as people know it. */
export function analysedTitle(project: string, name: string): string {
  const of = projects.value.find((one) => one.id === project)?.name ?? project;
  if (name === 'board') return `${of} ${headWord(project, 'board', 'board')}`;
  const table = (collections.value[project] ?? []).find((one) => one.name === name);
  return `${of} ${table?.title_chosen || table?.title || name}`;
}

/** Opens a record of the table in the drawer beside the page: a card as its board's drawer has it, any other row in its form. */
function openRecord(project: string, name: string, id: string): void {
  if (name === 'board') return openToldCard(project, id);
  void api.record(id).then((row) => openRow(project, name, row), () => {});
}

/** The tabs of a table's Analytics, each a part of what it shows; Card times only for a board. */
type AnalyticsTab = 'views' | 'members' | 'times' | 'history';
const TABS: [AnalyticsTab, string][] = [
  ['views', 'Views'],
  ['members', 'Members'],
  ['times', 'Card times'],
  ['history', 'History'],
];

export function AnalyticsView({ project, name }: { project: string; name: string }) {
  const [span, setSpan] = useState('30d');
  // Which part is shown, kept with the page's tab as it was left.
  const [tab, setTab] = useKept<AnalyticsTab>('analytics.tab', 'views');
  const row = useRef<HTMLDivElement>(null);
  const [summary, setSummary] = useState<Summary | null>(null);
  const [feed, setFeed] = useState<Feed | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [held, setHeld] = useState<Omit<Held, 'since'>>({});
  const since = useMemo(() => sinceOf(span, Date.now()), [span]);
  const asked = { ...held, since: since || undefined };
  // What was asked last is what is drawn: an answer for what was asked before it, in after it, is not.
  const latest = useRef(0);
  const shown = useRef<Feed | null>(null);
  shown.current = feed;

  const readAll = () => {
    const mine = ++latest.current;
    const fail = (error: unknown) => setFailed(error instanceof Error ? error.message : String(error));
    void readSummary(project, name, since).then((read) => mine === latest.current && setSummary(read), fail);
    void readFeed(project, name, asked).then((read) => {
      if (mine !== latest.current) return;
      // What was read on from the newest window stays, under what was written since.
      const kept = shown.current;
      setFeed(kept && kept.lines.length > read.lines.length ? { ...read, lines: joined(read.lines, kept.lines), next: kept.next } : read);
    }, fail);
  };
  const key = `${project}/${name}/${since}/${held.by ?? ''}/${held.kind ?? ''}/${held.record ?? ''}`;
  useEffect(() => {
    setFeed(null);
    shown.current = null;
    readAll();
  }, [key]);
  const again = useMemo(() => coalesce(readAll, 120), [key]);
  useEvents(['collection.history', 'collection.viewed'], (event) => isOurs(event, project, name) && again(), [key], again);

  const more = () => {
    const before = feed?.next;
    if (!before) return;
    const mine = latest.current;
    void readFeed(project, name, asked, before).then((read) => {
      if (mine === latest.current) setFeed((now) => (now ? { ...now, lines: [...now.lines, ...read.lines], next: read.next } : read));
    });
  };

  const title = analysedTitle(project, name);
  const board = name === 'board';
  const tabs = TABS.filter(([one]) => one !== 'times' || board);
  const showing = tabs.some(([one]) => one === tab) ? tab : 'views';
  useEffect(() => reveal(row.current), [showing]);
  return (
    <div class="analytics-page">
      <div class="view-head">
        <h1 class="grow truncate">{title} analytics</h1>
        <Pills value={span} options={SPANS.map(([word, said]) => [word, said] as [string, string])} onChange={setSpan} />
        <div class="view-tabs tabs-ruled super-tabs analytics-tabs">
          <div class="view-tabs-list" role="tablist" aria-label={`${title} analytics`} ref={row} onWheel={sideways}>
            {tabs.map(([one, called]) => (
              <button key={one} type="button" role="tab" class="view-tab analytics-tab" data-analytics-tab={one} aria-selected={one === showing} aria-controls={`analytics-panel-${one}`} onClick={() => setTab(one)}>
                {called}
              </button>
            ))}
            <SlideMark />
          </div>
        </div>
      </div>
      <div class="view-body stack analytics-body">
        {failed && (
          <p class="faint" role="alert">
            {failed}
          </p>
        )}
        <div role="tabpanel" id={`analytics-panel-${showing}`} aria-label={tabs.find(([one]) => one === showing)?.[1]} class="stack analytics-panel" data-analytics-tab={showing}>
          {showing === 'views' && <Views summary={summary} board={board} />}
          {showing === 'members' && <Counts project={project} name={name} summary={summary} board={board} />}
          {showing === 'times' && <BoardTimes project={project} open={(id) => openRecord(project, name, id)} />}
          {showing === 'history' && (
            <Happened
              feed={feed}
              counts={summary?.counts ?? []}
              held={held}
              onHeld={setHeld}
              onMore={more}
              open={(id) => openRecord(project, name, id)}
              board={board}
            />
          )}
        </div>
      </div>
    </div>
  );
}

function Views({ summary, board }: { summary: Summary | null; board: boolean }) {
  const views = summary?.views;
  const days = summary ? everyDay(summary.views.days, summary.since, summary.until, offsetHere()) : [];
  const total = days.reduce((sum, day) => sum + day.views, 0);
  return (
    <section class="panel analytics-views" aria-label="Views">
      <div class="panel-head">
        <h2 class="grow">Views</h2>
        {views && (
          <span class="muted analytics-total">
            {total} {total === 1 ? 'view' : 'views'}, {views.viewers.length} {views.viewers.length === 1 ? 'viewer' : 'viewers'}
          </span>
        )}
      </div>
      {!views ? (
        <p class="muted analytics-pad">Reading who looked…</p>
      ) : (
        <div class="analytics-pad stack">
          {!views.kept && <p class="faint analytics-unkept">Views are not kept in this factory just now: whoever manages it can turn that on in Settings.</p>}
          {views.kept && !views.own && <p class="faint">Your own views are not kept, and you are not shown among who looked (Settings).</p>}
          <DaysChart days={days} />
          {views.viewers.length === 0 ? (
            <Empty title="Nobody looked in this span">
              <p class="muted">A view is one a person or an agent a half hour, of the {board ? 'board or one of its cards' : 'table or one of its rows'}.</p>
            </Empty>
          ) : (
            <Cardable at={480}>
              <table class="analytics-viewers">
                <thead>
                  <tr>
                    <th>Who</th>
                    <th class="num">Views</th>
                    <th>Last looked</th>
                  </tr>
                </thead>
                <tbody>
                  {views.viewers.map((one) => (
                    <tr key={one.viewer} data-viewer={one.viewer}>
                      <td>
                        <Who actor={one.viewer} who={one.who} />
                      </td>
                      <td class="num">{one.views}</td>
                      <td class="muted" title={when(one.last)}>
                        {ago(one.last)}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </Cardable>
          )}
        </div>
      )}
    </section>
  );
}

const HEIGHT = 140;
const PAD = { top: 12, right: 10, bottom: 22, left: 30 };

/** Views each day as bars, and how many looked each day as a dot over each: plain SVG, as wide as it is given. */
export function DaysChart({ days }: { days: Day[] }) {
  const host = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  const [hover, setHover] = useState<number | null>(null);
  useEffect(() => {
    const box = host.current;
    if (!box) return;
    const observer = new ResizeObserver(() => setWidth(box.clientWidth));
    observer.observe(box);
    setWidth(box.clientWidth);
    return () => observer.disconnect();
  }, []);
  // Even, so that the line halfway up says a whole number.
  const top = Math.max(2, Math.ceil(Math.max(0, ...days.map((day) => Math.max(day.views, day.viewers))) / 2) * 2);
  const plotW = Math.max(10, width - PAD.left - PAD.right);
  const plotH = HEIGHT - PAD.top - PAD.bottom;
  const step = plotW / Math.max(1, days.length);
  const bar = Math.max(1, Math.min(24, step * 0.7));
  const x = (at: number) => PAD.left + step * at + step / 2;
  const y = (value: number) => PAD.top + plotH - (value / top) * plotH;
  const shown = hover === null ? null : days[hover];
  const said = days.reduce((sum, day) => sum + day.views, 0);
  return (
    <div
      ref={host}
      class="analytics-chart"
      role="img"
      aria-label={`Views per day: ${said} over ${days.length} days, the most in a day ${Math.max(0, ...days.map((day) => day.views))}`}
      onPointerMove={(event) => {
        const left = event.clientX - event.currentTarget.getBoundingClientRect().left - PAD.left;
        setHover(Math.min(days.length - 1, Math.max(0, Math.floor(left / step))));
      }}
      onPointerLeave={() => setHover(null)}
    >
      <div class="analytics-key muted">
        <span class="analytics-key-views" /> views <span class="analytics-key-viewers" /> viewers
      </div>
      {width > 0 && days.length > 0 && (
        <svg width={width} height={HEIGHT}>
          {[0, 0.5, 1].map((share) => (
            <g key={share}>
              <line class="grid" x1={PAD.left} x2={PAD.left + plotW} y1={y(top * share)} y2={y(top * share)} />
              <text class="tick" x={PAD.left - 6} y={y(top * share) + 4} text-anchor="end">
                {Math.round(top * share)}
              </text>
            </g>
          ))}
          {days.map((day, at) => (
            <g key={day.day} data-day={day.day} data-views={day.views} data-viewers={day.viewers}>
              {day.views > 0 && <rect class={classes('views-bar', hover === at && 'hovered')} x={x(at) - bar / 2} y={y(day.views)} width={bar} height={PAD.top + plotH - y(day.views)} rx="2" />}
              {day.viewers > 0 && <circle class="viewers-dot" cx={x(at)} cy={y(day.viewers)} r="3.5" />}
            </g>
          ))}
          <text class="tick" x={PAD.left} y={HEIGHT - 5}>
            {days[0]!.day}
          </text>
          <text class="tick" x={PAD.left + plotW} y={HEIGHT - 5} text-anchor="end">
            {days.at(-1)!.day}
          </text>
        </svg>
      )}
      {shown && (
        <div class="tip" style={`left:${Math.min(Math.max(x(hover!), 70), width - 70)}px;top:4px`}>
          <strong>{shown.day}</strong>
          <span>
            {shown.views} {shown.views === 1 ? 'view' : 'views'}, {shown.viewers} {shown.viewers === 1 ? 'viewer' : 'viewers'}
          </span>
        </div>
      )}
    </div>
  );
}

/** Somebody of a row: their face, their name, and what they are where they are no person (an agent, the factory's bot). */
function Who({ actor, who }: { actor: string; who: string }) {
  const { actor: drawn, word } = faceOf(actor, who);
  return (
    <span class="analytics-whom" data-kind={word ?? 'person'}>
      <Face actor={drawn} name={who} />
      <span class="analytics-name">{who}</span>
      {word && <span class="badge plain analytics-agent">{word}</span>}
    </span>
  );
}

/** Who did what to the table in the span, as one table laid out by the one table view (`cardrows.ts`), its views kept in this browser. */
function Counts({ project, name, summary, board }: { project: string; name: string; summary: Summary | null; board: boolean }) {
  // Each somebody as the cells of who draw them, by the name the count says them by: the factory's bot by its face.
  const counts = useMemo(() => (summary?.counts ?? []).map((one) => ({ ...one, actor: faceOf(one.actor, one.who).actor })), [summary]);
  const fields = useMemo(() => didFields(board), [board]);
  const rows = useMemo(() => didRows(counts, board), [counts, board]);
  const people = useMemo(() => counts.map((one) => ({ value: one.actor, name: one.who })), [counts]);
  const list = WHO_DID_LIST(name);
  const table = useMemo(() => listTable(project, list, fields, { name: 'Everybody', kind: 'table' }), [project, list, fields]);
  const views = useViews(project, table, list, 'table', KEPT_HERE);
  return (
    <section class="panel analytics-counts" aria-label="Who did what">
      <div class="view-head analytics-list-head">
        <h2 class="grow">
          Who did what <span class="muted analytics-head-said">counted, never scored</span>
        </h2>
        {summary && rows.length > 0 && <ViewsHead views={views} rows={rows} what="person" />}
      </div>
      {!summary ? (
        <p class="muted analytics-pad">Counting…</p>
      ) : rows.length === 0 ? (
        <Empty title="Nobody did anything in this span" />
      ) : (
        <div class="table-body analytics-list">
          <Laid views={views} fields={fields} rows={rows} people={people} what="person" byHand={false} onOpen={() => undefined} />
        </div>
      )}
    </section>
  );
}

function Happened(props: {
  feed: Feed | null;
  counts: Counted[];
  held: Omit<Held, 'since'>;
  onHeld: (held: Omit<Held, 'since'>) => void;
  onMore: () => void;
  open: (id: string) => void;
  board: boolean;
}) {
  const { feed, held, onHeld } = props;
  const [record, setRecord] = useState(held.record ?? '');
  const people = whoOf(props.counts);
  // Whoever it is held to stays offered though nobody of that name is counted in the span.
  if (held.by && !people.some((one) => one.actor === held.by)) people.unshift({ actor: held.by, who: held.by });
  return (
    <section class="panel analytics-happened" aria-label="Everything that happened">
      <div class="panel-head">
        <h2 class="grow">Everything that happened</h2>
      </div>
      <div class="analytics-pad stack">
        <div class="row analytics-filters">
          <label class="row">
            <span class="muted">Who</span>
            <select aria-label="Who did it" value={held.by ?? ''} onChange={(event) => onHeld({ ...held, by: event.currentTarget.value || undefined })}>
              <option value="">Anybody</option>
              {people.map((one) => (
                <option key={one.actor} value={one.actor}>
                  {one.who}
                </option>
              ))}
            </select>
          </label>
          <label class="row">
            <span class="muted">What</span>
            <select aria-label="What kind of change" value={held.kind ?? ''} onChange={(event) => onHeld({ ...held, kind: event.currentTarget.value || undefined })}>
              <option value="">Any change</option>
              {(feed?.kinds ?? []).filter(([kind]) => props.board || kind !== 'finished').map(([kind, said]) => (
                <option key={kind} value={kind}>
                  {said}
                </option>
              ))}
            </select>
          </label>
          <form
            class="row"
            onSubmit={(event) => {
              event.preventDefault();
              onHeld({ ...held, record: record.trim() || undefined });
            }}
          >
            <input aria-label={props.board ? 'Which card' : 'Which row'} placeholder={props.board ? 'Card, as shop-12' : 'Row id'} value={record} onInput={(event) => setRecord(event.currentTarget.value)} />
            {held.record && (
              <button
                type="button"
                class="ghost"
                onClick={() => {
                  setRecord('');
                  onHeld({ ...held, record: undefined });
                }}
              >
                Any {props.board ? 'card' : 'row'}
              </button>
            )}
          </form>
        </div>
        {!feed ? (
          <p class="muted">Reading what happened…</p>
        ) : feed.lines.length === 0 ? (
          <Empty title="Nothing happened that fits" />
        ) : (
          <ol class="analytics-feed">
            {/* One person's saves of one thing in one sitting are one line (card 853). */}
            {folded(feed.lines, (line) => `${line.record}\u0000${line.actor}`).map((one) => (
              <Line key={one.line.seq} line={one.line} one={one} open={props.open} />
            ))}
          </ol>
        )}
        {feed?.next && (
          <button type="button" class="analytics-more" onClick={props.onMore}>
            Show more
          </button>
        )}
      </div>
    </section>
  );
}

function Line({ line, one, open }: { line: FeedLine; one: Folded<FeedLine>; open: (id: string) => void }) {
  return (
    <li class="analytics-line" data-kind={line.kind} data-actor={line.actor}>
      <time class="muted" dateTime={new Date(line.ts).toISOString()} title={when(line.ts)}>
        {ago(line.ts)}
      </time>
      <button type="button" class="ghost link analytics-record" title={`Open ${line.record}`} onClick={() => open(line.record)}>
        <code>{line.record}</code> {line.title ?? ''}
      </button>
      <span class="analytics-said">
        {sittingSaid(one)}
        <SittingSaves one={one} record={line.record}>
          {(save) => (
            <li key={save.seq} class="sitting-save" data-seq={save.seq}>
              <time dateTime={new Date(save.ts).toISOString()}>{when(save.ts)}</time>
              <span>{save.said}</span>
            </li>
          )}
        </SittingSaves>
      </span>
    </li>
  );
}
