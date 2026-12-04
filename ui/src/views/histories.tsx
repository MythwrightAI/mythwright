// Activity's History: everything's history in one place, of all the
// projects the page is of and the factory's pages, every line the reader
// may read, newest first (`GET /api/history`). Each line says who, what in
// the history's own words, where (the project, the table and the record,
// each pressed to open it) and when.
//
// Read a window at a time as the page scrolls to its foot (and by Show
// more, for the keyboard), held to the page's own choice of projects and
// to who, the kind of thing and words; read again from the newest as the
// daemon says a line was written (`collection.history`), never on a
// timer. What is worked out of what was read is `histories.ts`, with its
// cases.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { faceOf } from '../analytics.ts';
import { coalesce } from '../events.ts';
import { heard, joined, keyOf, offered, pagedOf, readHistory, tableSaid, tableTabOf, whereOf } from '../histories.ts';
import type { Asked, HistoryLine } from '../histories.ts';
import { only } from '../narrowing.ts';
import { shown } from '../narrowed.ts';
import { agents, me, openTab, projects, speaker } from '../store.ts';
import { Empty, useEvents } from '../ui.tsx';
import { folded, sittingSaid } from '../sittings.ts';
import type { Folded } from '../sittings.ts';
import { ago, when } from '../util.ts';
import { Face } from './participants.tsx';
import { openRow } from './records.tsx';
import { useKept } from './returned.tsx';
import { openToldCard } from './toldcard.tsx';
import { SittingSaves } from './sitting.tsx';

/** What was read, and for which asking: kept with the tab, and drawn at once as it is shown again. */
interface Read {
  key: string;
  lines: HistoryLine[];
  next: string | null;
  things: [string, string][];
}

/** Opens a line's record: a card or a row in the drawer beside the page, a page or a document as itself. */
function openRecord(line: HistoryLine): void {
  if (line.thing === 'cards') return openToldCard(line.project, line.record);
  const paged = pagedOf(line);
  if (!paged) return;
  if (paged.row) return void api.record(line.record).then((row) => openRow(line.project, line.table, row), () => {});
  openTab(paged.tab);
}

export function HistoryTab() {
  const of = shown.value;
  const where = whereOf(of);
  const projectsShown = only(of);
  const [asked, setAsked] = useKept<Asked>('history.asked', {});
  const [typed, setTyped] = useKept<string>('history.typed', asked.words ?? '');
  const key = JSON.stringify([where, asked]);
  const [read, setRead] = useKept<Read | null>('history.read', null);
  const [failed, setFailed] = useState<string | null>(null);
  const [reading, setReading] = useState(false);
  const [people, setPeople] = useState<{ actor: string; name: string }[]>([]);
  useEffect(() => void api.people().then(setPeople, () => {}), []);
  // What was asked last is what is drawn: an answer for what was asked before it, in after it, is not.
  const latest = useRef(0);
  const kept = useRef<Read | null>(null);
  kept.current = read && read.key === key ? read : null;

  const readNewest = () => {
    if (!where) return;
    const mine = ++latest.current;
    void readHistory(where, asked).then(
      (window) => {
        if (mine !== latest.current) return;
        setFailed(null);
        const was = kept.current;
        // What was read on from the newest window stays, under what was written since.
        const lines = was ? joined(window.lines, was.lines) : window.lines;
        setRead({ key, lines, next: was && was.lines.length >= window.lines.length ? was.next : window.next, things: window.things });
      },
      (error: unknown) => mine === latest.current && setFailed(error instanceof Error ? error.message : String(error)),
    );
  };
  useEffect(() => {
    if (!kept.current) setRead(null);
    readNewest();
  }, [key]);
  const again = useMemo(() => coalesce(readNewest, 150), [key]);
  useEvents('collection.history', (event) => heard(event, projectsShown) && again(), [key], again);

  const more = () => {
    const now = kept.current;
    if (!where || !now?.next || reading) return;
    const mine = latest.current;
    setReading(true);
    void readHistory(where, asked, now.next).then(
      (window) => {
        setReading(false);
        if (mine !== latest.current) return;
        setRead((was) => (was && was.key === key ? { ...was, lines: joined(was.lines, window.lines), next: window.next } : was));
      },
      (error: unknown) => {
        setReading(false);
        setFailed(error instanceof Error ? error.message : String(error));
      },
    );
  };
  // The next window is read as the foot of the list comes into sight.
  const foot = useRef<HTMLDivElement>(null);
  const moreNow = useRef(more);
  moreNow.current = more;
  const next = kept.current?.next ?? null;
  useEffect(() => {
    const box = foot.current;
    if (!box || !next) return;
    const watching = new IntersectionObserver((seen) => seen.some((one) => one.isIntersecting) && moreNow.current());
    watching.observe(box);
    return () => watching.disconnect();
  }, [next, key]);

  // The words are asked for as they are typed, once typing pauses.
  const typedNow = useRef(typed);
  typedNow.current = typed;
  const askWords = useMemo(() => coalesce(() => setAsked((was) => ({ ...was, words: typedNow.current.trim() || undefined })), 300), []);

  const shownRead = kept.current;
  const who = offered(me.value?.actor ?? null, people, agents.value.map((one) => one.name), speaker.value?.name ?? null);
  if (asked.by && !who.some((one) => one.actor === asked.by)) who.push({ actor: asked.by, name: asked.by });
  const things = shownRead?.things ?? read?.things ?? [];
  const narrowed = Boolean(asked.by || asked.kind || asked.words);
  return (
    <section class="panel history-panel" aria-label="History">
      <div class="panel-head">
        <h2>History</h2>
        <span class="muted">
          {of.kind === 'everything'
            ? 'every line of every history you may read, of every resource group and the factory’s pages'
            : of.kind === 'projects' && of.project
              ? 'every line of every history of this resource group you may read'
              : 'every line of every history you may read, of this workspace’s resource groups and pages'}
        </span>
      </div>
      <div class="analytics-pad stack">
        <div class="row analytics-filters history-filters">
          <label class="row">
            <span class="muted">Who</span>
            <select aria-label="Who did it" value={asked.by ?? ''} onChange={(event) => setAsked({ ...asked, by: event.currentTarget.value || undefined })}>
              <option value="">Anybody</option>
              {who.map((one) => (
                <option key={one.actor} value={one.actor}>
                  {one.name}
                </option>
              ))}
            </select>
          </label>
          <label class="row">
            <span class="muted">What</span>
            <select aria-label="What kind of thing" value={asked.kind ?? ''} onChange={(event) => setAsked({ ...asked, kind: event.currentTarget.value || undefined })}>
              <option value="">Everything</option>
              {things.map(([thing, said]) => (
                <option key={thing} value={thing}>
                  {said}
                </option>
              ))}
            </select>
          </label>
          <form
            class="row history-search"
            role="search"
            onSubmit={(event) => {
              event.preventDefault();
              setAsked({ ...asked, words: typed.trim() || undefined });
            }}
          >
            <input
              type="search"
              aria-label="Words in what happened"
              placeholder="Search the history"
              value={typed}
              onInput={(event) => {
                setTyped(event.currentTarget.value);
                askWords();
              }}
            />
          </form>
          {narrowed && (
            <button
              type="button"
              class="ghost history-clear"
              onClick={() => {
                setTyped('');
                setAsked({});
              }}
            >
              Show everything
            </button>
          )}
        </div>
        {failed && (
          <p class="faint" role="alert">
            {failed}
          </p>
        )}
        {!shownRead ? (
          <p class="muted">Reading the history…</p>
        ) : shownRead.lines.length === 0 && !shownRead.next ? (
          <Empty title={narrowed ? 'Nothing in the history fits' : 'Nothing has a history here yet'}>
            <span class="muted">A line is written as a card, a row, a document, a page or a setting is made or changed.</span>
          </Empty>
        ) : (
          <ol class="history-lines" aria-label="What happened, newest first">
            {/* One person's saves of one thing in one sitting are one line (card 853). */}
            {folded(shownRead.lines, (line) => `${line.record}\u0000${line.actor}`).map((one) => (
              <Line key={keyOf(one.line)} line={one.line} one={one} />
            ))}
          </ol>
        )}
        {shownRead?.next && (
          <div ref={foot} class="history-foot">
            <button type="button" class="history-more" disabled={reading} onClick={more}>
              {reading ? 'Reading…' : 'Show more'}
            </button>
          </div>
        )}
      </div>
    </section>
  );
}

function Line({ line, one }: { line: HistoryLine; one: Folded<HistoryLine> }) {
  const { actor, word } = faceOf(line.actor, line.who);
  const project = line.project === '@' ? null : (projects.value.find((one) => one.id === line.project)?.name ?? line.project);
  const table = tableTabOf(line);
  const called = line.title ? `${line.record} ${line.title}` : line.record;
  return (
    <li class="history-line" data-thing={line.thing} data-actor={line.actor} data-record={line.record} data-project={line.project}>
      <time class="muted" dateTime={new Date(line.ts).toISOString()} title={when(line.ts)}>
        {ago(line.ts)}
      </time>
      <span class="analytics-whom history-who" data-kind={word ?? 'person'}>
        <Face actor={actor} name={line.who} />
        <span class="analytics-name">{line.who}</span>
      </span>
      <span class="history-said">
        {sittingSaid(one)}
        <SittingSaves one={one} record={line.record}>
          {(save) => (
            <li key={keyOf(save)} class="sitting-save" data-seq={save.seq}>
              <time dateTime={new Date(save.ts).toISOString()}>{when(save.ts)}</time>
              <span>{save.said}</span>
            </li>
          )}
        </SittingSaves>
      </span>
      <span class="history-where">
        {project && (
          <button type="button" class="ghost link history-project history-step" title={`Open ${project}`} onClick={() => openTab({ kind: 'project', id: line.project })}>
            {project}
          </button>
        )}
        {table ? (
          <button type="button" class="ghost link history-table history-step" title={`Open ${tableSaid(line)}`} onClick={() => openTab(table)}>
            {tableSaid(line)}
          </button>
        ) : (
          <span class="muted history-table history-step">{tableSaid(line)}</span>
        )}
        <button type="button" class="ghost link history-record history-step" title={`Open ${called}`} onClick={() => openRecord(line)}>
          <code>{line.record}</code> {line.title ?? ''}
        </button>
      </span>
    </li>
  );
}
