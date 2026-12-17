// A table of a project that is neither its board, a library nor its
// mockups: whatever else a blueprint declared, such as who is in its
// fleet and what they do with a card.
//
// It is the table and nothing more: a row a record, a cell changed where
// it is, a row added by what it is called, and one opened to be read
// whole or taken away (where its rows are written only by what keeps it,
// `byhand.ts`, a row is read, as words, and nothing else); and the same records as a list, a gallery, on a
// calendar or in columns by a choice, where somebody saved such a view. What changing a row does is whoever hears of it
// to say (`record.updated`): this page writes the field and draws what is
// then there.
//
// A table that sits beside another (`sits.ts`) is drawn the same way in
// the drawer, beside the page of the table it sits beside (`aside`): the
// same rows, cells and views, with a way to a tab of its own; and one row
// of any table is opened into its form from wherever it is named.

import { StampsDetails } from './stamped.tsx';
import { tableLines } from './outline.tsx';
import type { ComponentChildren } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection } from '../api.ts';
import type { Paged } from '../drawerpage.ts';
import { closedWhy, offered } from '../byhand.ts';
import { KeptBy } from './keptby.tsx';
import { coalesce } from '../events.ts';
import { rowWords } from '../sits.ts';
import { agents, attempt, collections, draftOf, drawer, keepDraft, me, openTab, projectName } from '../store.ts';
import { commentsOnWay } from '../onway.ts';
import { wordsBack } from '../sending.ts';
import { Refused, useSender } from './sendingbox.tsx';
import { tableCalled } from '../called.ts';
import { TableTitle } from './tabletitle.tsx';
import { columns as columnsOf, filled, keptIn, knownBy, titleField } from '../table.ts';
import type { Field, Group, Named, Row } from '../table.ts';
import { TypeBehind } from './typeused.tsx';
import { Empty, useEvents } from '../ui.tsx';
import { saidDeleted } from './trash.tsx';
import { useJourney } from './journey.tsx';
import { RecordTabs } from './recordtabs.tsx';
import type { Tab } from '../tab.ts';
import { TagBox } from './tagbox.tsx';
import { Laid, ViewsHead, useViews } from './laid.tsx';
import { TableActs } from './tablehead.tsx';
import { Titled, copy } from './pagehead.tsx';
import { signs } from './signs.tsx';
import { rowLink } from '../address.ts';
import { PeekProps } from './peekprops.tsx';
import type { Person } from './table.tsx';
import { opensInto, rowsOf, Within } from './within.tsx';
import { useNamed } from './others.ts';
import { useKept } from './returned.tsx';
import { worn } from '../clock.ts';
import { TableWith, useTableTools, ViewsTools } from './tabletools.tsx';
import { TableTelemetry, telemetryHint, useTelemetryTables } from './tabletelemetry.tsx';
import { byHand } from '../byhand.ts';
import { Trail } from './sametab.tsx';
import { useRowsRead, WHOLE } from '../rowsread.ts';
import { SMALL } from '../window.ts';
import { goneBy } from '../drawerkept.ts';
import { RowsFind } from './rowsfind.tsx';
import { bringing, notInView, openedRow } from '../rowfound.ts';
import { outSaid } from '../rowslive.ts';
import { askFilter } from './viewtune.tsx';
import { RowsChart } from './rowschart.tsx';
import { sayViewed } from '../analytics.ts';
import { DESIGNS } from '../designagent.ts';
import { DesignReview } from './designagent.tsx';
import { releasesOf } from '../releasing.ts';
import { ReleaseCards } from './releasecards.tsx';
import { thingCalled } from './viewfind.tsx';
import { ChosenBar, RowSteps } from './chosenbar.tsx';
import { count as chosenCount, NONE, without } from '../rowschosen.ts';
import type { Chosen } from '../rowschosen.ts';
import { rowsApi } from '../rowsapi.ts';
import { mayChoose } from '../icons.ts';
import { hasPage } from '../rowpage.ts';
import { openRowTab, RowPage } from './rowpage.tsx';
import { asksMore } from '../rowmaking.ts';
import { openMaking } from './rowmaking.tsx';

/** Shows a table in the drawer, beside whatever page is showing. */
export function openAside(project: string, name: string): void {
  // Called for people as its page calls it (the team is Team, card 1050), its name where it is called nothing.
  const table = collections.peek()[project]?.find((one) => one.name === name);
  drawer.value = { title: `${projectName(project)} ${table ? tableCalled(table) : name}`, body: () => <RecordsView key={`${project}/${name}`} project={project} name={name} aside />, page: { tab: { kind: 'table', project, name } } };
}

/**
 * Opens one row of a table into its form in the drawer, as its own page
 * opens it. Where it was opened from a table shown in the drawer, `back`
 * shows that table again: when the form is left, and from its head.
 */
export function openRow(project: string, name: string, row: Row, back?: () => void, at?: number, backCalled?: string): void {
  const table = (collections.value[project] ?? []).find((each) => each.name === name);
  const called = titleField(table?.fields ?? []);
  sayViewed(project, name, row.id);
  drawer.value = {
    title: String((called && row.data[called.name]) || row.id),
    body: () => <One key={row.id} project={project} name={name} row={row} back={back} backCalled={backCalled} at={at} />,
    gone: goneBy(() => api.record(row.id)),
    page: pageOfRow(project, table, row),
  };
}

/**
 * The page a row is on: a page of its own where it has one (card 1114), else its form over its table where its table
 * is shown as rows; a document, a card or mockups have their own ways.
 */
function pageOfRow(project: string, table: Collection | undefined, row: Row): Paged | undefined {
  if (!table || table.name === 'board' || table.store === 'documents' || table.store === 'mockups') return undefined;
  if (hasPage(table)) return { tab: { kind: 'row', project, name: table.name, id: row.id, title: knownBy(row, table.fields) || row.id } };
  return { tab: { kind: 'table', project, name: table.name }, row: row.id };
}

/**
 * Shows one row of a table in its form, over its table, as an address
 * that names it asks (`address.ts`). One that is not there, or is not the
 * reader's to read, is said so in the drawer, in the same words.
 */
export function showRow(project: string, name: string, id: string, open: (tab: Tab) => void = (tab) => openTab(tab)): void {
  // Asked for by where it is: its table is brought to it as it shows (card 976).
  bringing.value = id;
  open({ kind: 'table', project, name });
  const none = () => {
    drawer.value = {
      title: id,
      body: () => (
        <Empty title="There is no such row here">
          {id} is not a row of {name} that you may read: it was taken away, or was never there.
        </Empty>
      ),
    };
  };
  void api.record(id).then((row) => (row.id === id ? openRow(project, name, row) : none()), none);
}

/** Where the view of its table leaves the row out, said at the top of its form, with what shows it (card 976). */
function RowOut({ id }: { id: string }) {
  const out = notInView.value;
  if (out?.id !== id) return null;
  return (
    <p class="row-out" role="status">
      Not in this view. {out.said}{' '}
      <button type="button" class="ghost link" onClick={out.show}>
        Show it
      </button>
    </p>
  );
}

/** Copies the address that opens a row's form over its table (`address.ts`), from the form's head. */
function RowLink({ project, name, id }: { project: string; name: string; id: string }) {
  return (
    <button type="button" class="ghost icon row-link" aria-label="Copy link" title="Copy an address that opens this row" onClick={() => void copy(rowLink(project, name, id), `Copied. It opens ${id} for whoever is signed in to this factory here and may read it.`)}>
      {signs.link()}
    </button>
  );
}

/**
 * One row's form, of the table as it is now, for wherever it is opened
 * from. `closed` says why nothing of it is the reader's to change, and
 * `closedFor` why one field is not, where whoever draws it says so (an
 * agent's setup, `agentedit.tsx`).
 */
export function One({ project, name, row, back, backCalled, closed, closedFor, at }: { project: string; name: string; row: Row; back?: () => void; backCalled?: string; closed?: string | null; closedFor?: (field: Field) => string | null; at?: number }) {
  const table = (collections.value[project] ?? []).find((each) => each.name === name);
  // A row of the table the board keeps its releases in is a release, whose page lists its cards (`releasecards.tsx`).
  const releasing = releasesOf((collections.value[project] ?? []).find((each) => each.name === 'board')?.fields ?? []);
  const others = useNamed(project, table?.fields ?? [], name);
  // A field that names a record of this table is chosen from its own rows, as they were last read.
  const rows = rowsOf(project, name).rows.value;
  if (!table) return <p class="faint">There is no such table here any more.</p>;
  const people: Person[] = agents.value.map((slot) => ({ value: `agent:${slot.name}`, name: slot.name }));
  const named: Named = { ...others, [name]: { fields: table.fields, rows: rows ?? [row] } };
  return (
    <>
      {back && (
        <div class="row-acts">
          <button type="button" class="ghost link sits-back" onClick={back}>
            ‹ {backCalled ?? `All ${rowWords(table, [project, projectName(project)]).many}`}
          </button>
        </div>
      )}
      <RowOut id={row.id} />
      <Whole
        // On the line of its tabs, at their right (card 880). A document and a mockup have addresses of their own, as files; a card is its board's.
        acts={table.store !== 'documents' && table.store !== 'mockups' && name !== 'board' && <RowLink project={project} name={name} id={row.id} />}
        project={project} name={name} row={row} fields={columnsOf(table.fields, table.order_chosen)} groups={table.groups} people={people} named={named} what={rowWords(table, [project, projectName(project)]).one} onDone={back ?? (() => (drawer.value = null))} closed={closed} closedFor={closedFor} kept={closedWhy(table)} at={at} review={name === DESIGNS ? <DesignReview project={project} id={row.id} /> : name === releasing ? <ReleaseCards project={project} row={row} /> : undefined} />
    </>
  );
}

/**
 * Escape, while a table is shown in the drawer, is first for what is
 * open in the table: a cell being filled in, or what a button of its head
 * opened (its layout, a menu, the menu of a column's head, the icons of a column). The frame puts the
 * drawer away on Escape whatever was meant by it, so the key is kept from
 * the frame while anything is open, wherever the caret is, and what was
 * opened is told as a press outside it would tell it. With nothing open,
 * Escape is the drawer's, as it always was.
 *
 * Whether anything is open is asked as the key comes down (`opens`, at
 * the window, before anything else hears it): asked on the way back up, a
 * cell that had just closed itself was no longer there. Where the caret
 * is in the table the key goes on to whatever has it, a cell's own way of
 * being given up, and is stopped as it leaves the table (`firstHere`);
 * where the caret is elsewhere it goes no further.
 */
const OPEN = '.cell-edit, .menu, .layout-menu';
const taken = new WeakSet<Event>();
function closeOpen(): void {
  document.dispatchEvent(new Event('pointerdown', { bubbles: true }));
}
function opens(table: HTMLElement | null, event: KeyboardEvent): void {
  if (event.key !== 'Escape' || !table || !(table.querySelector(OPEN) || document.querySelector('.iconpick, .headmenu, .dropdown'))) return;
  if (table.contains(event.target as Node)) return void taken.add(event);
  event.stopPropagation();
  closeOpen();
}
function firstHere(event: KeyboardEvent): void {
  if (!taken.has(event)) return;
  event.stopPropagation();
  closeOpen();
}

/**
 * What a table shown fixed to one thing is held to (card 1461: an agent's Asked of it): a column and the one value its
 * rows hold there, beside whatever the view looked at is filtered by, which nobody choosing a view lets go of; and how it
 * is shown again in the drawer, which a row's form opened from it goes back to.
 */
export interface Fixed {
  field: string;
  value: string;
  again: () => void;
  /** What the way back to it from a row's form says. */
  called: string;
}

/** The line the daemon holds a window to for what is fixed (`typed::queried`): the column and its value, quoted. */
export const fixedLine = (fixed: Fixed): string => `${fixed.field}:"${fixed.value.replace(/"/g, '')}"`;

export function RecordsView({ project, name, aside, trail, fixed }: { project: string; name: string; aside?: boolean; trail?: boolean; fixed?: Fixed }) {
  const table = (collections.value[project] ?? []).find((each) => each.name === name);
  // Fixed to one thing, what is read and kept is that thing's alone, apart from the table's whole.
  const held = fixed ? fixedLine(fixed) : null;
  const keptAt = held ? `${project}/${name}?${held}` : `${project}/${name}`;
  // `null` while they are first being read.
  // What was read is shown at once when its tab shows again, and read again behind.
  const [read, setRows] = useKept<Row[] | null>(`rows:${keptAt}`, null);
  // Read whole, the rows of what is fixed alone; read a window at a time the daemon holds them to it.
  const rows = useMemo(() => (read && fixed ? read.filter((row) => row.data[fixed.field] === fixed.value) : read), [read, fixed?.field, fixed?.value]);
  const [adding, setAdding] = useState(false);
  // Shown, it was looked at: once a half hour is all that is kept of it (`analytics.ts`).
  useEffect(() => sayViewed(project, name), [project, name]);
  // Its own look is a table; whoever looks at it saves other views beside that.
  const views = useViews(project, table, name, 'table');
  // How it is laid out, filtered, sorted and charted, in a panel beside it that its tab keeps; not in the drawer, which has no room beside.
  const tools = useTableTools(true, aside);
  // Laid out as a table it is read a window at a time, sorted, filtered as the view is and counted by the daemon
  // (`rowsread.ts`), whatever it holds; what the view is sorted by is sent with each reading, and the reader's zone,
  // which a day said by a word in its filter is worked out in.
  const sort = views.sorts;
  const setSort = views.setSorts;
  // A view the table keeps, or the reader's own changes to the look it is drawn with where it keeps none, read as they have it.
  // Judged by the table the view was saved to here, with its sort: by the tables as last read, a first change was read
  // twice, by no view and a moment later by the view, and its rows drawn, taken away and drawn again.
  const keptView = views.kept;
  const says = { filter: views.filter, group: views.view.group ?? null, figures: views.view.figures ?? null };
  // What is searched for among the view's rows, the view's alone and kept by the tab: laid out as a table, the daemon
  // looks for it row by row (`rowsfind.tsx`); laid out another way, the rows in hand are narrowed to it (`Laid`).
  const find = views.find;
  const reading = useRowsRead(project, name, { view: keptView ? views.view.name : null, sort, zone: worn.value.zone, says, find, q: held }, table !== undefined, `rows.read:${keptAt}`);
  const counted = reading.counted;
  // Every row is read as well only while the table is small enough (`WHOLE`), for what still goes by all of them: the
  // other layouts, what a view can be held to, a CSV written out, a row naming another of the same table. Past that
  // nothing reads it whole.
  const whole = counted !== null && counted.of <= WHOLE;
  const reload = useMemo(() => coalesce(() => void api.records(project, name).then(setRows, () => setRows([])), 80), [project, name]);
  useEffect(() => {
    if (whole) reload();
    else if (counted !== null) setRows(null);
  }, [reload, whole]);
  // Read once, and again when a record of it is added, changed or taken
  // away by anyone, or the table itself is declared again; and where the
  // stream may have missed some of that, or came back after it was lost.
  useEvents(
    ['record.created', 'record.updated', 'record.removed', 'collection.ensured', 'collection.fields'],
    (event) => whole && event.data?.project === project && (event.data?.collection ?? event.data?.name) === name && reload(),
    [project, name, reload, whole],
    () => whole && reload(),
  );

  // What its records name, where a field names records of another table.
  const others = useNamed(project, table?.fields ?? [], name);

  // Rows chosen to be acted on together (card 1091), of the view as it stands: another view, filter, sort or search lets
  // go of them, and a row taken away by anyone is let go of.
  const [chosen, setChosen] = useState<Chosen>(NONE);
  const choosingOf = JSON.stringify([views.at, find, views.filter, sort]);
  useEffect(() => setChosen(NONE), [choosingOf]);
  useEvents(['record.removed'], (event) => event.data?.project === project && event.data?.collection === name && setChosen((was) => without(was, [String(event.data?.id)])), [project, name]);
  // Rows given back from the Trash come back where they stood, among rows read already: the view is read again around
  // where the reader is, once for all that came back together.
  const readNow = useRef(reading);
  readNow.current = reading;
  const restored = useMemo(() => coalesce(() => readNow.current.again(), 120), []);
  useEvents(['record.created'], (event) => event.data?.restored === true && event.data?.project === project && event.data?.collection === name && restored(), [project, name, restored]);
  const asking = { view: keptView ? views.view.name : null, sort, zone: worn.value.zone, find, q: held };
  const anyChosen = chosenCount(chosen, counted?.count ?? 0) > 0;
  // Escape lets go of them, where nothing in the table is open and, on the table's own page, no row's form is over it.
  // Listened for all along and asked of what is chosen as the key comes: listened for only once something was chosen, an
  // Escape pressed as the first row was chosen came before the listening did.
  const choosingNow = useRef(anyChosen);
  choosingNow.current = anyChosen;
  useEffect(() => {
    const key = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || !choosingNow.current || (!aside && document.querySelector('.drawer')) || document.querySelector(`${OPEN}, .iconpick, .headmenu, .dropdown`)) return;
      event.stopPropagation();
      choosingNow.current = false;
      setChosen(NONE);
    };
    window.addEventListener('keydown', key, true);
    return () => window.removeEventListener('keydown', key, true);
  }, [aside]);
  // The ids of a run's rows not in hand, read where they stand in the view.
  const readIds = async (band: string | null, from: number, many: number) => {
    const ids: string[] = [];
    while (ids.length < many) {
      const read = await rowsApi.window(project, name, { ...asking, band, from: { at: from + ids.length }, limit: Math.min(200, many - ids.length) });
      if (read.rows.length === 0) break;
      ids.push(...read.rows.map((row) => row.id));
    }
    return ids;
  };

  // In the drawer, Escape is first for what is open in the table (`opens`).
  const shown = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!aside) return;
    const first = (event: KeyboardEvent) => opens(shown.current, event);
    window.addEventListener('keydown', first, true);
    return () => window.removeEventListener('keydown', first, true);
  }, [aside]);

  // The row whose drawer is open is found in the table and marked (card 976): where it is not drawn (opened in a new
  // tab, from a link or the address, or deep in a table read a window at a time), where it stands in the view is read
  // and the table brought to it; where the view leaves it out, the drawer's head says so and how to show it.
  const opened = aside ? null : openedRow(drawer.value?.page, project, name);
  // The table is brought to the row only where the row was asked for by where it is (`bringing`): a row opened over a
  // table already showing (a press, what an automation acted on) is marked where it is, and the table is left where it
  // was, as it is when the drawer closes.
  useEffect(() => {
    if (!opened || !table) {
      if (notInView.peek() && !opened) notInView.value = null;
      return;
    }
    const bring = bringing.peek() === opened;
    let gone = false;
    const drawn = () => shown.current?.closest('.view')?.querySelector(`[data-row="${CSS.escape(opened)}"]`) ?? null;
    if (drawn()) {
      if (notInView.peek()?.id !== opened) notInView.value = null;
      if (bring) {
        drawn()?.scrollIntoView({ block: 'nearest' });
        bringing.value = null;
      }
      return;
    }
    bringing.value = null;
    // Not drawn: brought to where it was asked for by where it is, and otherwise only asked whether the view holds it.
    void (bring ? reading.goTo(opened, false) : reading.holds(opened)).then((found) => {
      if (gone) return;
      if ('in' in found && !found.in) {
        const out = found.out;
        // Shown by asking for it: the table is brought to it as the view lets it in.
        const show = () => {
          bringing.value = opened;
          if (out.includes('find')) views.seek('');
          else if (out[0]) askFilter(views.at, out[0]);
        };
        notInView.value = { id: opened, said: outSaid(out, columnsOf(table.fields, table.order_chosen)), show };
        return;
      }
      if (notInView.peek()?.id === opened) notInView.value = null;
      if (bring) requestAnimationFrame(() => drawn()?.scrollIntoView({ block: 'nearest' }));
    });
    return () => {
      gone = true;
    };
  }, [opened, views.at, views.find, table !== undefined]);

  if (!table) {
    return (
      <Empty title="There is no such table here">
        A project has a table once a blueprint declares it: <code>std/fleet</code> declares <code>agents</code> and <code>stages</code>.
      </Empty>
    );
  }
  const fields = columnsOf(table.fields, table.order_chosen);
  const people: Person[] = agents.value.map((slot) => ({ value: `agent:${slot.name}`, name: slot.name }));
  // What one of its rows is called and what several are: in the words it is called for people where it is (`A/B attempts`).
  // A word that would only repeat its project's name says nothing of a row (card 1112).
  const words = rowWords(table, [project, projectName(project)]);
  const what = words.one;
  const where = keptIn(table);
  // A table whose rows are written only by what keeps it is read here: nothing adds a row or changes one (`byhand.ts`).
  const hand = offered(table);
  const change = async (row: Row, field: Field, value: unknown) => {
    // The reader's own change is drawn where the row is as the daemon says it, and is counted as nothing that changed under them.
    // And drawn as it was changed until what is read of the row has caught up with it (`rowsheld.ts`).
    reading.mine(row.id);
    const answered = reading.changing(row.id, { [field.name]: value });
    answered(await attempt(() => api.setRecord(row.id, { [field.name]: value })));
    if (whole) reload();
  };
  const called = titleField(table.fields);
  // A field that names a record of this table is chosen from its own rows.
  const named: Named = { ...others, [name]: { fields: table.fields, rows: rows ?? [] } };
  // Several opened one after another (the chosen rows' Open each), each form has the way to the next and back at its head.
  const open = (row: Row, apart?: boolean, steps?: { rows: Row[]; at: number }) => {
    // Ctrl or Cmd, or the middle button, on its Open: a row with a page opens as that page, in a tab (card 1114).
    if (apart && hasPage(table)) return openRowTab(project, name, row);
    // From the drawer, its form takes the table's place there, and gives it back: fixed as it was, where it was.
    if (aside) return fixed ? openRow(project, name, row, fixed.again, undefined, fixed.called) : openRow(project, name, row, () => openAside(project, name));
    drawer.value = {
      title: knownBy(row, table.fields),
      body: () => (
        <>
          <RowOut id={row.id} />
          <Whole
            key={row.id}
            // On the line of its tabs, at their right (card 880).
            acts={
              <>
                {steps && <RowSteps at={steps.at} of={steps.rows.length} go={(at) => open(steps.rows[at]!, false, { rows: steps.rows, at })} />}
                <RowLink project={project} name={name} id={row.id} />
              </>
            }
            project={project}
            name={name}
            row={row}
            fields={fields}
            groups={table.groups}
            people={people}
            named={named}
            what={what}
            kept={closedWhy(table)}
            review={name === DESIGNS ? <DesignReview project={project} id={row.id} /> : undefined}
            onDone={() => {
              drawer.value = null;
              reading.mine(row.id);
              if (whole) reload();
            }}
            // Each property is kept as it is changed (card 1131): the table draws it as the daemon says, as a cell's own change.
            onWriting={() => reading.mine(row.id)}
            onWritten={() => whole && reload()}
          />
        </>
      ),
      gone: goneBy(() => api.record(row.id)),
      // The row it is the page of, which the table marks (card 976).
      page: pageOfRow(project, table, row),
    };
  };
  // Written out and read in against every record as it is then, read as it is asked for: the rows drawn are a window of them.
  // Fixed to one thing, its rows alone.
  const readEvery = () => api.records(project, name).then((all) => (fixed ? all.filter((row) => row.data[fixed.field] === fixed.value) : all));
  const every = counted ? { read: readEvery, count: fixed ? counted.count : counted.of, again: () => reading.again() } : undefined;
  // A table its pipeline fills from telemetry has a Telemetry part in its gear: what it keeps (card 1206).
  const telemetry = useTelemetryTables(project, !byHand(table));
  const telemetered = telemetry?.tables.find((one) => one.set && one.table === name) ?? null;
  // What the table has of its own to be done with it, first among its settings in its Details.
  const own = () => [
    ...(telemetered ? [{ label: 'Telemetry', mark: signs.pipeline(), hint: telemetryHint(telemetered), opens: 'telemetry', act: () => tools.show('telemetry') }] : []),
    ...tableLines(project, name),
  ];
  // The Tools panel takes room beside the whole page, its head too, from the top of the page's area (`tabletools.tsx`).
  return (
    <TableWith
      tools={tools}
      panel={() => (
        <ViewsTools
          tools={tools}
          views={views}
          rows={rows}
          what={what}
          counted={counted}
          chart={() => <RowsChart views={views} rows={rows} what={what} say={thingCalled(views.heads.fields, named, people)} people={people} />}
          details={{ tab: { kind: 'table', project, name }, table, rows, what, every, own }}
          parts={telemetered ? { telemetry: () => <TableTelemetry project={project} table={telemetered} /> } : undefined}
        />
      )}
    >
    {/* Its project the path above its head, which says its name alone (card 1112); the Tools panel stands beside both. */}
    {trail && !aside && <Trail tab={{ kind: 'table', project, name }} />}
    <div class={aside ? 'split sits-table' : 'split'} ref={shown} onKeyDown={aside ? firstHere : undefined}>
      <div class="view-head">
        <Titled class="table-head-title">
          {/* In the drawer its name is the drawer's own head. */}
          {/* What it is for, as its blueprint says, is said where its name is pointed at, and takes no line of the head. */}
          {!aside && (
            // Its name alone, as Notion's database title is: the project is the path above it (card 1112).
            // Renamed in place, as a page's title is (card 1111, `tabletitle.tsx`).
            <TableTitle project={project} table={table} />
          )}
          {(counted || rows) && (
            <span class="muted">
              {/* Fixed to one thing, how many are of it, and not how many the table has. */}
              {((fixed ? counted?.count : counted?.of) ?? rows!.length).toLocaleString()} {((fixed ? counted?.count : counted?.of) ?? rows!.length) === 1 ? words.one : words.many}
            </span>
          )}
          {where && (
            <span class="faint" title={where.more}>
              {where.words}
            </span>
          )}
          {/* What keeps it, by name, where its rows are not written by hand (card 1291). */}
          <KeptBy table={table} />
          {!aside && <TypeBehind table={table} />}
        </Titled>
        <span class="grow" />
        {!aside && (
          <TableActs tab={{ kind: 'table', project, name }} table={table} rows={rows} tool={tools.tool} />
        )}
        {aside && !fixed && (
          <button type="button" title="This table in a tab of its own, as wide as the page" onClick={() => {
              // What was in the drawer goes to a tab of its own: it is put away, and kept for no tab to have back.
              drawer.value = null;
              openTab({ kind: 'table', project, name });
            }}
          >
            Open as a tab
          </button>
        )}
        <ViewsHead
          views={views}
          rows={rows}
          counted={counted}
          what={what}
          aside={aside}
          onPanel={aside ? undefined : () => tools.show('layout', true)}
          // Where the page has a Tools panel its layout is a line of the panel's list, with no button of the head for it.
          onTool={aside ? undefined : (at) => tools.show(at, true)}
          // A new row at the right end of the row of tools, in every layout (card 885): where people write its rows alone.
          onNew={hand.adds ? () => setAdding(true) : undefined}
          search={views.layout === 'table' ? <RowsFind key={views.at} find={find} onFind={views.seek} reading={reading} what={what} /> : undefined}
        />
      </div>
      <div class="table-body">
      {views.layout === 'table' && counted && (
        <ChosenBar
          project={project}
          name={name}
          table={table}
          words={words}
          chosen={chosen}
          shown={counted.count}
          asked={asking}
          writes={hand.changes && hand.removes && table.store === 'local' && name !== 'board' && mayChoose(me.value?.principal.scopes ?? [], table)}
          people={people}
          named={named}
          onChoose={setChosen}
          onDone={() => {
            if (whole) reload();
            reading.again();
          }}
          onOpenEach={(rows) => open(rows[0]!, false, { rows, at: 0 })}
        />
      )}
      {views.layout !== 'table' && views.layout !== 'chart' && counted !== null && !whole ? (
        // Laid out another way it would read every row: past `WHOLE` it is read a window at a time, as a table alone, until the other layouts are.
        <div class="empty">
          This table has {counted.of.toLocaleString()} {words.many}: laid out as a {views.layout} it would read every one of them. Lay this view out as a table, which reads them a window at a time.
        </div>
      ) : (views.layout === 'table' || (views.layout === 'chart' && counted !== null && !whole) ? counted === null && rows === null : rows === null) ? (
        <div class="empty">Reading the table</div>
      ) : (
        <Laid
          views={views}
          fields={fields}
          groups={table.groups}
          current={opened}
          // Marked only: the table is brought to it here, where it came with the row's drawer open (above).
          brings={false}
          rows={rows ?? []}
          reads={{ reading, sort, setSort, large: (counted?.of ?? 0) > SMALL }}
          choose={views.layout === 'table' && counted ? { chosen, onChoose: setChosen, shown: counted.count, read: readIds } : undefined}
          // Too large to be read whole, a chart of it reads its own rows, at most so many (`chartlayout.tsx`).
          unheld={counted !== null && !whole ? counted.of : null}
          people={people}
          named={named}
          what={what}
          adding={hand.adds && adding}
          byHand={hand.changes}
          onOpen={open}
          within={opensInto(project, name) ? (row) => <Within project={project} name={name} id={row.id} /> : undefined}
          onChange={hand.changes ? change : undefined}
          onAdd={
            hand.adds
              ? async (title) => {
                  setAdding(false);
                  // Where every row has to say more than its title, it is made in the drawer as that is given (card 1131).
                  if (title && asksMore(table.fields, called?.name ?? 'title')) {
                    return void openMaking(project, name, { [called?.name ?? 'title']: title }, (row) => {
                      if (whole) reload();
                      reading.again();
                      open(row);
                    });
                  }
                  const made = title ? await attempt(() => api.addRecord(project, name, { [called?.name ?? 'title']: title })) : undefined;
                  if (whole) reload();
                  reading.again();
                  return made?.id;
                }
              : undefined
          }
        />
      )}
      </div>
    </div>
    </TableWith>
  );
}


/**
 * One record read whole: its properties, each changed in place and kept at once as Notion's database pages have them
 * (card 1131, `PeekProps`), its page under them where its table gives its rows one, and the record taken away. A
 * field of words is written as it is left, not a letter at a time: something may be following this table. What is
 * shown once it is taken away is whoever opened it to say (`onDone`). A row of a table what keeps it writes is read,
 * each field as words, and is not taken away.
 */
function Whole(props: { acts?: ComponentChildren; project: string; name: string; row: Row; fields: Field[]; groups?: Group[] | null; people: Person[]; named: Named; what: string; onDone: () => void; closed?: string | null; closedFor?: (field: Field) => string | null; kept?: string | null; at?: number; review?: ComponentChildren; onWriting?: () => void; onWritten?: () => void }) {
  const { project, row, fields, people, what, onDone, closed } = props;
  // Where its table's rows are written only by what keeps it (`byhand.ts`), every field is read as words and none is
  // changed here, nor is the row taken away: it is what happened. What was said on it, its history and what is
  // attached to it are as any row's.
  const kept = props.kept ?? null;
  // What has happened to it and what was said on it, where its table keeps
  // that; and somewhere to say more, which whatever follows the table hears.
  // What is being said is kept in the store until it is sent: the drawer
  // closes on a key, and the page is put away when another tab is shown.
  const lines = useJourney(row.id);
  const unsaid = `say:${row.id}`;
  const [saying, setSaying] = useState(draftOf(unsaid)?.text ?? '');
  const write = (text: string) => {
    setSaying(text);
    keepDraft(unsaid, text.trim() ? { text, base: '' } : null);
  };
  // Drawn where it lands at once, faint, and the box emptied; refused, its words back in it (`onway.ts`).
  const sender = useSender(commentsOnWay);
  const say = async () => {
    const words = saying.trim();
    if (!words || sender.busy) return;
    write('');
    await sender.send({ place: row.id, parent: null, body: words }, () => api.say(row.id, words).then(() => null), (body) => write(wordsBack(body, draftOf(unsaid)?.text ?? '')));
  };
  const box = (
    <div class="card-say">
      <TagBox rows={2} value={saying} label={`Say something on this ${what}`} placeholder={`Say something on this ${what}. Name somebody with @ and they are told in their inbox.`} onInput={write} />
      <div class="row">
        <span class="grow" />
        <button type="button" disabled={!saying.trim() || sender.busy} aria-busy={sender.busy || undefined} onClick={() => void say()}>
          {sender.busy ? 'Saying…' : 'Say'}
        </button>
      </div>
      <Refused failed={sender.failed} />
    </div>
  );
  const table = (collections.value[project] ?? []).find((each) => each.name === props.name);
  // A row's page (card 1114), under its properties, over what else is said of it and Remove.
  const paged = table !== undefined && hasPage(table) ? table : null;
  return (
    // One row of tabs at the top, as a card's form has them: Details, which is its properties and what takes the row
    // away; what was said on it, with the box to say more, apart from what happened to it; and what is attached to it.
    <RecordTabs record={row.id} kept={`row-tab:${row.id}`} of={`What is kept of this ${what}`} lines={lines} box={box} at={props.at} acts={props.acts} may={!closed} reply={{ record: row.id, among: 'record' }} empty="Nothing has been kept of it yet.">
      {/* A card of the project's designer is reviewed before what it keeps: its files before and after, and what is done with them. */}
      {props.review}
      {table ? (
        <PeekProps
          project={project}
          library={table}
          record={row.id}
          // What its table says is kept on a record for whatever looks after it is nobody's to fill in; and only what the
          // row's own values say it needs, where its table says so (`shown_if`, card 1092), as its values are now (`DocProps`).
          row={{ fields: filled(fields), groups: props.groups, seed: row, closed, closedFor: props.closedFor, kept, what, onWriting: props.onWriting, onWritten: props.onWritten }}
        />
      ) : (
        <p class="faint">There is no such table here any more.</p>
      )}
      {paged && <RowPage table={paged} row={row} />}
      <div class={paged ? 'form row-page-foot' : 'form'}>
        <StampsDetails row={row} fields={fields} people={people} />
        <p class="faint">{row.id}</p>
        {kept && !closed && <p class="faint row-closed">{kept}</p>}
        {closed ? (
          <p class="faint row-closed">{closed}</p>
        ) : kept ? null : (
          <div class="row">
            <button
              type="button"
              class="danger"
              onClick={async () => {
                const gone = await attempt(() => api.removeRecord(row.id));
                if (gone === undefined) return;
                // Into the Trash, with Undo, which gives it back where it was.
                saidDeleted(gone as { trash?: string; kept?: number | null }, knownBy(row, fields) || `This ${what}`);
                onDone();
              }}
            >
              Remove this {what}
            </button>
          </div>
        )}
      </div>
    </RecordTabs>
  );
}
